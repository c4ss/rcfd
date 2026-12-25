# ADR 1468: F-1377 registration: the STL surface that gives no tet mesh on Linux

Status: **REGISTERED 2026-12-24, written before any code of F-1377 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1377-stl-no-mesh-on-linux.md` ([the brief](briefs/f1377-stl-no-mesh-on-linux.md)) under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1377-stl-no-mesh-on-linux` at a4e7038bb ("the base"). Scratch folder `E:/projects/cfd/w49i-work/f1377-scratch`.

Size (agent): done; 1; 0; 1; 220000

## Acceptance, by clause

- **a** the cause is found and shown by a test that switches it alone;
- **b** the input gives a valid mesh on Windows and Linux, worst face within the present limit;
- **c** also under at least 100 last-digit changes of other C libraries per system;
- **d** and for at least two held-out inputs of the same family;
- **e** every input that gives a mesh today keeps its bits on Windows and its recorded value on Linux (`tetmesh_linux_f325`, `tet_linux_f325`).

## What is known

**The input K.** A cylinder (radius 0.5, 16 points round, 4 rows) as a hole in a box, written as an ASCII STL, read back, welded bit for bit and remeshed by curvature with `(theta, h_min, h_max) = (0.25, 0.05, 0.5)`. [ADR 1458](1458-f325-registration-linux-fingerprints-of-the-f306-inputs.md): on Linux "Steiner point budget exhausted during boundary recovery or refinement", with `limit_face_angle` on and off.

**What the text of the error says.** It comes from `split_surface_edge` alone. The refinement that ran away in [ADR 1444](1444-f1342-registration-the-tet-mesher-repairs-where-the-refinement-runs-away.md) has another text, from the insertion of inner points. `split_surface_edge` is called by `recover`, by `split_flat_boundary`, and by the refinement if `split_boundary` is on, which it is not here.
So the points are used up on the surface. If that happens in `recover` before any refinement, the spaced refinement of ADR 1444 repeats it step by step, which would explain why it does not help.

**Candidates, by reading.** (1) `recover` splits each missing edge at its midpoint. The method ends only if the surface does not cross or touch itself. Where two surface triangles overlap, or cross by a last digit, each split makes new missing edges without end. (2) Two surface triangles at a very small angle, or a needle, ask for many splits; the budget is 100 times the points plus 10000.
(3) `split_flat_boundary`, 20 rounds, each followed by `recover`. (4) Edges `improve` has flipped away, which `recover` then splits. The remesher may also have made a bad surface: on Windows the member (0.12, 0.025, 0.25) of the family has two degenerate triangles.

## Two stages

**Stage 1** finds the cause with the unchanged product, in scratch copies with prints: where the points go, in which call, at which place, and what the surface looks like there; whether the Linux points give the same end on Windows. Then an amendment fixes the design, committed before any product code. **Stage 2** is the code and its checks. The limits of both stages are here.

The design keeps clause e by construction where it can: the new path starts only where today's mesher returns an error, or the amendment says why not. If the cause is a surface that crosses itself, which has no inside, the repair belongs in the remesher, or the error must name the place; the amendment decides.

## Checks

"Valid" is V of ADR 0228 (cells positive by the exact predicate, volume to 1e-12 of the enclosed one, `to_mesh` accepts it). The limit of the worst face is 85 degrees, `Thresholds::non_orthogonality_error`. Options are the defaults, `limit_face_angle` on. Windows, and the Ubuntu of this machine under WSL 2 (glibc 2.35), release, rustc 1.99.0. New tests in `crates/rcfd-io/tests/stl_no_mesh_f1377.rs`.

**The sweeps.** As in ADR 1405, amendment 1: x and y of the points of the cylinder moved by -1, 0 or +1 last digit, equal numbers together, before the STL is written. **P** (seed 0x1377, 100 variants of K) may be looked at while the code is written. **Held out**, run once per system after the code is final, which is not changed after them: **Q**, 100 variants of K with seed 0x1468;
**G1** (0.3, 0.06, 0.6), **G2** (0.22, 0.045, 0.45) and **G3** (0.18, 0.035, 0.35), each as it is and with 20 variants, seed 0x1468. None of G1 to G3 is in the F-306 sweep and none has been run.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | a | the call, the place and the state of the surface where the points run out | named | acceptance | named | none (reported) | code verification |
| A1 | a | a test that changes only the cause: with it the base's error, without it a mesh, everything else equal | as stated, on both systems | acceptance | as stated | exact | code verification |
| K1 | b | K on each system, and K from the points of the other system | valid; at most 85 degrees | acceptance | 84 | 1.01 | solution verification |
| P1 | c | P on each system: variants without a valid mesh or above 85 degrees | 0 of 100 | acceptance | 0 | 1 | solution verification |
| Q1 | c | Q, held out, on each system | 0 of 100 | acceptance | 0 | 1 | solution verification |
| G | d | G1 to G3, held out, on each system | 0 of 63 | acceptance | 0 | 1 | solution verification |
| B1 | e | Windows, base against head: every mesh of the test files that call the mesher, as called and with the repair forced on, and of P: inputs that gave a mesh and changed | 0 | acceptance | 0 | 1 | unchanged default output |
| B2 | e | the same on Linux for the files of `rcfd-mesh` and `rcfd-io` | 0 | acceptance | 0 | 1 | unchanged default output |
| B3 | e | `tetmesh_linux_f325`, `tet_linux_f325`, unedited, on both systems | pass; but see below | acceptance | pass | exact | unchanged default output |
| N1 | b | surfaces that must be refused (open, crossing itself): an error, not a mesh | an error | `t8_located_errors` | error | exact | code verification |
| T1 | - | time of the refused surfaces and of K, base and head | reported | - | - | none (reported) | solution verification |
| R1 | - | existing mesher tests of `rcfd-mesh`, `-io`, `-fem`, `-fv`, `-api`, `baseline_hashes`, `docs_site`, clippy, fmt | pass | rule 7 | pass | exact | unchanged default output |
| R2 | - | `git apply --check` of every tracked `*.mutation.patch` | all apply | the lead's message | all | exact | code verification |

**B3 and the record of the error.** `tet_linux_f325.rs` records the error text of K on Linux with `limit_face_angle` off. K gives no mesh there today, so clause e does not protect that line. If the design gives K a mesh with the repair off too, the line has to change; I do not edit it, and give the lead file, line, old and new text.

**Mutations.** At least two, named in the amendment; one is the fix switched off, which K1 must catch. One is committed.

## Decision rule

Done when every row with a limit is met. Partial when one is missed, or when the cause is found and only some of the inputs get a mesh.

## Not covered

Rotated and scaled copies of the family. STL files from other programs. Hosted runners, macOS, ARM.

## Amendment 1 (2026-12-24): the cause and the design, before any product code

Stage 1 is through. It ran in scratch copies of the base, one of which held a trial of the design below. P has been run on that trial. Q and G1 to G3 have not been run on anything.

**The cause (S1).** `recover`, in the first call, before any refinement. The Linux points give the same end on Windows. The surface is sound: no edge meets a triangle it does not belong to (exact predicates), and the smallest inner angle is 90 degrees. But 13 diagonals between two triangles of one flat cap are not the Delaunay ones in the plane. `recover` keeps such a diagonal and halves it. The halves make thinner triangles, whose edges are missing in turn: 12 missing edges at first, 46081 after 15 rounds, all round (-0.27, -0.40, -0.5).
With the 13 diagonals exchanged, and points, tags and shape as they were, the unchanged mesher misses no edge and gives 3195 cells, valid. The candidates (1), (2) and (4) are out, and so is (3): `split_flat_boundary` was not reached.

**A second cause, found by P.** In 3 of the first 10 variants of the Windows points the remesher leaves a triangle of three rim points in a line on a cap, and the mesher refuses the surface as "degenerate". It is the extreme case of the same thing: a diagonal opposite an angle of 180 degrees.

**A slow runaway.** In variant 10 the halving closes in on one vertex. After several minutes on the base it had not ended.

**Design.**

- **D1** `flat_delaunay(surface)`: exchanges every diagonal of a pair of triangles that have one tag and lie in one plane to rounding, if the angles opposite add up to more than 180 degrees and the exchanged triangles keep the direction of the face. Points, tags and shape stay.
- **D2** The boundary is recovered as today. If that fails, or an edge to be halved is shorter than 1e-6 of the shortest edge of the surface, it is tried again on D1's surface. If that fails too, today's way is gone to its end, so the error stays today's.
- **D3** A surface refused for degenerate triangles alone is meshed from D1's surface if that has none.
- **D4** D2 and D3 act only with `limit_face_angle` on, the default, as the second refinement of ADR 1444 does. With it off the mesher is the one of today. So the records of `tet_fold_f306.rs` (an error on Windows) and `tet_linux_f325.rs` (K's error), both made with it off, stay true, and no existing test moves. The price: with it off, K has no mesh on Linux.

**Clause e under D2.** The fallback starts where today's mesher returns an error, with one exception: an input whose recovery passes below 1e-6 and would still end well would now get another mesh. The base's recoveries were measured. In the 249 of the test files the shortest edge halved to at least 0.30 of the shortest edge of the surface; in the 203 successful ones of P's run to at least 4.5e-4. So 1e-6 is 450 times below the nearest. This is a measurement, not a proof, and B1 and B2 check it.

**Checks added.**

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A2 | a | as A1 for the second cause: a variant with three points in a line, refused as it is, meshed with only the diagonals exchanged | as stated, on both systems | acceptance | as stated | exact | code verification |
| B4 | e | the smallest part of the shortest edge in any recovery of B1's files that succeeds on the base | at least 1e-5, ten times the threshold | D2 | 0.30 | 30000 | solution verification |

A1 and A2 use `limit_face_angle` off, which is today's mesher, and exchange the diagonals in the test itself, so they stay true after the change.

**N1** is a surface of two boxes that cross each other, and an open one.

**Mutations.** M1: D2's second try gets the surface as given; K1 must fail. M2: D3 off; the test of A2's variant at default options must fail. M3: the sign of D1's angle test reversed; K1 must fail. M1 is committed.

## Addendum 1 (2026-12-24): results

Code and tests: 26bcde230. Q and G ran once per system on it, and the code was not changed afterwards.

| Id | Limit | Measured | Met |
|---|---|---|---|
| S1 | named | the first `recover`, a flat cap round (-0.27, -0.40, -0.5); amendment 1 | yes |
| A1 | as stated | 13 diagonals exchanged: from "Steiner point budget exhausted" to a valid mesh, on both systems | yes |
| A2 | as stated | 17 exchanged: from "1 degenerate" to a valid mesh, on both | yes |
| K1 | 85 degrees | Linux points 69.762 (3195 cells), Windows points 69.080 (3499 cells, as before), on both systems | yes |
| P1 | 0 of 100 | Windows 0 (worst 83.839), Linux 0 (79.054) | yes |
| Q1 | 0 of 100 | Windows 0 (82.409), Linux 0 (83.350) | yes |
| G | 0 of 63 | Windows 0 (84.276), Linux 0 (81.680) | yes |
| B1 | 0 changed | as called: 159 inputs, 141 within the limit, 0 changed. Repair forced on: 151 within, 11 of them repaired, 0 changed. P with the points of both systems: 93 of 202 gave a mesh on the base, 0 changed | yes |
| B2 | 0 changed | 155 inputs, 139 within, 0 changed | yes |
| B3 | pass | both unedited, both systems. Their K line, an error with `limit_face_angle` off, stays true | yes |
| B4 | 1e-5 | 0.30 | yes |
| N1 | error | the crossing boxes and the open box give the errors of the base | yes |
| T1 | reported | below | - |
| R1 | pass | the survey's files of five crates, `tet_limit_f1328`, `tet_runaway_f1342`, `tetmesh_linux_f325`, `tet_linux_f325`, `baseline_hashes` 3, `docs_site` 2, clippy, fmt | yes |
| R2 | all | 582 of 582 | yes |

**How common it was.** Of the 202 inputs of P (K and 100 variants, with the points of each system) the base gives no mesh for 109: 85 have three points in a line, 24 run away. Of the 24, 12 ran out of points and 12 were cut off by me at 1e-6, since they would have run for minutes. Now none fails. So K was no odd case of Linux: on Windows too more than half of the last-digit variants gave no mesh.

**T1.** K with Linux points: 19.6 s to the error before, 10.8 s to the mesh now, nearly all of it the runaway before the second try. A few variants took 20 to 40 s. The crossing boxes at default options: 1.5 s before, 3.3 s now.

**The new tests on the code of the base.** A1 and N1 pass, A2 fails in its last line and K1 with the Linux points.

**Mutations.** M1 (committed): K1 fails. M2: A2 fails. M3: K1 and A2 fail.

**Deviations.** B1's comparison of P used the base with the cut-off named above. A trial of the design ran P in a scratch copy before amendment 1, as that says. The survey copies hold a print-only wrapper round `tetrahedralize`. Existing tests, goldens and patches edited: none.

**Not proven.** That no input exists whose recovery passes below 1e-6 of the shortest edge and would still end well; it would now get another mesh. That every sound surface is recovered: a runaway on a face that is curved, or flat only to more than rounding (a scaled or rotated STL in single precision, for example), is not helped, and there the error stays. Newer glibc, macOS, ARM. The remesher still leaves triangles with three points in a line; only the mesher now copes with them.

Size (actual): done; 1; 0; 1; 230000

Decision by the registered rule: F-1377 **done**.

## Open questions for the maintainer

1. **With `limit_face_angle` off.** (a) Leave it as the old mesher, so K has no mesh on Linux there. (b) Give the second try there too. That changes two recorded errors: `crates/rcfd-io/tests/tet_fold_f306.rs`, the entry (0.12, 0.025, 0.25), and `crates/rcfd-io/tests/tet_linux_f325.rs`, the entry (0.25, 0.05, 0.5). Recommendation: (a).
2. **The remesher.** By reading, not by a test: its edge flip has no check against a triangle of three points in a line, as its collapse has. (a) A new item to refuse it there; it would change remeshed surfaces that hold one. (b) Leave it. Recommendation: (a), since other users of a remeshed surface do not have the mesher's second try.

### For the lead: roadmap entries

> status: done

> ADR 1468, 2026-12-24, done: the tet mesher halved diagonals of flat faces that are not the Delaunay ones without end, and refused faces with three points in a line. Such a surface is now meshed with the Delaunay diagonals of its flat faces, by default; with limit_face_angle off both stay errors. The STL (0.25, 0.05, 0.5) gives a mesh with the points of Windows and Linux (worst face 69.8 degrees). Held out, 100 last-digit variants of it and 63 of three other sizes all give a valid mesh on both systems (worst 84.3 degrees). Before, 109 of 202 variants gave none. No surveyed input that gave a mesh changes.
