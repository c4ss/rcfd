---
type: source
tags: [reference-data, multiphase]
sources: []
origin: docs/reference-data.md
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# Reference data: ADR 1191 (F-127): gas-fraction profiles of an airlift bubble column (Mandalahalli, Wagner, Portela and Mudde)

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "ADR 1191 (F-127): gas-fraction profiles of an airlift bubble column (Mandalahalli, Wagner, Portela and Mudde)" (lines 2748-2766) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

Measured gas-fraction profiles of an airlift bubble column (CC0 data set).

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Read 2026-12-16 for ADR 1191, from files fetched that day by the 4TU API; nothing here is from memory. Source: M. M. Mandalahalli, E. C. Wagner, L. M. Portela, R. F. Mudde, "Experimental data: electrolyte effects on hydrodynamics in an airlift bubble column", 4TU.ResearchData, version 1, DOI 10.4121/15087255.v1, licence CC0 (its paper: AIChE Journal, DOI 10.1002/aic.16696, not read). Files: the ReadMe PDF (sha256 `c3aa4b0f8d08af4d7e2051c49921d8eb40fe75dd8fe759b6954a224e029c9c0c`), `Gas fraction profiles.xlsx` (sha256 `a1607b9a740828d51f0d93e48e3a7acce79e32b183a035c71549f68ab1c9c996`), `bubble size distribution-data.xlsx` (sha256 `a2468b83f7c6e00b5db4026602c0d5391f4f8e0990844e3f9e44bfbcc6feae38`).

| Quantity | Source | Value and use |
| --- | --- | --- |
| Column W x D x H 300 x 100 x 1000 mm; riser 100 x 100 x 400 mm, its bottom 200 mm above the column bottom; liquid height 750 mm | ReadMe p. 1, p. 2 and Figure 1a | the planar model of ADR 1191 |
| Two spargers 25 x 75 x 25 mm at the riser bottom, 25 mm wide, 10 mm apart, 20 mm from the riser walls | ReadMe p. 2, Figure 3 (p. 3) | the source cells of ADR 1191 |
| Superficial gas velocity = gas flow rate / riser cross-section; 0.8, 1.6, 3.2, 4.8 cm/s | ReadMe p. 2 | 1.6 cm/s: Q = 1.6e-4 m^3/s |
| Measurement heights: position 1 50 mm above the riser bottom, position 2 90 mm above position 1, position 3 at the riser top (the sheet "Mid-riser (0.25Hr)" would put position 2 at 100 mm) | ReadMe Figure 2a (p. 3), read at 300 dpi | 250, 340, 600 mm above the column bottom |
| Local gas fraction: X-ray, averaged along the depth and over windows of 15 mm x 4 mm and 15 s at 20 Hz; lateral profiles M-shaped above the spargers | ReadMe p. 4 | the comparison and check V1 of ADR 1191 |
| Lateral gas fraction, water, 1.6 cm/s, 24 points at x/W_R = k/23: riser bottom 0.00654 0.0071 0.0086 0.00986 0.01378 0.02198 0.04188 0.07392 0.09258 0.08481 0.05888 0.03957 0.03512 0.052304 0.079794 0.094225 0.069523 0.034736 0.016515 0.010684 0.0083815 0.0076198 0.0068217 0.0071251; mid-riser and top-riser in the test file | `Gas fraction profiles.xlsx`, sheets "Riser bottom", "Mid-riser (0.25Hr)", "Top-riser", column "Water" under 1.6 cm/s (0.8 cm/s for the negative control) | ADR 1191, checks V2a to V2c, NC1, NC2 (`crates/rcfd-fv/tests/mixture_bubble_column_f127.rs`) |
| Band 0.007144: the largest difference of the riser-bottom profile from its mirror image (k = 6) | computed from the row above | the limit of V2a to V2c |
| Mean bubble diameter 2.1038 mm (water, 1.6 cm/s, riser above the sparger plate) | `bubble size distribution-data.xlsx`, sheet "riser_above sparger plate", row "Average bubble size (mm)" | the drift-flux closure's diameter |

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[roadmap-multiphase-and-particles]]
- [[doc-reference-data-f127-venturi-cavity]], [[adr-thread-vof-multiphase-particles]]
- [[adr-thread-bubble-column-and-venturi]]
