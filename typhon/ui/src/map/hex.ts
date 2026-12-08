import type { LandCell } from "../../../bindings/terrain"

export const HEX_W = 8
export const HEX_R = HEX_W / Math.sqrt(3)
export const ROW_H = HEX_R * 1.5

const HEX_CORNERS = Array.from({ length: 6 }, (_, k) => {
	const a = (Math.PI / 3) * k - Math.PI / 2
	return [HEX_R * Math.cos(a), HEX_R * Math.sin(a)] as const
})

export function hex_center(c: LandCell): [number, number] {
	const cx = c.u * HEX_W + (c.v % 2) * (HEX_W / 2) + HEX_W / 2
	const cy = c.v * ROW_H + HEX_R
	return [cx, cy]
}

export function map_size(width: number, height: number): [number, number] {
	return [width * HEX_W + HEX_W / 2, (height - 1) * ROW_H + HEX_R * 2]
}

export function hex_path(
	ctx: CanvasRenderingContext2D,
	cx: number,
	cy: number,
) {
	ctx.beginPath()
	for (const [dx, dy] of HEX_CORNERS) ctx.lineTo(cx + dx, cy + dy)
	ctx.closePath()
}

export function pixel_to_cell(
	x: number,
	y: number,
	width: number,
	height: number,
): [number, number] | undefined {
	const px = x - HEX_W / 2
	const py = y - HEX_R
	const fq = ((Math.sqrt(3) / 3) * px - py / 3) / HEX_R
	const fr = ((2 / 3) * py) / HEX_R
	const fs = -fq - fr
	let q = Math.round(fq)
	let r = Math.round(fr)
	const s = Math.round(fs)
	const dq = Math.abs(q - fq)
	const dr = Math.abs(r - fr)
	const ds = Math.abs(s - fs)
	if (dq > dr && dq > ds) q = -r - s
	else if (dr > ds) r = -q - s
	if (r < 0 || r >= height) return undefined
	const u = q + (r - (r & 1)) / 2
	return [((u % width) + width) % width, r]
}
