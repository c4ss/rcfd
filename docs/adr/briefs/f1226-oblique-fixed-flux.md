# Brief: F-1226 (lead, 2026-12-24)

Branch: f1226-oblique-fixed-flux
Items: F-1226
ADR: 1529
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 0; 164473

The lead gave this work in a message; the agent filed it here. The lead gave no size: it is the agent's, and its last value is the sum of the reading list.

## Goal

/goal Finish roadmap item F-1226 by its acceptance, with ADR 1529, and hand back a draft pull request.

Acceptance (roadmap): "Every limit not stated here is registered in the ADR before the run. A symmetry or slip face is fixed-flux in the pressure equation whatever the direction of its normal, as an opt-in with the defaults bit-identical (baseline_hashes unchanged). On the 2-degree wedge and the 45-degree rotated quarter wedge of ADR 1193, ADR 1192's laminar pipe flow (nr 8, 200 steps of 0.01 s) stays finite with a phase-fraction Courant number <= 1 at every step, its rotation residual against the axis-aligned quarter wedge is <= 1e-8 (ADR 1193 row A2-d), and ADR 1192's V2a observed order between nr 8 and 16 is >= 1.5."

The lead's rules: neither repeat nor contradict F-1333 (`solver.oblique_symmetry`, held on another branch); no test or run on the lead's machine, tests run hosted, at most one hosted job at a time; registration committed before any code result; limits never move, a miss stays as an ignored `*_known_miss` test; no edit of an existing test, golden, mutation patch or `baseline_hashes.rs`; at least one committed mutation patch that the new test catches; clean-room; a draft pull request on `lead-batch20-1223`; a proposal in `docs/roadmap/proposals`.

## Reading list

- AGENTS.md 1698
- CONTRIBUTING.md 2345
- docs/process/agent-rules.md 14341
- docs/adr/1192-f127-registration-venturi-sheet-length-trend.md 28834
- docs/adr/1193-f127-registration-wedge-diagnosis.md 35056
- docs/adr/1194-f127-registration-oblique-symmetry-pressure.md 30065
- docs/adr/1196-f127-registration-per-component-rau.md 37227
- docs/adr/1479-f1228-registration-the-variable-density-solver-on-the-thin-wedge.md 14907

Read in part, not counted: ADR 1195, ADR 1406 of F-1333 on its own branch, the two test files of ADR 1194 and ADR 1196, and the parts of `vof.rs`, `pressure.rs` and `bc.rs` in `crates/rcfd-fv/src` that the VOF step uses.
