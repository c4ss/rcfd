# Brief: F-969, the gate time of the laminar step (lead, 2026-12-23)

Branch: f969-gate-time
Items: F-969
ADR: 1392
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 34623

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1379-f969-registration-the-laminar-step-at-re-800-with-the-inlet-of-each-source.md 20282

## Task (the lead's message)

Yes to the remedy: ADR 1392, the same SIMPLEC run with SimpleSolver::amg_pressure and each mesh started from the coarser solution. Register before the run: the same limits S1 to S3 and T (1800 s on both systems, unchanged); the steady state must equal the one of ADR 1379 within a registered distance (both runs steady to 1e-7), so that the start and the pressure solver are shown not to move the answer; one run per system, and what counts if one system passes and the other misses. Time it on the hosted machine at a shard's usual parallel load, not alone, otherwise T proves nothing for the gate. No gate_limits.tsv row for now. Old branch: put only the files of ADRs 1022 and 1026 on your branch, unchanged but for a first line that says they were never merged and that ADR 1379 supersedes them; no tests from there. Base: lead-batch18-1223, new branch f969-gate-time. Hosted only, gate branch deleted afterwards; scripts/fmt_check.py over all crates before the push.
