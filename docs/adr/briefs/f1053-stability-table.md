# Brief: F-1053, aeroelastic stability table over rotation and inflow speed with the zero crossing

Branch: f1053-stability-table
Items: F-1053
ADR: 1577
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; -; -; -; 182080

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal One row per tracked mode and operating point with frequency, stated zeta_s, zeta_a, zeta, W, k_a and w_eff, as CSV and JSON beside the Campbell table, whose bytes stay; the onset by linear interpolation only between computed points, a/b within 1e-12 and Theodorsen's onset within 1e-6 on the mock; a broken tracking refused with its speed; in a draft pull request with green hosted checks.

1. Build on main, not on the branches of F-1440 and F-1055. One place for C(k), agreed with F-1055.
2. The table carries the share of the time step that the driver reports, so that nobody reads a numerically damped mode as stable. A row whose sign of zeta would change without that share is visibly marked. Registered as a row of its own.
3. A crossing from negative to positive, two crossings, a crossing exactly on a point and a mode without any: each gets a check. One planted fault that swaps the direction of the crossing, caught on Windows and Linux.
4. No existing test, golden entry or planted fault edited; check the tests that pin counts and schema digests first. At most 2 hosted jobs at a time, 6 job hours.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1567-f1052-registration-aerodynamic-damping-per-mode-and-operating-point.md 38100
- docs/adr/0933-frequency-domain-flutter-milestone-plan.md 37938
- crates/rcfd-post/src/aerodamp_points.rs 19000
- crates/rcfd-fem/src/rotating.rs 72000
