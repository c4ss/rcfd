# ADR 1457: F-857 registration: Linux values of the default FAN-01 meshes

Status: **REGISTERED 2026-12-24, written before any code of F-857 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f857-linux-mesh-values.md` ([the brief](briefs/f857-linux-mesh-values.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f857-linux-mesh-values` on 28609cfaf ("the base", `lead-batch20-1223`), scratch folder `E:/projects/cfd/w49i-work/f857-scratch`.

Size (agent): partial; 0; 0; 1; 170000

## The question

`w49r_default_meshes_are_bit_identical` (`crates/rcfd-api/tests/fan01_hub_mesh_w49r.rs`, ADR 0181) compares the content hashes of two FAN-01 meshes, B3 and B2, with values recorded on Windows. On Linux it fails, and the Linux gate skips it by name. The item asks for x86_64 Linux values beside the Windows ones, each made by the rule of [ADR 0137](0137-linux-gate-platform-values.md).

## What is there

- **The reference commit.** The test came with 776d2e071. The generator was first changed by dd73d0cd6 (`c_grid_grading`); f556d86bd is the last commit before that and holds the test. It still resolves and is an ancestor of the base. The key `c_grid_grading` does not parse there, so at f556d86bd only the case without the key exists; at the base there are two, without it and with `"capped"`.
- **An earlier attempt.** ADR 1105 (2026-12-16) registered the same item on a branch that was not merged. It showed the Windows values at f556d86bd and on the main of that day. Its Linux run 49804463124 ended in clippy, before any test, so it gave no Linux value, and an amendment ruled out "done" for that registration. The form of the edit below and the mutation come from it.
- **Values already named, to be reproduced and not copied.** ADR 0137 gives for B3 on Linux `b2563dff49086f53` (glibc 2.36, reference e65b4ea). The maintainer's draft pull request 19 gives the same for B3 and `b9ff46541fae1983` for B2 (glibc 2.39).
- **Why the systems differ, and how much they may.** The generators call sin, cos and others of the system's C library. ADR 1431 built 101 generated meshes on both systems: 58 were equal to the bit; 31 differed by rounding, at most 1.6e-12 of the radius R; 12 really differed, by 5.9e-5 to 2.8e-2 R. Those 12 are the 120 mm fan in two designs and three sizes with `offset_seam` or `offset_seam_refinable`, because the mesher takes decisions that hang on a last digit. For such a mesh a recorded Linux value would hide a different mesh behind a hash. B3 and B2 are built with `camber_seam_h`, which was not among the 12. That is an observation on other meshes, so P1 below checks it for these two.

## Design

**Environments.** All builds use rustc 1.99.0, the version of the gate, in release.

| Name | What | glibc | Use |
|---|---|---|---|
| A | a container of `ubuntu:24.04` on this machine | 2.39 | the registered environment: the glibc of the gate's `ubuntu-24.04` |
| B | WSL Ubuntu 22.04 on this machine | 2.35 | shows whether the values hang on the glibc version |
| G | the hosted gate, `ubuntu-24.04` | 2.39 | condition 3 of the rule |

A is the registered one whether or not B agrees, because the gate runs there. If B differs, the test fails on a system with that glibc; that is then written down as a limit of the record.

**Making a value.** The tree of a commit is a `git archive`. A probe is appended to the test file, which is otherwise untouched: it builds B3 and B2 from the file's own `case_toml` (and `case_toml_g(.., Some("capped"))` where it exists) with `build_mesh` and prints cells and hash. At the base it also writes the bits of the points and a hash of everything else in the mesh. The probe is never committed.

**The edit of the existing test** (covered by the maintainer's decision on F-857). The table gets a second column with the Linux values. The value is chosen by `cfg!(windows)`, then by `cfg!(all(target_os = "linux", target_arch = "x86_64"))`; anywhere else the test prints its values and fails with "no recorded hash for this platform". The two Windows values, the cell counts, both forms of the case and the assertion stay.

**The three points that the acceptance leaves to the registration.**

1. *Table files: no.* The expected hashes of other test files stay where they are. The item needs none of it, it would edit about twenty existing tests that the decision does not cover, and `baseline_hashes.rs` among them is never edited. It is question 1.
2. *The name-order assertion of `w33b_default_bits`* stays, since that file is not touched.
3. *A platform without a value fails.* So it was before (the Windows values were asserted everywhere), and a skipped check shows nothing.

**The skip list.** The row of this test in `docs/investigations/f1311-linux-gate/skip-list.tsv` is taken off, as the head of that file asks when a test passes on Linux. No row is added.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| L1 | shown twice | A: B3 and B2 at f556d86bd, at the base, and at the base with `"capped"` | one pair (cells, hash) for each mesh; cells 4920 and 13627 | ADR 0137, conditions 1 and 2 | equal | exact | code verification |
| L2 | one environment | the same in B, against A | reported; equal means that glibc 2.35 and 2.39 give one value | brief | equal | none (reported) | code verification |
| L3 | one environment | A at the base with the FMA and AVX2 variants of glibc switched off (`GLIBC_TUNABLES`), against A | reported: whether a value hangs on the processor | the question of ADR 0137's rule | not known | none (reported) | code verification |
| L4 | not copied | A against the values of ADR 0137 (B3) and of pull request 19 (B3, B2) | reported | acceptance | equal | none (reported) | code verification |
| P1 | the same mesh | B3 and B2 at the base, A against Windows: everything but the points; largest distance of two points over the casing radius 0.25 m | equal; 1e-8 | tolerances.md, "Same discrete problem by two routes" | 1.6e-12 (ADR 1431) | 6000 | code verification |
| E1 | Windows values | diff of `fan01_hub_mesh_w49r.rs` against the base: each Windows literal and cell count | unchanged; no assertion dropped | acceptance | met | exact | unchanged default output |
| E2 | baseline_hashes | diff of `crates/*/src`, `baseline_hashes.rs` and every other existing test against the base | empty | acceptance; rule 3 | empty | exact | unchanged default output |
| T1 | asserts on both | the edited test on Windows and in A | passes | acceptance | passes | exact | code verification |
| N1 | no value | a copy in which both platform questions answer no | fails with "no recorded hash for this platform" after printing | acceptance | fails | exact | code verification |
| G1 | gates | the edited test in a hosted gate of `ubuntu-24.04` and of `windows-latest`, each with `-f only` | passes in both | acceptance; ADR 0137, condition 3 | passes | exact | code verification |
| G2 | gates | the same in a dispatched full gate on both systems | passes in both | acceptance | not run here | exact | code verification |
| S1 | skip list | `scripts/test_gate_linux_f1343.py` after the row is taken off | passes | the head of the list | passes | exact | code verification |
| Q1 | rule 7 | fmt and clippy `-D warnings` of `rcfd-api`, `docs_site`, every mutation patch applies, `process_report.py --check` | pass, but for a generated file that is not current | rule 7 | met | exact | code verification |

G2 is not mine to run: the lead allows gates with `-f only`. A clause whose run was not made is not met, so the estimate of this registration is partial.

**If L1 fails** for a mesh, that mesh gets no Linux value, as ADR 0137 says, and the test is left as it is. If P1 fails, the value is not recorded either, whatever L1 says: the hash would stand for another mesh.

**Mutations.** M1: the cell sizes of `capped_cells` (`fan_cgrid.rs`) times 0.999; T1 must fail on Windows and in A. Committed as `crates/rcfd-api/tests/fan01_hub_mesh_w49r.mutation.patch`. M2: the two columns swapped; T1 must fail on both.

**Decision rule.** Done if every row with a limit holds, G2 among them. Partial if only G2 was not run. Todo if L1 or P1 fails for B3 or B2.

**Not covered.** macOS, Linux on other processors, musl. A later glibc or runner image may change the values. The numbers of a flow on these meshes. The other tests of the skip list.

## Open questions for the maintainer

1. **Expected hashes in table files.** Pull request 19 also moves the expected hashes of about twenty test files into `tests/fixtures/expected_hashes/*.tsv`. (a) Leave them in the test sources. (b) Move them, as an item of its own with a script that shows every value unchanged. Recommendation: (a); a value beside its test is read with it, and `baseline_hashes.rs` is not to be edited.

## Addendum 1 (2026-12-24): results

A is the container (glibc 2.39), B is WSL (glibc 2.35), both on this machine with rustc 1.99.0. The hosted Linux run is 51501238532 (`ubuntu-24.04`, selected) at 560d2dc22. Each row was run once.

| Id | Limit | Measured | Met |
|---|---|---|---|
| L1 | one pair for each mesh | B3 4920 cells `b2563dff49086f53`, B2 13627 cells `b9ff46541fae1983`, the same at f556d86bd, at the base and at the base with `"capped"` | yes |
| L2 | reported | **B differs**: B3 `fbeb58b3b8810e00`, B2 `29ec24bd1e9f3c21`, each the same at f556d86bd and at the base | - |
| L3 | reported | **differs** without FMA and AVX2: B3 `c68933697a50edef`, B2 `37509d5fbe15ae2d` | - |
| L4 | reported | A equals ADR 0137 (B3, glibc 2.36) and pull request 19 (B3, B2) | - |
| P1 | equal; 1e-8 | A against Windows: everything but the points equal; B3 2.7e-12, B2 2.7e-12 of the casing radius | yes |
| E1 | unchanged | both Windows literals, both cell counts, both forms and the assertion as before | yes |
| E2 | empty | empty; of the existing files only `fan01_hub_mesh_w49r.rs` and the skip list changed | yes |
| T1 | passes | on Windows and in A | yes |
| N1 | fails with the message | "B3: no recorded hash for this platform", after the value was printed (in A) | yes |
| G1 | passes in both | hosted Linux: passed. **Hosted Windows: no result.** Run 51502469623 ended in the step `fmt`, before any test | **no** |
| G2 | passes in both | not run | **no** |
| S1 | passes | 13 tests of `test_gate_linux_f1343.py` passed; the list has 128 rows | yes |
| Q1 | pass | fmt and clippy clean, `docs_site` 2 passed, 564 mutation patches apply; the process report names only `docs/adr/index.md`, which is the lead's | yes |

**What L2 and L3 say.** The Linux hash belongs to a C library and a kind of processor, not to Linux. glibc 2.35 and 2.39 round some values otherwise, and so does glibc on a processor without FMA. The meshes are the same but for the last digits: the largest distance between A and either variant is 7.7e-15 of the radius, and everything but the points is equal. A stays the registered environment, since the gate runs `ubuntu-24.04`. On this machine's WSL the test therefore fails, as it did before. The comment of the test says so. When the gate moves to another Ubuntu, the values may have to be made again.

**Why the hosted Windows run ended early.** `cargo fmt -p rcfd-api` hands 499 test files to one command, which is longer than Windows allows (os error 206). The base has the same 499 files, so this is not from this work. F-1371 (ADR 1461) has since repaired the step. The run was not repeated, because one Windows gate was allowed.

**Mutations.** M1 (committed) and M2 make T1 fail on Windows and in A.

**Deviations.** `test_gate_linux_f1343.py` needs PyYAML, which the Python of this machine lacks; the first call ended at the import, and the run that counts used `uv run --with pyyaml`.

**Decision by the rule: partial.** The rule names partial for a missing G2 alone; the Windows half of G1 is missing too, for the reason above. L1 and P1 hold for both meshes, so it is not todo. A full gate on both systems settles G1 and G2 together; the Linux one now runs this test, since its row has left the skip list.

**Not proven.** That the test passes on a hosted Windows machine with this change (it does on this one). That later runner images or other processors give the same Linux values.

Size (agent), actual: partial; 0; 0; 2; 260000

### Open questions, continued

2. **Linux systems with another glibc.** (a) Leave it: one value, that of the gate. (b) Also accept the values of glibc 2.35, so that the test passes in WSL here. (c) Compute sin and cos in rcfd itself, so that all systems give one mesh; this changes default meshes and is an item of its own. Recommendation: (a).

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1457, 2026-12-24, partial: w49r_default_meshes_are_bit_identical holds x86_64 Linux values beside the unchanged Windows values (B3 b2563dff49086f53, B2 b9ff46541fae1983), each made twice by the rule of ADR 0137 in one ubuntu-24.04 container (at f556d86bd and at 28609cfaf) and confirmed by hosted run 51501238532. The Windows and Linux meshes are the same mesh, within 2.7e-12 of the radius. The values hold for glibc 2.39: glibc 2.35 and processors without FMA give others. Expected hashes of other tests were not moved into table files (question 1). The test's row has left the skip list of the Linux gate.

> Gap: The test has not passed in a full gate on windows-latest and ubuntu-24.04 with this change; the only hosted Windows run (51502469623) ended in the fmt step before any test (repaired by F-1371). The next full gates on both systems decide it.
