# ADR 1770: F-1686 registration: a run that ends on a squeezed mesh says so, and warns long before

Status: **REGISTERED 2026-12-31, written before any code of F-1686 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1685-start-checks](briefs/f1685-start-checks.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 1533e37b8 of the main branch.

Size (agent): done; 0; 0; 0; 250000

## What is wrong, from the source and one recorded run

A poppet valve on 26 693 tetrahedra opens by an entry of `[dynamic_mesh.wall_motions]`, with the variable-density solver. The run ended after step 58 as `diverged` (exit 6), "residuals are not finite". The monitor `worst_cell_ratio` was 0.0238 then, and the guard of [ADR 1662](1662-f1554-registration-several-walls-each-with-its-own-motion.md) stops at 0.01. So it looked as if the solver had broken down before the guard.

The record says something else. The ratio falls by 0.024 in each step, so the mesh of step 59 would have been at about 0. The last event repeats step 58 with the time unchanged and without residuals, which is what the simulation returns when the *mesh* step gives an error. The error is kept as `failure()`. But `drive` asks for it only if `diverged()` is true, which it is not for an error of the mesh. It then writes "residuals are not finite".

**So, as far as can be read, the guard did its work and its message was lost.** Check H1 runs the case with the corrected message to prove or refute it.

## Design

- **D1, no message is lost.** When a step has no finite residuals, `drive` takes `failure()` whenever there is one. The state `diverged` and the code 6 stay.
- **D2, the squeeze in the message.** When a run on a stretched mesh ends in a breakdown, or by an error of the mesh, and its worst cell is below the level of D3, the message also says: cell, place, nearest moving wall, share of its first size, and the way out. The guard's own message has the first four already and gets only the way out. The way out names `dynamic_mesh.smoothing.method` `inverse_distance` or `inverse_volume` with `exponent` when `laplacian` is in use, and more room or less way otherwise. It promises nothing: another smoothing moves the end of the travel and may not take it away.
- **D3, the warning.** One warning event per run, at the first step whose worst cell is below **0.2** of its first size, with the same facts. Reason for 0.2: a cell squeezed to a fifth is five times as steep as it was made, and at a steady approach to 0 a fifth of the way is still left, twenty times the distance between the guard and 0. It is a notice level and not a limit of accuracy.
- **D4, where it is measured.** On every mesh stretched by smoothing, with the measure of ADR 1662, also for one motion, a body and a solved motion. Rigid motion, layering and remeshing are left out: they do not squeeze cells or make new ones. The monitors and the guard stay with `wall_motions` alone, as ADR 1662 left them. Nothing of it enters the solution.

## Checks

`crates/rcfd-api/tests/squeezed_mesh_f1686.rs`, small boxes, through `runctl::drive`:

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| M1 two walls close a box of gas, variable-density solver: the reason is the guard's text with cell, wall and way out | met | D1, D2 | met | exact | code verification |
| M2 a flow that breaks down on a box squeezed to 0.15: the reason has the solver's text, then cell, place, wall, share and way out | met | D2 | met | exact | code verification |
| M3 the same breakdown on the unsqueezed box: no word of the mesh | met | D2 | met | exact | unchanged default output |
| M4 the warning comes once, at the first step below 0.2, for `wall_motions` and for one motion; a box squeezed to 0.3 gives none | met | D3, D4 | met | exact | code verification |
| M5 with `inverse_distance` set, the way out does not name it | met | D2 | met | exact | code verification |

H1, by hand with the built program, the valve above: the end message is that of the guard, and the warning comes before step 55. Recorded, not a test.

C1: the existing tests of moving meshes pass unedited, in the pull request.

Mutation: `squeezed_mesh_f1686.mutation.patch`: `drive` asks `diverged()` again. M1 must fail.

## Decision rule

**done** when M1 to M5 hold on a hosted run, C1 holds in the pull request, and the mutation is caught. Otherwise partial, with the row named. If H1 shows that the solver did break down by itself, that is said here in an addendum, and D2 covers it.

## Amendment 1, 2026-12-31, before any run of the checks

The way out of D2 names `inverse_distance` with `exponent = 1.0`, or `inverse_volume`. The agent of F-1688 (ADR 1772) reports that `inverse_distance` with exponent 2 crushes cells as well, because its solve stops too early. A message for a displacement solve that misses its aim is that item's work and not this one's.

## Amendment 2, 2026-12-31, before any hosted run with the text of amendment 1 that counts

The way out names `inverse_volume` with `exponent = 1.0` first and `inverse_distance` with the same second, and says that it depends on the mesh. The agent of F-1688 measured the motion alone for a general poppet on five meshes: the smallest cell stayed positive on all five with the first, turned over on two with the second, and on all five with `laplacian`. The trial of this item agrees that the second is no safe choice: in a box of 12 cells whose end moves by 45 percent of the length it left a cell 0.1375 of its size, where an even squeeze leaves 0.55.

M2 and M5 use another breakdown than first written: scalars do not go with a moving mesh, so the speed at an inlet overflows in the solver.

## Addendum 1, 2026-12-31: results, **done**

Hosted, commit 4e4eec0c6: run 53008284540 (Windows) and 53008287907 (Ubuntu 24.04), 97 tests in 22 files each, all passed. The pair before it, 52985967862 and 52985971752, passed too; after it the code was put in another order, so that three existing planted faults apply again.

| Check | Result |
| --- | --- |
| M1 to M5 | met |
| H1 | the guard ended the run and not the solver: "dynamic_mesh: step 59, t = 5.900000e-3: cell 23783 at (-5.4972e-3, -1.3822e-2, -9.8370e-3), next to the moving wall 'valve', is down to 1.404e-4 of its first size (the limit is 0.01)". The warning came at step 51, at 0.194, eight steps before the end |
| C1 | several_wall_motions_f1554, vd_two_walls_f1504, dynamic_mesh, diverged_end_f1650 and value_range_f1652 pass unedited; the full gate is that of the pull request |
| Mutation | caught: M1 gets "residuals are not finite" again; run 53015692608 (Windows, commit 60e6ed45c, on the final code). An earlier run, 52995176425, stopped at the format check and tested nothing. |

In the first pair of hosted runs, 52977925209 and 52977929128, M1 passed, and M2 to M5 did not start, because their case had a scalar (amendment 2). H1 was run before amendment 2, so its message still named the older way out.

A run through the run service has the warning in `log.txt` and `events.jsonl`, and the message with the cell in `status.json`.

**Not proven.** That another smoothing carries this valve to the end of its travel was not tried here. The cost of the measure for a single motion, one pass over the cells in each step, was not timed.

## For the lead: roadmap entries

> F-1686: A run that ends on a squeezed moving mesh names the cell, the wall and the way out, and warns before

> Acceptance: The message of the guard of ADR 1662 is kept with the gas solvers, a breakdown on a mesh squeezed below 0.2 names cell, place, wall and way out, and one warning comes at the first step below 0.2; ADR 1770 rows M1 to M5.
