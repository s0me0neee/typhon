export type Ramp = [number, number, number][]

export const VIRIDIS: Ramp = [
	[68, 1, 84],
	[59, 82, 139],
	[33, 145, 140],
	[94, 201, 98],
	[253, 231, 37],
]

export const THERMAL: Ramp = [
	[203, 224, 252],
	[179, 189, 253],
	[179, 147, 236],
	[184, 103, 196],
	[182, 59, 138],
	[166, 6, 71],
	[128, 9, 2],
]

export const HUMID: Ramp = [
	[255, 255, 217],
	[199, 233, 180],
	[65, 182, 196],
	[34, 94, 168],
	[8, 29, 88],
]

export function ramp_color(ramp: Ramp, t: number): string {
	const p = Math.min(Math.max(t, 0), 1) * (ramp.length - 1)
	const i = Math.min(Math.floor(p), ramp.length - 2)
	const f = p - i
	const [a, b] = [ramp[i]!, ramp[i + 1]!]
	const mix = (k: number) => Math.round(a[k]! + (b[k]! - a[k]!) * f)
	return `rgb(${mix(0)}, ${mix(1)}, ${mix(2)})`
}

export function ramp_gradient(ramp: Ramp): string {
	const stops = ramp.map(([r, g, b]) => `rgb(${r}, ${g}, ${b})`).join(", ")
	return `linear-gradient(to right, ${stops})`
}
