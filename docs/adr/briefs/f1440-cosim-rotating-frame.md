# Brief: F-1440, the co-simulation fluid of a flow case at a rotation speed, for the aerodynamic-damping driver

Branch: f1440-cosim-rotating-frame
Items: F-1440
ADR: 1575
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; -; -; -; 173973

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

F-1440 (key cosim-fluid-at-rotation-speed), ADR 1575, acceptance as in the proposal of ADR 1567.

/goal A flow case with [cosim] accepts a rotating frame of constant speed, the driver sets it from the operating point, the forces in the rotating frame equal those of the same flow in the frame at rest within a registered limit, and at speed 0 and without the frame every bit stays; in a draft pull request with green hosted checks.

1. Pull request 1379 (F-1045) touches `cosim.rs` and `motion_coupling.rs`: read its branch first, use its frames where they fit, keep the changes apart; stack on it if its code is needed.
2. The danger is a wall that moves in the rotating frame: the wall's own vibration, the frame's speed and the Coriolis and centrifugal terms each belong in once. Register a control and a planted fault for each, caught on Windows and Linux.
3. Give the damping driver an extrapolation over two time steps only if it is small; else leave it to F-1053 and say so in the documentation. The result must carry the share of the time step visibly.
4. No existing test, golden entry or planted fault edited; additive schema only; check the tests that pin counts and any schema digest first. Branch from origin/main, 2 hosted jobs at a time, 8 job hours.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1567-f1052-registration-aerodynamic-damping-per-mode-and-operating-point.md 16116
- docs/adr/1259-f1071-registration-a-rotating-frame-whose-speed-comes-from-a-motion.md 27276
- crates/rcfd-fv/src/cosim.rs 43638
- crates/rcfd-fv/src/pimple/moving.rs 31288
- crates/rcfd-api/src/cosim_case.rs 15084
- crates/rcfd-api/src/frame_motion.rs 19139
- crates/rcfd-api/src/aerodamp_case.rs 6390
