# ADR 1017: F-1097 registration: the checks of ADR 1012 run again unamended, with MU6' in place of MU6

Status: **REGISTERED 2026-12-05, written before any run of its checks.** Rule 13 applies: this registration has no clause of
its own and diagnoses a miss of F-1097. Before this text the branch was at 0c86d46ff, and `df -h /e` gave 453 GB free on
E:. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the lead's message of
2026-12-05 (rule 13), within the brief `docs/adr/briefs/f1097-build-recipes-solid.md`
([the brief](briefs/f1097-build-recipes-solid.md)), and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f1097-build-recipes-solid`, at 0c86d46ff. Scratch folder
`E:/projects/cfd/w49i-work/f1097-build-recipes-solid-scratch`; `CARGO_TARGET_DIR` is its `target` (`mut-target` for the
mutations); `CARGO_BUILD_JOBS=8`.

Size (agent): done; 0; 0; 1; 60000

## Why

[ADR 1012](1012-f1097-registration-build-recipes-of-the-solid-box-and-fan-blade.md) met every check in its registered run.
Its verdict was partial for one reason: MU6, in the form registered, did not compile (an edit inside the `json!` macro),
and amendment 1 replaced it with MU6'. This registration runs ADR 1012's checks once more, unamended, with MU6' in the
mutation list from the start. It changes no code and no test.

## What was read

The rules (version 6), AGENTS.md and the brief, read in full at the start of this conversation. ADR 1012 in full, as
written in this conversation, with its amendment 1 and addendum 1. The lead's message.

Arithmetic beforehand: none. Compilation beforehand, as the lead asked: each mutation MU1 to MU5 and MU6' was applied to a
`git archive` copy of 887151fc6 (the code commit; `git diff 887151fc6 0c86d46ff -- crates` is empty), and
`cargo test --release -p rcfd-workspace --test build_mesh_solid_f1097 --no-run` was run on it with the `mut-target`
folder. All six compiled (exit 0). No test was run.

## Checks

The checks are those of ADR 1012's table, with their limits, sources, estimates, margins and kinds unchanged. They use
the same test names in `crates/rcfd-workspace/tests/build_mesh_solid_f1097.rs` and the same inventory, set-ups and
negative controls (NC1, NC2). Two rows are restated against fixed commits, and S3 is taken from the earlier run.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S1 | `s1_one_call_writes_the_solid_file_and_its_recipe`, as ADR 1012 S1 | every item as stated | ADR 1012 S1 | as stated | 1 | code verification |
| S2 | `s2_e1_built_file_equals_the_generator_mesh` with NC1, as ADR 1012 S2 | 0 differences, 40 named cases | ADR 1012 S2; the tolerance table, row "Bit-identity of default output" | 0 | 1 | unchanged default output |
| S3 | ADR 1012's heavy record `s3_e3_every_case_heavy`, taken from its run (39 runs equal, 304.5 s), valid only if `git diff 0c86d46ff <head> -- crates` is empty | every pair equal; the code unchanged | ADR 1012 S3; the lead's message | equal | 1 | unchanged default output |
| S3f | `s3f_e3_five_named_cases` with NC2, as ADR 1012 S3f | 5 of 5 equal | ADR 1012 S3f | 5 of 5 | 1 | unchanged default output |
| S4 | `s4_refusals_carry_the_generator_messages`, as ADR 1012 S4 | 10 of 10, 0 bytes changed | ADR 1012 S4 | 10 of 10 | 1 | code verification |
| S4g | `git diff --stat ad089b43 <head> -- crates/rcfd-api crates/rcfd-fem crates/rcfd-io crates/rcfd-mesh` (fixed commits), and `cargo test -p rcfd-api --release --test solid_case_fan_blade_f593` | empty; 0 failed | ADR 1012 S4g | empty; 0 | 1 | unchanged default output |
| S5 | `s5_verify_rebuilds_the_solid_file`, as ADR 1012 S5 | 4 of 4 | ADR 1012 S5 | 4 of 4 | 1 | code verification |
| D1 | ADR 1012 D1's list, run with `--no-fail-fast` | 0 failed | ADR 1012 D1 | 0 failed | 1 | unchanged default output |
| D2 | against fixed commits: `git diff --name-only 0c86d46ff <head>` lists only this ADR and `docs/roadmap/proposals/1017-F-1097.json`; `git diff 0c86d46ff <head> -- crates` is empty; ADR 1012 D2's file list and its 4 hunks of `build.rs` still hold for `ad089b43 <head>`, apart from those two files | as stated | ADR 1012 D2; the lead's message (no code or test change) | as stated | 1 | unchanged default output |
| B1 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass, file unedited | rule 3 | pass | 1 | unchanged default output |

The lead's note names "D2 and N1 against fixed commits". ADR 1012 has no row N1. This registration reads the note as the
fixed-commit checks D2 and S4g above; the negative controls NC1 and NC2 run inside S2 and S3f, as before.

Rule 7 besides, each once: `cargo fmt -p rcfd-workspace --check`, `cargo clippy --release -p rcfd-workspace --all-targets
-- -D warnings`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check --start
1145 docs/roadmap/proposals/1017-F-1097.json` and `python scripts/process_report.py --check`.

## Mutations (rule 16)

MU1 to MU5 as in ADR 1012, with the same catchers. MU6' replaces MU6: in `build` of
`crates/rcfd-workspace/src/build/solid.rs`, `let default = !params.get(*p).is_some_and(|v| !v.is_null());` becomes
`let default = false;`. It is reached by S1 (a) and (b) and expected to be caught by S1. Each mutation runs once on the
scratch copy with `mut-target`, against its registered catcher(s): MU1 against S2 and S3f; MU2 against S2 and S3f; MU3
against S2; MU4 against S5; MU5 against S4; MU6' against S1. The committed patch,
`crates/rcfd-workspace/tests/build_mesh_solid_f1097.mutation.patch` (MU1), is unchanged.

## Decision rule

Done for F-1097 if every check above is met in its run with no amendment and each of MU1 to MU5 and MU6' is caught by its
registered check; partial otherwise.

## Not covered

As ADR 1012. The build_mesh description and the golden are left alone: ADR 1012's open question 1 waits for the
maintainer.

## Addendum 1: results (2026-12-05)

Registration at 54052e3f8. Each check was run once, in release, on that head. The code is that of 887151fc6:
`git diff 0c86d46ff 54052e3f8 -- crates` is empty.

| Id | Limit | Measured | Met |
|---|---|---|---|
| S1 | every item as stated | (a), (b) and (c) as in ADR 1012 | met |
| S2 | 0 differences, 40 named cases | 40 cases, 0 differences in both comparisons, none missing; NC1: 1 difference | met |
| S3 | every pair equal; the code unchanged | taken from ADR 1012's run: 39 runs equal (304.5 s); `git diff 0c86d46ff <head> -- crates` empty | met |
| S3f | 5 of 5 | 5 of 5 equal; NC2: not equal | met |
| S4 | 10 of 10, 0 bytes changed | 10 of 10 | met |
| S4g | empty; 0 failed | the diff between ad089b43 and 54052e3f8 of the four generator crates is empty; `solid_case_fan_blade_f593` 4 passed, 1 ignored | met |
| S5 | 4 of 4 | 4 of 4 | met |
| D1 | 0 failed | `rcfd-workspace` `--lib`: 27 passed and 1 failed. `view::tests::v3_f979_the_live_forms_are_valid` panicked at `view.rs:3283` in its `copy_dir`, where `std::fs::copy` was refused with OS error 32 ("The process cannot access the file because it is being used by another process"). The rest: `build_mesh_f1088` 9 (4 ignored), `build_mesh_same_transform_f1088` 1, `project_list_f270` 1, `tool_list_f275` 8, `golden_every_tool_f1001` 1, `list_features_f1026` 7 (2 ignored), `doc_counts_f1021` 4, `native_mesh_f1087` 8, `case_hashes_w48u` 1, `w48v_case_hashes` 0 (1 ignored, as on main), `solid_case_fan_blade_f593` 4 (1 ignored); all passed | missed |
| D2 | as stated | given in the next note, at the head of this addendum's commit | see below |
| B1 | pass, file unedited | 3 passed, 1 ignored, as on main | met |

Diagnosis of the D1 miss. The failing test is in `crates/rcfd-workspace/src/view.rs`, a file that neither ADR 1012 nor this
registration changed. In its set-up, the operating system refused a file copy because another process held the file;
other agents run cargo on this machine at the same time. In ADR 1012's run the same test passed (28 of 28) on the same
code. As the brief says, a failure on a file refused by the operating system under load is reported. The test was not run
again.

Mutations, each run once on the scratch copy of 887151fc6 with `mut-target`, each compiled before this registration:
- MU1 (the committed patch) caught by S2 and S3f.
- MU2 caught by S2 and S3f.
- MU3 caught by S2 (the fan blade text of blade 1).
- MU4 caught by S5 ((c) and (d) reported equal).
- MU5 caught by S4 ((c) and (h) located at `/params`).
- MU6' caught by S1 ((b), every parameter tagged `default: false`).

6 of 6 caught.

fmt clean; clippy (`--release`, `--all-targets`, `-D warnings`) clean. `docs_site`, the proposal check and
`process_report --check` are given in the next note.

Decision by the registered rule: **partial**. Every check but D1 was met, with no amendment, and 6 of 6 mutations were
caught. D1 missed on one existing test, which the operating system's refusal of a file copy stopped. That test is not in
the code of F-1097.

Size (actual): partial; 0; 0; 1; about 70000.

## Open questions for the maintainer

1. **ADR 1012's question 1, the build_mesh description and the golden.** It still waits for the maintainer. Options as
   in ADR 1012. Recommended: (a), one later commit for every family item of ADR 0942.

## For the lead: roadmap entries

> Status of F-1097: partial.

> Note: ADR 1017, 2026-12-05, partial: ADR 1012's checks run again unamended with MU6' in place of MU6 (rule 13); S1 to S5, S4g, B1 and D2 met, 6 of 6 mutations caught; D1 missed on one existing test outside this item, rcfd-workspace view::tests::v3_f979_the_live_forms_are_valid, whose file copy the operating system refused with error 32 (file in use by another process) on the shared machine.

> Gap: a run of ADR 1012's D1 list in which no test is stopped by a file the operating system refuses under load; the build_mesh description and schema text in the tools-list golden still name cavity_2d alone (waits for the maintainer).

The same entries are in `docs/roadmap/proposals/1017-F-1097.json`.

D2, measured at 226483838: `git diff --name-only 0c86d46ff 226483838` lists only this ADR and
`docs/roadmap/proposals/1017-F-1097.json`. `git diff 0c86d46ff 226483838 -- crates` is empty. From ad089b43, the files are
ADR 1012's seven and these two; `build.rs` has 4 hunks with 1 line removed. Met.

At the same head, `docs_site` gave 2 passed, and the proposal check gave "F-1097: todo -> partial; gap set".
`python scripts/process_report.py --check` gave one failure, `docs/adr/index.md` not current; that file is generated and
is the lead's (rule 9).
