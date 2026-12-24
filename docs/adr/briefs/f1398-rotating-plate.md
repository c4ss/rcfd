# Brief: F-1398 (lead, 2026-12-24)

Branch: f1398-rotating-plate
Items: F-1398
ADR: 1507
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 52331

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's.

## Goal

/goal Say whether the misses of the Southwell coefficients of 2T and 1B in ADR 1490 belong to the solid solver or lie outside it, by an independent Ritz solution with its own convergence and a new fit of the source's Table II.

## Reading list

- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1490-f1205-registration-a-measured-rotating-plate-from-nasa-tp-2304.md 20977
- crates/rcfd-fem/tests/si_rotating_measured_plate_f1205.rs 11993
- validation-data/reference/f1205_nasa_tp2304_tables.csv 2042

## Task

> Next item, your follow-up: F-1398, ADR 1507: "The Southwell coefficients of a rotating cantilever plate in torsion and bending against an independent solution". Aim: say whether the misses of 2T (15.08 against 13.8 to 14.0) and 1B (2.219 against 2.13 to 2.19) belong to the solver or to the measurement and its fit. Independent means: a second method that shares no code with the solid solver, e.g. a Rayleigh-Ritz solution of the rotating thin or first-order plate with its centrifugal membrane stress, written in the test from the open theory with its own convergence shown, plus a published numerical value for a rotating cantilever plate if an open source gives one (cited with page). Also redo the source's fit from its Table II with its scatter, as a registered row. One small job first, on the same branch, since the file has never been on main: the committed test takes about 10 minutes on a loaded machine; make it cheap for the fast gate (coarser registered control, or the long rows as ignored heavy tests with a short one left), no limit changed, and say what the short one still guards. Read the whole notes of F-971 again only where they touch this; F-972 (branch f972-cyclic-campbell) is at work beside you in rcfd-fem. Rules as before: brief and registration alone first, limits before runs, no edit of an existing test, golden or mutation patch that is on origin/main, a miss stays on record, all patches checked, at least two mutations in their own build folder, proposal JSON (numbers of new items come from me), hand-back with tip and what is not proven. New branch f1398-rotating-plate from lead-batch20-1223 once F-1205's merge is in (a few minutes). The machine is at about 89 %: 1 build job, 2 test threads. No push.
