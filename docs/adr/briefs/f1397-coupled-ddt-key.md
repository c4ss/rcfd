# Brief f1397-coupled-ddt-key: a case key for the old-difference term of periodic faces

Branch: f1397-coupled-ddt-key
Items: F-1397
ADR: 1505
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not stated; not stated; not stated; not stated; 102636

Filed by the agent with the lead's words; the lead's message gave no size and no reading list. The last value of the size is the sum of the reading list, which the agent wrote.

## Goal

/goal Meet the acceptance of F-1397 as it stands under Task.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1497-f1391-registration-order-on-periodic-faces.md 11505
- docs/adr/0675-f754-registration-rhie-chow-ddt-correction-on-coupled-faces.md 27520
- docs/adr/1471-f1380-registration-bdf2-with-central-convection.md 18342
- crates/rcfd-fv/tests/coupled_ddt_correction_f754.rs 19574
- crates/rcfd-fv/tests/periodic_order_f1391.rs 6388
- crates/rcfd-api/src/central_opt.rs 1394
- crates/rcfd-api/tests/central_implicit_f1380.rs 3572

## Task

F-1397, ADR 1505: "A case key for the old-difference term of periodic faces (PimpleSettings::coupled_ddt_correction)". The lead's words: Opt-in; absent = today's bits and case hashes. Beyond the key: (1) show it on rotational pairs: a sector against the full annulus or against the same sector cut at another angle, in a transient run with an equal limit registered beforehand; (2) say what happens on moving and sliding meshes, which do not read the setting: a located error or warning when key and motion are combined, never silence; (3) measure how the seam error falls with cell size and time step; (4) list the shipped transient cases with periodic pairs and how much each changes with the key (no recorded value edited). At the end one recommendation on the default for the maintainer, with that list; read F-775 and F-754 first, the related default has been held since 2026-11-18.

Coordinate files: F-1386 (amg.rs, precond.rs) and F-1393 (VOF key in the schema) are at work beside this item. Rules as before: brief and registration alone first, one thing switched at a time, defaults keep their bits, no edit of an existing test, golden or mutation patch, a miss stays on record, all patches checked; additive inventory row, then python scripts/studio_counts.py --write; at least two mutations; proposal JSON; hand-back with tip and what is not proven. New branch from lead-batch20-1223. 1 build job, 2 test threads. No push to main; heavy runs on a hosted gate branch.
