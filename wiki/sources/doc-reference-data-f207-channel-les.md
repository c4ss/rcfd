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

# Reference data: ADR 1183 (F-207): inflow-outflow channel LES, inflow and log-law check

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "ADR 1183 (F-207): inflow-outflow channel LES, inflow and log-law check" (lines 2731-2738) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

Inflow and log-law check values of the inflow-outflow channel LES.

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Read 2026-12-16 for ADR 1183, from files fetched that day; nothing here is taken unread.

| Quantity | Source | Value and use |
| --- | --- | --- |
| Channel DNS Re_tau = 178.12, U+ at y+ = 30.019, 49.118, 98.037, 147.67: 13.870, 15.264, 17.094, 18.103 (above the log law kappa 0.41, B 5.2 by 2.76, 3.85, 4.34, 4.14 percent) | `chan180.means` of Moser, Kim and Mansour at torroja.dmt.upm.es/turbdata/agard/chapter5/PCH10/chan180/profiles/ (7 014 bytes), four of its 65 rows | the log-law evaluator's check E1 and control E2 (`crates/rcfd-turb/tests/f207_channel_les.rs`) |
| Inflow-outflow channel with synthetic inlet fluctuations: domain 8 pi x 2 delta x 0.5 pi, baseline L_t = 0.11, T = 0.22 (the case T/12, a = 0.936), u_in,rms = 1.5, fluctuations zero at the wall; mean profiles agree with DNS at x = delta, 10 delta, 24 delta; u_tau within 1 percent at about x = 5 delta; log law for y+ >= 30 | L. Davidson, Adv. Appl. Fluid Mech. 1(1) (2007) 1-35: p. 7 step 2, p. 9 Eq. (7), pp. 10 to 11 section 6.1 and Table 3, p. 14 Figs. 6 and 9 | the case, inflow, developing length 10 delta and band of ADR 1183 (H1) |

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[roadmap-turbulence]]
- [[doc-reference-data-f207-synthetic-inflow]], [[doc-reference-data-f207-wale-constant]]
- [[doc-reference-data-channel-dns]]
