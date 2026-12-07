import { useEffect, useState } from "preact/hooks"
import type { Status } from "../../../bindings/simulation"
import { get_status, post_step } from "../api"

export function StepButton() {
	const [status, setStatus] = useState<Status>()
	const [busy, setBusy] = useState(false)
	useEffect(() => {
		get_status().then(setStatus)
	}, [])
	const step = async () => {
		setBusy(true)
		setStatus(await post_step())
		setBusy(false)
	}
	return (
		<button onClick={step} disabled={busy || !status}>
			Year {status?.year ?? "…"} → step
		</button>
	)
}
