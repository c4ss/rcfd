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

# Reference data: ADR 1184 (F-207): the WALE constant

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "ADR 1184 (F-207): the WALE constant" (lines 2740-2746) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

The WALE constant.

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Read 2026-12-17 for ADR 1184, from the open copy fetched that day; nothing here is from memory.

| Quantity | Source | Value and use |
| --- | --- | --- |
| WALE constant Cw: Cw^2 = Cs^2 alpha with alpha = <sqrt(2) (S_ij S_ij)^(3/2)> / <S_ij S_ij OP1/OP2> (equal mean subgrid dissipation to Smagorinsky); alpha from six fields of isotropic turbulence 10.81, 10.52, 10.84, 10.55, 10.70, 11.27; "0.55 <= Cw <= 0.60 is appropriate for Cs = 0.18"; best fit to Comte-Bellot and Corrsin on 32^3 "Cw about 0.5" (about 0.45 on 48^3), "the constant Cw is set to 0.5"; Cs = 0.1 named as the Smagorinsky value needed in channel flow with van Driest damping | F. Nicoud and F. Ducros, Flow Turbul. Combust. 62 (1999) 183-200, doi 10.1023/A:1009995426001, open copy hal-00910373 (hal.science/hal-00910373/document): section 2, Eq. (13) and the equation after it, Table 1; section 3.1; section 1 (the paragraph on the van Driest function) | the default `CW_DEFAULT = 0.325` of `crates/rcfd-turb/src/les.rs` is not stated in the paper; it equals Cs sqrt(alpha) with Cs = 0.1 and alpha 10.56 (between fields b and d of Table 1): a reconstruction recorded in ADR 1184, not a value of the paper |

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[roadmap-turbulence]]
- [[doc-reference-data-f207-decaying-grid-turbulence]], [[doc-reference-data-f207-channel-les]]
