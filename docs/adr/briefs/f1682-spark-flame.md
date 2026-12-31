# Brief: F-1682, a flame started by a spark in a closed vessel (lead, 2026-12-31)

Branch: f1682-spark-flame
Items: F-1682
ADR: 1766
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; -; -; -; 89115

The lead gave this work as messages; the agent filed them here, shortened.

## Goal

/goal F-1682 is built on F-1555: a premixed flame in a gas of changing density, started by a spark, on a fixed mesh. A case without the new table keeps every bit, and a planted fault is caught.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1693-f1555-registration-a-gas-of-several-species-in-the-variable-density-solver.md 34713
- docs/adr/1664-f1524-plan-fuel-flame-and-emissions.md 12209
- crates/rcfd-fv/src/varden/species.rs 25680

## Later additions

- Refuse turbulence, inlets and moving meshes beside `[flame]` by name.
- The message of an unsound run names the measured share, the limit of 1e-4 and the setting that will help; a small test for that choice.
- No fixed number for the tolerance is right: carry the energy that a step leaves over into the next one.
- The limits of the checks stay after a run; a corrected test mesh is registered before its run.
