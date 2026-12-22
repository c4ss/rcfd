---
type: source
tags: [reference-data, flat-plate, turbulence]
sources: []
origin: docs/reference-data.md
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# Reference data: ADR 1167 (F-041): the TMR SA flat-plate Cf on each grid of the nested family

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "ADR 1167 (F-041): the TMR SA flat-plate Cf on each grid of the nested family" (lines 2703-2709) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

The TMR Spalart-Allmaras flat-plate skin friction on each grid of the nested family.

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Read 2026-12-16 for ADR 1167, from a file fetched that day; nothing here is from memory.

| Quantity | Source | Value and use |
| --- | --- | --- |
| SA (noft2) Cf at x = 0.970084071 of the zero-pressure-gradient flat plate, Re 5e6 per unit length, M 0.2, on the five nested TMR grids (208896, 52224, 13056, 3264, 816 cells); computed, not measured; both codes first-order upwind for the turbulence advection (`flatplate_sa.html`) | NASA Turbulence Modeling Resource, `FlatPlate/SA/cf_convergence.dat` (https://tmbwg.github.io/turbmodels/FlatPlate/SA/cf_convergence.dat, 653 bytes, sha256 `966a9f9c8036c3c6d8a1f2c4f1744b6a79f395f5986c8a2b37941803faf67695`, Last-Modified 2026-09-02) | CFL3D 2.70562153e-3, 2.70673749e-3, 2.71115173e-3, 2.72834697e-3, 2.79568508e-3; FUN3D 2.70540473e-3, 2.70448475e-3, 2.70215403e-3, 2.69497594e-3, 2.66737774e-3 (finest first). The CFL3D 545 x 385 value equals the `cf_cfl3d.dat` value 2.70565e-3 of ADR 0014 at x = 0.97 to five digits, so that value is the finest grid's. ADR 1167, rows "same grid" (`crates/rcfd-turb/tests/flat_plate_sa_f041_mesh_study.rs`) |

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[flat-plate]]
- [[doc-reference-data-flat-plate]], [[doc-reference-data-spalart-allmaras]], [[spalart-allmaras]]
