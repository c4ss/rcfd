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
