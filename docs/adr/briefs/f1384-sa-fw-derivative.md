# Brief F-1384: an opt-in linearisation of the SA destruction term with the derivative of fw (ADR 1484)

Item: F-1384, the follow-up of F-1221 (ADR 1476). ADR: 1484. Branch: `f1384-sa-fw-derivative` on 70e44bef4 (`lead-batch20-1223`). Scratch: `E:/projects/cfd/w49i-work/f1384-scratch`. Rules: `docs/process/agent-rules.md`, version 7.

## Acceptance

As in `docs/roadmap/proposals/1476-F-1221.json`:

> An opt-in setting of the Spalart-Allmaras model linearises the destruction term with the derivative of fw with respect to nuTilde, in a form that keeps the matrix diagonal positive; the default keeps its bits. With it, the 816-cell TMR grid of ADR 1476 (run C, relax_turb 0.6) converges to a velocity change below 1e-9 and a nuTilde change below 1e-6, and its Cf at x = 0.97 equals that of control K9 of ADR 1476 within a registered tolerance. The grids of 3264 and 13056 cells converge to the values of the default within the same tolerance, and their iteration counts are reported. The aerofoil cases of ADR 1027 are run with it and reported. Every limit not stated here is registered in the ADR before the run.

The lead adds: the iteration count on grids that converge today is not worse than a registered factor; the diagonal stays positive (shown, or the term is limited); at least one other shipped SA case is run. If it is clearly better everywhere, a change of the default is a question for the maintainer, with the list of the recorded results it moves.

## Size

Size (lead): not stated; not stated; not stated; not stated; 156786

Filed by the agent; the lead's message gave no size. The last value is the sum of the reading list.

## Reading list

- docs/adr/1476-f1221-registration-sa-flat-plate-mesh-study-that-converges.md 19572
- docs/investigations/f1221-sa-cycle/probe.patch 5217
- docs/adr/1027-f967-registration-sa-relax-nut-on-the-flat-plate-and-the-stalled-residuals.md 33961
- crates/rcfd-turb/src/sa.rs 41444
- crates/rcfd-turb/tests/flat_plate_sa_f1221_mesh_study.rs 24282
- crates/rcfd-api/tests/sa_relax_nut_second_case_f967.rs 32310

Only in part, by search: the SA parts of `model.rs`, `schema.rs` and `turb.rs`.

## Limits of the work

Clean-room, open literature. No edit of an existing test, golden or mutation patch. At most 2 build jobs and 2 test threads.
