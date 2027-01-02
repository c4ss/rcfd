# Brief: F-1796, heat in steady turbulent runs of constant density (lead, 2027-01-01)

Branch: f1796-heat-in-sst-runs
Items: F-1796
ADR: 1852
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 107361

The lead gave this work as messages; the agent filed it here in its own words. The reading list is the agent's. `schema.rs`, `sim.rs` and `turb.rs` of `crates/rcfd-api/src` were searched and read in parts.

Registration: [ADR 1852](../1852-f1796-registration-heat-in-steady-turbulent-runs-of-constant-density.md).

## Goal

Temperature in steady k-omega SST runs of constant density, with the wall resolved or with the law of the wall for heat of ADR 1646; wall heat flux and film coefficient as fields and over a part of a wall.

## Reading list

- crates/rcfd-turb/src/wall.rs 31699
- crates/rcfd-fv/src/energy.rs 10434
- crates/rcfd-fv/src/scalar.rs 17256
- crates/rcfd-api/src/region_report.rs 14848
- crates/rcfd-api/src/postproc.rs 22020
- crates/rcfd-post/src/region.rs 11104

## Task

One law of the wall for heat for both solvers. Limits before the runs. No existing test is edited. New keys leave the case hash and the written case as they are. Planted faults that named tests catch. A mesh of tetrahedra with prism layers among the checks.
