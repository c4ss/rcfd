---
type: source
tags: [reference-data, aerodamping]
sources: []
origin: docs/reference-data.md
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# Reference data: F-138 bending force coefficient of a vibrating flat-plate cascade, for the aerodynamic damping check (ADR 1112)

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "F-138 bending force coefficient of a vibrating flat-plate cascade, for the aerodynamic damping check (ADR 1112)" (lines 2609-2640) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

The bending force coefficient of a vibrating flat-plate cascade from Whitehead (1962), for a check of aerodynamic damping.

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Recorded 2026-12-16 for ADR 1112 (row C2, not yet run). The source was fetched that day and the values read from an image of the page; nothing here is from memory. No copy of the source is kept.

Source: D. S. Whitehead, "Force and Moment Coefficients for Vibrating Aerofoils in Cascade", Aeronautical Research Council Reports and Memoranda No. 3254, HMSO, 1962 (scan of `naca.central.cranfield.ac.uk/reports/arc/rm/3254.pdf`, the Internet Archive's copy of 2007-07-14). Incompressible flow, unstalled flat plates at zero mean incidence. The blades move in pure translation normal to the chord with the velocity `q e^(i omega t)`; the force on a blade is `F = pi rho U c q C_Fq` (Eq. (21), page 8; `F` positive upwards, `U` the mainstream velocity, `c` the chord). `beta` is the phase angle between adjacent blades, `lambda = omega c / U` the frequency parameter, `s` the spacing and `xi` the stagger (notation, pages 12 and 13). The real part of `C_Fq` is the force in phase with the velocity: negative means damped (section 6, page 11), so the aerodynamic damping is `-Re(C_Fq)`. The tables hold to one unit in the fourth decimal place (section 5, page 11).

Table 2d, page 28: `s/c = 1`, `xi = 45 deg`, the block `lambda = 1.0`.

| `beta/(2 pi)` | `Re(C_Fq)` | `Im(C_Fq)` |
|---|---|---|
| 0.0 | -0.4261 | -0.2267 |
| 0.1 | -0.5918 | -0.2035 |
| 0.2 | -0.7318 | -0.1558 |
| 0.3 | -0.8317 | -0.0913 |
| 0.4 | -0.8734 | -0.0232 |
| 0.5 | -0.8458 | 0.0345 |
| 0.6 | -0.7503 | 0.0662 |
| 0.7 | -0.6037 | 0.0559 |
| 0.8 | -0.4446 | -0.0118 |
| 0.9 | -0.3484 | -0.1368 |

Use: the published curve of the second clause of F-138's acceptance (aerodynamic damping versus interblade phase angle within 10 percent), registered in ADR 1112, row C2. No test reads these values yet.

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[adr-thread-moving-wall-loads-and-aerodamping]]
- [[adr-thread-structural-dynamics-harmonic]], [[doc-reference-data-f406-flap-bound]]
- [[adr-thread-harmonic-balance-and-flutter-plan]]
