# Brief: F-1602, why an open mass balance grows in the coupled solver on one row of cells (lead, 2026-12-27)

Branch: f1602-coupled-growth
Items: F-1602
ADR: 1687
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 70000

The lead gave this work as a message; the agent filed it here. The reading list is the agent's. The message speaks of growth in flat cells; the record of F-1491 has it the other way round: flat cells settle at any viscosity, tall ones grow.

## Goal

> Start F-1602 by reading only: write the amplification of the coupled iteration for one row of flat cells (Fourier, with the wall rows as they are in the code), state what it predicts for the heights and viscosities already run, and register the check that could prove it wrong. No new run before I have read it.

## Reading list

- crates/rcfd-fv/src/coupled.rs 60000
- crates/rcfd-linalg/src/amg.rs 10000
