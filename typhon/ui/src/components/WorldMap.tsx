import { useEffect, useRef } from "preact/hooks"
import type { World } from "../../../bindings/terrain"
import { hex_center, hex_path, map_size } from "../map/hex"
import { BIOME_COLOR, bounds, SCALAR, type Layer } from "../map/layers"
import { ramp_color } from "../map/ramp"
import { Legend } from "./Legend"

export function WorldMap({ world, layer }: { world: World; layer: Layer }) {
	const ref = useRef<HTMLCanvasElement>(null)
	const scalar = layer === "biome" ? undefined : SCALAR[layer]
	const [lo, hi] = scalar ? bounds(world, scalar.value) : [0, 0]
	const [cssW, cssH] = map_size(world.width, world.height)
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
				: BIOME_COLOR[c.terrain.biome]
			hex_path(ctx, cx, cy)
			ctx.fillStyle = color
			ctx.fill()
			// Same-colour stroke hides anti-aliasing seams between hexes
			ctx.strokeStyle = color
			ctx.stroke()
		}
	}, [world, layer, dpr])
	return (
		<div>
			<canvas
				ref={ref}
				width={Math.ceil(cssW * dpr)}
				height={Math.ceil(cssH * dpr)}
				style={{ width: `${cssW}px`, height: `${cssH}px`, display: "block" }}
			/>
			{scalar && (
				<Legend ramp={scalar.ramp} unit={scalar.unit} lo={lo} hi={hi} />
			)}
		</div>
	)
}
