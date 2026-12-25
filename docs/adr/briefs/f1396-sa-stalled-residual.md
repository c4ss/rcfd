# Brief: F-1396 (lead, 2026-12-24)

Branch: f1396-sa-stalled-residual
Items: F-1396
ADR: 1530
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 142611

The lead gave this work as a message, not as a file; the agent filed it here, shortened. The reading list is the agent's.

## Goal

/goal Finish roadmap item F-1396 by its acceptance, with ADR 1530, and hand back a draft pull request.

## Reading list

- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/0760-f868-registration-naca0012-lift-curve-against-ladson.md 40909
- docs/adr/1476-f1221-registration-sa-flat-plate-mesh-study-that-converges.md 19572
- docs/adr/1484-f1384-registration-sa-destruction-term-with-the-derivative-of-fw.md 20609
- crates/rcfd-turb/src/sa.rs 44202

## Task

> The item: the NACA 0012 case SA-a15 of ADR 0760 with turbulence.sa.destruction = "newton" ends at a steady lift while the nuTilde target stays unmet; diagnose it: name the cell and the term that keep the nuTilde change up, by runs that hold one term at a time. It is a diagnosis: a repair is welcome only as an opt-in if the cause makes it small and clear; otherwise propose it as a follow-up. No tests or runs on this machine; they are hosted, at most one job at a time until pull request 60 has landed. Register first, with every limit, the table of runs and the decision rule, before any result. Limits never move after a run. Never edit an existing test, golden, mutation patch or baseline_hashes.rs; defaults stay bit-identical. If you add code, at least one committed mutation patch that the new test really catches. Clean room. Pull request: draft, base lead-batch20-1223.
