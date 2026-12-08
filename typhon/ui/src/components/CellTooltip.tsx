import type { LandCell } from "../../../bindings/terrain"
import { SCALAR } from "../map/layers"

function format(n: number): string {
	return Math.abs(n) >= 100 ? n.toFixed(0) : n.toFixed(1)
}

export function CellTooltip({
	cell,
	x,
	y,
}: {
	cell: LandCell
	x: number
	y: number
}) {
	const { biome, landform } = cell.terrain
	const form = landform === "Flat" ? "" : `, ${landform}`
	const title = `${biome}${form} (${cell.u}, ${cell.v})`
	const flip_x = x > window.innerWidth - 220
	const flip_y = y > window.innerHeight - 140
	return (
		<div
			style={{
				position: "fixed",
				left: flip_x ? x - 14 : x + 14,
				top: flip_y ? y - 14 : y + 14,
				transform: `translate(${flip_x ? "-100%" : "0"}, ${
					flip_y ? "-100%" : "0"
				})`,
				zIndex: 10,
				pointerEvents: "none",
				background: "rgba(0, 0, 0, 0.85)",
				border: "1px solid #444",
				borderRadius: 4,
				padding: "6px 8px",
				fontSize: 12,
				lineHeight: 1.5,
				whiteSpace: "nowrap",
			}}
		>
			<div style={{ fontWeight: 600 }}>
				{title}
			</div>
			{Object.entries(SCALAR).map(([name, s]) => (
				<div key={name}>
					{name}: {format(s.value(cell))}
					{s.unit}
				</div>
			))}
		</div>
	)
}
