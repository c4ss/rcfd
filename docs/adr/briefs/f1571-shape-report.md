# Brief: F-1571, a report of the shape of any closed surface

The lead gave this task as a message on 2026-12-27; this file was written from it afterwards, by the agent that did the work,
so that the record has a place for it (ADR 1675, amendment 2).

* Build F-1571: a report of the shape of any closed surface: wall thickness, gaps, draft, inner radius, volume, roundness.
  Registration ADR 1675. The acceptance is that of the item's proposal (ADR 1665, pull request 1521).
* A branch of its own, `shape-report`, from main. Registration first, hosted tests only, one planted fault as a patch.
* No edits of existing tests, goldens, mutation patches or `baseline_hashes.rs`. Additive inventory rows are allowed.
* By ADR 1599 a new kind is a value of an argument of an existing tool. The tool list has about 176 bytes left, so measure
  the text before the tool is chosen, and put the details into `docs/mcp-tools.md`. If it needs more room, stop at the
  command line and report the exact text that would be needed.
* If it is more than two pull requests: first thickness, distance, draft, undercut, area and volume, then radius and
  roundness.
