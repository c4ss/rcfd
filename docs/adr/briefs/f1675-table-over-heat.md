# Brief: F-1675, material tables over a calculated temperature field (lead, 2026-12-31)

Branch: f1675-table-over-heat
Items: F-1675
ADR: 1759
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 101362

The lead gave this work as a message; the agent filed it here.

## Goal

A solid case with a flat free face is refused, by `--check` and by the run, when `[temperature.boundaries]` calculates the temperature and `[temperature.materials.<name>]` has `youngs_modulus` as a table. Wanted:

- the place where the field is lost, and the whole table of combinations looked at and written into the ADR: flat faces, `[linear_constraints]`, ties, `[supports]`, rigid sets, preload, contact, `[fatigue.states]`, `cg` and `direct`. Every one that takes heat takes a table over a calculated field;
- a free face with a calculated field and a table gives the growth that two held runs give by interpolation, within 1e-6, for `direct` and for `cg` with each preconditioner, with cells of four and ten nodes; an exact case; `--check` and the run agree in every combination; one planted fault.
- Registration first, general cases only, no existing test edited, no test on the machine of the project.

## Reading list

- crates/rcfd-api/src/solid_case/solver.rs 2630
- crates/rcfd-api/src/solid_case/temperature.rs 26231
- crates/rcfd-api/src/solid_case/fatigue_states.rs 16448
- crates/rcfd-api/src/solid_case/states_contact.rs 21223
- crates/rcfd-fem/src/mat_ortho.rs 23404
- docs/adr/1756-f1674-registration-flat-faces-with-the-preconditioned-conjugate-gradients.md 11426
