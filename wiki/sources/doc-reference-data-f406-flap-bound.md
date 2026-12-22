---
type: source
tags: [reference-data, modal]
sources: []
origin: docs/reference-data.md
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# Reference data: F-406 the flap bound of the fan blade at speed (ADR 1118)

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "F-406 the flap bound of the fan blade at speed (ADR 1118)" (lines 2642-2651) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

The bound on the rise of a fan blade's flap frequency with speed, derived from the Euler-Bernoulli beam; no published source.

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Recorded 2026-12-16 for ADR 1118. Derived from first principles (the Euler-Bernoulli clamped-free modes, `1 + cos(beta) cosh(beta) = 0`, Simpson's rule with 4000 intervals). No published source was used. As a check, the same quadrature at `e = 0` gives 1.19334, which is ADR 0403's recomputed Rayleigh quotient 1.1933 of the radial beam.

| Quantity | Source | Value and use |
|---|---|---|
| Southwell coefficient `K_n(e) = int_0^1 ((1 + e)^2 - (e + x)^2)/2 w_n'(x)^2 dx / int_0^1 w_n^2 dx` of a uniform radial cantilever with hub ratio `e = r_hub / L = 0.589041` (the blade of `ComputerFan::default()`) | derived in [ADR 1118](../../docs/adr/1118-f406-registration-fan-rotor-campbell-bladed-hub-blade-passing.md), arithmetic 2 | `K_1..K_4` = 2.11865, 11.57175, 32.55734, 66.36692: the flap bound of check CB5 |
| Static tip shares of the clamped-free modes under a uniform load | the same, arithmetic 7 | 1.013388, -0.014300, 0.001069, -0.000199; the response at a tenth of the first frequency is 1.0233e-2 above static (the estimate of BP2) |

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[adr-thread-structural-case-file-and-fan-blade]], [[campbell-diagram]]
- [[doc-reference-data-f971-rotating-cantilever]], [[doc-reference-data-f420-stress-stiffening]]
- [[adr-thread-turbomachinery-interfaces-and-blade-passages]]
