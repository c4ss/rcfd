# Brief: F-1349 (lead, 2026-12-23)

Branch: f1349-turbulence-runaway-stop
Items: F-1349
ADR: 1425
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 40385

The lead gave this work in a message; the agent filed it here word for word, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

An opt-in ends a run whose turbulence quantities run away, with the state and the exit code of a divergence.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1415-f1340-registration-a-runaway-of-the-turbulence-quantities-is-reported.md 21368

## Task

Next item, please: F-1349, ADR 1425, your own follow-up turbulence-runaway-stop of ADR 1415 (acceptance in docs/roadmap/proposals/1415-F-1340.json). New branch f1349-turbulence-runaway-stop in a new worktree from lead-batch20-1223 (a16e85d69 or later; F-1340 is merged there). Same rules as before: brief and registration committed alone first; clean-room; no edit of an existing test, golden or mutation patch (test on origin/main = the maintainer's; additive inventory/schema rows are fine); off by default, hash and text unchanged at the default; mutations; proposal JSON; hand-back with tip and what is not proven. At most 2 build jobs and 2 test threads, one cargo command at a time, own CARGO_TARGET_DIR. No push. F-1336 (branch f1336-diverged-step-is-an-error) touches the same ending of a run as diverged; read it so that the two fit.

The acceptance of the proposal: Every limit not stated here is registered in the ADR before the run. An opt-in, off by default, ends a steady or transient run at the first iteration or step at which the watch of ADR 1415 finds a quantity outside its range, with state diverged, exit code 6 and the sentence as the reason. On the annulus and on the steady channel of ADR 1415 the run ends at step 23 and at iteration 3. A run in range gives the same bytes with and without the key, and without the key every bit stays. An existing test or golden that pins the outcome is not changed.
