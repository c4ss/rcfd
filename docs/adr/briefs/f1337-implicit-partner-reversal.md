# Brief: F-1337 (lead, 2026-12-23)

Branch: f1337-implicit-partner-reversal
Items: F-1337
ADR: 1446
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 140921

Written down by the agent from the lead's message of 2026-12-23, which is the order.

## Goal

/goal The cause of the growth on path M4 of ADR 1398 (implicit periodic partner, uneven nodes) is found and switched alone on and off by a test; then the growth is gone over ten reversals with sector and annulus equal within 1e-8, or the limit is refused or warned about at the key with the measured bound; defaults keep every bit.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1311-f1269-registration-uniform-flow-divergence-at-high-eddy-viscosity.md 16461
- docs/adr/1316-f1273-registration-pressure-lag-check-at-later-steps-and-on-every-moving-mesh.md 19329
- docs/adr/1357-f1293-registration-case-key-of-a-sliding-sector-that-equals-the-annulus.md 29384
- docs/adr/1398-f1327-registration-a-rotor-sector-that-turns-backwards.md 36128
- crates/rcfd-fv/tests/sliding_backwards_f1327.rs 20602

## Task

> F-1337, ADR 1446: no growth after a reversal with the implicit periodic partner on uneven nodes (acceptance in docs/roadmap.json; measured in ADR 1398 path M4, growth from step 232). New branch f1337-implicit-partner-reversal in a new worktree from lead-batch20-1223 (e32678afe or later). Same rules: brief and registration committed alone first, reading list under 194023 bytes; no edit of an existing test, golden or mutation patch; defaults bit-identical (a changed default result is the maintainer's); every *.mutation.patch in the repository applied with --check at the end; mutations; hand-back with tip and what is not proven. If the cause is found but not a cure within the rule, say so and stop. At most 2 build jobs and 2 test threads, one cargo command at a time. No push.
