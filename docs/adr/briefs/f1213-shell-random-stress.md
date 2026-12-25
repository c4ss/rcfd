# Brief: F-1213 (lead, 2026-12-24)

Branch: f1213-shell-random-stress
Items: F-1213
ADR: 1513
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 162192

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's.

## Goal

/goal Give the random response of a shell model the covariance and the spectral moments of its resultants and surface stresses, as an opt-in, checked against one mode in closed form and against the harmonic resultants.

## Reading list

- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/0477-f417-registration-random-vibration-by-modal-superposition.md 41401
- docs/adr/1150-f983-registration-shell-random-response-and-harmonic-stress.md 33336
- crates/rcfd-fem/src/random.rs 49328
- crates/rcfd-fem/tests/sa_shells_random_harmonic_stress_f983.rs 20808

## Task

> Next item: F-1213, ADR 1513, "The random stress of shells by their resultants"; whole entry in docs/roadmap.json (its note is empty; it depends on F-983, partial: read that item's note, ADR 0477 D6 and ADR 1150 first). Branch f1213-shell-random-stress from lead-batch20-1223, its own draft pull request. Rules as before: brief and registration alone first, limits before runs, opt-in, defaults and models without shells keep their bits, no edit of an existing test, golden or mutation patch on origin/main, at least two mutations, proposal JSON, hand-back with what is not proven.

> New way of working by the maintainer's word: no tests on this machine any more; tests run in pull requests, chained, merging automatically when green.
