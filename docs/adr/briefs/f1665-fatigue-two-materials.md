# Brief: F-1665, fatigue at a node where two materials meet (lead, 2026-12-30)

Branch: f1665-fatigue-two-materials
Items: F-1665
ADR: 1747
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-30
Size (lead): not given; not given; not given; not given; 153394

The lead gave this work as a message, with ADR 1738 as its scope; the agent filed it here. The reading list is the agent's.

## Goal

`[fatigue]` and `[fatigue.states]` refuse a node that joins elements of two materials, so every part with an insert stops there. Judge each material at such a node with the stress averaged over its own cells and with its own strengths at the temperature there. The field shows the lower safety and the higher damage; the report names the material of the worst node, and says that the stress at the edge of such a joint grows with every finer mesh. A part of one material keeps every byte. Judged on general cases. Registration first; ADR 1721 is amended where it says that the refusal stays.

Base: the branch with F-1640.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1333-f1256-registration-nodal-stress-per-material-in-a-static-solid-case.md 10736
- docs/adr/1721-f1640-registration-fatigue-and-yield-safety-with-strengths-over-temperature.md 17696
- crates/rcfd-fem/src/recover.rs 29853
- crates/rcfd-fem/src/fatigue.rs 47891
- crates/rcfd-api/src/solid_case/fatigue_states.rs 12370
- crates/rcfd-api/src/solid_case/strength.rs 15345
- crates/rcfd-api/src/solid_case/mean_measure.rs 2990
