use crate::ts_file;
use anyhow::{Result, bail};
use serde::Serialize;
use std::{fmt::Display, ops::Range};
use ts_rs::TS;

// credits to: https://www.redblobgames.com/maps/terrain-from-noise/

#[derive(
    Debug, Clone, Copy, strum::EnumIter, TS, Serialize, PartialEq, PartialOrd,
)]
#[ts(export, export_to = ts_file!())]
pub(crate) enum Biome {
    Ocean,
    Coast,
    Lake,
    Ice,
    Tundra,
    Taiga,
    Plain,
    Wood,
    Steppe,
    Desert,
    Savanna,
    Jungle,
    Marsh,
}

impl Biome {
    pub(crate) fn is_water(self) -> bool {
        matches!(self, Biome::Ocean | Biome::Coast | Biome::Lake)
    }
}

#[derive(Debug, Clone, Copy, TS, Serialize, PartialEq)]
#[ts(export, export_to = ts_file!())]
pub(crate) enum Landform {
    Flat,
    Hills,
    Mountains,
}

#[derive(Debug, Clone, Copy, TS, Serialize)]
#[ts(export, export_to = ts_file!())]
pub(crate) struct Terrain {
    pub(crate) biome: Biome,
    pub(crate) landform: Landform,
    pub(crate) elevation: f32,
}

#[derive(Debug, Clone, Copy, TS, Serialize)]
#[ts(export, export_to = ts_file!())]
pub(crate) struct LandCell {
    pub(crate) terrain: Terrain,
    pub(crate) temp: f32,
    pub(crate) humidity: f32,
    pub(crate) u: u32,
    pub(crate) v: u32,
}

impl LandCell {
    fn new(u: u32, v: u32) -> LandCell {
        let biome = Biome::Plain;
        let terrain = Terrain {
            biome,
            landform: Landform::Flat,
            elevation: 0.0,
        };
        LandCell {
            terrain,
            temp: 0.0,
            humidity: 0.0,
            u,
            v,
        }
    }
}

impl Display for LandCell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let cell_char = match (self.terrain.landform, self.terrain.biome) {
            (Landform::Mountains, _) => '^',
            (Landform::Hills, b) if !b.is_water() => 'n',
            (_, Biome::Ocean) => '~',
            (_, Biome::Coast) => '-',
            (_, Biome::Lake) => 'o',
            (_, Biome::Ice) => '*',
            (_, Biome::Tundra) => ',',
            (_, Biome::Taiga) => 't',
            (_, Biome::Plain) => '.',
            (_, Biome::Wood) => '#',
            (_, Biome::Steppe) => ':',
            (_, Biome::Desert) => '"',
            (_, Biome::Savanna) => ';',
            (_, Biome::Jungle) => '&',
            (_, Biome::Marsh) => '%',
        };

        write!(f, "{}", cell_char)
    }
}

/*
 * w ---------------
 *|   * * * * * * * *
 *|    * * * * * * *
 *|   * * * * * * * *
 *|    * * * * * * *
 *|   * * * * * * * *
 *h
 *
 */

#[derive(Debug, TS, Serialize)]
#[ts(export, export_to = ts_file!())]
pub(crate) struct World {
    pub(crate) cells: Vec<LandCell>,
    pub(crate) world_width: u32,
    pub(crate) world_height: u32,
}

impl Display for World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for v in 0..self.world_height {
            if v % 2 == 0 {
                for u in 0..self.world_width {
                    write!(f, "{} ", self.cells[self.index((u, v))])?;
                }
            } else {
                write!(f, " ")?;
                for u in 0..self.world_width {
                    write!(f, "{} ", self.cells[self.index((u, v))])?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl World {
    pub fn new(w: u32, h: u32, conf: &WorldGenConf) -> Result<World> {
        if w < 2 || w % 2 != 0 {
            bail!("World width have to be at least 2 and even, got: {}", w);
        }

        if h < 3 {
            bail!("World height have to be at least 3, got: {}", h);
        }

        let mut cells = Vec::with_capacity((w * h) as usize);

        for v in 0..h {
            for u in 0..w {
                cells.push(LandCell::new(u, v));
            }
        }

        let mut world = World {
            cells,
            world_width: w,
            world_height: h,
        };

        crate::world_gen::world_gen(&mut world, conf)?;

        Ok(world)
    }

    pub fn index(&self, (u, v): (u32, u32)) -> usize {
        (v as usize) * (self.world_width as usize) + (u as usize)
    }
}

#[derive(Debug, Clone, Serialize, TS)]
pub(crate) struct WorldGenConf {
    /// range of min and max elevation
    pub(crate) elevation_range: Range<f64>,
    /// above 1 flattens coasts and lowlands and sharpens peaks; 1 is linear
    pub(crate) elevation_exponent: f64,
    /// the seed to generate noise
    pub(crate) perlin_noise_seed: u32,
    /// number of noise layers
    pub(crate) perlin_octaves: usize,
    /// the amount of increase in amp per octave
    pub(crate) perlin_frequency: f64,
    /// lower makes smoother
    pub(crate) perlin_persistence: f64,
    ///humidity right at the coastline
    pub(crate) water_humidity: f32,
    /// how many cells it takes to fall
    pub(crate) humidity_falloff: f32,
    /// how strongly high ground caps the moisture air can carry past it
    pub(crate) rain_shadow: f32,
    /// how much drier the 30° belts and poles are than the equator and 60°, 0..1
    pub(crate) belt_dryness: f32,
    /// share of a cell's air mixed in from all neighbours instead of upwind, 0..1
    pub(crate) wind_spread: f32,
    /// temp at equator
    pub(crate) max_temp: f32,
    /// temp at polls
    pub(crate) min_temp: f32,
    /// how much colder the highest peak is than sea level
    pub(crate) elevation_temp_drop: f32,
}
