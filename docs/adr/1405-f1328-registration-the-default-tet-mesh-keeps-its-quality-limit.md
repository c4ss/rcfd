# ADR 1405: F-1328 registration: the default tet mesh keeps its quality limit on every system

Status: **REGISTERED 2026-12-23, written before any code of F-1328 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1328-tet-mesh-quality.md` ([the brief](briefs/f1328-tet-mesh-quality.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Dependencies: F-132, F-1311. Branch `f1328-tet-mesh-quality`, base 889575fa5, scratch folder `E:/projects/cfd/w49i-work/f1328-tet-mesh-quality-scratch`.

Size (agent): done; 1; 0; 1; 217365

## What was read

**The record.** ADR 0137 and ADR 0143 give one number: on Linux the default mesh of test `p1_pipeline_cylinder_in_box` has 1100 cells and one face at 86.06 degrees; Windows has 1061 cells "under it". `w0_default_output_bit_identical` holds both systems' fingerprints of nine
default meshes: the cubes and spheres are equal on both, the torus and the three cylinder cases are not.

**The list asked for first.** By reading, the number of default meshes known to lie between 80 and 85 degrees on Windows is not zero but unknown: no ADR, test, log or page records the worst angle of any default tet mesh, except the 86.06 above. The tests assert `check_mesh(..).is_ok()`
for some of them, and print cells, dihedral angles and radius-edge ratios. Many never ask for the angle: `w0`, the box sweeps of ADRs 0228 and 0231, the torus, the STL case of ADR 0231, the fan blade of ADR 0500 and the two polyhedral-dual inputs. So the list needs a
measurement, S1 below. The only shipped case that uses the mesher, `[dynamic_mesh.remeshing]` on `box_3d`, asks for 3 quality sweeps, so its mesh is not a default one; it is listed too.

**The code.** `tetrahedralize` has no trigonometric function, no order taken from a hash map (its maps are looked up by key, or sorted before use) and a fixed random seed; it uses `+ - * / sqrt` and exact predicates, which IEEE 754 fixes on both systems. Before it there are three places that use the C library:
`cylinder` and `torus` in `surface.rs` (`sin`, `cos` of the points), `curvature` in `surface_remesh.rs` (`atan2`), and the feature and flip angles there (`cos`). `quality.rs` uses `atan2` for the reported angle only.

**Expected cause.** The first step that parts is the last digit of `cos` or `sin` in the points of the cylinder, before any meshing. The mesher then turns an input that differs in its last digit into a different mesh. If so, equal bits need `cylinder` and `torus` to
give on Linux what the C library of Windows gives. That is possible without changing a Windows mesh only if the Windows values follow a rule that can be written down, such as correct rounding (C2). And it would not help a user whose surface comes from a file.

## Two stages

Stage 1 measures the unchanged product. Then an amendment to this ADR fixes the design (equal bits, or the improvement with its details), committed before any product code. Stage 2 is the code and its checks. The limits of both stages are here.

- **S1, the survey.** A temporary line at the end of `tetrahedralize`, never committed to a product file, prints the options, the cells, a fingerprint and the worst face angle. Every test file that calls the mesher is run once with it on Windows. Listed: all meshes with default `quality_sweeps`, those between
  80 and 85, those above 85, and which of them have a recorded fingerprint or count in an existing test.
- **C1, the first step.** The new test file prints a digest after each step for the set R: the points of the built surface, the remeshed surface, the tet mesh. It runs on Windows and on `ubuntu-24.04`. Crossed control: the Windows bits of the built surface, saved to a file, are given to the Linux steps, and the reverse.
- **C2, can it be removed.** The Windows values of `sin` and `cos` at the angles `2 pi i / n`, n from 3 to 256, are compared with the correctly rounded values (computed to 60 digits). If one differs, no rule is known that gives the Windows bits, and the improvement is built.

**The set R**, fourteen default meshes: cube(2, 2); icosphere(1, 2); torus(2, 0.5, 24, 12); the cylinder in a box as built; the same after the curvature remesh (p1); torus(2, 0.5, 48, 24) remeshed as in `t5b`; icosphere(1, 2) with size 0.3; cube(2, 4) with size 0.5; cylinder(0.5, 1, 16, 4);
cylinder(0.5, 4, 24, 8); the box 1 x 0.1 x 0.1 with 10 x 1 x 1 squares and size 0.035; the cylinder in a box with 24 points around, remeshed; p1 scaled by 0.01; an icosphere of radius 0.6 as a hole in the box, remeshed as p1.

**The last-digit sweep P.** p1 with each x and y of the cylinder's points moved by -1, 0 or +1 last digit, drawn from a fixed generator, 100 variants. Each stands for a C library that rounds differently. The bits moved are the same for the points that must stay equal, since the surface has one copy of each point.

## Rules for the improvement, if it is built

It runs only when the finished mesh has a face above 85 degrees; otherwise no number is touched. It changes the cells round such a face only, keeps the surface as it is, keeps every cell positive by the exact predicate, and takes a change only if the worst angle of the faces it touches falls. It is built from the mesher's existing
operations (2-3 flip, edge removal, moving an interior vertex), and may add an interior point. When it cannot reach the limit the mesh is returned as it is now, and the report says so. If a mesh above the limit has a recorded fingerprint in an existing test, that test is not edited: the exact text goes to the maintainer, and the amendment says how the code avoids the conflict or why it cannot.

**The report.** When the limit is missed, the error text of `check_mesh` ends with the worst face: its number, whether it is between two cells or on which patch, the cell numbers and its centre. A mesh within the limit gives the same report bytes as today.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S1 | default meshes of the existing tests listed with their worst angle | all of them | the lead's message | about 60 | 1 | solution verification |
| C1 | the first step whose digest differs is named for each member of R; crossed runs give equal digests in every later step, or the next differing step is named | 0 members without a named step | acceptance | 0 | 1 | code verification |
| C2 | Windows values of `sin`, `cos` that are not the correctly rounded ones | counted; 0 means equal bits are built | acceptance | above 0 | 1 | code verification |
| L1 | worst face angle over R, Windows | 85 degrees | acceptance; `Thresholds::non_orthogonality_error` | 84 | 1.01 | solution verification |
| L2 | worst face angle over R, `ubuntu-24.04` | 85 degrees | the same | 84 | 1.01 | solution verification |
| L3 | variants of P above 85 degrees, on each system | 0 of 100 | acceptance ("on every system") | 0 | 1 | solution verification |
| B1 | meshes of S1 at or below 85 degrees whose fingerprint changed | 0 | acceptance | 0 | 1 | unchanged default output |
| V1 | cells of R and P that are not positive; difference from the enclosed volume; surface area difference | 0; 1e-10; 1e-10 | acceptance of F-132 (ADR 0030, the function `common` of `tetmesh.rs`) | 0; 1e-14; 1e-14 | 1e4 | code verification |
| W1 | a mesh with a face above the limit: the error names the face, which is the one with the largest angle by an independent loop | equal | acceptance | equal | 1 | code verification |
| W2 | reports of the meshes of R within the limit, as JSON, before and after | equal bytes | acceptance | equal | 1 | unchanged default output |
| G1 | the existing tests of the mesher, `--lib` of the crates touched, `baseline_hashes` | pass | rule 7 | pass | 1 | unchanged default output |

The margin of L1 and L2 is near 1 by their nature: the limit is what the improvement works towards, and it stops when it is met. That is not luck, since the mesher itself measures the angle; L3 is the check of that.

## Mutations

- **M1:** the improvement is not called. L1 or L3 must fail.
- **M2:** the improvement runs on every mesh, not only above the limit. B1 must fail.
- **M3:** the report names the first face above the limit, not the worst. W1 must fail.

One is committed as a patch beside the new test file.

## Decision rule

Done when C1, L1 to L3, B1, V1, W1, W2 and G1 are met, or when equal bits are built and shown on both systems with B1 and W1 met. Partial when one is missed. The ignore of `p1` stays; its removal, and any recorded Linux fingerprint that changes, are texts for the maintainer and do not decide the status.

## Not covered

- Skewness, dihedral angles and the radius-edge ratio, which keep their own records (F-132).
- macOS and ARM.
- Meshes with `quality_sweeps` above 0, unless S1 shows one above the limit.

## Open questions for the maintainer

None yet; the texts for `p1` and for recorded values go into the addendum.

## Amendment 1 (2026-12-23): stage 1 measured, the design of stage 2, a corrected sweep

Written before any product code. Nothing of the product was changed for the measurements; S1 used a temporary print, removed again.

**C1, the first step.** Hosted run 51299799618 (`ubuntu-24.04`) and Windows. Equal on both in every step: the cubes, spheres and boxes that call no `sin` or `cos`. In the torus, the cylinders and the cylinders in a box the first step that differs is the first one, the points of the built surface:
the last digit of `sin` and `cos` of the C library. The crossed runs settle the rest: Linux on the Windows points gives the Windows digests of the remeshed surface and of the tet mesh for all fourteen members, and Windows on the Linux points gives the Linux ones for the nine members that finished there. So neither the
remesher nor the mesher parts by itself; no sort, no hash order.

**C2.** Of 41938 values, 1388 of the Windows C library are not the correctly rounded ones, and 53 of the Linux one. No rule is known that gives the Windows bits, so equal bits would change Windows meshes. The improvement is built.

**The limit is missed on Windows too.** Of the fourteen members of R, four are above 85 degrees on Windows: long cylinder 86.6, thin box 88.2, p1 x 0.01 87.2, sphere in a box 88.8. The p1 of the existing test passes at **84.996**.

**S1.** The survey of the existing test files that call the mesher holds 54 different meshes without quality sweeps. Between 80 and 85: 2 (p1 at 84.996; the STL cylinder in a box at 81.8). Above 85: 8 (three thin boxes and a plate of ADRs 0228 and 0231, 87.4 to 89.9; one more box, 88.1; an STL case, 88.3; the box
of size 0.0333, 89.7; the fan blade without refinement, 89.8). With sweeps, not default: 4 between, 6 above, of 89. No shipped example uses the mesher; the recipe of `[dynamic_mesh.remeshing]` in the tests is below 80.

**Worse than an angle.** On Linux the long cylinder gives no mesh at all: `to_mesh` refuses it, "internal face 23745: normal does not point from owner to neighbour". Windows does the same on the Linux points: 15818 cells instead of 1774, the smallest of volume 1e-48. The refinement puts points next to each other until
they coincide. In a Delaunay mesh a circumcentre is at least one circumradius from every vertex, so refinement cannot shorten an edge; but the flips and the enlarged cavities leave a mesh that is not Delaunay everywhere, and there it can.

**A trial of the last digit** (the unchanged mesher, Windows, equal numbers moved together, by -1, 0 or +1 last digit): p1, 100 variants: 38 above 85. Long cylinder, 30 variants: 25 above 85 and 1 refused. So the last digit decides on every system, and p1 on Windows is luck.

**L3 is corrected.** The committed sweep moved each point by itself, so that points above each other no longer had equal x and y. No C library does that. One such variant ends in "Steiner point budget exhausted", which is a separate fault of the mesher and is proposed as an item. The corrected sweep moves equal numbers together.
The old test stays as an ignored record. L3 has 100 variants of p1 as registered; **L4** is new: 100 variants of the long cylinder, limit 0 above 85 degrees or without a mesh, the same source.

### Design

- **D1, when.** At the end of `tetrahedralize`, if refinement is on and a face is above 85 degrees. A new option `limit_face_angle`, default on, switches it off. With refinement off nothing is done, because the caller asked for no inner points. It acts with sweeps as well, since S1 shows such meshes above the limit.
- **D2, the measure.** The cosine of the angle between the face normal and the line of the two cell centres (the face centre at the boundary), compared with cos 85 degrees written as a number. Only `+ - * / sqrt` are used, so equal points still give equal bits on both systems.
- **D3, one operation.** A region of cells round the bad face is emptied and filled again from one apex: every boundary face of the region that does not hold the apex is joined to it. The regions are the ring of each edge of the two cells, the two cells, each with its neighbours, both with their neighbours, and all cells round each inner
  vertex of the two. The apex is a vertex of the region's boundary or a new point: the mean of the vertices or the centre of volume, then moved by a pattern search with halved steps to lower the worst angle. This contains the 3-2 flip, edge removal by fans, and moving a vertex. Surface faces always bound a region, so the surface stays.
- **D4, when a change is taken.** Every new cell is positive by the exact predicate; each boundary face of the region is met once and each other face twice; the worst angle over the region's faces falls; and the smallest volume quality does not fall unless it stays above the mesher's own bound `sliver_q`. The best candidate is taken. The worst face
  comes first. Each change lowers the worst angle of its region, so it cannot cycle; at most 20 passes.
- **D5, the second try.** If faces are left, the mesh is built again with one rule more: a point is not inserted when it lies nearer to a vertex of its cavity than the shortest edge of the cell it is to remove. In a Delaunay mesh that never happens. Then D3 again. If faces are still left, the first mesh is returned as it is today.
- **D6, the report.** `TetReport` gets `angle_changes` and `angle_left`, the faces still above the limit.
- **D7, the quality report.** As registered.

**Existing tests that this meets.** Seven of the eight default meshes above the limit, and the six with sweeps, have their cells or hashes recorded in `tetmesh_fold_f306.rs`, `tetmesh_check_f324.rs` and `tet_fold_f306.rs`. They must change if the item is met, and a conflict cannot be avoided in the code without excepting just those inputs. I do not edit them.
With D1 the records can stay as they are: one line, `limit_face_angle: false`, in the options of those tests. The exact text goes to the maintainer; until then those tests fail on the branch, and the branch is held. On Linux the recorded fingerprint of p1 in `w0_default_output_bit_identical` changes too.

G1 therefore reads: the existing tests pass, except the named ones, and those pass with the proposed line in a scratch copy.

**Correction to amendment 1 (2026-12-23, before any product code).** In the trial of the last digit, p1 has 33 of 100 variants above 85 degrees and 51 between 80 and 85, not 38 above: the first number was counted by eye, this one by a script on the same log. The long cylinder is as stated: 25 of 30 above, 1 refused, 4 between.

## Amendment 2 (2026-12-23): after the first run of stage 2 on Windows

First run: L1 met (worst 84.996, p1, unchanged), L3 met (0 of 100, 32 repaired), B1 met, **L4 missed**, W1 stopped in its own set-up. The code was not committed yet. No limit changes.

- **L4, cause.** One variant of the long cylinder came back as a mesh that `to_mesh` refuses. The first try repaired a mesh with 2325 points, some 6e-17 apart. Its faces met the limit by the measure of D2, but not by the solver mesh, whose centres of such cells are rounding only. In the same run the spaced refinement of D5 was
  used five times and always gave a clean mesh: about 415 points, shortest edge 0.11 to 0.13.
- **D5 changed: the order.** The spaced refinement is tried first, the repair of the mesh as it is second. A mesh whose points have run together should not be kept because its angles happen to pass.
- **D1 and D2 changed: who decides.** Whether a mesh is within the limit, before and after, is decided by the solver mesh itself (`to_mesh` accepts it and no face of `compute_metrics` is above 85 degrees). The cosine of D2 only steers the repair. A mesh that `to_mesh` refuses is now also repaired.
- **W1 set-up.** The test took the worst face of the thin box for one between two cells; it is on the patch `wall`. The corrected test reads both kinds: the thin box for a boundary face, and the first member of R whose worst face without the repair is between two cells.

The corrected run is made once, on both systems, with the code committed.

## Amendment 3 (2026-12-23): after the second run on Windows

At commit 02118dc9b. L1 met (worst 84.996), L3 met (0 of 100), W1 met; **L4 missed** again and B1 stopped. No limit changes.

- **L4, cause.** One kind of place resists. Two flat cells lie on one facet of the cylinder and have their common tip on the next facet; the face between them is at 86.221 degrees, in 17 trials of the sweep. Filling one of the fixed regions of D3 from its mean fails, because the mean does not see all faces of the region.
- **D3 extended: the region follows from the point.** For each face of the two cells a point is set off from the face's centre along its normal into the inside, by 1, 1/2 and 1/4 of the face's root mean square edge (a regular cell has its tip at 0.82). The region starts as the two cells and takes in the cell behind each
  face that the point does not see, or sees so flat that the new cell would be below `sliver_q`, as the cavity of a point insertion grows; at most 60 cells. Then the pattern search as before. D4 is unchanged.
- **D5, a fault in the rule.** The spacing rule also stopped refinement by size: the thin box with size 0.035 fell from 1055 to 320 cells. L1 did not see it. A cell too large for the size may have edges longer than its circumradius r, and a point r away is then right. The distance asked for is now the smaller of the shortest edge and r (less one part in 1e9 for rounding). In a Delaunay mesh it still never acts.
- **S2, a new check for that:** over the members of R with a size h, the largest circumradius with the repair is at most 1.5 h, or at most that without the repair if that is larger. Source: check T6 of ADR 0030 (1.5 h). Kind: code verification.
- **B1's test** asked for `angle_changes > 0` in each repaired member. A spaced refinement can meet the limit alone. It now asks that the mesh differs.
- **Held-out sweeps H3 and H4.** The design has now been changed with the 100 variants of L4 in view. L3 and L4 are therefore repeated with another start of the generator (0x1405), 100 variants each, limit 0 above 85 degrees or without a mesh. They are run once per system, after everything else, and the code is not changed after them.

## Amendment 4 (2026-12-23): S2 made stronger

An additional mutation, M4, brings back the spacing fault of amendment 3 (the distance is the shortest edge alone). S2 did not catch it: in the thin box the largest circumradius belongs to flat cells at the surface, with and without the fault. S2 now asks for the second clause of check T6 of ADR 0030 too: the
number of cells is between 0.3 and 3 times the enclosed volume over the volume of a regular cell of edge h. For the thin box that is 594 to 5940; the fault gives 320.

## Addendum 1 (2026-12-23): results

Final code: 02118dc9b with the changes of amendments 3 and 4 (tip of the code 1170b1408). Windows locally, release; Linux hosted run 51307593821 on `ubuntu-24.04`. Limits unchanged.

| Row | Measured | Met |
|---|---|---|
| S1 | 54 different meshes without sweeps: 2 between 80 and 85 degrees, 8 above 85; with sweeps 89: 4 and 6 | listed, amendment 1 |
| C1 | first step that parts: the points of `cylinder` and `torus`, last digit of `sin` and `cos`. With the final code Windows on the Linux points gives the Linux digests in every step for all 14 members | yes |
| C2 | 1388 of 41938 Windows values not correctly rounded, so equal bits would change Windows meshes | counted |
| L1 | Windows, R: worst 84.996 (p1, untouched); the four members above the limit now 83.4, 84.1, 79.6, 81.5 | yes |
| L2 | Linux, R: worst 84.877 (cylinder in a box, untouched); p1 86.06 to 82.10; the long cylinder, refused before, 83.4 | yes |
| L3 | Windows 0 of 100 (32 repaired); **Linux 1 of 100, 85.892 degrees** (32 repaired) | **no** |
| L4 | 0 of 100 on both (66 and 69 repaired) | yes |
| H3 | 0 of 100 on both (35 and 28 repaired) | yes |
| H4 | Linux 0 of 100 (60 repaired); **Windows 1 of 100 without a mesh** | **no** |
| S2 | thin box 1055 to 987 cells, nominal 1979; circumradius over h 88 to 10.7; the two others unchanged | yes |
| B1 | 114 different meshes of the existing tests at or below 85 degrees: 0 changed; the 10 of R: equal digest and report | yes |
| V1 | asserted for each mesh of R, L3, L4, H3 and H4 that was made | yes |
| W1 | text equal to the face of the independent loop, for a face on a patch and one between two cells | yes |
| W2 | JSON reports of the 14 members, old and new `quality.rs`: equal | yes |
| G1 | `rcfd-mesh` `--lib` 82, `polydual` 3, `tetmesh` 10, `stl_cylinder_in_box` 2, `tet_check_f324` 3, `w41d` 10, `w42c` 2, `sb_convert` 8, `sb_fan_blade` 3, `w19b` 2, `remesh_f247` 2, `remeshing_tree_f305` 5, `baseline_hashes` 3, `docs_site` 2 pass. 5 tests in 3 files fail, see below; with the proposed line these files pass, 30 tests | as amendment 1 says |

**The two misses.** Their code was not changed, by the rule of amendment 3. Both tests stay, ignored on the system where they miss.

- **L3 on Linux, variant 9.** Two flat cells on a wall, at 85.89 and 85.56 degrees. A way to fill the region at 66.5 degrees exists; D4 refuses it, since the smallest volume quality would fall below `sliver_q`. The mesh is returned with `angle_left` 2.
- **H4 on Windows, variant 58.** The refinement cascade of amendment 1 uses up the point budget, so the first mesh is never made and `tetrahedralize` returns the error it returned before F-1328. In a trial on a scratch copy the spaced refinement made a mesh within the limit for all 100 variants of H4.

**Outside R.** Of the 13 refined meshes of the existing tests above the limit, 12 are repaired. One stays: the box 1 x 0.1 x 0.1 with 10 x 1 x 1 squares and size 0.025, at 89.7 degrees. The mesh is as before.

**Mutations.** M1 (no repair): B1, L1 and L3 fail. M2 (repair always): B1 fails. M3 (first face named): W1 fails. M4 (amendment 4): S2 fails after its change. M1 is committed as `tet_limit_f1328.mutation.patch`.

**Cost.** Best of five on Windows: no clear difference for a mesh within the limit (p1 0.12 and 0.11 s); a repaired one takes two to three times as long (long cylinder 0.34 to 0.69 s).

**Deviations.** W1's inner face is a pair of cells made by hand, not a member of R as amendment 2 says: no member has an inner worst face above the limit. The design was changed twice after runs (amendments 2 and 3); H3 and H4 are the check that was held out from that. The hosted job ran three times, one at a time; the second was of the code before amendment 3.

Decision by the rule: **partial**, since L3 is missed on Linux. The acceptance over the registered set is met on both systems.

Size (agent), actual: partial; 1; 0; 2; 300000

## Open questions for the maintainer

1. **Records of meshes above the limit.** `c6` in `crates/rcfd-mesh/tests/tetmesh_check_f324.rs`, `n1_a10`, `n1_a20` and `n1_b` in `crates/rcfd-mesh/tests/tetmesh_fold_f306.rs`, and `n1s` in `crates/rcfd-io/tests/tet_fold_f306.rs` record meshes that are now repaired. (a) Add one line, `limit_face_angle: false,`, after the line `quality_sweeps,` (in the first two files) and
   `quality_sweeps: 0,` (in the third) of their options. No recorded value changes, and the tests pass so. (b) Record the values again. Recommendation: (a). The branch cannot land before one of them.
2. **The ignore of p1.** In `crates/rcfd-mesh/tests/tetmesh.rs` delete the five lines of `#[cfg_attr(not(windows), ignore = "known miss on Linux, ADR 0143 (ADR 0137): ...")]` above `p1_pipeline_cylinder_in_box`. The test passes on Linux in run 51307593821. Recommendation: yes.
3. **The Linux record of p1.** In `w0_default_output_bit_identical` (`crates/rcfd-io/tests/w41d_tet_quality.rs`), case `p1_in_code`, replace the Linux pair `(1100, 8442970156282097805)` by `(1093, 7854382796483930011)`. The old pair is the mesh at 86.06 degrees. The Windows pair stays. Recommendation: yes.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1405, 2026-12-23, partial: Windows and Linux part at the last digit of sin and cos in the points of cylinder and torus; from equal points the meshes are equal. A refined tet mesh above 85 degrees is now repaired; all 114 surveyed meshes within the limit are unchanged. The worst face over fourteen default meshes is 84.996 on Windows and 84.877 on Linux, where p1 had 86.06 and a long cylinder gave no mesh. check_mesh names the worst face. Two of 800 last-digit variants still miss.

> Gap: Two of 800 last-digit variants miss: one p1 on Linux keeps a face at 85.89 degrees, because the repair refuses a filling of low volume quality; one long cylinder on Windows gives no mesh, because the refinement runs out of points before the repair. Five existing tests record meshes above the limit and need one option line each file (question 1).

> Follow-up: The tet mesher repairs where the refinement runs away. Deps: F-1328. Acceptance: when the first refinement ends without a mesh, the spaced one is tried; when no filling keeps the volume quality, one with positive cells that meets the limit is taken; no surveyed mesh within the limit changes; the two known misses of ADR 1405 pass, and a new held-out sweep of 100 variants each of p1 and the long cylinder has none above 85 degrees or without a mesh on Windows and Linux.

## Amendment 5 (2026-12-23): the repair is opt-in

The lead's word on addendum 1: a repair that is on by default changes meshes that users get today above 85 degrees, and five recorded ones. That is a change of a default, which the maintainer decides. Written before the code of this amendment. Earlier limits stay; the checks of addendum 1 now hold with the option on.

- **D8, the library.** `TetOptions::limit_face_angle` is `false` by default. Then no step of the repair runs, not even the look at the angles, and every mesh keeps its bits.
- **D9, the case key.** `[dynamic_mesh.remeshing] limit_face_angle`, a boolean, default `false`, in the one table of the case tree that uses the mesher. It is left out of the hash and of the written text at its default.
- **D10, the message.** `check_mesh` goes on naming the worst face. The library cannot know a case, so the interfaces that hold one (`rcfd run`, `rcfd check`, `rcfd check-mesh` on a case, the service's `mesh.check`, chains, studies, design runs) add to that error, when the case uses the mesher with the key off:
  `dynamic_mesh.remeshing.limit_face_angle = true repairs such faces`. The rule set of `setup_rules.json` is not touched: a test pins its 21 rules.
- **The switch to on by default** is not made. It becomes a set of patches outside the branch, with the list of meshes that change.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K1 | the case K (`box_3d` 1 x 0.1 x 0.1, 20 x 2 x 2, `h0` 0.025) without the key, and with `false`: mesh hash equal to the library mesh with default options; case hash equal in both forms | equal | the lead's message, D8, D9 | equal | 1 | unchanged default output |
| K2 | K with `true`: worst face; case hash differs | 85 degrees; differs | acceptance | 84.1 | 1.01 | solution verification |
| K3 | K without the key: the error names the worst face and the key; with `true`, and for a case without the table, no text has the key | as stated | the lead's message | as stated | 1 | code verification |
| K4 | R with default options against `limit_face_angle: false`: digests; the existing mesher tests, unedited | equal; pass | the lead's message | equal | 1 | unchanged default output |

Mutation M5: the case key is not handed to the mesher; K2 must fail. It is committed beside the new test file of the case key.

## Addendum 2 (2026-12-23): the repair is opt-in

Release, Windows, on the merge with the lead branch at 84d148ea8.

| Id | Result | Met |
|---|---|---|
| K1 | mesh hash equal to the library's default without the key and with `false`; one case hash; the key is not written | yes |
| K2 | worst face 87.737 to 84.078 degrees; the case hashes differ | yes |
| K3 | the error names face 6710, its cell, patch and centre, then the key; no key with `true` or without the table; `rcfd check-mesh` and `rcfd run` show the same text | yes |
| K4 | digests of R equal; every existing mesher test passes unedited | yes |

M5 (the key not handed to the mesher): K2 and K3 fail. Committed as `tet_limit_key_f1328.mutation.patch`. The Studio inventory gained one row, `case:dynamic_mesh.remeshing.limit_face_angle`, and its counts; no other row changed. In `study.rs` and `dynmesh.rs` the code was placed so that the mutation patches of F-1329 and F-305 still apply.

### The switch to on by default: patches outside the branch, not applied

In this order. They change a default and existing tests, so the maintainer decides.

| Patch | What | Alone |
|---|---|---|
| `01-option-lines.patch` | `limit_face_angle: false,` in the options of `tetmesh_check_f324.rs`, `tetmesh_fold_f306.rs` (`rcfd-mesh`) and `tet_fold_f306.rs` (`rcfd-io`); no recorded value changes | needed only with the switch; could go in alone without effect |
| `02-switch-the-default.patch` | the default of `TetOptions` and of the case key; the docs; K1 to K4 turned round | the switch; needs 01 |
| `03-p1-runs-on-linux.patch` | removes the Linux ignore of `p1_pipeline_cylinder_in_box` | no: without 02 p1 fails on Linux at 86.06 degrees |
| `04-linux-pair-of-p1.patch` | the Linux pair of `p1_in_code` in `w41d_tet_quality.rs` | no: without 02 the old pair is right, with 02 it is wrong |

So 02, 03 and 04 belong in one commit. No row of a schema golden, of the inventory or of `baseline_hashes` changes. The case hash of a case without the key stays the same although its mesh changes when it was above the limit; a case with `false` gets a new hash.

With all four applied on Windows, the same tests pass (`rcfd-mesh`, `rcfd-io`, `rcfd-fem` and `rcfd-api` as above, `baseline_hashes` unedited) and clippy is clean. On Linux, 03 and 04 rest on run 51307593821 of the code of addendum 1, where the repair was on.

**Meshes that change with the switch.** No shipped case. Of the meshes in the existing tests (Windows, worst angle in degrees and cells):

| Mesh | Size | Sweeps | Before | After |
|---|---|---|---|---|
| box 10 x 1 x 1 | 0.035 | 0 | 88.23, 1055 | 84.12, 987 |
| box 20 x 2 x 2 | 0.025 | 0 | 87.39, 3095 | 84.65, 3029 |
| box 20 x 2 x 2 | 0.025 | 3 | 87.74, 3381 | 84.08, 3135 |
| the box of `n1_b` | 0.05 | 0 | 88.11, 3915 | 84.64, 3872 |
| F12, plate | 0.035 | 0 | 89.90, 11292 | 84.97, 10920 |
| F5, box 10 x 1 x 1 | 0.0333 | 0 | 89.72, 1156 | 84.81, 1075 |
| the STL surface of `n1s` | default | 0 | 88.26, 6866 | 77.64, 6856 |
| F13, plate | 0.035 | 3 | 89.73, 13383 | 82.54, 11710 |
| F2, box 10 x 1 x 1 | 0.025 | 1 | 88.51, 3486 | 84.83, 3088 |
| F3, box 10 x 1 x 1 | 0.025 | 2 | 86.90, 3941 | 84.23, 3367 |
| F4, box 10 x 1 x 1 | 0.025 | 3 | 85.50, 4485 | 84.68, 3645 |
| F9, box 10 x 1 x 1 | 0.035 | 1 | 87.03, 1125 | 80.62, 1028 |
| p1 on Linux | default | 0 | 86.06, 1100 | 82.10, 1093 |

The members of R above the limit change as addendum 1 says. Not repaired, so unchanged: F1 (89.70 degrees) and the fan blade of `sb_fan_blade` (89.76, made without `refine`). Tests that record one of these meshes: `c6`, `n1_a10`, `n1_a20`, `n1_b`, `n1s`, and `w0` on Linux.

**Cost of the switch** (best of five, Windows, seconds, off and on). Within the limit there is no clear difference: p1 0.119 and 0.111, torus 0.761 and 0.793, sphere 0.107 and 0.125. Repaired: long cylinder 0.338 and 0.688, thin box 0.026 and 0.077, p1 at a hundredth of the size 0.042 and 0.087, sphere in a box 0.016 and 0.038.

The decision stays **partial**: L3 is missed on Linux with the option on, and by default a mesh can still be above the limit.

Size (agent), actual, with this addendum: partial; 1; 0; 2; 420000

## Open questions for the maintainer, replacing those of addendum 1

1. **On by default?** (a) Apply the four patches in their order. (b) Keep the repair opt-in. Recommendation: (a); it changes only meshes that `check_mesh` rejects. Until then p1 stays ignored on Linux.

### For the lead: roadmap entries, replacing those of addendum 1

> Status: partial.

> Note: ADR 1405, 2026-12-23, partial: Windows and Linux part at the last digit of sin and cos in the points of cylinder and torus; from equal points the meshes are equal. A refined tet mesh above 85 degrees can be repaired, opt-in: TetOptions::limit_face_angle, or limit_face_angle = true in [dynamic_mesh.remeshing] of a case; by default every mesh keeps its bits. With it the worst face over fourteen default meshes is 84.996 on Windows and 84.877 on Linux, where p1 had 86.06 and a long cylinder gave no mesh; two of 800 last-digit variants still miss. check_mesh names the worst face, and for a case the key.

> Gap: The repair is off by default, so a default mesh can still be above 85 degrees and p1 stays ignored on Linux; four patches for the switch wait for the maintainer (ADR 1405 addendum 2). With the repair, two of 800 last-digit variants miss: one p1 on Linux keeps a face at 85.89 degrees; one long cylinder on Windows gives no mesh.

> Follow-up: The tet mesher repairs where the refinement runs away. Deps: F-1328. Acceptance: when the first refinement ends without a mesh, the spaced one is tried; when no filling keeps the volume quality, one with positive cells that meets the limit is taken; no surveyed mesh within the limit changes; the two known misses of ADR 1405 pass, and a new held-out sweep of 100 variants each of p1 and the long cylinder has none above 85 degrees or without a mesh on Windows and Linux.

## Addendum 3 (2026-12-23): the switch to on by default

The coordinator relayed the approval: the maintainer's answer of 2026-12-23, item 39, "mesh repair is also approved". Branch `f1328-switch` on 3dd52149d: patch 01 as one commit, 02 to 04 as the second, as listed in addendum 2 and without a change. Then this record, the proposal and three sentences on [the page on meshing](../meshing.md).

**Old results.** A case without the key keeps its hash although its mesh can change. Could an old result pass for a current one? Found by reading; the repair starts only when a face is above 85 degrees, and that is what `check_mesh` rejects, so every mesh that changes was a rejected one.

| Stored thing | What happens |
|---|---|
| rows of `rcfd study` | the point fails on such a mesh with exit code 4, and `--resume` takes only rows with status `ok`: run again |
| runs of a project | the check before the start fails; a study adopts no failed run |
| restart files | they hold the hash of the mesh and are refused on another, unless they are interpolated |
| failed evaluations of a design study | the record of the failure stays, though the point might work now; no wrong number |
| results of a session of the service, MCP or Python | **exposed**: a session warns but does not refuse a rejected mesh, so such a result can exist; its files hold the hash of its mesh, the case hash does not tell |

The counter `NUMERIC_DEFAULTS` ([ADR 1386](1386-f738-registration-corrected-component-diagonal-as-the-default.md) D4) would add no protection for the first two rows, which are safe without it, and does not reach the last two. Raising it changes the records of `continue_f287::r1c` and `design_journal_f274::b`, existing tests. So it stays 0.

**Checked** (Windows, release, on the two commits): the mesher tests of `rcfd-mesh`, `rcfd-io` and `rcfd-fem` named in addendum 1, K1 to K4, `baseline_hashes`, `case_hashes_w48u`, the remeshing tests of F-305 and F-1233, `rcfd-api --lib` and `docs_site` pass; clippy is clean.

The Linux side of 03 and 04 rests on run 51307593821 until the next hosted Linux gate.

Open question 1 of addendum 2 is answered: (a). The decision stays **partial**, by L3 on Linux and H4 on Windows; F-1342 takes them up.

### For the lead: roadmap entries, replacing those of addendum 2

> Status: partial.

> Note: ADR 1405, 2026-12-23, partial: Windows and Linux part at the last digit of sin and cos in the points of cylinder and torus; from equal points the meshes are equal. A refined tet mesh above 85 degrees is now repaired by default (the maintainer's answer of 2026-12-23, item 39); limit_face_angle = false, in TetOptions or in [dynamic_mesh.remeshing] of a case, gives the old mesh, and a mesh within the limit keeps its bits. The worst face over fourteen default meshes is 84.996 on Windows and 84.877 on Linux, where p1 had 86.06 and a long cylinder gave no mesh; p1 is no longer ignored there. Two of 800 last-digit variants still miss. check_mesh names the worst face, and for a case the key.

> Gap: Two of 800 last-digit variants miss (F-1342): one p1 on Linux keeps a face at 85.89 degrees, because the repair refuses a filling of low volume quality; one long cylinder on Windows gives no mesh, because the refinement runs out of points before the repair.

The follow-up is entered as F-1342.

## Addendum 4 (2026-12-24): the two misses of addendum 1 are closed

The two misses of addendum 1, L3 on Linux (variant 9) and H4 on Windows (variant 58), are closed by F-1342, [ADR 1444](1444-f1342-registration-the-tet-mesher-repairs-where-the-refinement-runs-away.md). This stands here and not as a line in addendum 1, because an ADR is only added to.

The coordinator decided that the two ignores in `crates/rcfd-mesh/tests/tet_limit_f1328.rs` go, since the file was never on origin/main. Limits, bodies and names are unchanged; ADR 1444 (N3) and the ignore text of `l3_first_form_points_moved_one_by_one` name the tests. The whole file at d2f5da9f2, release: 9 passed, 0 failed on Windows and on Linux
(Ubuntu under WSL 2, glibc 2.35, not `ubuntu-24.04`); the two records that print or keep a first form stay ignored.

L3 was the only missed row of the decision rule above, which asks for C1, L1 to L3, B1, V1, W1, W2 and G1. L4, H3 and H4, added by the amendments, are met too. Decision by the registered rule: F-1328 **done**.

### For the lead: roadmap entries, replacing those of addendum 3

> status: done

> ADR 1405, 2026-12-24, done: Windows and Linux part at the last digit of sin and cos in the points of cylinder and torus; from equal points the meshes are equal. A refined tet mesh above 85 degrees is now repaired by default (the maintainer's answer of 2026-12-23, item 39); limit_face_angle = false, in TetOptions or in [dynamic_mesh.remeshing] of a case, gives the old mesh, and a mesh within the limit keeps its bits. The worst face over fourteen default meshes is 84.996 on Windows and 84.877 on Linux, where p1 had 86.06 and a long cylinder gave no mesh; p1 is no longer ignored there. The two of 800 last-digit variants that missed are closed by F-1342 (ADR 1444, 2026-12-24): none is above 85 degrees or without a mesh on Windows or Linux. check_mesh names the worst face, and for a case the key.
