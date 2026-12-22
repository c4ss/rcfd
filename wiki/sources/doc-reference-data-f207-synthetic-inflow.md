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

# Reference data: ADR 1181 (F-207): synthetic inflow targets and method constants

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "ADR 1181 (F-207): synthetic inflow targets and method constants" (lines 2711-2718) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

Targets and method constants of synthetic turbulent inflow.

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Read 2026-12-16 for ADR 1181, from files fetched that day; nothing here is from memory.

| Quantity | Source | Value and use |
| --- | --- | --- |
| Channel DNS Re_tau = 178.12, Reynolds stresses at y+ = 30.019 (y = 0.16853), in u_tau^2: R_uu 4.9093, R_vv 0.53880, R_ww 1.1719, R_uv -0.72308 (R_uw 1.0625e-2 and R_vw 1.1431e-3 printed, zero by symmetry per the file's header) | `chan180.reystress` of Moser, Kim and Mansour at torroja.dmt.upm.es/turbdata/agard/chapter5/PCH10/chan180/profiles/ (7 861 bytes), line 49 | the anisotropic target of ADR 1181 (R_uw = R_vw = 0), check T1 (`crates/rcfd-turb/tests/f207_synthetic_inflow.rs`) |
| Random Fourier modes: kappa_max = 2 pi/(2 Delta), kappa_1 = kappa_e/p with p = 2, kappa_e = alpha 9 pi/(55 L_t) with alpha = 1.453, u^n = (E(kappa_n) Delta kappa)^(1/2); modified von Karman spectrum E proportional to (kappa/kappa_e)^4/(1 + (kappa/kappa_e)^2)^(17/6) exp(-2 (kappa/kappa_eta)^2); time filter a = exp(-Delta t/T), b = (1 - a^2)^(1/2) | L. Davidson, Adv. Appl. Fluid Mech. 1(1) (2007) 1-35, section 3, p. 7 steps 2 to 4, p. 8 step 7 and Eq. (4), pp. 8 to 9 Eq. (5); angle distributions Table 1 (p. 7) and his MTF270 notes appendix J, Eqs. (J.1), (J.3) | the generator `rcfd_turb::synthetic_inflow` (ADR 1181 D2, D4; kappa_eta taken infinite) |

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[energy-cascade-and-kolmogorov-scales]], [[roadmap-turbulence]]
- [[doc-reference-data-f207-channel-les]], [[doc-reference-data-f207-decaying-grid-turbulence]], [[doc-reference-data-f207-wale-constant]]
