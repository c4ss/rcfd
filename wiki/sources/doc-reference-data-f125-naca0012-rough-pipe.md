---
type: source
tags: [reference-data, naca0012]
sources: []
origin: docs/reference-data.md
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# Reference data: F-125 NACA 0012 correlations and rough-pipe friction read from open NTRS copies (ADR 1110)

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "F-125 NACA 0012 correlations and rough-pipe friction read from open NTRS copies (ADR 1110)" (lines 2595-2607) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

NACA 0012 correlations and rough-pipe friction read from open NTRS copies; what could not be obtained is named.

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Recorded 2026-12-16 for ADR 1110. Both sources were fetched from NTRS that day (rights determination GOV_PUBLIC_USE_PERMITTED) and read from their text and from page images; nothing here is from memory. Their checksums and licence records are in `validation-data/manifest-f125.json`. AGARD AR-138, Armaly's reattachment lengths and the tube local-Nusselt table were not obtained (reasons in the same manifest).

| Quantity | Source | Value and use |
|---|---|---|
| `beta Cl_alpha = 0.1025 + 0.00485 log10(Re/10^6)` per degree, `2 x 10^6 < Re < 2 x 10^7`, `beta = sqrt(1 - M^2)`; within +-2 % for M < 0.5 | W. J. McCroskey, NASA TM 100019 (1987; AGARD CP-429 paper 1), Eq. (1), p. 1-4, and summary point 1, p. 1-7 (read) | `f125_mccroskey1987_naca0012_correlations.csv`; against the Ladson subset (ADR 1110, C3) |
| `Cd0 = 0.0044 + 0.018 Re^-0.15` (no trip); `Cd0 = 0.0017 + 0.91/(log10 Re)^2.58` (tripped); Group 2 band +-0.0010 | the same, Eqs. (2) and (3), p. 1-4 (read) | the same file (ADR 1110, C4 and N1) |
| Rough-pipe friction: 24 rows (u, nu, dp/dx, log Re, log(100 lambda), 1/sqrt(lambda) - 2 log r/k, log(v* k/nu)) for r/k = 507, 252, 126, 60, 30.6, 15 | J. Nikuradse, NACA TM 1292 (1950), Tables 2 to 7, pp. 31 to 36 (read) | `f125_nikuradse1933_rough_pipe_tm1292.csv`, as printed; misprints kept: Table 2 u 835, Table 4 u 301 and 326 (ADR 1110, C2) |
| Moody's chart | L. F. Moody, Trans. ASME 66 (1944) 671, pp. 671 and 672 (read) | no table printed; the chart rests on Colebrook's function and Nikuradse's tests |

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[naca0012]], [[validation-data-pack]]
- [[doc-reference-data-f043-naca0012-sst]], [[doc-reference-data-f868-ladson-naca0012]], [[doc-validation-data]]
