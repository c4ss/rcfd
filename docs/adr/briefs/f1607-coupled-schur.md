# Brief: F-1607, the row sum in the preconditioner of the coupled solver (lead, 2026-12-27)

Branch: f1607-coupled-schur
Items: F-1607
ADR: 1692
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 100000

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

> The repair gets item F-1607 and ADR 1692: solver.coupled_schur = "row_sum", opt-in, the default bit-identical. Register checks R0 to R8 with their limits before any code, among them: a shape that grows today settles; the settled answer equals the one of the segregated solver on the same mesh within a limit you name; one flow with inertia and one turbulent flow, since your closed form covers only large viscosity; the number of iterations beside today's on a case that settles today (reported). Then write it on a branch from origin/main, with cargo check and clippy only. One hosted single run after I have read it.

## Reading list

- crates/rcfd-fv/src/coupled.rs 60000
- docs/adr/1097-f1130-registration-coupled-steady-solve-at-the-segregated-fixed-point.md 30000
- crates/rcfd-fv/tests/coupled_shapes_f1485.rs 10000

## Task

As the goal says.
