# Brief: F-1399 (lead, 2026-12-24)

Branch: f1399-fringe-start
Items: F-1399
ADR: 1508
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 0; 181617

## Goal

/goal The own-frame fringe start of ADR 1500 is measured on the Taylor-Green vortex across a turning component, with every combination of the solver's options checked or refused, the rest of F-369's error is given to a part of the coupling by runs that make one part exact, its cost per step is measured, and one recommendation on the default is made with the list of recorded values that would move.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1500-f1214-registration-the-couplings-own-error-of-a-linear-field-under-translation.md 14305
- docs/adr/1164-f369-registration-the-couplings-share-of-the-linear-field-error-on-b3.md 25373
- crates/rcfd-fv/src/overset.rs 122922

The base is lead-batch20-1223 at e80dda4e8.

## Task, in the lead's words

> F-1399, ADR 1508: "The own-frame fringe start of the overset coupling on a non-linear flow, with BDF2 and a turning component, and the rest of F-369's error". Parts: (A) the Taylor-Green case of ADR 0219 with the option on and off: error level and order in time and space, limits registered beforehand, so that harm would show; (B) BDF2, geometry corrections, prescribed fringe flux, quadratic donors and 2D meshes: each combination either checked or refused with a located error, never silently untested; (C) F-369's turning case with the option: which part holds the remaining 1.0e-4, by the same one-part-exact method; (D) its cost per step. At the end one recommendation on the default for the maintainer, with the list of recorded overset values that would move (none edited). Number of the item in the proposal comes from me, as here. Rules as before: brief and registration alone first, limits before runs, defaults keep their bits, no edit of an existing test, golden or mutation patch that is on origin/main, a miss stays on record, all patches checked, at least two mutations, proposal JSON, hand-back with tip and what is not proven. New branch f1399-fringe-start from lead-batch20-1223 once F-1214's merge is in (a few minutes). The machine is at about 89 %: 1 build job, 2 test threads; long runs hosted on a gate branch of your own, at most 2 jobs at a time. No push to main.
