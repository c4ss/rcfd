# Brief: F-1338, the small 120 mm fan with an outlet in radial equilibrium (lead, 2026-12-23)

Branch: f1338-fan-radial-outlet
Items: F-1338
ADR: 1412
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 9; 0; 84769

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1381-f1312-registration-first-flow-of-the-computer-fan.md 25898
- docs/adr/1402-f1326-registration-the-cycle-of-the-small-fan-outlet-or-blade.md 16537
- crates/rcfd-api/tests/fan_cycle_f1326.rs 27993

## Task (the lead's message)

F-1338, ADR 1412, "The small 120 mm fan with an outlet in radial equilibrium: mesh study and stall point", acceptance as in the proposal of ADR 1402, with "Every limit not stated here is registered in the ADR before the run." in front:

> ComputerFan::rom_reference() of ADR 1381 with radial_equilibrium_outlet (area average, in the frame's rate) at the design point on its meshes C, M and H and towards stall on C and M. For each run whether it settles by the criterion of ADR 1381, torque, static and total rise, efficiency and the backflow at the outlet. If the three design runs settle, an error band by a rule registered before the runs. One run with the outlet twice as far away says how much the place of this outlet matters. The page on fans says which outlet to use for a flow that swirls and how the cycle shows in the monitors. No validation: no measured data of this fan exist.

Additions: (1) F-1324 (branch and gate f1324-fan-scheme, ADR 1397) measures what the convection scheme does to the false torque of the default fan: with upwind it was 15 to 21 percent of the torque. Register one run here with the scheme that the evidence there favours, on mesh M, so that the static rise of 15.6 Pa is not taken for settled when it still hangs on the scheme. Read its ADR when its addendum is in; do not wait for it with the other runs. (2) One run of ComputerFan::default() on its F-1300 mesh with the new outlet at the point of ADR 1381, against the values there (static rise 4.1 Pa): it is the fan that the user designs from. (3) The fan page (docs) says which outlet to use for a flow that swirls, how the cycle shows in the monitors, and which numbers are still not good for design. It may land before the runs, as its own commit. (4) Propose, do not build: whether a set-up rule should warn when a rotating case has a uniform pressure outlet, and what it would fire on among the tracked cases.
Heavy runs hosted, a matrix of at most 6 jobs at a time. Brief and registration alone before the runs. No edit of an existing test or golden, no default changed. Base 5f1b4f3c2, new branch f1338-fan-radial-outlet.

## Goal

/goal ADR 1412 with addendum 1 and the proposal file are committed on f1338-fan-radial-outlet, and every registered run has its verdict.
