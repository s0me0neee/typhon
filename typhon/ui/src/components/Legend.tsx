import { ramp_gradient, type Ramp } from "../map/ramp"

export function Legend({
	ramp,
	unit,
	lo,
	hi,
}: {
	ramp: Ramp
	unit: string
	lo: number
	hi: number
}) {
	return (
		<div
			style={{ display: "flex", alignItems: "center", gap: 8, fontSize: 12 }}
		>
			<span>
				{lo.toFixed(0)}
				{unit}
			</span>
			<div style={{ width: 200, height: 10, background: ramp_gradient(ramp) }} />
			<span>
				{hi.toFixed(0)}
				{unit}
			</span>
		</div>
	)
}
