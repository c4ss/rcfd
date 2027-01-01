# Brief: F-1666, a face that stays flat and moves freely along a direction (lead, 2026-12-31)

Branch: f1666-free-flat-face
Items: F-1666
ADR: 1748
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 171596

The lead gave this work as a message; the agent filed it here.

## Goal

The item F-1666 of ADR 1738: a node set of a solid case shares one unknown displacement along a direction, free or under a given total force, and moves freely within the face. The report gives the displacement and the force.

- In static cases and in `[fatigue.states]`, also with heat; with contact and preload if the equations allow it, else refused by name.
- Base: the branch of F-1656. A table of its own if that keeps the stored digests still.
- Registration first, planted faults, no existing test edited, no test on the machine of the project.

## Reading list

- crates/rcfd-fem/src/mpc.rs 77050
- crates/rcfd-fem/src/preload.rs 23543
- crates/rcfd-api/src/solid_case/bodies.rs 37071
- crates/rcfd-api/src/solid_case/states_contact.rs 19541
- crates/rcfd-api/src/solid_case/fatigue_states.rs 14391
