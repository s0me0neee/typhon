import { useEffect, useMemo, useRef, useState } from "preact/hooks"
import type { LandCell, World } from "../../../bindings/terrain"
import { hex_center, hex_path, map_size, pixel_to_cell } from "../map/hex"
import { biome_color, bounds, SCALAR, type Layer } from "../map/layers"
import { ramp_color } from "../map/ramp"
import { CellTooltip } from "./CellTooltip"
import { Legend } from "./Legend"

type Hover = { cell: LandCell; x: number; y: number }

export function WorldMap({ world, layer }: { world: World; layer: Layer }) {
	const ref = useRef<HTMLCanvasElement>(null)
	const scalar = layer === "biome" ? undefined : SCALAR[layer]
	const [lo, hi] = useMemo(
		() => (scalar ? bounds(world, scalar.value) : [0, 0]),
		[world, layer],
	)
	const [hover, setHover] = useState<Hover>()
	const [cssW, cssH] = map_size(world.world_width, world.world_height)
	const dpr = window.devicePixelRatio || 1
	useEffect(() => {
		const canvas = ref.current!
		const ctx = canvas.getContext("2d")!
		ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
		ctx.clearRect(0, 0, cssW, cssH)
		ctx.lineWidth = 0.6
		for (const c of world.cells) {
			const [cx, cy] = hex_center(c)
			const color = scalar
				? ramp_color(scalar.ramp, (scalar.value(c) - lo) / (hi - lo || 1))
				: biome_color(c)
			hex_path(ctx, cx, cy)
			ctx.fillStyle = color
			ctx.fill()
			ctx.strokeStyle = color
			ctx.stroke()
		}
	}, [world, layer, dpr])
	const on_move = (e: MouseEvent) => {
		const at = pixel_to_cell(
			e.offsetX,
			e.offsetY,
			world.world_width,
			world.world_height,
		)
		const cell = at && world.cells[at[1] * world.world_width + at[0]]
		setHover(cell && { cell, x: e.clientX, y: e.clientY })
	}
	return (
		<div
			style={{
				flex: 1,
				minHeight: 0,
				display: "flex",
				flexDirection: "column",
			}}
		>
			<div
				onScroll={() => setHover(undefined)}
				style={{
					flex: 1,
					minHeight: 0,
					overflow: "auto",
					border: "1px solid #333",
				}}
			>
				<canvas
					ref={ref}
					onMouseMove={on_move}
					onMouseLeave={() => setHover(undefined)}
					width={Math.ceil(cssW * dpr)}
					height={Math.ceil(cssH * dpr)}
					style={{
						width: `${cssW}px`,
						height: `${cssH}px`,
						display: "block",
					}}
				/>
			</div>
			{hover && <CellTooltip {...hover} />}
			{scalar && (
				<Legend ramp={scalar.ramp} unit={scalar.unit} lo={lo} hi={hi} />
			)}
		</div>
	)
}
