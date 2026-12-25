# Brief: F-1414 (lead, 2026-12-25)

Branch: f1414-vof-symmetry
Items: F-1414
ADR: 1538
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): done; 0; 0; 0; 122816

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

/goal F-1414 meets its acceptance text in docs/roadmap.json, handed back as a draft pull request against main with green checks, or the rows it misses are stated with their causes.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1482-f1227-registration-cost-of-the-cavitation-re-linearisations.md 24803
- docs/adr/1499-f1393-registration-case-key-for-the-amg-of-the-vof-pressure-solve.md 9023
- docs/adr/1529-f1226-registration-fixed-flux-on-oblique-symmetry-planes.md 20771
- docs/adr/1194-f127-registration-oblique-symmetry-pressure.md 30065
- docs/adr/0106-wave42b-height-function-curvature-hysing-rerun.md 19129

In part: `crates/rcfd-api/src/vof.rs`, `crates/rcfd-fv/src/vof.rs`, `pressure.rs`, `bc.rs`, `gradient.rs`, `pimple.rs`.

## Task

A case with `multiphase.enabled = true` takes `velocity = "symmetry"` on a boundary patch. Find out first why it is refused: only a missing path in the case layer, or a term that the VOF solver lacks at such a patch (normal velocity, viscous stress on an oblique plane, contact angle and surface tension, alpha gradient, gravity head). What works is let through; what does not keeps a located error that names it. Acceptance: the wedge venturi of ADR 1482 from a case file, two steps without AMG, equals the library run to a relative 1e-9 in p, u and alpha. Add a check that does not depend on that equality: a symmetric flow on half the domain against the full domain, cell by cell, with the limit registered beforehand. Cases accepted today keep bits and hashes. The set-up check, the schema text and the documentation say what is allowed. At least one planted fault caught by its own test. Goldens: only additions. Any other edit of an existing test, golden or mutation patch goes to the lead with the exact lines.
