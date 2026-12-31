# ADR 1685: F-1600 registration: a stretched mesh solves its smoothing once per direction of motion

Status: **REGISTERED 2026-12-27, written before any code of F-1600 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1600-one-solve-per-motion.md` ([the brief](briefs/f1600-one-solve-per-motion.md)). Rules: `docs/process/agent-rules.md`, version 10. Branch `one-solve-per-motion` on top of `compressible-moving-threads` (959741505, [ADR 1679](1679-f1594-registration-the-moving-compressible-step-on-several-threads.md)). It is question 1 of ADR 1679, which the lead took up as an opt-in key.

Size (agent): partial; 0; 0; 1; 120000

## The task, as the lead gave it

> The mesh displacement is linear in the wall displacements, so one solve per independent direction of motion of each law could serve a whole run. Opt-in key, default off and bit-identical. Register first where it holds and where not. Where it does not hold, the case is refused at its key or solved each step, said openly. Checks: positions against a solve each step within a stated tolerance; geometric conservation exact as today; a restart gives equal bits; a planted fault.

## Why it is linear

`MovingMesh::points` always starts from the first mesh. Read in `smoothing.rs`, each part is linear in the wall displacements: the face means on the moving walls; the equation, whose matrix, diffusivity and non-orthogonal correction belong to the first mesh; the sliding condition, which takes the components already solved, linearly; the fit at each point, whose matrix is geometry; the projection onto the first normals of a sliding wall. The six passes are linear too, converged or not.

Not linear are three stops: the relative and the absolute tolerance of the solver, and the end of the passes when nothing changes by more than 1e-14. They decide how exactly the same linear problem is solved. So the two ways differ by the tolerance of the solve, and neither is the exact one.

## The directions of a law

A law with fixed origin `o`, unit axis `k`, angle `a(t)` and translation `T(t)` moves a wall point `p`, with `r = p - o`, by (Rodrigues)

    u = T + sin(a) k x r + (1 - cos(a)) k x (k x r),      1 - cos(a) = 2 sin^2(a/2)

So **at most five fields serve any such law, for any angle**: three unit shifts and two of the turn. A shift along one axis needs one. A field is solved when its factor is first not zero.

## Where it holds and where not

| Case | What happens |
|---|---|
| a prescribed translation, rotation about a fixed axis, or both (also from `[motions]`) | one set of fields |
| several laws at once (F-1554, ADR 1662) | the fields of the laws add up, one set for each law, solved with the other walls held. F-1554 is not in this branch: the function takes a list of laws, and the merge passes them |
| a mesh swap (F-1509, ADR 1673 amendment 3) | the matrix is another: all fields are solved anew on the new mesh. There a law reads `M(t) M(t_k)^-1`, again a turn about a fixed axis and a shift |
| points on a curved wall (F-1593, ADR 1678, `slide.on = "shape"`) | **not linear**: the points are put back on the wall. That happens after the solve, point by point, so the fields before it could serve and the points be put back each step. Until that has code and a check of its own, whichever branch comes second **refuses it at the key**. `slide.on = "faces"` holds |
| a six-degree-of-freedom body, a solved motion | **refused at the key**: a free turn needs twelve fields, and such runs solve few steps against their cost. Not covered |
| `deformation` `rigid`, `layering`, `remeshing`; `[mesh.sliding]` | **refused at the key**: they do not solve this equation, or not from here |

Nothing is solved each step in silence when the key asks for the other way.

## The key

`dynamic_mesh.smoothing.solves = "every_step"` (default) or `"once"`. At its default it is left out of the hash and of the written case, and the code path is that of today.

## Design

- **D1.** `motion_mesh/unit_solves.rs`: `UnitSolves` holds the fields with what they were made for: mesh, patch classes, method, solver control, the switch of the numbering, and per field the walls, the direction, origin and axis. Anything else makes them anew. Each field is solved from nothing, so it does not depend on when, or after which other, it was solved.
- **D2.** The displacement of a point is the sum of factor times field, in a fixed order; a factor of zero is left out. **Points on a moving wall take their exact place, with the bits of today**; fixed points stay.
- **D3.** Nothing after the points changes. The swept volumes come from the points that are used, so conservation does not know how the points were found.
- **D4.** `crates/rcfd-api/examples/one_solve_bench.rs`: the bench of ADR 1679 with the key on.

**Restart.** A run on a dynamic mesh cannot be continued from a file today ([ADR 1606 D1](1606-f1473-registration-a-moving-run-does-not-continue-silently-from-a-file-without-its-motion.md)), with or without the key. What can be shown is what such a file would need: the fields hang on the first mesh and the law alone, so a new process that has seen none of the earlier steps finds the same bits. C5 shows it by handing the state over to a new solver and a new mesh technique in the middle of a run.

**Cost.** Up to five solves in the first steps, then a sum. A run of fewer steps than fields gets slower. Memory: 24 bytes per point and field, 2.3 MB for 105 000 tetrahedra.

## Checks

Mesh: the warped box of tetrahedra of ADR 1679 with 4374 cells, `xmax` moving, `xmin` fixed, the others sliding; solver tolerance 1e-12, the default. Motions: **A** a shift along x; **B** a shift along all axes and a turn about a tilted axis that does not pass the wall's centre.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C1 | positions | A and B, three methods, with and without the switch of the numbering, five poses each, turns up to 2.5 rad: largest distance of a point from its place with a solve each step, over the largest displacement of a wall point in those poses | 1e-9 | tolerance table, closed form | 1e-11 | 100 | code verification |
| C2 | positions | points of `xmax` and `xmin` against a solve each step | 0 values with other bits | as today | 0 | exact | code verification |
| C3 | number of solves | after all poses: fields solved | A 1, B 5 | the derivation | 1, 5 | exact | code verification |
| C4 | conservation | motion B of small size, 20 steps through `step_ale`, every cell: swept volume against the change of volume, over the volume; and the gas uniform, with walls that let it through: largest relative change of density and energy | 1e-12 | ADR 0033 G1, G2 | 1e-14 | 100 | code verification |
| C5 | restart | 10 steps, the state given to a new solver and technique, 10 more, against 20 in one go; and poses asked for in another order | 0 values with other bits | tolerance table, bit-identity | 0 | exact | code verification |
| C6 | made anew | method, classes, tolerance, mesh, or axis changed on a technique that has fields: the points against a new technique | 0 | as C5 | 0 | exact | code verification |
| C7 | default | a compressible and a `piso` case with the key at its default and left out: hash, written case, bits after 5 steps | equal | rule 3 | equal | exact | unchanged default output |
| C8 | the key acts | the same cases with `"once"`: another hash; points of the last mesh within the limit of C1, and not all with equal bits | 1e-9 | as C1 | 1e-11 | 100 | code verification |
| C9 | refused | `rigid`, `layering`, `remeshing`, six degrees of freedom, a solved motion: one error at the key; `"every_step"` none | exact | the table above | exact | exact | code verification |
| C10 | threads | motion B above the serial limit, 1, 2 and 4 threads | 0 values with other bits | as C5 | 0 | exact | code verification |
| R1 | unchanged | unedited: `baseline_hashes` and the tests of the pull request's check | pass | rule 3 | pass | exact | unchanged default output |
| T4 | the gain | `large` of ADR 1679, 5 steps, 1 thread: run time with the key over without, the one solve counted in | `<= 0.5` | tolerance table, run time, a stated budget | 0.38 | 1.3 | unchanged default output |
| Q | rules | rustfmt, clippy, `process_report.py --check`, links, all mutation patches apply | clean | rules 7, 9 | clean | exact | code verification |

**C1 by hand.** The residual is 1e-12 of the first one. For 9 cells across, the largest over the smallest eigenvalue of the equation is about `4 / (pi^2 h^2)` = 33, some ten times that for tetrahedra, so the error of a solve is below 3e-10 and, spread over the spectrum, near 1e-11. The absolute stop of 1e-16 matters for displacements far below those of C1 only.

**T4 by hand.** ADR 1679 estimates 890 ms a step for the tip, 700 of them the solve. With one solve for five steps: (190 + 140) / 890 = 0.37, and the sum of the fields adds 1 ms. Protocol of ADR 1473 as in ADR 1679, in the same hosted run. The estimates are operation counts and may be wrong; the bench records its parts.

### Planted faults

1. The factor of the second turn field is `sin^2(a/2)` without the 2: C1 must fail.
2. The fields are kept when the method changes: C6 must fail.
3. The key is not read by `from_case`: C8 must fail.

## Decision rule

**done** when every row is met; **partial** without T4. If C1 fails with the right sums, the key stays out. If T4 is missed, the key goes in only if the ratio is below 1, and the item is partial with the number. The default stays `"every_step"`.

## Not covered

Bodies and solved motions; curved walls held on their shape; several laws and the mesh swap beyond what the function takes; the deforming rotor and the co-simulation, which have smoothing of their own.

## Amendment 1 (2026-12-27, on the merge with F-1554, before any run)

This branch has F-1554 beside F-1600, so `MovingMesh` now passes one entry for each law. One check more, by the same rules as C1 to C3:

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C11 | several laws | the box of 4374 cells, `xmax` with a shift and a turn, `xmin` with a shift of its own, three poses: distance as in C1; wall points; fields solved | 1e-9; the same bits; 6 | as C1 to C3 | 1e-11 | 100 | code verification |

Planted fault: every moving wall is given the law of the pose; C11 must fail.

## Amendment 2 (2026-12-27, before its code and before any run): curved walls and a mesh swap

The lead asked whether `solves = "once"` can serve `slide.on = "shape"` too, which the table above refuses until it has code. Read on `curved-wall-slide` (c19bef640) and `slide-and-swaps` (90885473b):

**The argument holds.**

1. With the shapes held, `smooth_displacement_free` solves the same equation and leaves out the projection onto the normals. The condition on the sliding wall still uses the normals of the first mesh. Every part is linear in the wall displacements, as above.
2. `WallShapes::hold` runs after that, on finished points. It reads and writes the sliding points alone, one by one, from their first place, their place now and the shapes of the first mesh.
3. **The inner points do not depend on the held wall points.** Their displacement comes from the cells and faces of the solve. Nothing is solved again after the holding, and the next step starts from the first mesh, not from held points. So nothing of step 2 comes back into step 1.

So the fields are solved once **without the projection**, added up, and the wall points put on their shapes at every step. The row "points on a curved wall" of the table is replaced by this: `"once"` is allowed with `"shape"`. Newton's steps are the ones of today and end at rounding, so the points stand on the shape as exactly as with a solve each step. Along the wall they differ by the tolerance of the solve.

**A mesh swap** (ADR 1673 amendment 3) gives `MovingMesh` another first mesh. The fields belong to a mesh, so all are solved anew at the first pose on it. The law starts anew from the time of the swap, again a turn about a fixed axis and a shift. The rehearsal before the run solves for each file too, and those fields are not kept.

What the fields are compared for (D1) gains whether the wall points are projected or held.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C12 | curved wall | vessel C of ADR 1678, `lid` goes 0.3 m down and turns 0.4 rad about the axis in 0.5 s, compressible, `on = "shape"`, `"once"` against `"every_step"`: all points of the last mesh, over the largest displacement; not all bits equal | 1e-9 | as C1 | 1e-11 | 100 | code verification |
| C13 | on the shape | C12 with `"once"`, every step: the radius of every point of `liner` | 1e-12 m | C1 of ADR 1678 | 1e-15 | 1000 | code verification |
| C14 | mesh swap | the case G1 of ADR 1678 with a swap at 0.04 s, once against every step, after every step: points as in C12, `liner` as in C13, the same number of points | 1e-9; 1e-12 m; equal | as C12, C13 | 1e-11; 1e-15 | 100; 1000 | code verification |
| C15 | made anew | a technique that has fields: `start_from` with another mesh, and `hold` switched, each against a new technique with that state | 0 values with other bits | as C6 | 0 | exact | code verification |

Planted faults: the wall points are not put back on their shapes when the fields are added up, C13 must fail; the fields are kept when the mesh is another, C15 must fail.

## Addendum 1: the first hosted runs (2026-12-31)

Runs 52917205757 (Windows) and 52917208443 (Ubuntu 24.04), the first in which these tests ran. C4 to C6, C10 and C15 hold. **C1 and C11 miss with the inverse distance**: 3.6e-4 m of 1.815 m (2.0e-4, limit 1e-9), and 2.5e-4 for two walls. C1 with `laplacian` has 4e-15. C7 to C9 and C12 to C14 did not run, because another test did not end.

**Cause.** The estimate by hand forgot the diffusivity `1/l`. On the moving faces `l` is zero and is cut at 1e-12, so the equations beside them are 1e12 times the others, and a residual of 1e-12 of the first one says little about the inner cells. The sums are right: with a finer tolerance the two ways come together.

| Tolerance of the solve | `laplacian` | `inverse_volume` | `inverse_distance` |
|---|---|---|---|
| 1e-12 (default) | 4.1e-15 m | 4.0e-15 m | **3.6e-4 m** |
| 1e-16 | 8e-16 m | 7e-16 m | 8.3e-8 m |
| 1e-20 | 8e-16 m | 1e-15 m | 5.6e-12 m |
| 1e-24 | 8e-16 m | 1e-15 m | 2.1e-15 m |

Own program on Windows, the box and motion B of C1, largest distance of a point between the two ways. At the default the solve at every step is off by 6.3e-4 m itself, and with the exponent 2 by 0.58 m. That is so without the key and on main too; it is no error of the flow, since any place of an inner point is allowed, but the mesh is not the one that the method describes.

## Amendment 3 (2026-12-31), before its hosted run

By the decision rule the key stays out where C1 fails. **`solves = "once"` is refused at the key with `method = "inverse_distance"`**, and stays for `laplacian` (the default) and `inverse_volume`.

- C1 keeps its limit for all three methods; the inverse distance is solved to 1e-24 in both ways, which tests the sums. The miss at the default tolerance is the record above.
- C11 uses `laplacian`.
- C9 has one row more: `inverse_distance` is refused, `inverse_volume` is not.

The default solve with the inverse distance is not changed here, since that would change stored results. It is proposed as a follow-up.

## Addendum 2: the runs with amendment 3 (2026-12-31)

Runs 52973576151 (Windows) and 52973579928 (Ubuntu 24.04).

| Id | Result | Limit | |
|---|---|---|---|
| C1 | 4.1e-15 at most, all three methods (inverse distance solved to 1e-24) | 1e-9 | met |
| C2 to C7, C9, C10 | as registered | | met |
| C8 | 1.7e-14 at most | 1e-9 | met |
| C11 | 2.1e-15 at most | 1e-9 | met |
| C14 | 1.2e-16 m; 1.1e-16 m off the wall | 1e-9; 1e-12 m | met |
| C12, C13 | no result: the motion presses a cell flat and the run has no end | | open |

## Amendment 4 (2026-12-31), the set-up of C12 and C13, before its hosted run

The vessel is the coarse one of ADR 1678 amendment 4, and the lid goes down and turns there at the same time. C12 and C13 end at 0.17 s (0.102 m, 0.136 rad). Limits stay. A run whose least cell is flat has no end and proves nothing about the key.

T4, the gain of the key, has not been measured.

## Addendum 3: the runs with amendment 4 (2026-12-31)

Runs 52978205421 (Windows) and 52978209338 (Ubuntu 24.04). C12 on Linux: 117 steps, 1.8e-15 of 0.123 m (limit 1e-9), not all bits equal; Windows has 336 steps and the same number. C13: 1.1e-16 m off the wall on both (limit 1e-12 m). Open are T4 and the planted faults, which have not run yet.
