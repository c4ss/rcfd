# Brief: F-1218 (lead, 2026-12-24)

Branch: f1218-decaying-turbulence
Items: F-1218
ADR: 1486
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): partial; 0; 1; 1; 72985

Written down by the agent from the lead's message of 2026-12-24, which is the order. The size line is the agent's; the message gave none.

## Goal

/goal The miss of ADR 1182 (decaying isotropic turbulence against Comte-Bellot and Corrsin) is traced to its causes by switching one thing at a time (random-phase start, seed, 64^3 mesh, time step), with every limit registered before its run, and the shell spectra of a run with all repairs are compared with the measured ones.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1182-f207-registration-decaying-isotropic-turbulence-against-comte-bellot-corrsin.md 25156
- crates/rcfd-turb/tests/f207_decaying_hit.rs 15284
- crates/rcfd-turb/src/les.rs 13528

## Task

> F-1217 is in batch 20 as done; your question: (a), the model stays out of the plugin registry; recorded. Next item: F-1218, ADR 1486: "Diagnose the ADR 1182 miss of decaying isotropic turbulence against Comte-Bellot and Corrsin"; read the whole entry, notes and dependencies in docs/roadmap.json (say which open points of partial dependencies touch you) and any earlier work (git log --all --grep F-1218). Possibly related and at work: F-1380 (ADR 1471, branch f1380-bdf2-central-growth): BDF2 with central convection at small viscosity grows from a Courant number of about 0.3; check early which time scheme and Courant number the ADR 1182 run used, and do not change that branch's files. Rules as for F-1217: brief and registration alone first, every limit registered before its run; clean-room, measured data only from an open source that is cited; the cause shown by switching one thing at a time; repairs opt-in, defaults keep their bits; no edit of an existing test, golden or mutation patch; a miss stays on record; all patches checked; at least two mutations; proposal JSON; hand-back with tip and what is not proven. New branch f1218-decaying-turbulence in a new worktree from lead-batch20-1223 (if the name exists, add -2). Locally at most 1 build job and 2 test threads; heavy runs on a hosted gate branch of your own, at most 2 jobs at a time.
