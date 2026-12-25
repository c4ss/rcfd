# Brief: F-1425 (lead, 2026-12-25)

Branch: f1425-cavitation-momentum
Items: F-1425
ADR: 1542
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): done; 0; 0; 0; 76902

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

A cavitating cell keeps its velocity when only its phase changes and no force acts, or it is shown that this makes the runs of ADR 0056 and ADR 1525 worse.

## Reading list

- AGENTS.md 1851
- docs/process/agent-rules.md 15042
- docs/process/tolerances.md 2978
- docs/adr/0056-wave29b-mixture-cavitation.md 31283
- docs/adr/1525-f1416-registration-the-speed-runs-away-when-a-cavity-reaches-the-outlet.md 14386
- docs/adr/1526-f1417-registration-the-volume-balance-of-a-closed-cavitation-coupling.md 11362

In part: `AlphaTransport` and `VofSolver::step` in `crates/rcfd-fv/src/vof.rs`.

## Task

F-1425, ADR 1542, acceptance as in `docs/roadmap/proposals/1525-F-1416.json`, key cavitation-momentum-imbalance. Start with the derivation for any number of sub-steps and show first that it explains the 1.6 to 6.1 % that ADR 1525 missed; register limits before the first run. If the opt-in makes N5 or the four starting states worse, say so and leave it out of any recommendation. One draft pull request against main. Tests run hosted, at most two jobs at a time. Defaults keep their bits. No edit of an existing test, golden or mutation patch, nor of `docs/roadmap.json`.
