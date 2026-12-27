# Brief: F-1588, boundary values over time (lead, 2026-12-27)

Branch: boundary-values-over-time
Items: F-1588
ADR: 1671
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): done; 0; 0; 0; 250000

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The message gave no size: the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/0006-compressible-boundary-conditions.md 9426
- crates/rcfd-api/src/exprs.rs 18938
- crates/rcfd-core/src/table.rs 21806

## Task (the lead's message)

> Next please build F-1588 (boundary values over time, table or expression, in the compressible and the variable-density solver), ADR 1671: it waits for nothing. Own worktree, new branch boundary-values-over-time from origin/main. Registration first with limits fixed in advance. Reuse the table and expression code of F-104 and F-105 that the constant-density solver uses; no new tool. Other agents change vd.rs now (vd-turbulence-*, vd-moving-mesh): keep your changes at the boundary code and small. No edits of existing tests, goldens, mutation patches or baseline_hashes.rs; if a test pins the present refusal, write the exact change as a patch file for the maintainer and stop at that point. Additive Studio inventory rows are allowed. Planted fault with a mutation patch. Hand back when the draft PR is open.

## Goal

The acceptance of F-1588, as quoted at the top of ADR 1671.
