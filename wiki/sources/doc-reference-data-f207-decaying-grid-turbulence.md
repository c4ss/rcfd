---
type: source
tags: [reference-data, les, turbulence]
sources: []
origin: docs/reference-data.md
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# Reference data: ADR 1182 (F-207, part P2): decaying grid turbulence of Comte-Bellot and Corrsin (AGARD HOM00)

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "ADR 1182 (F-207, part P2): decaying grid turbulence of Comte-Bellot and Corrsin (AGARD HOM00)" (lines 2720-2729) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

The decaying grid turbulence of Comte-Bellot and Corrsin (AGARD HOM00).

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Read 2026-12-16 for ADR 1182, from files fetched that day. The three-dimensional spectrum is used by `crates/rcfd-turb/tests/f207_decaying_hit.rs` (checks C1 to C4, N1 of ADR 1182).

| Quantity | Source | Value and use |
| --- | --- | --- |
| E(k, t) in cm3/s2 at tU0/M = 42, 98, 171, k in cm-1 ("-" none): k 0.15: -, -, 49.7; 0.20: 129, 106, 92.0; 0.25: 230, 196, 120; 0.30: 322, 195, 125; 0.40: 435, 202, 98.0; 0.50: 457, 168, 81.5; 0.70: 380, 127, 60.2; 1.00: 270, 79.2, 39.4; 1.50: 168, 47.8, 24.1; 2.00: 120, 34.6, 16.5; 2.50: 89.0, 28.6, 12.5; 3.00: 70.3, 23.1, 9.12; 4.00: 47.0, 14.3, 5.62; 6.00: 24.7, 5.95, 1.69; 8.00: 12.6, 2.23, 0.520; 10.00: 7.42, 0.900, 0.161; 12.50: 3.96, 0.363, 0.0520; 15.00: 2.33, 0.162, 0.0141; 17.50: 1.34, 0.0660, -; 20.00: 0.80, 0.0330, - | "Table 3 from Comte-Bellot and Corrsin (J.F.M. 1971)", AGARD database file `https://torroja.dmt.upm.es/turbdata/agard/chapter3/HOM00/Hom00.dat` (1272 bytes, sha256 `88a4a2aeb83ad17f6834c884ff1bb054f4801826554074c152d27007119c4ba7`); three-dimensional spectrum by AGARD AR-345 figure 2, p. 13 | the 42 data set the initial field; 98 and 171 are compared (ADR 1182, C1, C2, N1) |
| Grid mesh M = 50.8 mm, U0 = 10.0 m/s near the grid, grid Reynolds number U0 M / nu = 34 000; R_lambda 71.6, 65.3, 60.7 at the three stations; spectral uncertainty "a few percent at the lower and intermediate frequencies" | J. Jimenez (ed.), AGARD Advisory Report 345 (1998), data sheet HOM00, pp. 59 to 60; `https://torroja.dmt.upm.es/turbdata/agard/docs/AGARD-AR-345.pdf` (sha256 `2bd5f0f6d71f22d41b3b95868207c70eb4ea7f642b850fd5ebe6aa2524a59d93`) | time scale M/U0 = 5.08e-3 s; nu = 0.149412 cm2/s |
| `u'^2 = (2/3) int E dk`, `eps = 2 nu int k^2 E dk`; uncertainty of the turbulent kinetic energy 3 %; statistical uncertainty of large-scale energy densities "of the order of 10 %"; second-order quantities of experiments and simulations "may be off by 10 % or more" | AR-345 section 3.1.3, pp. 10 to 11; chapter 1, p. 3 | limits of ADR 1182 C1 (20 %) and C2 (13 %) |

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[energy-cascade-and-kolmogorov-scales]], [[roadmap-turbulence]]
- [[doc-reference-data-f207-synthetic-inflow]], [[doc-reference-data-f207-wale-constant]]
