# Brief: F-1571, a report of the shape of any closed surface

The lead gave this task as a message on 2026-12-27; this file was written from it afterwards, by the agent that did the work,
so that the record has a place for it (ADR 1675, amendment 2). The lead gave no size: the Size (lead) line is the agent's, from its registration, and its last
value is the sum of the reading list.

Size (lead): partial; 1; 0; 1; 117439

## Task

* Build F-1571: a report of the shape of any closed surface: wall thickness, gaps, draft, inner radius, volume, roundness.
  Registration ADR 1675. The acceptance is that of the item's proposal (ADR 1665, pull request 1521).
* A branch of its own, `shape-report`, from main. Registration first, hosted tests only, one planted fault as a patch.
* No edits of existing tests, goldens, mutation patches or `baseline_hashes.rs`. Additive inventory rows are allowed.
* By ADR 1599 a new kind is a value of an argument of an existing tool. The tool list has about 176 bytes left, so measure
  the text before the tool is chosen, and put the details into `docs/mcp-tools.md`. If it needs more room, stop at the
  command line and report the exact text that would be needed.
* If it is more than two pull requests: first thickness, distance, draft, undercut, area and volume, then radius and
  roundness.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1599-f1463-registration-the-tool-list-stays-small.md 13280
- crates/rcfd-mesh/src/surface.rs 30509
- crates/rcfd-mesh/src/surface_remesh.rs 31558
- crates/rcfd-io/src/stl.rs 15842
- crates/rcfd-io/src/common.rs 9737
