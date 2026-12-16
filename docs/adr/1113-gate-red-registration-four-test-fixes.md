# ADR 1113: gate red registration: the four tests that keep the full gate on main red, and the flaky negative control

Status: **REGISTERED 2026-12-16, written before any code of this work and before any run of its checks.** Results go
in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/gate-red-four-test-fixes.md` ([the brief](briefs/gate-red-four-test-fixes.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `gate-red-four-test-fixes`,
at 97c488cba, the commit of the brief. Items: none. Scratch folder
`E:/projects/cfd/w49i-work/gate-red-four-test-fixes-scratch`.

Size (agent): done; 0; 0; 0; 60000

## Why

The scheduled full gate on main has been red on every run since 2026-11-30. The lead's read-only diagnosis of run
49646095945 at c7260ba40 names four tests that fail every time and one that fails on and off, none of them a wrong
numerical result. The maintainer's word of 2026-12-16 ("issue the gate fix agent") allows the edits of these five
existing tests, which rule 2 otherwise forbids, and nothing beyond them.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, in this conversation. The five test files; the diff of
f622503c5 to `crates/rcfd-fem/src/mesh.rs`; `resolve_mesh_file` and `build_case_mesh` in
`crates/rcfd-workspace/src/meshes.rs`; `rcfd_project::paths::canonicalize`; the folder
`crates/rcfd-mcp/tests/validate_case_feature_rules_f1116/`; the logs of runs 49646095945 and 49337360703 under
`w49i-work/gate-red-diagnosis/`; the dispatch inputs of `.github/workflows/gate.yml`.

From the logs: test 1 gives `[H_S, H_W, H_F] = [0xa511402cb9dd4ab9, 0x9eee16dea5faf6a2, 0xdca3eb2e8739e746]` on Windows
in both runs against the record `[0xd135e8503d05e054, 0x9eee16dea5faf6a2, 0x21c219cfc1e34528]`; no Linux value is in
the downloaded logs. Test 2 panics at `pictures.rs:574` (`build_case_mesh`) with `mesh.file = "meshes/hex.msh" is
outside the project folder C:\Users\runneradmin\AppData\Local\Temp\rcfd-f1006-unit-u2-6584`. Tests 3 and 4 print `54
solid case files (limit at least 38), 51 accepted (limit all)`, the three refused being s11, s12 and s13 of the F-1116
folder, with 1 and 4 violations. Test 5 prints `n3: Counts { full: 116, partial: 0, sharing: 0, absent: 775, other: 0 }`.

## The five tests: cause, confirmation, edit

1. **`rcfd-fem` `sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`** (ADR 0799, F-672). Cause: f622503c5
   (F-1038, ADR 0937) added `shell_orientation: Option<Vec3>` to `ElementBlock`, whose derived `Debug` text is part of
   the hashed texts of `H_S` (the Shell4 sector's full rotor) and `H_F` (the wheel's full rotor), so they print
   `, shell_orientation: None` in each block; `H_W` holds no mesh text. Confirmation (C1): a copy of the test file in
   the scratch folder, compiled in a `git archive` of this branch extracted there and never committed, removes every
   `, shell_orientation: None` from each text before hashing; the cause is the whole cause if it reproduces the stored
   Windows record exactly. Edit: only then, `RECORD_WINDOWS` H_S and H_F set to the values the unchanged test prints
   here, with a comment naming this ADR and the values before. `RECORD_LINUX` is left as it is: no Linux value of the
   gate can be read here, and it is not guessed.
2. **`rcfd-workspace` `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`** (ADR 1070, F-1006). Cause: the test's
   project is `std::env::temp_dir().join(..)`, passed as is to `Case::from_json_in` as the case's `base_dir`, while
   `Workspace::open` canonicalises the project root; `resolve_mesh_file` strips the root from `base` and refuses when
   the two spell the folder differently, as they do where the temp folder is not canonical (on the runner the temp
   variable holds a short 8.3 name). Confirmation (C2): the unchanged test run with `TMP` and `TEMP` set to a directory
   junction in the scratch folder (so that `temp_dir()` is not canonical) fails with the runner's message; run with the
   ordinary temp folder it passes. Edit: in u2, the project folder `dir` taken through
   `rcfd_project::paths::canonicalize` before the case is made, as `crates/rcfd-workspace/tests/f834/mod.rs` line 168
   does. No library line: the library is given a canonical root by every caller that reads a case from the project.
3. **`rcfd-api` `feature_registry_f1113::z3c_solid_files_accepted_and_no_violation`** (ADR 0966) and 4.
   **`feature_registry_f1112::z3c_solid_files_accepted_and_no_violation`** (ADR 0965). Cause: `solid_files()` walks every
   `crates/*/tests` folder, and 5574d364c (F-1116, ADR 1078) committed the seeded, deliberately invalid cases s11, s12
   and s13 under `crates/rcfd-mcp/tests/validate_case_feature_rules_f1116/`. Confirmation (C3): the unchanged tests
   fail locally naming exactly those three files as refused and no file of another folder. Edit: `solid_files()` in each
   file leaves out that folder by name, with a comment saying why; nothing else of the sweep or of what it asserts
   changes.
5. **`rcfd-project` `write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially`** (ADRs 0834 and
   0835, F-998). Cause, from the code: `hammer` sets the file index, sleeps 2 ms, writes 8 MiB, sleeps 2 ms; the readers
   loop on `fs::read` and catch a partial file only if a read lands inside the write. When the write ends before any
   reader opens the file (the runner's `full 116, partial 0, absent 775`) the control sees nothing, by timing alone.
   Edit: N3 alone made sequential in one thread: the plain write (`create_new`, no share mode 0) writes the first half
   of the 8 MiB pattern, then the file is read with `fs::read`, then the writer writes the rest and syncs. What it
   shows is unchanged (a plain write without share mode 0 is read partially), now every time. `hammer`, W1, W2 and W3
   are unchanged.

## Checks (rule 14)

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C1 | scratch copy of test 1 with `, shell_orientation: None` removed from each text, on this branch's library | prints `[H_S, H_W, H_F]` equal to the stored Windows record `[0xd135e8503d05e054, 0x9eee16dea5faf6a2, 0x21c219cfc1e34528]` | the brief, test 1 | equal | 1 | code verification |
| C2 | unchanged test 2 with `TMP`/`TEMP` on a junction | fails with "is outside the project folder" at `build_case_mesh` | the brief, test 2; the gate log | fails | 1 | code verification |
| C3 | unchanged tests 3 and 4 | fail, the refused files being s11, s12, s13 of the F-1116 folder only | the brief, tests 3 and 4; the gate log | as the gate | 1 | code verification |
| T1 | test 1 after its edit | passes on Windows; `H_W` unchanged from the record | the brief, test 1 | passes | 1 | unchanged default output |
| T2 | test 2 after its edit, with `TMP`/`TEMP` on the junction and without | passes both ways; u1 and u3 of the module still pass | the brief, test 2 | passes | 1 | code verification |
| T3 | tests 3 and 4 after their edit; all tests of both files | pass; Z3c counts at least 38 files, all accepted, 0 violations, and the files it leaves out are only those of the F-1116 folder (the count falls by exactly that folder's solid files) | ADRs 0965 and 0966 Z3c; the brief | pass | 1 | code verification |
| T5 | N3 after its edit, run 20 times; all tests of the file | 20 of 20 pass with partial = 1; W1 to W3 pass | ADR 0834 N3; the brief | 20 of 20 | 1 | code verification |
| M5 | N3 after its edit with `share_mode(0)` added to its writer, scratch only | N3 fails (the read meets a sharing violation, not a partial file) | ADR 0834 (share mode 0 is what W1 relies on) | fails | 1 | code verification |
| G | the one registered full gate on GitHub on the final head: `git push origin HEAD:refs/heads/gate/gate-red-four-test-fixes`, `gh workflow run gate.yml --ref gate/gate-red-four-test-fixes -f os=windows-latest -f shards=4` | no failed test | the brief | no failed test | 1 | code verification |

Local runs are only these five test files, fmt and clippy of `rcfd-fem`, `rcfd-workspace`, `rcfd-api` and
`rcfd-project`, with `CARGO_BUILD_JOBS=2` and a target folder under the scratch folder, as the brief says; no
`docs_site` run (the brief limits the local runs), the links of this ADR are checked by hand against the files.
A failed test in G is listed with its message and not re-run. After G is read, the branch
`gate/gate-red-four-test-fixes` is deleted from origin.

Mutations (rule 16): M5 above, and C1 to C3, each a run of the code before its fix, which the fix must turn. No
mutation patch is committed: the brief names the files this work may change, and a patch file is not among them.

## Decision rule

**done** if C1 to C3 confirm the causes as diagnosed, T1 to T5 and M5 are as limited, and G has no failed test.
If a confirmation shows a different cause, that test is not edited and is reported (the brief). **partial** if G has any
failed test (each listed with its message, saying whether it is one of the five), or one confirmation or edit is not
made.

## Not covered

The Linux record of test 1 (no Linux gate value is read here). Any other red test of the gate. No roadmap entry: the
work has no item.
