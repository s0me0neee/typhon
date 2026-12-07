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
