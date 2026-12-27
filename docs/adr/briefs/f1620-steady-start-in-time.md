# Brief: F-1620, a run in time that starts from a steady run

Branch: steady-state-starts-time-run
Items: F-1620
ADR: 1701
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 85328

General feature, for any flow case. This file was written by the agent from the lead's messages.

A steady restart file is the initial state of a transient run on the same mesh, with velocity, pressure level, face fluxes, k, omega or epsilon, and temperature; the first step is Euler where bdf2 has no older level; the time starts at 0. Different numerics between the two runs are allowed and said. Another mesh or model is refused. Bits of all present runs unchanged.

Most of it exists. The item is narrowed to: prove with a small case that the old time level of the temperature is not taken over, and repair it; look for the same omission in every other quantity; the checks below; the guide, with `--restart-from` for this use; the refusal of `--continue-from` points to it. If an existing test or a stored value would change, stop and name the lines.

Checks at least: a steady laminar and a steady SST solution started in time stay put; a cylinder at Re 100 started from a steady state reaches the known period; each refusal; one planted fault, the turbulence state not taken over.

## Reading list

- crates/rcfd-api/src/sim/restart.rs 64147
- docs/adr/1383-f1314-registration-checkpoint-and-restart-of-the-two-equation-turbulence-state.md 21181
