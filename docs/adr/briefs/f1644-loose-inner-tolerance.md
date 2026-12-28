# Brief: F-1644, a gas run in time with a loose inner tolerance (lead, 2026-12-28)

Branch: f1644-loose-inner-tolerance
Items: F-1644
ADR: 1725
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-28
Size (lead): not given; not given; not given; not given; 139548

The lead gave this work as a message; the agent filed it here, without paths of the working machine. The reading list and its sum are the agent's.

## Goal

/goal F-1644: "A gas run in time with a loose inner tolerance is wrong and says nothing": -30 %, -8.6 % and -0.67 % at 1e-5, 1e-6 and 1e-7 (ADR 1704). The run says so, with the number that would do.

## Reading list

- AGENTS.md 1851
- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- docs/adr/1704-f1623-registration-the-variable-density-solver-behind-a-sudden-widening.md 32196
- crates/rcfd-fv/src/varden.rs 86010

## Task

> Own branch on top of vd-upwind-sign, brief and registration first. Wanted: the same measure of the lag, a warning only (sentence of its own cause: tolerance too loose for the step; name the number that would do); fields, iteration counts and defaults bit-identical; `validate` may hint when inner_tolerance is looser than some value that you can justify. First find out whether other loops have the same hole: pimple/piso with constant density and temperature or scalars, turbulence, and the `compressible` solver's inner iterations; one table, small cases, the program and not `cargo test`, 2 threads, not below 8 GB free memory. Where another loop has it, say so in the table and propose, do not widen the item. Do not report a settled flow (H9 of ADR 1704). Hand back with branch, table and the id of one small hosted run.
