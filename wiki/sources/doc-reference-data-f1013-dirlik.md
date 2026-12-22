---
type: source
tags: [reference-data, fatigue]
sources: []
origin: docs/reference-data.md
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# Reference data: F-1013 Dirlik's broadband fatigue formula read against open sources (ADR 0919)

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "F-1013 Dirlik's broadband fatigue formula read against open sources (ADR 0919)" (lines 2553-2569) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

Dirlik's broadband fatigue formula read against open sources; his thesis was not read.

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Recorded 2026-11-30 for ADR 0919. Both sources were fetched that day and the equations read from an image of the page; nothing here is from memory. Dirlik's thesis (Warwick, 1985) and the review by Dirlik and Benasciutti (Metals 11, 1333,
2021) were not read (no open copy of the first; the publisher refused the fetch of the second). Spectral moments `m_k = int_0^inf f^k G(f) df` of the one-sided spectrum in Hz; source 1 states them in `omega`, which leaves `x_m` and `alpha_2` unchanged and gives `nu_p = sqrt(m4/m2)`. No copy of a source is kept.

| Quantity | Source | Value and use |
|---|---|---|
| `x_m = (m1/m0) sqrt(m2/m4)`, `alpha_2 = m2/sqrt(m0 m4)` | H. Sun, Y. Qiu, J. Li, J. Bai, M. Peng, "Novel models for fatigue life prediction under wideband random loads based on machine learning", arXiv:2311.07114v1 (https://arxiv.org/abs/2311.07114), Eq. 4, p. 5 and Eq. 8, p. 7 (read) | `x_m` and `gamma` of `fatigue::dirlik_coefficients` (F-566, ADR 0497) |
| `D1 = 2 (x_m - alpha_2^2)/(1 + alpha_2^2)`, `D2 = (1 - alpha_2 - D1 + D1^2)/(1 - R)`, `D3 = 1 - D1 - D2`, `Q = 1.25 (alpha_2 - D3 - D2 R)/D1`, `R = (alpha_2 - x_m - D1^2)/(1 - alpha_2 - D1 + D1^2)` | the same, Eq. 8, p. 7 (read) | the coefficients of `fatigue::dirlik_coefficients`, checked to `1e-12` on five block spectra (ADR 0919, C1) |
| Density of the rainflow amplitude `S`, `p(S) = (1/sigma_X) [D1/Q e^(-Z/Q) + D2 Z/R^2 e^(-Z^2/(2 R^2)) + D3 Z e^(-Z^2/2)]`, `Z = S/sigma_X`, `sigma_X = sqrt(m0)` | the same, Eq. 7, p. 7 (read) | `DirlikCoefficients::density` (ADR 0919, C2) |
| Damage per unit time on `N S^k = C`, `(nu_p/C) sigma_X^k [D1 Q^k Gamma(1 + k) + (sqrt 2)^k Gamma(1 + k/2) (D2 R^k + D3)]`, `nu_p = (1/(2 pi)) sqrt(lambda_4/lambda_2)` | the same, Eq. 9, p. 7, and Eq. 3, p. 5 (read) | `fatigue::broadband_damage_rate` where `R > 0` (ADR 0919, C4); where `R < 0` the moment of the density of Eq. 7 has `abs(R)^k` (derivation in ADR 0919), not the printed `R^k` |
| Density of the stress range `S`, `p(S) = (1/(2 sqrt m0)) [G1/Q e^(-Z/Q) + G2 Z/R^2 e^(-Z^2/(2 R^2)) + G3 Z e^(-Z^2/2)]`, `Z = S/(2 sqrt m0)`, `G1, G2, G3, Q` as `D1, D2, D3, Q` above | "On long-term fatigue damage estimation for a floating offshore wind turbine using a surrogate model", arXiv:2311.15411 (https://arxiv.org/abs/2311.15411; Renewable Energy, doi:10.1016/j.renene.2024.120238; CC BY 4.0), Eq. 10, p. 11 (read) | the amplitude density above under `S_range = 2 S_amplitude` (ADR 0919, C3); its `R` is printed as the product `(alpha_2 - x_m - G1^2) (1 - alpha_2 - G1 + G1^2)`, a misprint of source 1's quotient, not used |
| Damage with `G2 abs(R)^b + G3` and `nu_p = sqrt(m4/m2)` | the same, Eq. 11, p. 12 (read) | corroborates `abs(R)^k` (ADR 0919, C5); its factor `(sqrt m0)^b` for ranges is not used |

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[fatigue]], [[adr-thread-structural-fatigue-and-radiated-sound]]
- [[doc-reference-data-f413-fatigue]], [[doc-reference-data-f417-random-vibration]]
