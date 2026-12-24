# Brief: F-1205 (lead, 2026-12-24)

Branch: f1205-measured-rotating-blade
Items: F-1205
ADR: 1490
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 65643

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's. It also read parts of `crates/rcfd-fem/src/rotating.rs` and the open reports named in the registration.

## Goal

/goal A measured case of a rotating blade with natural frequencies at rest and at speed, from an open source that is read, is recorded, and the solid solver is compared with it within bands registered before the run from the source's stated measurement uncertainty.

## Reading list

- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1119-f971-registration-a-published-rotating-cantilever-reproduced-by-the-solid-solver.md 32508
- crates/rcfd-fem/tests/si_rotating_published_beam_f971.rs 6275
- validation-data/fetch.py 4891
- crates/rcfd-io/tests/datapack.rs 4650

## Open point of the partial dependency F-971 that touches this item

- Mode 2 at nu = 2 of ADR 1119 missed 5e-4 by 5e-5 (relative error 2e-5 of the frequency), from the extrapolation in slenderness. The bands here are of relative size 1e-2, so it does not matter; the mesh is checked by its own rows.
- The run of the fetch script was denied to that agent; here the report's host is on the list of `validation-data/fetch.py`.

## Task

> Next item: F-1205, ADR 1490: "Structural fan rotor: a measured rotating blade or bladed disc from an open source"; read the whole entry, notes and dependencies in docs/roadmap.json (F-971 is partial: say whether its open point touches you), ADR 1119 for how a source is recorded, and any earlier work (git log --all --grep F-1205). First stage, light on the machine: find and read the open source (an openly readable report or paper with geometry, material, boundary condition and measured natural frequencies at rest and at speed); clean-room, no vendor documentation; no personal data of the maintainer in any request; record the licence and what may be stored. If no open source gives enough to build the model, say exactly what is missing and stop there. Second stage: registration with all limits before any run, taking the measurement's own scatter into account, then the runs.
> Rules: brief and registration alone first; defaults keep their bits; no edit of an existing test, golden or mutation patch; a miss stays on record; all patches checked; at least two mutations; proposal JSON; hand-back with tip and what is not proven. New branch f1205-measured-rotating-blade in a new worktree from lead-batch20-1223 (if the name exists, add -2). Locally at most 1 build job and 2 test threads while the machine is above 70 %; heavy runs on a hosted gate branch of your own, at most 2 jobs at a time. No push to main.
