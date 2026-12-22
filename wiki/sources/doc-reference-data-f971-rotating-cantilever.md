---
type: source
tags: [reference-data, rotordynamics]
sources: []
origin: docs/reference-data.md
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# Reference data: F-971 A rotating cantilever: Banerjee and Kennedy (2014), Table 1 (ADR 1119)

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "F-971 A rotating cantilever: Banerjee and Kennedy (2014), Table 1 (ADR 1119)" (lines 2653-2671) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

The published frequencies of a rotating cantilever (Banerjee and Kennedy 2014, Table 1).

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Recorded 2026-12-16 for ADR 1119. Source: J. R. Banerjee, D. Kennedy, "Dynamic stiffness method for inplane free vibration of rotating beams including Coriolis effects", J. Sound Vib. 333(26) (2014) 7299-7312, doi:10.1016/j.jsv.2014.08.019; the accepted version from City Research Online (https://openaccess.city.ac.uk/id/eprint/14355/), fetched that day (500 324 bytes, SHA-256 `31328abf...d783c6`, script `validation-data/fetch_f971.py`) and read; page numbers are those printed on the pages. A benchmark solution (exact dynamic stiffness, Wittrick-Williams algorithm), not a measurement. No copy of the source is kept; all 35 values of Table 1 are in `validation-data/reference/f971_banerjee_kennedy_2014_table1.csv` (manifest dataset `f971-banerjee-kennedy-2014-rotating-beam`).

| Quantity | Source | Value and use |
|---|---|---|
| Geometry | p. 4 and Figure 1, p. 22 (read) | uniform straight Bernoulli-Euler beam along `X`, length `L`, rotating about an axis parallel to `Z` through a hub of radius `r_h`; in-plane (lag) bending `v` in `Y`, axial `u` in `X`; Table 1 has `r_0 = r_h/L = 0`, cantilever (clamped at the hub) |
| Material | Eq. 9, p. 6 and Eq. 42, p. 14 (read) | none stated: the results are non-dimensional in `rho A`, `EA`, `EI`; slenderness `sigma = L sqrt(EA/EI) = L/r_g` = 100 in Table 1 |
| Model | Eq. 1, p. 5 and Eqs. 5, 6, p. 6 (read) | `T(x) = rho A Omega^2 [r_h (L - x) + (L^2 - x^2)/2]`; `EI v'''' + rho A v.. + 2 rho A Omega u. - rho A Omega^2 v - (T v')' = 0`; Case B drops the Coriolis terms (p. 14) |
| Parameters | Eq. 42, p. 14 (read) | `eta = Omega sqrt(rho A L^2/(EA))`, `lambda_i = omega_i sqrt(rho A L^2/(EA))` |
| Case B, `lambda_1` at `eta` = 0, 0.02, 0.05, 0.1 | Table 1, p. 20 (read) | 0.03516, 0.03622, 0.04074, 0.05049; times `sigma` = 100 the bending frequency `omega L^2 sqrt(rho A/(EI))` at `Omega L^2 sqrt(rho A/(EI))` = 0, 2, 5, 10 (ADR 1119 D1); compared within 5e-4 of that product (half a unit of the fifth decimal) by `si_rotating_published_beam_f971` |
| Case B, `lambda_2` at the same `eta` | Table 1, p. 20 (read) | 0.22035, 0.22526, 0.24950, 0.32120; the same use |
| Precision | Table 2, p. 21 (read) | five printed decimals; Case A equals an independent method (the paper's ref. 16) in every printed digit for `sigma` = 20, 50, 100 |

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[campbell-diagram]], [[adr-thread-structural-rotordynamics]]
- [[doc-reference-data-f415-coriolis-campbell]], [[doc-reference-data-f420-stress-stiffening]], [[doc-reference-data-f406-flap-bound]], [[rotating-reference-frame]]
