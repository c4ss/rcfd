# Brief: F-1419 (lead, 2026-12-25)

Branch: f1419-simplec-body-force
Items: F-1419
ADR: 1539
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): not given; not given; not given; not given; not given

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's.

## Goal

/goal F-1419 meets its acceptance text in docs/roadmap.json, handed back as a draft pull request against main with green checks, or the rows it misses are stated with their causes.

## Reading list

- docs/process/agent-rules.md
- docs/process/tolerances.md
- docs/adr/1506-f1234-registration-per-component-pressure-coupling.md
- docs/adr/0193-f246-registration-pressure-interpolation-variants.md
- docs/adr/0071-wave33d-rotating-frame-foundation.md, docs/adr/0008-mrf.md and docs/adr/0085-wave37b-rotor-passage-robustness.md, the parts on the wall pressure
- crates/rcfd-fv/src/simple.rs, crates/rcfd-fv/src/pressure_interp.rs, crates/rcfd-api/src/sim.rs, crates/rcfd-api/src/sources.rs

## Task

> First the reach: which case files get to simplec with a body force without the switch, shown by one shipped or tested case of each kind with the size of the error in a quantity the user reads. Explain the mechanism. Then the smallest remedy that keeps every default bit: a case key and/or a set-up warning that names the key. A changed default is the maintainer's decision: a question with the cases whose recorded results would move, by how much, and a recommendation. Say plainly if a shipped example is affected. Limits fixed before the first run; at least one planted fault caught by its own test; tests run hosted only.
