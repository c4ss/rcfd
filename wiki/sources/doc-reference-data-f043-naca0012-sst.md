---
type: source
tags: [reference-data, naca0012, turbulence]
sources: []
origin: docs/reference-data.md
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# Reference data: ADR 1125 (F-043): NACA 0012 references for the SST and BSL validation (McCroskey's correlations, the TMR's CFL3D SST values)

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "ADR 1125 (F-043): NACA 0012 references for the SST and BSL validation (McCroskey's correlations, the TMR's CFL3D SST values)" (lines 2673-2682) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

NACA 0012 references for the SST and BSL validation: McCroskey's correlations and the TMR's CFL3D values.

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Read 2026-12-16 for ADR 1125, from files fetched that day; nothing here is from memory. The measured lift itself is Ladson's 80-grit zone already stored (the row "NACA 0012 force and Cp data" and the fragment of ADR 0760).

| Quantity | Source | Value and use |
| --- | --- | --- |
| Lift slope near zero lift, `beta Cl_alpha = 0.1025 + 0.00485 log10(Re/10^6)` per degree (2e6 < Re < 2e7), within +-2 % for M < 0.5 | W. J. McCroskey, NASA TM 100019 (1987; AGARD CP-429 paper 1), NTRS 19880002254, PDF sha256 `9d392eb460a927dff295dda3d11f2a3042eba3b5a85e6b518be6e231fd5f99ef`: Eq. (1), p. 1-4; summary point 1, p. 1-7 | at Re 6e6, beta 1: 0.106274 per degree; ADR 1125, check MCS (`crates/rcfd-api/tests/naca0012_sst_f043.rs`) |
| Minimum drag with a fully turbulent (tripped) boundary layer, `Cd0 = 0.0017 + 0.91/(log10 Re)^2.58`, uncertainty +-0.0005 proposed | the same, Eq. (3), p. 1-4; drag summary point 2, p. 1-9 | at Re 6e6: 0.0082279; ADR 1125, check MC0 |
| CFL3D SST on the 897 x 257 grid with the point-vortex far field, M 0.15, Re 6e6: (alpha, cl, cd) = (0, -7.6275807991e-6, 8.0937292380e-3), (10, 1.0778080613, 1.2362110998e-2), (15, 1.5067867358, 2.2186245406e-2); computed, not measured; CFL3D, FUN3D and NTS within 1 % in lift and 5 % in drag on the same grid | NASA Turbulence Modeling Resource, `NACA0012_validation/n0012clcd_cfl3d_sst.dat` (417 bytes, sha256 `373dc142018816628b7b53ad278327db731162988ba35a166cd9fdc131a7fd7a`) and `naca0012_val_sst.html` (sha256 `a3d77099532bafdc7faea8d7fddf1830ab6dffd0e0d2d587242385edaf12ac29`), both at commit 20a39f549dbff988a6accc421ac84dafc4487695 of TMBWG/turbmodels (CC0-1.0) | cd at 0 degrees; ADR 1125, check TM0 |

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[naca0012]], [[roadmap-turbulence]]
- [[doc-reference-data-f125-naca0012-rough-pipe]], [[adr-thread-early-turbulence]], [[doc-investigation-job48y-aoa-sweep]], [[doc-reference-data-turbulence-finishing]]
