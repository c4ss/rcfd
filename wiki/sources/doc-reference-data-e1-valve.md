---
type: source
tags: [reference-data, les, engine]
sources: []
origin: docs/reference-data.md
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# Reference data: ADR 1221 (candidate E1 of ADR 1220): the Thobois/Graftieaux axisymmetric valve in a sudden expansion

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "ADR 1221 (candidate E1 of ADR 1220): the Thobois/Graftieaux axisymmetric valve in a sudden expansion" (lines 2812-2831) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

The axisymmetric valve in a sudden expansion of Thobois and Graftieaux, a candidate engine case; nothing was digitised.

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Read 2026-12-16 for [ADR 1221](../../docs/adr/1221-engine-e1-valve-flow-reference-record.md), from PDFs fetched that day; nothing here is from memory and nothing was digitised. TR is CERFACS TR/CFD/05/92 (Thobois et al., preprint of Int. J. Vehicle Design 39(4), 2005; PDF sha256 `5f78cd3d50c875fe0905e4b5634c5ae888ca2055b16160c224e05f0bc931dbfe`; no terms found). AX is arXiv:2503.14977v1 (Villanueva et al. 2025; sha256 `a53e4e40019ed35b46d5e2229d4ec3e176f6feaa8fd36fbb4417e7cca88d861f`; CC BY 4.0). TH is Theodorakakos, Computation 12:138 (2024), doi:10.3390/computation12070138 (CC BY 4.0). The measurements themselves are attributed to Graftieaux et al. 2001 (TR) and Thobois 2006 (AX), neither read.

| Quantity | Source | Value and use |
| --- | --- | --- |
| Geometry: D_v 40, D_p 120, L_p 500, L_e 104, L_vh 10, L_g 92, D_g 16, D_e 9, R_pe 40, R_ge 3.5, R_vs 14.5 mm; beta_vh 44.75, beta_vs 21 deg | AX Fig. 6 and text, p. 15 | E3 and E4 geometry; the meaning of L_g, D_e, R_pe, R_ge, R_vs and the angles is read from the drawing (ADR 1221, "The geometry"). Lift, seat width and inner seat diameter not stated |
| Measured discharge coefficient C_D = 0.163 (LES 0.175) | TR p. 8; definition TR Eq. 1, p. 3, A_R on the inner seat diameter (value not given) | candidate E4; operating point unresolved, the arithmetic of ADR 1221 ties it to about 0.015 kg/s |
| Measured global pressure loss 1910 Pa (LES 1730 Pa) | TR p. 7 | candidate E4 |
| Operating point, TR: N2, 0.015 kg/s, Re 30000 (TR Eq. 3), outlet 101300 Pa | TR Table 3, p. 7 | conflicts with AX; unresolved |
| Operating point, AX: air (M 28.9 g/mol, mu 1.82e-5 kg/(m s), Pr 0.708), 0.055 kg/s, 295 K, u_b 65 m/s, Re 37500 on D_e, outlet 101325 Pa | AX pp. 15-16 | conflicts with TR; unresolved |
| LDA axial mean velocity 20 mm below the head (x = 0.124 m) | figures only: TR Fig. 5, p. 8 (with rms; normalised by the chamber bulk velocity); AX Fig. 8, p. 17 (normalised by u_b) | not digitised; AX Fig. 8 is CC BY |
| Swirl number S(x) | TR Eq. 2, p. 3 | E2 |
| Tumble number N_T-R = 8G/(m V_o B); N_T-FEV = 2 pi N R_MPR / C_A; omega_Y = L_Y/I_Y with L_Y, I_Y over cells | TH Eq. 2 to 6, pp. 3 and 7; Eq. 6 as printed has a minus sign where I_Y needs a plus | E2 |
| C_f = Q/(A_in.seat V_o), C_d = Q/(A_v V_o), V_o = sqrt(2 DeltaP/rho) | TH Eq. 1, p. 3 | E2 |

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[validation-data-pack]]
- [[doc-reference-data-f127-venturi-cavity]]
- [[adr-thread-engine-milestone]]
