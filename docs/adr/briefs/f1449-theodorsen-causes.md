# Brief: F-1449 (lead, 2026-12-26)

Branch: f1449-theodorsen-causes
Items: F-1449
ADR: 1586
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; not given; not given; not given; 91954

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's.

## Goal

/goal For lift and pitch damping it is shown, one change at a time, how much of the difference from Theodorsen comes from the tail, the thickness, the Reynolds number and the size of the domain, and whether what is left goes to zero, with a prediction registered before each series; in a draft pull request.

1. The strongest single test is a flow without viscosity on slip walls, if the solver can do it: it takes the Reynolds number out at once. But then a round tail has no reason to shed as the closed form assumes (Kutta condition), so say beforehand what a sharp tail does and what would refute the reading.
2. Extrapolate only where at least three values lie on a line that was predicted; else say "not shown".
3. Say for a user in one table: at which Reynolds number and thickness the damping can be taken as it is, and by how much it is off otherwise and in which direction. Here the damping comes out too low, which would be on the safe side for flutter if it holds in general; do not claim that beyond what was run.

Stacked on f1055-theodorsen, 12 job hours, at most 2 jobs at a time.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1576-f1055-registration-pitching-thin-section-against-theodorsen.md 19079
- crates/rcfd-post/tests/common/section.rs 14115
- crates/rcfd-post/tests/common/theodorsen.rs 2329
- crates/rcfd-post/tests/aerodamp_theodorsen_f1055.rs 9488
- crates/rcfd-fv/src/bc.rs 20807
- crates/rcfd-fv/src/ale.rs 11094
