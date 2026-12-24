# ADR 1477: F-1383 registration: the surface remesher leaves no triangle of three points in a line

Status: **REGISTERED 2026-12-24, written before any code of F-1383 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1383-remesh-collinear.md` ([the brief](briefs/f1383-remesh-collinear.md)) under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1383-remesh-collinear` at 4d2d2e795 ("the base"). Scratch folder `E:/projects/cfd/w49i-work/f1383-scratch`.

Size (agent): done; 0; 0; 1; 160000

## Acceptance, by clause

- **a** the step that makes such a triangle is shown by a test that switches it alone;
- **b** none of the 202 variants of [ADR 1468](1468-f1377-registration-the-stl-surface-that-gives-no-mesh-on-linux.md) and of at least two held-out families leaves one;
- **c** a surface that holds none today keeps its bits, surveyed over all shipped and tested remeshed surfaces on Windows and Linux;
- **d** surfaces that hold one today and are still meshed are counted. If one belongs to a shipped case or a recorded value, the check is an opt-in and its default a question to the maintainer, with the list; if none does, it may be the default.

## What is known

"In a line" is `Diagnostics::degenerate_tris` with the default options: an area below 1e-12 of the longest edge squared. ADR 1468 found such triangles in 85 of the 202 variants: the corner of a rim, the middle of the chord beside it and the next corner, on a flat cap.
By reading, not by a test: the flip compares unit normals, and the unit normal of a triangle whose area is rounding points either way, so half of such flips pass. The collapse has a check of the area.

**Users.** `surface_remesh::remesh` is called by tests only, not by a program, a case or a script of the repository (searched). It is a public function of the library.

**A recorded value that holds one.** `tet_fold_f306.rs` records "surface has 2 degenerate" for (0.12, 0.025, 0.25) on Windows, and `tet_linux_f325.rs` reads that record. By clause d this points to an opt-in. The survey counts.

## Design

- **D1** The flip refuses to make a triangle in a line, by the measure above.
- **D2** `RemeshOptions` gets a switch. With it on, `remesh` runs as today; only if the result holds a triangle in a line, it runs again from the input with D1. So a surface that holds none keeps its bits by construction, also with the switch on, though a flip on the way to it may have made one that went away again.
- **D3** The default follows clause d. If the switch is off by default, nothing changes for anybody.

If the test of clause a shows another step, an amendment changes D1 before the code.

## Checks

New tests in `crates/rcfd-mesh/tests/remesh_collinear_f1383.rs`, with the surfaces of ADR 1468 built without the STL text, whose numbers are written so that they read back bit for bit. Windows, and the Ubuntu of this machine under WSL 2 (glibc 2.35), release, rustc 1.99.0. **P**, the 202 variants (the points of both systems, seed 0x1377), may be looked at while the code is written. **Held out**, run once per system after the code is final: **H1** (0.28, 0.055, 0.55) and **H2** (0.17, 0.032, 0.32), the cylinder of ADR 1468; **H3** a cylinder of radius 0.4 with 24 points round at (0.25, 0.05, 0.5); each as it is and with 40 variants, seed 0x1477. None has been run.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | a | every operation (split, collapse, flip, smooth) in P that makes a triangle in a line, counted in a scratch copy | the flip only | acceptance | flip only | exact | code verification |
| A1 | a | a test with the switch, on the smallest input that shows it: off, a triangle in a line; on, none; the input the same | as stated, on both systems | acceptance | as stated | exact | code verification |
| P1 | b | P with the switch on: surfaces with a triangle in a line | 0 of 202 | acceptance | 0 | 1 | solution verification |
| P0 | b | P with it off: the same count as ADR 1468 | 85 of 202 | ADR 1468 | 85 | exact | code verification |
| H | b | H1 to H3, held out, switch on | 0 of 123 on each system | acceptance | 0 | 1 | solution verification |
| W1 | b | every surface of P1 and H that ran again: closed, no free, non-manifold, misoriented edge or duplicate, Euler number as the input's, area and volume against the surface with the switch off | 0 defects; 1e-3 relative | `surface_remesh.rs` checks | 0; 1e-4 | 1; 10 | solution verification |
| W2 | b | the surfaces of P1 that ran again give a tet mesh at default options | all | ADR 1468 | all | 1 | solution verification |
| B1 | c | every call of `remesh` in the tests of `rcfd-mesh` and `rcfd-io`, on Windows and Linux: base against head at default, and base against head with the switch forced on; surfaces without a triangle in a line that changed | 0 | acceptance | 0 | 1 | unchanged default output |
| D | d | the surfaces of B1 that hold one, with the test and what it records | listed | acceptance | 1 | none (reported) | solution verification |
| R1 | - | existing tests of `surface_remesh`, the mesher tests of `rcfd-mesh` and `rcfd-io`, `baseline_hashes`, `docs_site`, clippy, fmt | pass | rule 7 | pass | exact | unchanged default output |
| R2 | - | `git apply --check` of every tracked `*.mutation.patch` | all apply | the lead's message | all | exact | code verification |

**Mutations.** M1: D1's check off; A1 must fail (committed). M2: the second run always, not only where the first left such a triangle; a test that a clean surface keeps its bits must fail, or the report says that no surface tells them apart.

## Decision rule

Done when every row with a limit is met, whatever the default. Partial when one is missed.

## Not covered

Slivers above the measure. Surfaces that hold such a triangle in the input. Rotated and scaled copies. Hosted runners, macOS, ARM.

## Amendment 1 (2026-12-24): S1 has run, before any product code

**S1 is missed as registered.** In P the flip made 1099 triangles in a line and the split 1820; the limit was "the flip only". The row asked for the wrong thing: a split halves a triangle, so one that is in a line gives two. In a second count, by the state of the triangle that was split, all 1820 came from one already in a line. The collapse and the smoothing made none. The missed row stays missed, and this one is added; it was measured before it was written, so it is a record, not a test:

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1b | a | operations in P that make a triangle in a line from sound ones | the flip only | S1 | measured: 1099, all by the flip | exact | code verification |

A trial of D1 in the scratch copy: with the check on the flip and nothing else, no operation of P makes one, and 0 of 202 surfaces hold one instead of 85.

**D2 matters.** Of the 117 surfaces of P that hold none, 85 had one on the way. D1 alone would have led those another way and perhaps changed their bits.

**D2, more exactly.** The switch is `RemeshOptions::refuse_collinear`. If the second run still holds a triangle in a line, for example because the input does, the first result is returned.

**A1's input.** The cylinder alone (radius 0.5, 16 points round, 2 rows, the Windows points as bits), sizes of K, 2 iterations.

**M2's test.** The surfaces of P that hold none are equal bit for bit with the switch on and off.

## Addendum 1 (2026-12-24): results

Code and tests: e1cc4ba99. H ran once per system on it, and the code was not changed afterwards.

| Id | Limit | Measured | Met |
|---|---|---|---|
| S1 | the flip only | flip 1099, split 1820 | **no**, amendment 1 |
| S1b | the flip only | all 1820 splits were of a triangle already in a line | yes |
| A1 | as stated | off 1, on 0, on both systems | yes |
| P0 | 85 of 202 | 85, on both | yes |
| P1 | 0 of 202 | 0, on both | yes |
| H | 0 of 123 | 0, on both. With the switch off H1 holds one in 15 of 41 (Windows) and 19 of 41 (Linux), H2 and H3 in none | yes |
| W1 | 0; 1e-3 | 0 defects; area at most 3.8e-5, volume 2.3e-5 | yes |
| W2 | all | all 85 give a tet mesh, on both | yes |
| B1 | 0 changed | Windows: 320 different inputs in 379 calls, 318 clean, 0 changed. Linux: 319, 318 clean, 0 changed. Each at default and with the switch forced on | yes |
| D | listed | below | - |
| R1 | pass | the test files of the survey, `baseline_hashes` 3, `docs_site` 2, clippy, fmt. Of the ignored records the same ones fail on base and head: `r5_volume_known_miss`, `t5_torus_known_miss`, `s2_` (Windows), `s3_`, `l12_known_miss` | yes |
| R2 | all | all, counted in the report | yes |

**D, the surfaces that hold one today.** Two on Windows, the second also on Linux. No shipped case, program or script calls the remesher.

1. (0.12, 0.025, 0.25) of the F-306 sweep, 2 such triangles, Windows. Recorded: `tet_fold_f306.rs`, `n1s_fold_free_stl_candidates_bit_identical`, as the error "surface has 2 degenerate"; `tet_linux_f325.rs`, `l1s_...`, reads that record. `w42c_tet_default_eval.rs`, `s0_smoke_finer_candidates`, prints it. With `limit_face_angle` on the mesher of ADR 1468 meshes it.
2. The variant of A2 in `stl_no_mesh_f1377.rs`, which asserts "surface has 1 degenerate", on both systems.

With the switch forced on exactly those three tests fail (on Linux only the last). So by clause d it is an opt-in, off by default, and nothing changes for anybody who does not ask.

**What the held-out families reach.** Only H1 puts clause b to the test. H2 and H3 have no such triangle with the switch off either, so they show only that clean surfaces stay as they are.

**Mutations.** M1 (committed): A1 and P1 fail. M2: P1 fails, a clean surface changes.

**Deviations.** Amendment 1. A first run of P1 together with W2 was cut off by my own time limit before a result; the test was then split in two. The survey did not run the long ignored tests `c1_`, `l3_first` and those of `stl_no_mesh_f1377.rs`; the surfaces of the last are of the family of P. Existing tests, goldens and patches edited: none.

**Not proven.** That a second run never leaves one: then the first result comes back, silently, and the caller sees it only with `diagnose`. It did not happen in the 100 (Windows) and 104 (Linux) second runs of P and H. Slivers just above the measure. Input surfaces that hold one. Flat faces that are flat only to more than rounding. Newer glibc, macOS, ARM.

Size (actual): done; 1; 0; 1; 170000

Decision by the registered rule: **partial**, for the row S1 alone, which asked the wrong question. The clauses a to d of the acceptance are all met, S1b included.

## Open questions for the maintainer

1. **The default of `refuse_collinear`.** (a) Off, as now. (b) On; that needs new values in the three tests listed under D. Recommendation: (a) for now. The mesher copes with such surfaces by default since ADR 1468, no program calls the remesher, and the recorded error of `tet_fold_f306.rs` is still of use as a test of the mesher.

### For the lead: roadmap entries

> status: partial

> ADR 1477, 2026-12-24, partial: only the edge flip of the surface remesher makes a triangle of three points in a line. RemeshOptions::refuse_collinear, off by default, remeshes such a surface again without those flips: 0 instead of 85 of the 202 surfaces of ADR 1468 hold one, and 0 of 123 held-out ones, on Windows and Linux; all 85 give a tet mesh. None of 318 clean surfaces in the tests changes. Off by default because two tested surfaces that hold one are in recorded values; no shipped case calls the remesher.

> gap: One registered row was missed: it said that only the flip makes such triangles, but a split of one already there gives two. A second count shows that the flip alone makes them from sound triangles. The acceptance itself is met; whether the item counts as done is for the lead. The default stays off until the maintainer decides.
