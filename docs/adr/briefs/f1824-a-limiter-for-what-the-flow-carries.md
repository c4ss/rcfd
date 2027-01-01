# Brief: F-1824, a limiter for what the flow carries (lead, 2027-01-01)

Branch: f1824-limiter-for-scalars
Items: F-1824
ADR: 1880
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 41000

The lead gave this work as two messages; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1880](../1880-f1824-registration-a-limiter-for-what-the-flow-carries.md).

## Goal

A user sees when `solver.linear_upwind_limiter` leaves a carried quantity out, and can choose the limiter of the temperature, the scalars and the species apart from that of the flow.

## Reading list

- crates/rcfd-fv/src/scalar.rs 20000
- crates/rcfd-api/src/wall_heat.rs 9000
- crates/rcfd-api/src/upwind_gradient_opt.rs 12000

## Task

Part a: the warning SV334. Part b: one form of key for temperature, scalars and species, each as the flow, none, or a limiter of its own. The defaults keep every bit. A user wants to see what the limiter costs the heat while that of the speed stays on: with none for the temperature the flow keeps its bits, and the temperature is the one without a limiter on the same flow. Say openly that the limiter did not narrow the range in the pair that led here.
