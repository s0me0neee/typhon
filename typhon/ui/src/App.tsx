import { useEffect, useState } from "preact/hooks"
import type { World } from "../../bindings/terrain"
import { get_world } from "./api"
import { LayerToggle } from "./components/LayerToggle"
import { ServerUsage } from "./components/ServerUsage"
import { StepButton } from "./components/StepButton"
import { WorldMap } from "./components/WorldMap"
import type { Layer } from "./map/layers"

export function App() {
	const [world, setWorld] = useState<World>()
	const [layer, setLayer] = useState<Layer>("biome")
	useEffect(() => {
		get_world().then(setWorld)
	}, [])
	return (
		<div style={{ display: "flex", flexDirection: "column", height: "100vh" }}>
			<div>
				<StepButton />
				<LayerToggle layer={layer} setLayer={setLayer} />
				<ServerUsage />
			</div>
			{world ? <WorldMap world={world} layer={layer} /> : <p>loading…</p>}
		</div>
	)
}
