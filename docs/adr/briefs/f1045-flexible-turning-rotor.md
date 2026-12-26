# Brief: F-1045 (lead, 2026-12-26)

Branch: f1045-flexible-turning-rotor
Items: F-1045
ADR: 1568
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; not given; not given; not given; 187669

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's.

## Goal

/goal The breathing cylinder on a mock spring oscillates at sqrt(k/(m + m_a)) with the rotor zone at rest and turning, the two within a registered limit of each other, force, moment and energy balance within their limits, and a mesh that folds stops the coupled step with the cell named and both participants restored; in a draft pull request with green hosted checks.

1. Register limits, controls and planted faults (caught on Windows and Linux) before any run. The frames are the danger: a planted fault must leave out one turn of the load or of the displacement and be caught only when the zone turns.
2. No existing test, golden entry or planted fault edited; defaults keep their bits; check the tests that pin counts before you report.
3. Branch f1045-flexible-turning-rotor from origin/main. At most 2 hosted jobs at a time, 8 job hours of your own. Another agent works on F-1052; keep to files of your own where both could meet.
4. Read ADR 0931 (D6, D7), F-1043, F-400, F-401 and F-404 first and say whether the gaps of F-400 and F-401 touch this item.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/0931-three-solver-gaps-of-a-rotating-turbine-on-an-imported-mesh-scoping-record.md 35774
- docs/adr/1290-f1043-registration-sliding-rotor-with-deforming-walls.md 20706
- docs/adr/0434-f401-registration-piston-on-an-elastic-bar.md 47989
- crates/rcfd-fv/src/cosim.rs 43638
- crates/rcfd-fv/src/motion_mesh/deforming.rs 13237
- crates/rcfd-fv/src/motion_coupling.rs 11283
