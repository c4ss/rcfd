# Brief: F-1679, a heat contact says how far apart its surfaces may be, and --check finds it (lead, 2026-12-31)

Branch: f1679-heat-contact-check
Items: F-1679
ADR: 1763
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 178113

The lead gave this work as a message; the agent filed it here.

## Goal

- `[temperature.contacts.<name>]` takes `tolerance` as `[ties]` has it. The default stays, so that no result changes; the message names the value, where it comes from, and the key.
- `--check` runs the same search and refuses what the run refuses, before the heat is solved, all faults at once: every surface with the number of its points, the worst distance and its place. Then every other error that a run of `[bodies]` with contact, preload, heat, ties and condense can end with before its first solve: whether `--check` says it.
- What happens to points that lie further apart on purpose.
- General cases only, planted faults, one short pair of hosted runs together with F-1680.

## Reading list

- crates/rcfd-fem/src/tie.rs 54090
- crates/rcfd-fem/src/conduction.rs 22711
- crates/rcfd-api/src/solid_case/temperature.rs 26231
- crates/rcfd-api/src/solid_case/bodies.rs 46141
- crates/rcfd-api/src/solid_case/solver.rs 5036
- crates/rcfd-fem/src/preload.rs 23904
