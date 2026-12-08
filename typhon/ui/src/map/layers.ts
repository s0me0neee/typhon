import type {
	Biome,
	LandCell,
	Landform,
	World,
} from "../../../bindings/terrain"
import { HUMID, THERMAL, VIRIDIS, type Ramp } from "./ramp"

export const LAYERS = ["biome", "elevation", "temp", "humidity"] as const
export type Layer = (typeof LAYERS)[number]

export const BIOME_COLOR: Record<Biome, string> = {
	Ocean: "#1f4e8c",
	Coast: "#3a7bd5",
	Lake: "#5aa7e6",
	Ice: "#eef3f7",
	Tundra: "#a9b49c",
	Taiga: "#3f6b5b",
	Plain: "#9bc56b",
	Wood: "#2f6b34",
	Steppe: "#c4c47c",
	Desert: "#e3cf8a",
	Savanna: "#c9b25a",
	Jungle: "#1c5a2b",
	Marsh: "#5e8a70",
}

const LANDFORM_SHADE: Record<Landform, number> = {
	Flat: 1,
	Hills: 0.8,
	Mountains: 0.6,
}

export function biome_color(c: LandCell): string {
	const k = LANDFORM_SHADE[c.terrain.landform]
	const hex = BIOME_COLOR[c.terrain.biome]
	const [r, g, b] = [1, 3, 5].map((i) =>
		Math.round(parseInt(hex.slice(i, i + 2), 16) * k),
	)
	return `rgb(${r}, ${g}, ${b})`
}

export type ScalarLayer = {
	ramp: Ramp
	unit: string
	value: (c: LandCell) => number
}

export const SCALAR: Record<Exclude<Layer, "biome">, ScalarLayer> = {
	elevation: { ramp: VIRIDIS, unit: "", value: (c) => c.terrain.elevation },
	temp: { ramp: THERMAL, unit: "°C", value: (c) => c.temp },
	humidity: { ramp: HUMID, unit: "%", value: (c) => c.humidity * 100 },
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
