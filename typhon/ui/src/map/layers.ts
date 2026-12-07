import type { Biome, LandCell, World } from "../../../bindings/terrain"
import { THERMAL, VIRIDIS, type Ramp } from "./ramp"

export const LAYERS = ["biome", "elevation", "temp"] as const
export type Layer = (typeof LAYERS)[number]

export const BIOME_COLOR: Record<Biome, string> = {
	Plain: "#9bc56b",
	Water: "#3a7bd5",
	Wood: "#2f6b34",
	Hill: "#a08a62",
	Desert: "#e3cf8a",
}

export type ScalarLayer = {
	ramp: Ramp
	unit: string
	value: (c: LandCell) => number
}

export const SCALAR: Record<Exclude<Layer, "biome">, ScalarLayer> = {
	elevation: { ramp: VIRIDIS, unit: "", value: (c) => c.terrain.elevation },
	temp: { ramp: THERMAL, unit: "°C", value: (c) => c.temp },
}

export function bounds(
	world: World,
	value: (c: LandCell) => number,
): [number, number] {
	let lo = Infinity
	let hi = -Infinity
	for (const c of world.cells) {
		lo = Math.min(lo, value(c))
		hi = Math.max(hi, value(c))
	}
	return [lo, hi]
}
