# Brief: F-1640, fatigue and yield safety with a strength that depends on temperature (lead, 2026-12-28)

Branch: f1640-strength-over-temperature
Items: F-1640
ADR: 1721
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-28
Size (lead): not given; not given; not given; not given; not given

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

A hot part goes through two load states. The alternating stress comes from the states, the mean stress has the heat stress in it, and the strength at every node is that at the temperature of the node. Today this takes a script over three result files.

Wanted, as general features judged on general cases:

1. Fatigue strength and yield strength, and the ultimate strength where the mean-stress rule uses it, as tables over temperature, in the way `[temperature.materials]` of F-1575 writes tables. One number stays valid and keeps every bit.
2. The named states of F-1628 may contain the `[temperature]` of the case. Say what happens when two states have different temperatures.
3. Outside the range of a table: refuse with the node and its temperature, never extrapolate.
4. The safety against fatigue and against yield as fields in the `.vtu`, and in the report the smallest value with node, place, temperature and the strength used there.
5. Checks against closed forms: a bar with a linear temperature and a known stress, so that the weakest place is not the one with the largest stress; a restrained bar with heat stress as mean stress; a table with one constant value gives the bits of the number.

Contact together with fatigue is not part of it. New schema constants in existing tests are listed, not edited.

Base: the branches of F-1628, F-1633 and F-1632 merged with that of F-1575 (4925398b9).

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1709-f1628-registration-fatigue-of-a-solid-from-named-load-states.md 14659
- docs/adr/1669-f1575-registration-temperature-and-steady-conduction-in-the-solid-case-file.md 14440
- crates/rcfd-fem/src/fatigue.rs 46908
- crates/rcfd-fem/src/mat_table.rs 10469
- crates/rcfd-api/src/solid_case/fatigue_states.rs 12622
- crates/rcfd-api/src/solid_case/temperature.rs 23159
