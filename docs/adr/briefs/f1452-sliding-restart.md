# Brief: F-1452 (lead, 2026-12-26)

Branch: f1452-sliding-restart
Items: F-1452
ADR: 1591
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; not given; not given; not given; 147221

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's.

## Goal

/goal A sliding run (pimple and piso, laminar and SST) that is stopped, written and continued has the same bits in every field, in the moments and in the report's numbers as the run that was not stopped, on Windows and Linux; what cannot be continued is refused by name; in a draft pull request with green hosted checks.

## Reading list

- docs/process/agent-rules.md 15042
- docs/process/tolerances.md 2978
- docs/adr/1286-f1047-registration-bdf2-on-the-sliding-mesh.md 22028
- crates/rcfd-api/src/sim/restart.rs 47126
- crates/rcfd-fv/src/pimple/sliding_bdf2.rs 13505
- crates/rcfd-fv/src/pimple/moving.rs 32644
- crates/rcfd-turb/src/sst/moving.rs 13898

## Task

> 1. First read what exists: the restart of runs that do not slide, ADR 1553 (which wall functions and outflow do not continue bit for bit; F-1436 mends that and waits for the maintainer: do not touch it, refuse or name those cases), F-1045's moving walls inside a sliding zone, and the checkpoint key in docs/run-control.md. Use the same file and keys; no second format.
> 2. Everything that carries over must be in the file: angle and time to the last bit, old levels of all fields and fluxes, the interface state, the lagged terms, the turbulence state and wall distance, the time averages if they run. List them in the record with where each lives.
> 3. Stop at three points: right after a step, in the middle of a turn, after more than one turn. A planted fault that leaves out one of the old levels must be caught.
> 4. Old restart files keep working and no default or stored bit moves. If an existing test must change, stop and tell me its lines.
> 5. 10 job hours. The machines are full (53 waiting): read and write first, hosted runs when the queue is short, 2 at a time, ubuntu-24.04. Branch f1452-sliding-restart from main.
