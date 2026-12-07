import { useEffect, useState } from "preact/hooks"
import type { Usage } from "../api"
import { get_axum_usage } from "../api"

const POLL_MS = 1000

export function ServerUsage() {
	const [usage, setUsage] = useState<Usage>()
	useEffect(() => {
		const poll = () =>
			get_axum_usage().then(setUsage, () => setUsage(undefined))
		poll()
		const id = setInterval(poll, POLL_MS)
		return () => clearInterval(id)
	}, [])
	const text = usage
		? `${usage.cpu.toFixed(1)}% CPU · ${(usage.memory / 1e6).toFixed(1)} MB`
		: "—"
	return (
		<span style={{ marginLeft: 14, fontSize: 12, fontFamily: "monospace" }}>
			sim: {text}
		</span>
	)
}
