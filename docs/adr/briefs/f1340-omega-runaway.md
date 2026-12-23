# Brief: F-1340 (lead, 2026-12-23)

Branch: f1340-omega-runaway
Items: F-1340
ADR: 1415
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 63538

The lead gave this work in a message; the agent filed it here word for word, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

A run whose turbulence quantities run away says so, and the case check warns of the schemes with which it was seen.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1394-f1322-registration-gradient-schemes-on-the-coupled-faces-of-a-sliding-sector.md 27252
- docs/adr/1387-f1315-registration-a-steady-run-says-that-its-residuals-have-grown.md 17269

## Task

Next: F-1340, ADR 1415, "Omega runs away with linear_upwind for k and omega, without a message", with the acceptance of your proposal. Additions: (1) first say who can meet it: list the tracked cases and tests with turbulence.convection of a scheme without a limiter, and whether they are bounded; (2) the detection of a runaway turbulence quantity applies to steady and transient runs and must not fire on any tracked case; it changes no bits of a run that stays in range; a run that ends with a message today keeps it; (3) if a warning of the case check is the answer, it names a limited scheme and what it costs in accuracy, measured on one case; (4) if an existing test or golden pins an output that would change, stop with its exact text.

Base 0305e74f5, new branch f1340-omega-runaway. Brief and registration alone before code; at least two mutations; no edit of an existing test, golden, mutation patch or recorded value; baseline_hashes never re-recorded; 2 jobs, 2 threads; hosted machines are full until about 18:00; no push. Delete your f1322 build folder first, it is your own.

The acceptance of the proposal (`docs/roadmap/proposals/1394-F-1322.json`, `omega-linear-upwind-runaway`): Every limit not stated here is registered in the ADR before the run. On the full annulus of ADR 1394 amendment 2 (row G2, no sector, no periodic face) the cause of the runaway of omega at step 23 with turbulence.convection = linear_upwind is found by one-change runs, among them the undershoot to the floor by step 4, the explicit part of the convection, the wall value of omega and the time step. Then either the cause is removed behind an opt-in and omega stays bounded over the 60 steps, or a warning of the case check names the scheme and what to use instead. In either case a run whose omega or k leaves a registered range stops, or says so, instead of finishing without a message. Defaults keep every bit.
