import { LAYERS, type Layer } from "../map/layers"

export function LayerToggle({
	layer,
	setLayer,
}: {
	layer: Layer
	setLayer: (l: Layer) => void
}) {
	return (
		<span>
			{LAYERS.map((l) => (
				<label key={l} style={{ marginLeft: 12 }}>
					<input
						type="radio"
						name="layer"
						checked={layer === l}
						onChange={() => setLayer(l)}
					/>
					{l}
				</label>
			))}
		</span>
	)
}
