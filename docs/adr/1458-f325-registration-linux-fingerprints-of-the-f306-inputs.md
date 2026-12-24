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
