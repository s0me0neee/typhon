import type { Status } from "../../bindings/simulation"
import type { World } from "../../bindings/terrain"
import type { usage as Usage } from "../../src/server"

export type { Usage }

async function json<T>(path: string, init?: RequestInit): Promise<T> {
	const r = await fetch(`/api${path}`, init)
	if (!r.ok) throw Error(`${path}: ${r.status}`)
	return r.json()
}

export const get_world = () => json<World>("/world")
export const get_status = () => json<Status>("/status")
export const post_step = () => json<Status>("/step", { method: "POST" })
export const get_axum_usage = () => json<Usage>("/axum_usage")
