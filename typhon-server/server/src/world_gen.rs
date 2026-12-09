use crate::terrain::Biome;
use crate::terrain::LandCell;
use crate::terrain::Landform;
use crate::terrain::World;
use crate::terrain::WorldGenConf;
use anyhow::{Result, bail};
use noise::Fbm;
use noise::MultiFractal;
use noise::NoiseFn;
use noise::Perlin;
use rayon::prelude::*;
use std::cmp::max;
use std::cmp::min;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_6};
use std::f64::consts::TAU;
use tracing::instrument;

pub fn clamp<T: std::cmp::Ord>(value: T, range: std::range::Range<T>) -> T {
    min(max(value, range.start), range.end)
}

const SEA_SHARE: f64 = 0.42;

#[instrument(skip_all)]
pub fn world_gen(world: &mut World, conf: &WorldGenConf) -> Result<()> {
    let fbm = Fbm::<Perlin>::new(conf.perlin_noise_seed)
        .set_octaves(conf.perlin_octaves)
        .set_frequency(conf.perlin_frequency)
        .set_persistence(conf.perlin_persistence);

    let radius = world.world_width as f64 / TAU;
    let elevation_range = &conf.elevation_range;

    let mut noise = Vec::with_capacity(world.cells.len());
    for v in 0..world.world_height {
        for u in 0..world.world_width {
            let px = u as f64 + 0.5 * (v % 2) as f64;
            let py = v as f64 * 3f64.sqrt() / 2.0;
            let theta = TAU * px / world.world_width as f64;
            noise.push(fbm.get([
                radius * theta.cos(),
                radius * theta.sin(),
                py,
            ]));
        }
    }

    let (lo, hi) = noise
        .iter()
        .fold((f64::MAX, f64::MIN), |(lo, hi), &n| (lo.min(n), hi.max(n)));
    let span = (hi - lo).max(f64::EPSILON);

    if !(elevation_range.start < 0.0 && elevation_range.end > 0.0) {
        bail!(
            "elevation_range must span sea level 0, got {:?}",
            elevation_range
        );
    }
    let ts: Vec<f64> = noise.iter().map(|n| (n - lo) / span).collect();
    let mut sorted = ts.clone();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let sea_t = sorted[((sorted.len() - 1) as f64 * SEA_SHARE) as usize];
    let k = conf.elevation_exponent;

    for (cell, t) in world.cells.iter_mut().zip(ts) {
        let e = if t < sea_t {
            elevation_range.start * ((sea_t - t) / sea_t).powf(k)
        } else {
            let x = (t - sea_t) / (1.0 - sea_t).max(f64::EPSILON);
            elevation_range.end * x.powf(k)
        };
        cell.terrain.elevation = e as f32;
    }

    let mut elevations: Vec<f32> =
        world.cells.iter().map(|c| c.terrain.elevation).collect();
    elevations.sort_by(|a, b| a.partial_cmp(b).unwrap());

    let qot = |ratio: f64| {
        elevations[((elevations.len() - 1) as f64 * ratio) as usize]
    };

    let water = 0.0;
    let hills = qot(HILLS_FROM);
    let mountains = qot(MOUNTAINS_FROM);

    for cell in &mut world.cells {
        cell.terrain.landform = match cell.terrain.elevation {
            e if e >= mountains => Landform::Mountains,
            e if e >= hills => Landform::Hills,
            _ => Landform::Flat,
        };
    }

    let peak = qot(0.98);
    {
        // temp
        for cell in &mut world.cells {
            let eq = latitude(cell.v, world.world_height).cos();
            let above_sea = ((cell.terrain.elevation - water)
                / (peak - water).max(f32::EPSILON))
            .max(0.0);
            cell.temp = conf.min_temp + (conf.max_temp - conf.min_temp) * eq
                - conf.elevation_temp_drop * above_sea;
        }
    }

    humidity(world, conf, water, peak);
    biomes(world, water);

    Ok(())
}

const HILLS_FROM: f64 = 0.85;
const MOUNTAINS_FROM: f64 = 0.95;
const COAST_DEPTH: f32 = -50.0;
const LAKE_MAX_SHARE: f64 = 0.0005;
const FROZEN_BELOW: f32 = -20.0;
const COLD_BELOW: f32 = 3.0;
const HOT_FROM: f32 = 24.0;
const ARID_BELOW: f32 = 0.17;
const DRY_BELOW: f32 = 0.25;
const WET_FROM: f32 = 0.5;
const MARSH_HUMIDITY: f32 = 0.5;
const MARSH_MAX_ELEVATION: f32 = 30.0;

enum Heat {
    Frozen,
    Cold,
    Temperate,
    Hot,
}

enum Moisture {
    Arid,
    Dry,
    Moist,
    Wet,
}

fn heat(temp: f32) -> Heat {
    match temp {
        t if t < FROZEN_BELOW => Heat::Frozen,
        t if t < COLD_BELOW => Heat::Cold,
        t if t < HOT_FROM => Heat::Temperate,
        _ => Heat::Hot,
    }
}

fn moisture(humidity: f32) -> Moisture {
    match humidity {
        h if h < ARID_BELOW => Moisture::Arid,
        h if h < DRY_BELOW => Moisture::Dry,
        h if h < WET_FROM => Moisture::Moist,
        _ => Moisture::Wet,
    }
}

fn land_biome(c: &LandCell) -> Biome {
    let marsh = c.terrain.landform == Landform::Flat
        && c.terrain.elevation < MARSH_MAX_ELEVATION
        && c.humidity >= MARSH_HUMIDITY;
    match (heat(c.temp), moisture(c.humidity)) {
        (Heat::Frozen, _) => Biome::Ice,
        (_, Moisture::Wet) if marsh => Biome::Marsh,
        (Heat::Cold, Moisture::Arid | Moisture::Dry) => Biome::Tundra,
        (Heat::Cold, _) => Biome::Taiga,
        (_, Moisture::Arid) => Biome::Desert,
        (Heat::Temperate, Moisture::Dry) => Biome::Steppe,
        (Heat::Temperate, Moisture::Moist) => Biome::Plain,
        (Heat::Temperate, Moisture::Wet) => Biome::Wood,
        (Heat::Hot, Moisture::Dry) => Biome::Savanna,
        (Heat::Hot, Moisture::Moist) => Biome::Wood,
        (Heat::Hot, Moisture::Wet) => Biome::Jungle,
    }
}

fn biomes(world: &mut World, water: f32) {
    let lakes = lakes(world, water);
    for (c, lake) in world.cells.iter_mut().zip(lakes) {
        c.terrain.biome = match c.terrain.elevation {
            e if e >= water => land_biome(c),
            _ if lake => Biome::Lake,
            e if e >= COAST_DEPTH => Biome::Coast,
            _ => Biome::Ocean,
        };
    }
}

fn lakes(world: &World, water: f32) -> Vec<bool> {
    let w = world.world_width as usize;
    let n = world.cells.len();
    let max_lake = (n as f64 * LAKE_MAX_SHARE) as usize;
    let is_water = |i: usize| world.cells[i].terrain.elevation < water;
    let mut seen = vec![false; n];
    let mut lake = vec![false; n];
    for start in 0..n {
        if seen[start] || !is_water(start) {
            continue;
        }
        seen[start] = true;
        let mut body = vec![start];
        let mut k = 0;
        while k < body.len() {
            let c = &world.cells[body[k]];
            k += 1;
            for (nu, nv) in neighbors(c.u, c.v, world) {
                let j = nv as usize * w + nu as usize;
                if !seen[j] && is_water(j) {
                    seen[j] = true;
                    body.push(j);
                }
            }
        }
        if body.len() <= max_lake {
            for i in body {
                lake[i] = true;
            }
        }
    }
    lake
}

const LAND_RECYCLING: f32 = 0.25;

fn latitude(v: u32, h: u32) -> f32 {
    let mid = (h - 1) as f32 / 2.0;
    (v as f32 - mid).abs() / mid * FRAC_PI_2
}

fn humidity(world: &mut World, conf: &WorldGenConf, water: f32, peak: f32) {
    let w = world.world_width as usize;
    let h = world.world_height;
    let relief = (peak - water).max(f32::EPSILON);
    let decay = (-1.0 / conf.humidity_falloff).exp();

    let rows: Vec<(f32, i32)> = (0..h)
        .map(|v| {
            let lat = latitude(v, h);
            let belt =
                1.0 - conf.belt_dryness * (1.0 - (6.0 * lat).cos()) / 2.0;
            let wind = if (FRAC_PI_6..FRAC_PI_3).contains(&lat) {
                1
            } else {
                -1
            };
            (conf.water_humidity * belt, wind)
        })
        .collect();

    let mut air: Vec<f32> =
        world.cells.iter().map(|c| rows[c.v as usize].0).collect();
    let mut next = air.clone();
    let iterations = (4.0 * conf.humidity_falloff).ceil() as usize;
    for _ in 0..iterations {
        let prev = &air;
        next.par_iter_mut().zip(&world.cells).for_each(|(out, c)| {
            let (sea_air, wind) = rows[c.v as usize];
            if c.terrain.elevation < water {
                *out = sea_air;
                return;
            }
            let row = c.v as usize * w;
            let upwind =
                row + (c.u as i32 - wind).rem_euclid(w as i32) as usize;
            let (sum, n) = neighbors(c.u, c.v, world)
                .map(|(nu, nv)| prev[nv as usize * w + nu as usize])
                .fold((0.0, 0.0), |(s, n), x| (s + x, n + 1.0));
            let incoming = (1.0 - conf.wind_spread) * prev[upwind]
                + conf.wind_spread * sum / n;
            let recycled = sea_air * LAND_RECYCLING;
            let carried = recycled + (incoming - recycled).max(0.0) * decay;
            let height = (c.terrain.elevation - water).max(0.0) / relief;
            *out = carried.min(sea_air * (-conf.rain_shadow * height).exp());
        });
        std::mem::swap(&mut air, &mut next);
    }

    for (c, a) in world.cells.iter_mut().zip(air) {
        c.humidity = a;
    }
}

const EVEN_ROW: [(i32, i32); 6] =
    [(1, 0), (0, -1), (-1, -1), (-1, 0), (-1, 1), (0, 1)];
const ODD_ROW: [(i32, i32); 6] =
    [(1, 0), (1, -1), (0, -1), (-1, 0), (0, 1), (1, 1)];

fn neighbors(
    u: u32,
    v: u32,
    world: &World,
) -> impl Iterator<Item = (u32, u32)> {
    let offsets = if v % 2 == 0 { EVEN_ROW } else { ODD_ROW };
    offsets.into_iter().filter_map(move |(du, dv)| {
        let nv = v as i32 + dv;
        (0..world.world_height as i32).contains(&nv).then(|| {
            (
                (u as i32 + du).rem_euclid(world.world_width as i32) as u32,
                nv as u32,
            )
        })
    })
}

#[test]
fn world_gen_test() -> Result<()> {
    let conf = WorldGenConf {
        elevation_range: -30.0..210.0,
        elevation_exponent: 2.0,
        perlin_noise_seed: 1,
        perlin_octaves: 4,
        perlin_frequency: 0.05,
        perlin_persistence: 0.5,
        humidity_falloff: 6.0,
        water_humidity: 0.9,
        rain_shadow: 3.0,
        belt_dryness: 0.4,
        wind_spread: 0.7,
        max_temp: 32.0,
        min_temp: -20.0,
        elevation_temp_drop: 20.0,
    };
    let world = World::new(30, 15, &conf)?;

    println!("{}", world);
    // for (u, v) in neighbors(15, 10) {
    //     println!("{}", world.cells[world.index((u, v))])
    // }
    Ok(())
}

#[test]
fn neighbors_test() {
    let conf = WorldGenConf {
        elevation_range: -30.0..210.0,
        elevation_exponent: 2.0,
        perlin_noise_seed: 1,
        perlin_octaves: 4,
        perlin_frequency: 0.05,
        perlin_persistence: 0.5,
        humidity_falloff: 6.0,
        water_humidity: 0.9,
        rain_shadow: 3.0,
        belt_dryness: 0.4,
        wind_spread: 0.7,
        max_temp: 32.0,
        min_temp: -20.0,
        elevation_temp_drop: 20.0,
    };
    let world = World::new(6, 4, &conf).unwrap();
    let h = 4;
    let w = 6;
    assert_eq!(neighbors(2, 0, &world).count(), 4);
    assert_eq!(neighbors(2, h - 1, &world).count(), 4);
    assert!(neighbors(0, 1, &world).any(|n| n == (w - 1, 1)));
    for v in 0..h {
        for u in 0..w {
            for (nu, nv) in neighbors(u, v, &world) {
                assert!(
                    neighbors(nu, nv, &world).any(|n| n == (u, v)),
                    "({u},{v}) -> ({nu},{nv}) not symmetric"
                );
            }
        }
    }
}
