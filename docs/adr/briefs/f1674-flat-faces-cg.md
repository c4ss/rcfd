# Brief: F-1674, flat faces with the preconditioned conjugate gradients (lead, 2026-12-31)

Branch: f1674-flat-faces-cg
Items: F-1674
ADR: 1756
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 174032

The lead gave this work as a message; the agent filed it here.

## Goal

`[flat_faces]` with `[solver] method = "cg"` passes the check and is refused by the run, and its estimate is six times that of a held face. Wanted:

- flat faces run with `cg` and every preconditioner that a held face can use, with the answers of the direct solver;
- the memory stays within 1.15 of the same case with a held face;
- the check refuses whatever the run refuses for its solver, also for linear constraints and rigid sets, held by a test that walks through the pairs of solver and constraint.
- Registration first, planted faults, no existing test edited, no test on the machine of the project.

## Reading list

- crates/rcfd-fem/src/mpc.rs 77050
- crates/rcfd-fem/src/solve.rs 36337
- crates/rcfd-api/src/solid_case/cost.rs 34325
- crates/rcfd-api/src/solid_case/flat_faces.rs 16027
- docs/adr/1748-f1666-registration-a-face-that-stays-flat-and-moves-freely.md 10293
