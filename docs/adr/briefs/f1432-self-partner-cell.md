# Brief: F-1432 (lead, 2026-12-25)

Branch: f1432-self-partner-cell
Items: F-1432
ADR: 1557
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): not given; not given; not given; not given; 57746

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's.

## Goal

/goal F-1432 is met clause by clause in a draft pull request against main with green hosted checks, or each miss is recorded with its number.

1. The acceptance is the text of the follow-up of ADR 1544. If R3 of that record then passes, its ignore mark is removed in the same pull request, its limit stays, and F-1411 is proposed as done.
2. The registration says what the solver does with such a cell today in all paths (momentum, the pressure's flux, gradients, moving sectors) and which of them the change reaches. Meshes without such a cell keep their bits; if a mesh in the suite with such a cell changes its bits by default, stop and give the list.
3. One planted fault. The stale comment in `convection.rs` is corrected here. `docs/adr/index.md` is left alone (ADR 1550). At most one hosted job.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1544-f1411-registration-a-key-for-the-scheme-at-periodic-faces.md 17027
- docs/adr/0664-f743-registration-implicit-momentum-coupling-of-periodic-pairs.md 25677
