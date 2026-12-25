# Brief F-972: the Campbell table of the bladed hub at speed, one sector against the full rotor (ADR 1504)

Item: F-972, entered on the maintainer's answer to question 2 of ADR 0779 (option (b)); headline of the milestone fan-structure. ADR: 1504. Branch: `f972-cyclic-campbell` on a301e221b (`lead-batch20-1223`). Scratch: `E:/projects/cfd/w49i-work/f972-scratch`. Rules: `docs/process/agent-rules.md`, version 7.

## Acceptance

As in `docs/roadmap.json`:

> Every limit not stated here is registered in the ADR before the run. One sector of the bladed hub of F-406 at registered speeds from rest to the registered maximum, with stress stiffening and spin softening and, as a second table, with the Coriolis term: for every harmonic index 0 to Z/2 the sector frequencies equal those of the full rotor on the coarse mesh within 1e-6 (heavy record), at rest they have the bits of the sector of F-406, and every crossing of the engine orders is listed with its nodal diameter. Milestone fan-structure, headline.

The lead adds: say whether the open points of F-406 touch the item; F-1205 (`f1205-measured-rotating-blade`, in `rcfd-fem`) is at work beside it, so its files are not changed; the heavy record runs on a hosted gate branch.

## Size

Size (lead): not stated; not stated; not stated; not stated; 158183

Filed by the agent; the lead's message gave no size. The last value is the sum of the reading list.

## Reading list

- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1118-f406-registration-fan-rotor-campbell-bladed-hub-blade-passing.md 38013
- docs/adr/0407-f500-registration-rotating-modes-of-a-cyclic-sector.md 38155
- docs/adr/0427-f506-registration-sparse-whirl-lanczos.md 37994
- crates/rcfd-api/tests/si_fan_rotor_f406.rs 26702

Only in part, by search: ADR 0411 and ADR 0779, `rotating.rs`, `rotating/whirl.rs`, `rotating/whirl/sparse.rs`, `cyclic.rs` and `tie.rs` of `rcfd-fem`, and `docs/structural-solver.md`.

## Limits of the work

Clean-room, open literature. No edit of an existing test, golden or mutation patch. One build job and 2 test threads on the shared machine.
