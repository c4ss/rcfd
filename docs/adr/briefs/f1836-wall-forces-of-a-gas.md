# Brief: F-1836, wall forces of a gas of variable density (lead, 2027-01-02)

Branch: f1836-wall-forces-of-a-gas
Items: F-1836
ADR: 1892
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-02
Size (lead): not given; not given; not given; not given; 37933

The lead gave this work as a message; the agent filed it here in its own words. The reading list is the agent's. `sim.rs`, `varden.rs` and `vd.rs` were searched and read in parts.

Registration: [ADR 1892](../1892-f1836-registration-wall-forces-of-a-gas-of-variable-density.md).

## Goal

A run with a gas of variable density gives the force and moment on its walls, in the same parts as a run of constant density, and no report vanishes without a word.

## Reading list

- crates/rcfd-post/src/integrals.rs 34637
- crates/rcfd-fv/src/wall_offset.rs 3296

## Task

Force and moment with the viscosity of the gas at the wall and the turbulent part that the momentum equation takes. Say which density a force coefficient refers to, or refuse it. What cannot be worked out is refused by the check, or told once with its name and the reason. Steady. Defaults keep their bits. No existing test is edited.
