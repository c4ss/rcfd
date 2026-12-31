# ADR 1770: F-1686 registration: a run that ends on a squeezed mesh says so, and warns long before

Status: **REGISTERED 2026-12-31, written before any code of F-1686 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1685-start-checks](briefs/f1685-start-checks.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 1533e37b8 of the main branch.

Size (agent): done; 0; 0; 0; 250000

## What is wrong, from the source and one recorded run

A plain poppet made for this trial, on 26 693 tetrahedra, opens by an entry of `[dynamic_mesh.wall_motions]`, with the variable-density solver. The run ended after step 58 as `diverged` (exit 6), "residuals are not finite". The monitor `worst_cell_ratio` was 0.0238 then, and the guard of [ADR 1662](1662-f1554-registration-several-walls-each-with-its-own-motion.md) stops at 0.01. So it looked as if the solver had broken down before the guard.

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

## Amendment 3, 2026-12-31, written before any run of M6: the joint request with F-1688 and F-1690

This item goes into main in one request with F-1688 ([ADR 1772](1772-f1688-registration-the-displacement-of-a-stretched-mesh-is-solved-until-its-cells-stand-still.md)) and F-1690 ([ADR 1775](1775-f1690-registration-a-check-moves-the-mesh-through-its-motion-without-the-flow.md)), on the uneven steps and changes of mesh of F-1509. Three things come from that.

- **D5, a change of mesh.** With `[dynamic_mesh.meshes]` a run goes on from another mesh, and a share of the first size must then mean the size in the new mesh. The part that watches the cells takes its reference anew at the change already, and every run with such a table is watched, so the warning is right without new code. The agent of F-1688 had first read it otherwise: the reference and the worst cell that this item keeps for runs that are not watched stay as they were at a change. Such a run cannot change its mesh, so this never showed. Both are now cleared at the change as a safeguard. No test can fail without that clearing.
- **D4 is wider.** Since F-1688 the guard at 0.01 also stands for a single motion with the compressible solver. The monitors stay as D4 says.
- **M6**, `crates/rcfd-api/tests/squeezed_after_change_f1686.rs`: a box whose end comes in by 4.5 percent of the length in each of 20 steps. On one mesh the one warning comes at step 18 with the share 0.19. With another mesh of the same number of cells after step 10 it comes at step 20 with 0.1/0.55 = 0.1818. Limits: the step exact, the share to 1e-3. Source: the lengths, as an even box is squeezed evenly. Kind: code verification.

Mutation: `squeezed_after_change_f1686.mutation.patch`: the watch keeps its reference at a change of mesh. M6 must fail, with the warning at step 18.

**What the end of such a run should be called.** The guard ends an incompressible run as `failed` (exit 1) and a gas run as `diverged` (exit 6). A mesh pressed flat is neither a broken program nor a solution that ran away. Proposal: one end for every solver, `failed` with exit 1, because the motion cannot be carried out on this mesh, and a field `end_kind = "mesh_squeezed"` in `status.json`, so that a program need not read the text. This request does not change it: a gas run keeps exit 6. It is the follow-up F-1739 (ADR 1795). The field only adds; the change of the exit code is a question to the maintainer.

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

## Addendum 2, 2026-12-31: results of M6 and of the joint request

Run 53032834827 (Windows), F-1685, F-1686, F-1688 and F-1690 merged, before main at 96130311e was taken in.

| Check | Result |
| --- | --- |
| M6 | met: one warning at step 18 with 0.190 on one mesh, one at step 20 with 0.1818 after the change |
| Mutation of M6 | caught: the warning comes at step 18 with 0.19 |
| The other planted faults of the four items | 5 of 5 caught |
| Tests | the steps for moving meshes passed: 16 tests in `rcfd-fv`, 59 in `rcfd-api`. In `rcfd-mcp` and `rcfd-cli` 876 passed and 9 failed, all of them runs of solid cases: the run-only workflow had not built `rcfd-solid-run`. Run 53044964614 (Windows) built it: with main at 96130311e merged, those six test files pass, and so do the tests of the four items in `rcfd-api` and `rcfd-mcp` |

## For the lead: roadmap entries

> F-1686: A run that ends on a squeezed moving mesh names the cell, the wall and the way out, and warns before

> Acceptance: The message of the guard of ADR 1662 is kept with the gas solvers, a breakdown on a mesh squeezed below 0.2 names cell, place, wall and way out, and one warning comes at the first step below 0.2; ADR 1770 rows M1 to M5.

> Follow-up, F-1739: One end for every run whose moving mesh is pressed flat. Acceptance: Every limit not stated here is registered in the ADR (1795) before the run. A run that the guard of the moving mesh ends has in status.json the field end_kind with the value mesh_squeezed, whatever the solver; the field only adds. It ends as failed with exit status 1 with every solver, where a gas run now ends as diverged with exit status 6; that changes what a program sees at the end of a run, so it is done only after a yes of the maintainer. Exit status 6 then means only that the solution ran away.
