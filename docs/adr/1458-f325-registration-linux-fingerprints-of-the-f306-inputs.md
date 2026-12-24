# ADR 1458: F-325 registration: Linux fingerprints of the F-306 inputs

Status: **REGISTERED 2026-12-24, written before any code of F-325 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f325-linux-tet-records.md` ([the brief](briefs/f325-linux-tet-records.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f857-linux-mesh-values` on 28609cfaf ("the base", `lead-batch20-1223`), scratch folder `E:/projects/cfd/w49i-work/f857-scratch`.

Size (agent): partial; 0; 0; 1; 200000

## The question

The F-306 checks N1 (111 boxes and closed shapes, `crates/rcfd-mesh/tests/tetmesh_fold_f306.rs`) and N1s (7 STL surfaces, `crates/rcfd-io/tests/tet_fold_f306.rs`) compare the fingerprint of each tet mesh with a record made on Windows. On Linux they print the fingerprint and check only that the mesh is valid (V of [ADR 0228](0228-f306-registration-tetmesh-neighbour-link-panic-on-a-thin-box.md)). The item asks for Linux records by the rule of [ADR 0137](0137-linux-gate-platform-values.md), and for the N1 checks to compare them.

## What is there

- **The reference commit.** The records are those of the library of 9f95fb12. The commit fb62d0c31 adds the two test files and one ADR to it and changes nothing else, so its tree is that library with the checks in it. Both still resolve.
- **The checks today.** Inputs, order, fingerprint and records are those of fb62d0c31. One line was added in each file (8a642b0ad, F-1328): `limit_face_angle: false`. So the options are: size and `quality_sweeps` (0 to 3) as each input's name says, `limit_face_angle` off, everything else `TetOptions::default()`; for N1s the default size, 0 sweeps and `limit_face_angle` off. The repair of steep faces of ADR 1405 and ADR 1444 is therefore not in these fingerprints, on either system. That option did not exist at 9f95fb12, so the two texts agree in everything the old library can read.
- **An earlier attempt.** ADR 1104 (2026-12-16) registered the same item on a branch that was not merged. Its two Linux runs (49806784194 and 49806789489) ended in clippy, before any test, so there are no values from it. The new test files below follow its files.
- **Why the systems may differ.** Of these inputs, only the torus, the cylinder and the STL surfaces (made from a cylinder) call the C library, for sin and cos. Boxes, cube and icosphere use only operations that IEEE 754 fixes. ADR 1431 found that 12 of 101 generated meshes, all of the 120 mm fan with `offset_seam` or `offset_seam_refinable`, really differ between the systems, because a mesher's decisions can hang on a last digit. The tet mesher decides too, by exact predicates on points that may differ in the last digit. So for the 13 inputs with sin and cos even the number of cells may differ. That would not be an error: V, not equality with Windows, says whether such a mesh is good.

## Design

**Environments** as in [ADR 1457](1457-f857-registration-linux-values-of-the-default-fan01-meshes.md): A, a container of `ubuntu:24.04` (glibc 2.39), is the registered one; B is WSL (glibc 2.35); G is the hosted gate. All with rustc 1.99.0, in release.

**Making the values.** N1 and N1s print one record line for each input on Linux. They are run unchanged with `--nocapture`, at fb62d0c31 and at the base, and the lines are compared. Nothing is added to them.

**Comparing them.** The maintainer's decision on F-857 does not reach these two files, so they are not edited. Two new tests run the same 118 inputs with the same options, copied from N1 and N1s:

- L1, `crates/rcfd-mesh/tests/tetmesh_linux_f325.rs`, 111 inputs;
- L1s, `crates/rcfd-io/tests/tet_linux_f325.rs`, 7 inputs.

On x86_64 Linux they compare with a Linux record in the new file; on Windows with the record in the F-306 file, read from its text, which shows that the copied inputs and options are those of N1 and N1s. Elsewhere they fail, as in ADR 1457. V is asserted everywhere. A missing record is a failure.

**What N1 and N1s need to compare the Linux record themselves** is written as an exact text in the addendum and tried on a scratch copy (E1). It is not committed: question 1.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | recorded by ADR 0137 | A: the lines of N1 and N1s at fb62d0c31 against those at the base; both runs pass | 118 of 118 equal; V holds | ADR 0137, conditions 1 and 2 | 118 | exact | code verification |
| C2 | one environment | the lines of B at the base against A | reported; equal means that glibc 2.35 and 2.39 give one value | brief | equal | none (reported) | code verification |
| C3 | one environment | A at the base with the FMA and AVX2 variants of glibc switched off, against A | reported | ADR 1457, L3 | not known | none (reported) | code verification |
| C4 | report | A against the Windows records: which inputs differ, and whether their cells and points do | reported; the 105 inputs without sin and cos are expected equal | the section above | 105 equal | none (reported) | code verification |
| C5 | compared | L1 and L1s in A and on Windows | pass, 111 and 7 lines compared | acceptance | pass | exact | code verification |
| C6 | compared | L1 and L1s in the hosted gate of `ubuntu-24.04` and of `windows-latest` (`-f only`) | pass in both | acceptance; ADR 0137, condition 3 | pass | exact | code verification |
| E1 | N1 compares | N1 and N1s with the text for the maintainer, on a scratch copy, on Windows and in A | pass | acceptance | pass | exact | code verification |
| E2 | N1 compares | the same text committed | committed | acceptance | not without the maintainer's word | exact | code verification |
| D1 | defaults | diff of `crates/*/src` and of every existing test but `fan01_hub_mesh_w49r.rs` against the base | empty | rule 3 | empty | exact | unchanged default output |
| Q1 | rule 7 | fmt and clippy `-D warnings` of `rcfd-mesh` and `rcfd-io`, `docs_site`, every mutation patch applies, `process_report.py --check` | pass, but for a generated file that is not current | rule 7 | met | exact | code verification |

The 13 inputs with sin and cos: torus and cylinder with three numbers of sweeps each, and the seven STL surfaces.

**If C1 fails** for an input, that input gets no Linux value, L1 does not compare it on Linux and names it, and the item stays partial.

**Mutations.** M1: the two required signs swapped in `try_edge_removal` (`tetmesh.rs`; MU2 of ADR 0228); L1 must fail on Windows and in A. Committed as `crates/rcfd-mesh/tests/tetmesh_linux_f325.mutation.patch`. M2: one hexadecimal digit of one Linux record changed in each new file; L1 and L1s must fail in A.

**Decision rule.** Done if every row with a limit holds, E2 among them. Partial if only E2 is open. Todo if C1 fails for more than the inputs with sin and cos.

**Not covered.** The folded inputs F1 to F14, whose Linux values nobody asked for. The mesher with `limit_face_angle` on, which has its own Linux values (ADR 1405, ADR 1444). macOS, other processors, musl, later versions of glibc.

## Open questions for the maintainer

1. **N1 and N1s themselves.** (a) They read the Linux record too, by the text in the addendum, and L1 and L1s are removed. (b) They stay as they are, and L1 and L1s do the comparing; a gate then meshes the inputs twice, about 50 s. Recommendation: (a).

## Addendum 1 (2026-12-24): results

A is the container (glibc 2.39), B is WSL (glibc 2.35), both on this machine with rustc 1.99.0. The hosted Linux run is 51501238532 (`ubuntu-24.04`, selected) at 560d2dc22. Each row was run once.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1 | 118 of 118 equal; V holds | **117 of 118.** N1: 111 of 111. N1s: 6 of 7; `(0.15, 0.03, 0.3)` differs, and its mesh at fb62d0c31 fails V | **no** |
| C2 | reported | B equals A for all 118 | - |
| C3 | reported | equal for all 118 without FMA and AVX2 | - |
| C4 | reported | the 105 inputs without sin and cos have the Windows fingerprints; the other 13 do not (below) | - |
| C5 | pass | L1 111 lines, on Windows and in A; L1s 7 lines on Windows, 6 in A | yes, but for the input of C1 |
| C6 | pass in both | hosted Linux: passed. **Hosted Windows: no result**, run 51502469623 ended in the step `fmt` before any test (ADR 1457, addendum 1) | **no** |
| E1 | pass | N1 (6 tests) and N1s pass with the text, on Windows and in A | yes |
| E2 | committed | not committed, question 1 | **no** |
| D1 | empty | empty | yes |
| Q1 | pass | fmt and clippy clean, `docs_site` 2 passed, 564 mutation patches apply; the process report names only `docs/adr/index.md`, which is the lead's | yes |

**The input without a Linux value.** For the STL surface `(0.15, 0.03, 0.3)` the library of 9f95fb12 makes a mesh on Linux whose volume is wrong by 2.4e-6: "V(b): cell volume 3.123721405516268e1 against enclosed 3.123713948880844e1". The commit with the repair of F-306 and nothing after it (501904dbb) gives the line of the base, whose mesh is valid. So on Linux this input is one of the folded ones that F-306 repaired; on Windows it is not. The reference commit has no valid value for it, and by the registration it gets none. L1s names it, checks V for it and compares the other six.

**The 13 inputs with sin and cos.** Torus and cylinder have the same cells and points as on Windows and differ in the bits only. The STL surfaces give other meshes:

| STL input | Windows, cells | Linux, cells |
|---|---|---|
| (0.5, 0.1, 1.0) | 1115 | 1022 |
| (0.25, 0.05, 0.5) | 3499 | **no mesh**: "Steiner point budget exhausted during boundary recovery or refinement" |
| (0.2, 0.04, 0.4) | 4439 | 4523 |
| (0.15, 0.03, 0.3) | 6866 | 6851, no record |
| (0.12, 0.025, 0.25) | no mesh: "surface has 2 degenerate and 0 duplicate triangle(s)" | 12346 |
| (0.15, 0.03, 0.2) | 10710 | 10687 |
| (0.15, 0.03, 0.15) | 16855 | 17071 |

**A finding about the mesher.** `(0.25, 0.05, 0.5)` gives no mesh on Linux, at the reference and at the base. The record keeps the error text, as the Windows record does for `(0.12, 0.025, 0.25)`; it says what happens, not that it is right. In a run outside the registration, with `limit_face_angle` on and so the second refinement of ADR 1444, the same error came. So a user on Linux gets no tet mesh for a surface that has one on Windows. It is proposed as an item below. The cause was not looked for.

**Mutations.** M1 (committed): L1 fails on Windows and in A, and L1s in A. M2: L1 and L1s fail in A, each naming the changed line.

**The text for N1 and N1s** is `docs/investigations/f325-linux-records/01-n1-reads-the-linux-record.patch`. It adds a Linux record to each file (the 6 differing inputs of N1, the 6 recorded ones of N1s) and reads it on x86_64 Linux. No Windows value, input, option or assertion changes. With it, the files `tetmesh_linux_f325.rs` and `tet_linux_f325.rs` can go.

**Deviations.** None from the registered rows. The runs of 501904dbb and with `limit_face_angle` on were added after C1 to find the cause.

**Decision by the rule: partial.** C1 fails for one input, and it is one with sin and cos, so it is not todo. The Windows half of C6 and E2 are open. C1 cannot be met as written: the rule of ADR 0137 has no value for that input.

**Not proven.** That L1 and L1s pass on a hosted Windows machine (they do on this one). Why the mesher runs out of points on Linux.

Size (agent), actual: partial; 0; 0; 2; 260000

### Open questions, continued

2. **The 118th input.** (a) It stays without a Linux value, checked by V only, and the item counts as met with 117. (b) Its value is taken from 501904dbb and the base, which agree (6851 cells, 2051 points, `a402fcef11ddec4b`), as an exception to ADR 0137. Recommendation: (b); the old library is wrong for this input, so it cannot be its reference.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1458, 2026-12-24, partial: 117 of the 118 fold-free F-306 inputs have x86_64 Linux fingerprints by the rule of ADR 0137, equal at fb62d0c31 and 28609cfaf and equal for glibc 2.35 and 2.39; new tests compare them (hosted run 51501238532 passed). Options as the F-306 checks use them today, limit_face_angle off. The 105 inputs without sine and cosine have the Windows values. The STL input (0.15, 0.03, 0.3) has no Linux value, because the library of 9f95fb12 makes a folded mesh of it on Linux, which F-306 repaired. The STL input (0.25, 0.05, 0.5) gives no mesh on Linux, on Windows 3499 cells.

> Gap: N1 and N1s themselves do not compare the Linux record: the edit is written and tried (docs/investigations/f325-linux-records) and needs the maintainer's word (ADR 1458 question 1). One of the 118 inputs has no Linux value (question 2). The new tests have not run on a hosted Windows machine.

> Follow-up: The tet mesher gives no mesh on Linux for an STL surface that it meshes on Windows. Deps: F-325. Acceptance: the STL surface (0.25, 0.05, 0.5) of the F-306 check N1s, which ends on x86_64 Linux in "Steiner point budget exhausted" with limit_face_angle on and off, gives with default options a mesh that passes V of ADR 0228 and has no face above 85 degrees, on Windows and Linux; or the cause is shown to lie in the surface and the error names the place. A registered sweep of rotated and scaled copies of the seven surfaces reports how many give no mesh on each system. The recorded fingerprints of inputs that give a mesh today do not change. Every limit not stated here is registered in the ADR before the run.
