# Brief: F-1228 (lead, 2026-12-24)

Branch: f1228-wedge-density
Items: F-1228
ADR: 1479
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 1; 0; 180586

The lead gave this work in a message; the agent filed it here. The lead gave no size: it is the agent's, and its last value is the sum of the reading list.

## Goal

/goal F-1228, ADR 1479: "Diagnosis of the variable-density solver's divergence on the thin axisymmetric wedge pipe flow".

Acceptance (roadmap): "Every limit not stated here is registered in the ADR before the run. On ADR 1195's 2-degree and 10-degree wedges (nr 8, f = 0.01), the low-Mach constant-density pipe flow of ADR 1195's rows B2 and B10 (non-finite from step 6 at both angles) is diagnosed with a registered check per candidate, the averaged momentum diagonal among them, and either it stays finite with a Courant number <= 1 for 200 steps of 0.01 s through an opt-in with the defaults bit-identical, or its cause is located with its numbers."

The lead's rules: "A possible relative: F-1333 (symmetry and slip planes oblique to the axes were not closed in the pressure-based solvers [...]); check early whether the wedge faces are that case. Rules: brief and registration committed alone first, every limit registered before its run, reading list under 194023 bytes; clean-room; the cause shown by a test that switches one term at a time; any repair opt-in unless the present result is a failure, defaults keep their bits; no edit of an existing test, golden or mutation patch (additive inventory rows allowed); all *.mutation.patch checked with --check at the end; at least two mutations; "no failure that the base does not have" for existing tests; proposal JSON; hand-back with tip and what is not proven, questions with a recommendation."

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1195-f127-registration-wedge-thin-angle.md 30910
- docs/adr/1196-f127-registration-per-component-rau.md 37227
- crates/rcfd-fv/src/varden.rs 68431
- crates/rcfd-fv/tests/wedge_thin_angle_f127.rs 27979 (lines 395 to 520 only)
