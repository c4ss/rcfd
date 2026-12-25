# Brief f1221-sa-flat-plate: a mesh study of the SA flat plate that converges on every grid

Branch: f1221-sa-flat-plate
Items: F-1221
ADR: 1476
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not stated; not stated; not stated; not stated; 153372

Filed by the agent with the lead's words; the lead's message gave a ceiling of 194023 bytes for the reading list and no other size. The last value of the size is the sum of the reading list, which the agent wrote.

## Goal

/goal The SA flat plate with the TMR upstream symmetry segment converges on three nested grids, monotonically, with a Richardson value within 5 % of its references, and the limit cycle of the 816-cell grid is diagnosed.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1167-f041-registration-sa-flat-plate-mesh-study-and-deviations.md 31346
- docs/adr/1027-f967-registration-sa-relax-nut-on-the-flat-plate-and-the-stalled-residuals.md 33961
- docs/process/tolerances.md 2978
- crates/rcfd-turb/src/sa.rs 41444
- crates/rcfd-turb/tests/flat_plate_sa_f041_mesh_study.rs 18874
- crates/rcfd-turb/tests/flat_plate_sa.rs 9251
- docs/reference-data.d/1167-F-041.part 1177

## Task

Item F-1221, "SA flat plate: a mesh study that converges on every grid". Acceptance: every limit not stated here is registered in the ADR before the run. The SA flat plate with the TMR upstream symmetry segment on three nested grids converges on every grid (largest velocity change below 1e-9 and nuTilde change below 1e-6), converges monotonically at x = 0.97 and 1.0, and its Richardson value at x = 1.0 is within 5 % of 0.0576 Re_x^-0.2 and of the TMR CFL3D value 2.70565e-3 at x = 0.97, in a gate run; the limit cycle of the 816-cell TMR grid of ADR 1167 is diagnosed.

Say which open points of partial dependencies (F-041) touch the item, and look for earlier work. Clean-room, open references cited, no numbers from memory. No edit of an existing test, golden or mutation patch; defaults keep their bits; a miss stays on record with its limit; no failure that the base does not have. At least two mutations; every mutation patch is checked at the end; a proposal JSON.

New branch in a new worktree from lead-batch20-1223. The machine is shared: at most 1 build job and 2 test threads locally; heavy runs on a hosted gate branch of the agent's own, at most 2 jobs at a time, deleted afterwards.
