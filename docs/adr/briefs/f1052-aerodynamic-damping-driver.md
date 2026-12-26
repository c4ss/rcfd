# Brief: F-1052, driver: per mode and operating point, prescribe the mode's wall motion, run the flow, return aerodynamic damping and stiffness

Branch: f1052-aero-damping
Items: F-1052
ADR: 1567
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; -; -; -; 141753

The lead gave this work by message. The agent put the message on record here, so that the registration has a brief to cite; paths outside the repository are left out.

F-1052, ADR 1567. The full acceptance is in `docs/roadmap.json`; read ADR 0933, F-421, F-444, F-1050 and F-1051 with their gaps first (F-1051, F-421 and F-444 are partial: say whether a gap touches this item).

/goal For each mode and operating point the driver returns added mass, aerodynamic stiffness, damping and work per cycle; with a mock fluid of known impedance every quantity is within 1e-10; a history that does not repeat is refused; in a draft pull request with green hosted checks.

1. Register limits, controls and planted faults (caught on Windows and Linux) before any run. The sign of the work is the danger: a planted fault must flip it.
2. A library driver and, if the acceptance asks for it, a command; additive only. No existing test, golden entry or planted fault edited. Check the tests that pin counts (registry, settings, keys, feature lists) before the report. If a tools-list entry is needed, prepare it as additive and give its exact text.
3. After the mock, one small real flow case as a demonstration, not as validation; say so.
4. Branch from origin/main. At most 2 hosted jobs at a time, 8 job hours in all.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/0933-frequency-domain-flutter-milestone-plan.md 37938
- docs/adr/1265-f1050-registration-energy-method-for-a-general-wall-mode.md 25180
- crates/rcfd-post/src/solid_aerodamp.rs 22225
- crates/rcfd-api/src/mode_wall.rs 26284
- crates/rcfd-api/src/cosim_case.rs 15084
