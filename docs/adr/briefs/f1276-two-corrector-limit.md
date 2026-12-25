# Brief f1276-two-corrector-limit: the limit of two pressure correctors at the Courant numbers of a fan

Branch: f1276-two-corrector-limit
Items: F-1276
ADR: 1455
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not stated; not stated; not stated; not stated; 103941

Filed by the agent with the lead's words; the lead's message gave a bound of 194023 bytes for the reading list and no other size. The last value of the size is the sum of the reading list, which the agent wrote.

## Goal

/goal Meet the acceptance of F-1276 as it stands under Task.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1286-f1047-registration-bdf2-on-the-sliding-mesh.md 22028
- docs/adr/1315-f1272-registration-sliding-order-case-at-large-steps.md 12151
- docs/adr/1316-f1273-registration-pressure-lag-check-at-later-steps-and-on-every-moving-mesh.md 19329
- docs/adr/1446-f1337-registration-growth-on-the-reversing-path-with-the-implicit-partner.md 18216
- crates/rcfd-fv/tests/sliding_large_step_f1272.rs 9637
- crates/rcfd-api/tests/sliding_large_step_f1272.rs 4460
- crates/rcfd-fv/src/pimple/lag_follow.rs 3779

## Task

F-1276, ADR 1455: "The limit of two pressure correctors at the Courant numbers of a fan"; acceptance and note in docs/roadmap.json.

Acceptance: Every limit not stated here is registered in the ADR before the run. For the order case of ADR 1286 with nu 1e-5 the largest Courant number at which a run with the default of two pressure correctors stays bounded is found for Euler and BDF2, with piso and with pimple of 3 outer iterations, on the turning pair and on the mesh at rest (the probe of ADR 1315: stable at 6, growing at 11). The pre-run estimate SV301 is compared with it from both sides, also when the estimate rises during the run. Either SV301 or a run-time check warns by name above the limit, or the docs name the Courant number and the settings that raise it.

A new warning is additive and must not appear on a shipped example that is stable, or on a case whose defaults are fine; results and hashes stay bit-identical. If an existing test or golden pins the list of warnings, give file, line, old and new text and stop there. Brief and registration committed alone first; no edit of an existing test, golden or mutation patch; every *.mutation.patch checked with --check at the end; at least two mutations; proposal JSON; hand-back with tip and what is not proven. Keep the meshes small, so that a run takes seconds. At most 2 build jobs and 2 test threads, one cargo command at a time, own CARGO_TARGET_DIR. No push.
