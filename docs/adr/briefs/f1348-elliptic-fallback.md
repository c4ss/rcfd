# Brief: F-1348 (lead, 2026-12-23)

Branch: f1348-elliptic-fallback
Items: F-1348
ADR: 1424
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 1; 0; 1; 169513

Written down by the agent from the lead's message, which gave the task as text and not as a file. The size line and the reading list are the agent's.

## Goal

/goal ADR 1424 states whether the link of the fallback chain and the largest angle of a pursuit, smoothed, camber_seam or camber_seam_h mesh hang on the last digit of the input, on set-ups that no probe has touched and beside a stagger at which the chain switches.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1422-f1347-registration-an-offset-seam-angle-that-does-not-grow.md 21693
- docs/adr/1367-f1267-registration-c-grid-fan-passage-angle-and-its-lower-bound.md 26600
- crates/rcfd-mesh/src/fan_cgrid.rs 102229
- crates/rcfd-mesh/tests/f1191_cgrid_nc1_flip.rs 2952

## Task

> Next item, please: F-1348, ADR 1424, your own follow-up elliptic-fallback-last-digit of ADR 1422 (acceptance in docs/roadmap/proposals/1422-F-1347.json). New branch f1348-elliptic-fallback in a new worktree from lead-batch20-1223 (a16e85d69 or later; F-1347 is merged there). After it comes F-1351 (ADR 1427, the small-fan study on offset_seam_refinable) with hosted runs; do not start that one yet, the hosted fan slots are full (F-1344 has them). Same rules as before: registration committed alone first; clean-room; no edit of an existing test, golden or mutation patch; no mesh hash moves without a new opt-in; hand-back with tip and what is not proven. Fixtures small: a mesh fixture exhausted the machine's memory today. At most 2 build jobs and 2 test threads, one cargo command at a time, own CARGO_TARGET_DIR. No push.

Acceptance, from `docs/roadmap/proposals/1422-F-1347.json`:

> For pursuit, smoothed, camber_seam and camber_seam_h: the staggers of at least two fans and two mesh sizes each are changed by factors 1 + k 2.3e-16, k = -12 to 12, and the ADR states which link of the fallback chain every layer took and the spread of the largest angle. A construction whose spread exceeds a registered amount is named in docs/meshing.md, with a control that shows the check can see the fault (offset_seam on S1 of ADR 1417 does). Every mesh that can be built today keeps its hash; a cure is a new opt-in. Every limit not stated here is registered in the ADR before the run.

Later messages of the lead, before the registration:

> If you have measured anything already, say so openly in the ADR: figures seen before the registration count as exploration, not as registered results. Commit the registration before the next measuring run.

> As you already know the outcome on those five fans, let the registered run include at least two fans or staggers and mesh sizes that no probe has touched, and choose them in the registration, best near a stagger where the chain switches link, since that is where the last digit could count.
