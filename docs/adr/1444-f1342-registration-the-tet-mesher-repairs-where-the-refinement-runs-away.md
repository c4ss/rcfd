# ADR 1444: F-1342 registration: the tet mesher repairs where the refinement runs away

Status: **REGISTERED 2026-12-23, written before any code of F-1342 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1342-tet-refinement-runaway.md` ([the brief](briefs/f1342-tet-refinement-runaway.md)) under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1342-tet-refinement-runaway` at e32678afe. Scratch folder `E:/projects/cfd/w49i-work/f1342-scratch`.

Size (agent): done; 0; 0; 0; 165000

## Acceptance, by clause

- **a** when the first refinement ends without a mesh, the spaced one is tried;
- **b** when no filling keeps the volume quality, one with positive cells that meets the limit is taken;
- **c** no surveyed mesh within the limit changes;
- **d** the two known misses of [ADR 1405](1405-f1328-registration-the-default-tet-mesh-keeps-its-quality-limit.md) pass;
- **e** a new held-out sweep of 100 variants each of p1 and the long cylinder has none above 85 degrees or without a mesh on Windows and Linux.

## What is known

All from ADR 1405, addendum 1. The repair has been on by default since the maintainer's answer of 2026-12-23, item 39.

- **H4 on Windows, variant 58.** The first refinement uses up its budget of points, and `tetrahedralize` returns that error before the repair is reached. In a trial there the spaced refinement gave a mesh within the limit for all 100 variants of H4.
- **L3 on Linux, variant 9.** Two flat cells on a wall at 85.89 and 85.56 degrees. A filling at 66.5 degrees exists, but its smallest volume quality is below `sliver_q`, so D4 of that ADR refuses it.
- Equal points give equal meshes on both systems. So each miss can be reproduced on either system from the points of the other.

## Design

- **D1, clause a.** If the first refinement gives an error and the repair is on, the spaced refinement is made and repaired. A mesh the solver mesh accepts is returned; if a face stays above the limit, `angle_left` counts it, as for any other mesh. If this fails too, the first error is returned. With `limit_face_angle` or `refine` off the error is returned as today.
- **D2, clause b.** The two tries of today (spaced, then the mesh as it is) stay first and unchanged. Only if both leave a face above the limit are both continued, in the same order, with this addition: for a face that no filling improves under the bound `sliver_q`, the bound is lowered to 1/2, 1/4, 1/8 and 1/16 of it and then to 0, and the first bound
  with a filling whose worst face is within the limit decides. So the volume quality given up is the least, to a factor of two. The exact predicate still asks for positive cells.
- **D3, clause c by construction.** A mesh within the limit after the first refinement returns before any of this, and one that is repaired today returns before D2 acts. Only a mesh with `angle_left` above 0, or none, can change.
- Only `+ - * / sqrt` are used, so equal points still give equal bits.

## Checks

New tests in `crates/rcfd-mesh/tests/tet_runaway_f1342.rs`. Linux is the Ubuntu of this machine (WSL 2, glibc 2.35, rustc 1.99.0), so nothing is pushed; the hosted runs of ADR 1405 had `ubuntu-24.04`. Release profile.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| N1 | b, d | L3's variant 9 from the Linux points, written in the test as bits, on both systems | at most 85 degrees | acceptance; `Thresholds::non_orthogonality_error` | 84 | 1.01 | solution verification |
| N2 | a, d | H4's variant 58 from the Windows points, in the same way: the error without the repair, a mesh with it | error; at most 85 degrees | the same | 84 | 1.01 | solution verification |
| N3 | d | the two existing tests `l3_..._linux_known_miss` on Linux and `h4_..._windows_known_miss` on Windows, unedited, with `--include-ignored` | pass | acceptance | pass | 1 | solution verification |
| H5 | e | held-out sweep of p1, generator start 0x1342, 100 variants, each system | 0 above 85 degrees or without a mesh | acceptance | 0 | 1 | solution verification |
| H6 | e | the same for the long cylinder | 0 | acceptance | 0 | 1 | solution verification |
| V1 | - | every mesh of N1, N2, H5, H6: cells not positive; volume and area difference | 0; 1e-10; 1e-10 | ADR 1405, V1 | 0; 1e-14; 1e-14 | 1e4 | code verification |
| B1 | c | the survey of ADR 1405 (S1) at the base and at the head: every test file that calls the mesher, a digest per mesh. Meshes that changed although they were within the limit | 0 | acceptance | 0 | 1 | unchanged default output |
| B2 | c | the same survey: meshes that changed although `angle_left` was 0, repaired ones included | 0 | D3 | 0 | 1 | unchanged default output |
| X1 | - | digests of N1 and N2 on Windows and Linux | equal | ADR 1405, C1 | equal | 1 | code verification |
| G1 | - | the other tests of `tet_limit_f1328.rs`, unedited, on both systems; on Windows `--lib` of `rcfd-mesh`, the test files of the survey, `baseline_hashes`, `docs_site` | pass | rule 7 | pass | 1 | unchanged default output |
| P1 | - | `git apply --check` of every tracked `*.mutation.patch` | all apply | the lead's message | all | 1 | code verification |
| E1 | - | what changes in the survey, and the smallest volume quality of N1 before and after | reported | D2 | - | none (reported) | solution verification |

**H5 and H6 are held out.** They are run once per system, after everything else, and the code is not changed after them. While the code is written only the known sweeps (L3, L4, H3, H4) are looked at. A variant that fails is recorded with the limit intact.

## Mutations

M1: the first error is returned at once (N2 must fail). M2: the bound is never lowered (N1 must fail), committed as `tet_runaway_f1342.mutation.patch`. M3: the lowered bound is used from the first try on (B2, or a test on R, must fail).

## Decision rule

Done when every row with a limit is met. Partial when one is missed.

## Not covered

Meshes made with `refine` off. The input surfaces that fail before refinement. Other shapes than p1, the long cylinder, the set R and the surveyed ones. macOS and ARM. The first form of L3, whose points move one by one, stays a record.

## Amendment 1 (2026-12-24): B2 has no repaired mesh in it; one more check

Written after the survey, N1 to N3, X1 and the mutations, and before the run of B3. H5 and H6 have not been run.

The survey shows 0 changed meshes, but none of its meshes is repaired: the tests that record a mesh above the limit switch the repair off since ADR 1405, addendum 3. So B2 says nothing about repaired meshes, and M3 was not caught by it or by a test on R. The limits stay. Added:

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B3 | c | the same comparison of base and head over (i) the survey's test files of `rcfd-mesh` and `rcfd-io` with the repair forced on in a scratch copy, (ii) `tet_limit_f1328.rs` with its four known sweeps: meshes that changed although `angle_left` was 0 at the base | 0 | D3 | 0 | 1 | unchanged default output |

M3 is run through B3 and must change at least one such mesh. If it changes none, the order of the tries has no effect on any known mesh, and M3 is recorded as not caught.

## Addendum 1 (2026-12-24): results

Code: 35500358e; the committed mutation: 714a640f0. No code was changed after the first run of any check. Windows, and Ubuntu under WSL 2 (glibc 2.35, rustc 1.99.0), release. Nothing was run hosted.

| Id | Limit | Measured | Met |
|---|---|---|---|
| N1 | 85 degrees | 85.892 to 81.603, one region filled again, on both systems | yes |
| N2 | an error without the repair; 85 degrees | "Steiner point budget exhausted"; 1487 cells, worst 83.365, on both | yes |
| N3 | pass | both known-miss tests pass on both systems | yes |
| H5 | 0 of 100 | Windows 0 (worst 84.815, 29 repaired); Linux 0 (84.855, 29) | yes |
| H6 | 0 of 100 | Windows 0 (84.887, 71 repaired); Linux 0 (84.839, 54) | yes |
| V1 | 0; 1e-10; 1e-10 | asserted for every mesh of N1, N2, H5 and H6 | yes |
| B1 | 0 changed | 159 different inputs, 240 calls: 141 within the limit (115 different meshes), 0 changed | yes |
| B2 | 0 changed | 0; no repaired mesh among them (amendment 1) | yes |
| B3 | 0 changed | 508 inputs, 182 of them repaired at the base: 0 changed | yes |
| X1 | equal | N1 7b08f3fdc248646f, N2 5ecef9c79f92a01e on both | yes |
| G1 | pass | the survey's files (167 tests), `tet_limit_f1328`, `baseline_hashes` 3 and `docs_site` 2 on Windows; `tet_limit_f1328` and `tetmesh` on Linux. `tetmesh::t5_torus_known_miss`, an ignored record of ADR 0030, fails when asked for, as recorded | yes |
| P1 | all | 542 of 542 | yes |
| E1 | reported | below | - |

**E1.** With the repair on, two of the 508 inputs of B3 change: N2, and the box 1 x 0.1 x 0.1 with 10 x 1 x 1 squares and size 0.025, which ADR 1405 left at 89.703 degrees: now 84.926, 2766 cells instead of 3206. It is in no shipped case, and the test that records it switches the repair off. The smallest volume quality of the mesh of N1 is 2.79e-3 before and after:
it belongs to another cell, so the filling gives up less than that.

**What the held-out sweeps reach.** The same tests on the code of the base: on Linux 3 of the 100 variants of H6 (9, 10 and 28) give no mesh; on Windows none misses, and H5 has no miss on either. So clause a was tested three times by variants not seen before; clause b rests on N1 and the box of E1.

**Mutations.** M1: N2 fails. M2 (committed): N1 fails. M3: one repaired mesh of B3 changes (1116 to 1098 cells). M3 passed the registered tests and was caught by amendment 1's check only.

**Cost.** A mesh within the limit is checked once more (`finish`), which was not timed. The four known sweeps, B1 and the rest of `tet_limit_f1328` took 101 s before and after, though H4 stopped at variant 58 before.

Not proven: `ubuntu-24.04` with its newer glibc, macOS, ARM; other shapes than those named; that every surface gets a mesh within the limit. Where both ways fail, the mesh comes back with `angle_left` above 0, or the first error.

Deviations: amendment 1. Existing tests, goldens and patches edited: none.

Size (actual): done; 0; 0; 1; 200000

Decision by the registered rule: F-1342 **done**.

## Open questions for the maintainer

1. **The two ignores of ADR 1405.** In `crates/rcfd-mesh/tests/tet_limit_f1328.rs` the two `#[cfg_attr(..., ignore = "known miss on ...")]` above `l3_the_last_digit_does_not_decide_p1_linux_known_miss` and `h4_held_out_long_cylinder_windows_known_miss` can be deleted (lines 386 to 389 and 407 to 411). (a) Delete them. (b) Leave them. Recommendation: (a), names
unchanged, since ADR 1405 cites them. Both pass on both systems. This is an edit of an existing test, so it is not made here.

### For the lead: roadmap entries

> status: done

> ADR 1444, 2026-12-24, done: where the first refinement of the tet mesher ends without a mesh, the spaced one is used, and where no filling keeps the volume quality, one that gives up as little of it as the 85 degree limit needs. The two known misses of ADR 1405 pass on Windows and Linux (81.6 and 83.4 degrees). A new held-out sweep of 100 variants each of p1 and the long cylinder has none above 85 degrees or without a mesh on either system (worst 84.89); the old code gave no mesh for 3 of them on Linux. None of the 141 surveyed inputs within the limit changes its mesh, and none of 182 repaired ones; the thin box of size 0.025, which stayed at 89.70 degrees, is now at 84.93.

The gap of F-1328 names the same two misses. They pass now, so its status can be looked at again.
