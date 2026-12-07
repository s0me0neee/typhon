import { Elysia } from "elysia"
import pidusage from "pidusage"
import page from "../ui/index.html"
import { axum, axum_pid, elysia_port, log } from "./config"

export function startServer() {
	new Elysia()
		.get("/", page)
		.get("/api/world", () => fetch(axum("/view/world")))
		.get("/api/status", () => fetch(axum("/view/status")))
		.get("/api/axum_usage", async () => await get_usage(axum_pid ?? ""))
		.post("/api/step", () => fetch(axum("/step"), { method: "POST" }))
		.listen(elysia_port, (s) =>
			log.info(
				{ url: `http://localhost:${s.port}` },
				"ui and llm server listening",
			),
		)
}

export type usage = {
	cpu: number
	memory: number
}

async function get_usage(pid: string): Promise<usage> {
	let usg = await pidusage(pid)
	return { cpu: usg.cpu, memory: usg.memory }
}
