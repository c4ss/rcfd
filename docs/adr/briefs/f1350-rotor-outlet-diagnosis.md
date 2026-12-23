# Brief: F-1350, the diagnosis of an unsettled steady run names one outlet pressure behind a rotor (lead, 2026-12-23)

Branch: f1350-rotor-outlet-diagnosis
Items: F-1350
ADR: 1426
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 123050

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1402-f1326-registration-the-cycle-of-the-small-fan-outlet-or-blade.md 16537
- docs/adr/1412-f1338-registration-the-small-fan-with-an-outlet-in-radial-equilibrium.md 23368
- docs/adr/1387-f1315-registration-a-steady-run-says-that-its-residuals-have-grown.md 17269
- docs/roadmap/proposals/1412-F-1338.json 3002
- crates/rcfd-api/src/residual_growth.rs 9697
- crates/rcfd-api/src/bc_cat.rs 38836

## Task (the lead's message)

> F-1350, ADR 1426, your follow-up diagnosis-uniform-rotor-outlet of ADR 1412 (acceptance in docs/roadmap/proposals/1412-F-1338.json). New branch f1350-rotor-outlet-diagnosis in a new worktree from lead-batch20-1223. Same rules as before: registration committed alone first; clean-room; no edit of an existing test, golden or mutation patch (test on origin/main = the maintainer's; if one moves, name file, line, old and new text and stop there); results bit-identical, only the diagnosis text is added; mutations; proposal JSON; hand-back with tip and what is not proven. Existing expectations of F-1345 (f1345-outlet-pressure-warning, waits for the maintainer) must not be a dependency. At most 2 build jobs and 2 test threads, one cargo command at a time, own CARGO_TARGET_DIR. No push.

The acceptance: "Every limit not stated here is registered in the ADR before the run. When the diagnosis of a steady run that has not settled is formed, and the case has a rotating frame, an mrf zone or a sliding rotor, an outlet with one pressure over all radii and air that enters through that outlet, the diagnosis says so and names radial_equilibrium_outlet. It says so for the run base of ADR 1402 (one pressure, cycles) and not for its run radial, nor for a run that settles, nor for a case without a rotor. No shipped case gets a new message, no default changes, no existing test is edited."

## Goal

/goal ADR 1426 with its addendum and the proposal file are committed on f1350-rotor-outlet-diagnosis, and every registered check has its verdict.
