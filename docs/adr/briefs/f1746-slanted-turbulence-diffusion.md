# Brief: F-1746, the slanted part of the diffusion in the turbulence equations (lead, 2026-12-31)

Branch: f1746-diffusion-of-turbulence
Items: F-1746
ADR: 1802
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 170082

The lead gave this work as messages; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1802](../1802-f1746-registration-the-diffusion-of-k-and-omega-on-slanted-cells.md).

## Goal

One key, off by default and then bit for bit as today, that gives the equations of `k`, `omega`, `epsilon` and `nuTilda` the part of their diffusion that belongs to slanted cells, whatever their convection scheme is, without negative values. First for the steady solver with constant density.

## Reading list

- crates/rcfd-fv/src/diffusion.rs 17886
- crates/rcfd-turb/src/sst.rs 40798
- crates/rcfd-turb/src/kepsilon.rs 44413
- crates/rcfd-turb/src/sa.rs 46962
- crates/rcfd-turb/src/komega_wilcox.rs 20023

## Task

Limits before the code. Exact solutions on slanted cells with a known order; the channel on split bricks and on a free mesh at two sizes, at a fixed force; a plate with a friction law; a case with separation and a known answer; iterations and time. A planted fault that leaves the part out. A decision, by measurement, whether the missing part or the convection scheme moves the channel.

Later stages: solvers in time, gas, `rsm`.
