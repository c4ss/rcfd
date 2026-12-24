# Brief: F-1345, a set-up warning for one uniform pressure across the outlet of a rotor with swirl (lead, 2026-12-23)

Branch: f1345-outlet-pressure-warning
Items: F-1345
ADR: 1419
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 85420

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1083-f1033-registration-rotor-plausibility-rules.md 33040
- crates/rcfd-api/src/rotor_rules.rs 16077
- docs/adr/1402-f1326-registration-the-cycle-of-the-small-fan-outlet-or-blade.md 16537
- docs/fan-flow.md 5425

## Task (the lead's message)

> "No rule now" is reopened by the registered case itself (3.65 Pa against 2.08 Pa): RP106 is its own item, F-1345, ADR 1419, "A set-up warning for one uniform pressure across the outlet of a rotor with swirl". Acceptance: Every limit not stated here is registered in the ADR before the run. A case with a rotating zone whose flow leaves through an annular pressure outlet at one uniform pressure gets RP106 as a warning that names the patch, the key of radial_equilibrium_outlet and the size of the effect measured in ADR 1407 and 1412; a case with that outlet set, without rotation, or whose outlet lies where swirl cannot matter by a registered rule does not get it. No result, hash or exit code changes. False alarms over all case files and case texts in the repo are counted and listed. It is a warning, not an error, and it says "may". New branch f1345-outlet-pressure-warning off lead-batch20-1223 (f199e2d08). The existing tests that it touches (9 to 11): do not edit; give each with old and new text as a patch, and say first whether a narrower registered rule leaves them alone without losing the default and the small fan. I take the patch to the maintainer.

## Goal

/goal ADR 1419 with its addendum and the proposal file are committed on f1345-outlet-pressure-warning, and every registered check has its verdict.
