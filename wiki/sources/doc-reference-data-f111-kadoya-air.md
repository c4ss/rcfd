---
type: source
tags: [reference-data, properties]
sources: []
origin: docs/reference-data.md
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# Reference data: ADR 1166 (F-111): Kadoya, Matsunaga and Nagashima's air viscosity, against the Sutherland miss

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "ADR 1166 (F-111): Kadoya, Matsunaga and Nagashima's air viscosity, against the Sutherland miss" (lines 2692-2701) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

Kadoya, Matsunaga and Nagashima's air viscosity against the Sutherland law.

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Read 2026-12-16 for ADR 1166 from NIST's public reprint `https://srd.nist.gov/jpcrdreprint/1.555744.pdf` (sha256 `985428589472f6316af725b12d5ce1aaf3fed08cd29ff175ddf13e606da5d46e`); nothing here is from memory.

| Quantity | Source | Value and use |
| --- | --- | --- |
| Viscosity of dry air, `eta = H [A1 Tr + A0.5 Tr^0.5 + sum_{i=-4..0} A_i Tr^i + sum_{i=1..4} B_i rho_r^i]`, `Tr = T/T*`, `rho_r = rho/rho*`; 85-2000 K, to 100 MPa, gaseous phase | K. Kadoya, N. Matsunaga, A. Nagashima, J. Phys. Chem. Ref. Data 14, 947 (1985), DOI 10.1063/1.555744: Eq. (3), (3a)-(3d), p. 956; Table 7, p. 953 | T* 132.5 K, rho* 314.3 kg/m^3, H 6.16090e-6 Pa s; A1 0.128517, A0.5 2.60661, A0 -1.00000, A-1 -0.709661, A-2 0.662534, A-3 -0.197846, A-4 0.00770147; B1 0.465601, B2 1.26469, B3 -0.511425, B4 0.274600; `rcfd_core::fluids::air_viscosity_kadoya` |
| Viscosity of air calculated with Eq. (3), uPa s, 300-650 K by 50 K | the same, Table 8, p. 954 | 0.01 MPa: 18.56, 20.90, 23.09, 25.16, 27.13, 29.01, 30.82, 32.56; 0.10 MPa: 18.57, 20.90, 23.10, 25.17, 27.13, 29.02, 30.82, 32.57; ADR 1166, check T1 (`crates/rcfd-core/tests/f111_air_viscosity_kadoya.rs`) |
| Molar mass of dry air | the same, Table 3, p. 950 | 28.9644 kg/kmol; the ideal-gas density of the checks |

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[doc-reference-data]]
- [[doc-reference-data-viscosity-laws]], [[doc-reference-data-material-library]]
