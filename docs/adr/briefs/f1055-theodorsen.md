# Brief: F-1055 (lead, 2026-12-26)

Branch: f1055-theodorsen
Items: F-1055
ADR: 1576
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; not given; not given; not given; 174035

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's.

## Goal

/goal Lift, moment and pitch damping of the pitching thin section agree with Theodorsen's closed form within the registered limits over the registered reduced frequencies, with the share of the time step taken out or shown, in a draft pull request with green hosted checks; a miss is reported as a miss.

1. The closed form first, on its own: check the function of the reduced frequency against two limits that can be derived (quasi-steady and very fast) before any flow run. Register what thickness, amplitude, viscosity and the size of the domain do to the comparison, and one run that varies each that matters.
2. ADR 1567 found that implicit Euler can give 80 percent of a damping. Use a second-order step where the path allows it, or two steps and an extrapolation; say which.
3. The sign: a case in which the closed form says the work goes the other way, if it exists in the range, is the best control. One planted fault, caught on Windows and Linux.
4. No existing test, golden entry or planted fault edited, no default changed. Branch f1055-theodorsen from origin/main, at most 2 hosted jobs at a time, 15 job hours of your own; tell the lead first if the estimate is higher.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/0933-frequency-domain-flutter-milestone-plan.md 37938
- docs/adr/1265-f1050-registration-energy-method-for-a-general-wall-mode.md 25180
- docs/adr/1567-f1052-registration-aerodynamic-damping-per-mode-and-operating-point.md 16116
- crates/rcfd-post/src/solid_aerodamp.rs 22225
- crates/rcfd-post/src/aerodamp_points.rs 15152
- crates/rcfd-fv/src/ale.rs 11094
- crates/rcfd-fv/src/pimple/moving.rs 31288
