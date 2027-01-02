# Brief: F-1863, the gradient of a layer cell leaves out the neighbour round a sharp edge (lead, 2027-01-02)

Branch: f1863-one-sided-gradient
Items: F-1863
ADR: 1919
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-02
Size (lead): not given; not given; not given; not given; 65000

The lead gave this work as a message; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1919](../1919-f1863-registration-the-gradient-of-a-layer-cell-leaves-out-the-neighbour-round-a-sharp-edge.md).

## Goal

With a key, off by default, the wall heat beside a sharp edge or corner agrees with an exact heat, also on walls of uneven temperature.

## Reading list

- crates/rcfd-fv/src/gradient.rs 30000
- crates/rcfd-fv/src/scalar.rs 15000
- crates/rcfd-fv/src/diffusion.rs 20000

## Task

Register first: limits, rows from K1 to K5 of ADR 1917, given heat and coupled walls either covered or named. Exact field first, then a solved case. Controls: a round shaft in 24, 48 and 96 steps must not change, and no bit changes without the key. Angle and height come from the exact field, and not from the heat somebody expects. Temperature and scalars first; friction, `k` and `omega` are a separate step, with the expectation written down.
