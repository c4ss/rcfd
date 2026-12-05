# ADR 1019: F-1097 registration: D1 of ADR 1017 run again, once, after its miss on OS error 32

Status: **REGISTERED 2026-12-05, written before any run of its checks.** Rule 13 applies: this registration has no clause
of its own and diagnoses a miss of F-1097. Before this text the branch was at 45aa0f76b, and `df -h /e` gave 451 GB free on
E:. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the lead's message of
2026-12-05, which took the recommendation of
[ADR 1017](1017-f1097-registration-adr-1012-checks-run-again-unamended.md), within the brief
`docs/adr/briefs/f1097-build-recipes-solid.md` ([the brief](briefs/f1097-build-recipes-solid.md)), and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1097-build-recipes-solid`, at
45aa0f76b. Scratch folder `E:/projects/cfd/w49i-work/f1097-build-recipes-solid-scratch`; `CARGO_TARGET_DIR` is its
`target`, used by no other worktree; `CARGO_BUILD_JOBS=8`.

Size (agent): done; 0; 0; 1; 20000

## The cause being run again

In ADR 1017, D1 missed on one existing test outside F-1097, `rcfd-workspace` `view::tests::v3_f979_the_live_forms_are_valid`.
It panicked at `crates/rcfd-workspace/src/view.rs:3283`, in `copy_dir` of its set-up `quick_start`. There `std::fs::copy`
was refused with OS error 32: "The process cannot access the file because it is being used by another process". The test
passed in ADR 1012's run on the same code. No code has changed since 0c86d46ff (`git diff 0c86d46ff 45aa0f76b -- crates`
is empty).

The test's paths, as read before this registration (`view.rs` lines 3259 to 3267):
- Its source is `example-projects/quick-start` under `CARGO_MANIFEST_DIR`, which is this worktree.
- Its destination is `std::env::temp_dir()/rcfd-f976-unit-<process id>-<nanoseconds>`, a fresh folder for each process and
  call.

To make the temporary folder this run's own as well, the run sets `TMP` and `TEMP` (which `std::env::temp_dir` reads on
Windows) to `E:/projects/cfd/w49i-work/f1097-build-recipes-solid-scratch/tmp1019`, a new, empty folder of this scratch
folder. This is a set-up of the run, fixed here; no code or test changes.

## Checks

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| D1 | ADR 1017 D1, the whole list, each command with `--no-fail-fast`, run once with the `TMP` and `TEMP` above: `cargo test --release -p rcfd-workspace --lib`; `cargo test --release -p rcfd-mcp` with `--test build_mesh_f1088`, `build_mesh_same_transform_f1088`, `project_list_f270`, `tool_list_f275`, `golden_every_tool_f1001`, `list_features_f1026` and `doc_counts_f1021`; `cargo test --release -p rcfd-api` with `--test native_mesh_f1087`, `case_hashes_w48u`, `w48v_case_hashes` and `solid_case_fan_blade_f593` | 0 failed | ADR 1012 D1; rule 3 | 0 failed | 1 | unchanged default output |
| D2 | against fixed commits: `git diff --name-only 45aa0f76b <head>` lists only this ADR and `docs/roadmap/proposals/1019-F-1097.json`, and `git diff 45aa0f76b <head> -- crates` is empty | as stated | the lead's message (no code or test change) | as stated | 1 | unchanged default output |
| R | ADR 1017's other rows stand as measured there (S1, S2, S3, S3f, S4, S4g, S5, D2, B1 met; 6 of 6 mutations caught); valid only if D2 above holds | as in ADR 1017 | ADR 1017 Addendum 1 | stand | 1 | unchanged default output |

Rule 7 besides, each once: `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check
--start 1145 docs/roadmap/proposals/1019-F-1097.json` and `python scripts/process_report.py --check`. fmt and clippy are
taken from ADR 1017's run, since no Rust file changes.

## Mutations

None new. ADR 1017 ran MU1 to MU5 and MU6' and all were caught; R carries them.

## Decision rule

Done for F-1097 if D1 is met in its one run and ADR 1017's other rows stand (D2 and R met); partial otherwise.

## Not covered

As ADR 1012. ADR 1012's open question 1 (the build_mesh description and the golden) waits for the maintainer.

## Addendum 1: results (2026-12-05)

Registration at 931bcf744. D1 was run once on that head, with `TMP` and `TEMP` set to the new folder `tmp1019` of the
scratch folder, each command with `--no-fail-fast`.

| Id | Limit | Measured | Met |
|---|---|---|---|
| D1 | 0 failed | `rcfd-workspace` `--lib` 28 passed, with `view::tests::v3_f979_the_live_forms_are_valid` among them; `build_mesh_f1088` 9 (4 ignored), `build_mesh_same_transform_f1088` 1, `project_list_f270` 1, `tool_list_f275` 8, `golden_every_tool_f1001` 1, `list_features_f1026` 7 (2 ignored), `doc_counts_f1021` 4; `native_mesh_f1087` 8, `case_hashes_w48u` 1, `w48v_case_hashes` 0 (1 ignored, as on main), `solid_case_fan_blade_f593` 4 (1 ignored); 0 failed | met |
| D2 | as stated | given in the next note, at the head of this addendum's commit | see below |
| R | as in ADR 1017 | ADR 1017's other rows stand: S1, S2, S3, S3f, S4, S4g, S5, D2 and B1 met, 6 of 6 mutations caught, no code change since 0c86d46ff | met (given D2) |

Deviations: none. Not run: nothing registered was left out.

Decision by the registered rule: **done**. D1 is met in its one run, and ADR 1017's other rows stand with the code
unchanged.

Size (actual): done; 0; 0; 1; about 20000.

## Open questions for the maintainer

1. **ADR 1012's question 1, the build_mesh description and the golden.** It still waits for the maintainer. Recommended:
   (a), one later commit for every family item of ADR 0942.

## For the lead: roadmap entries

> Status of F-1097: done.

> Note: ADR 1019, 2026-12-05, done: D1 of ADR 1017 run once more (rule 13) after its miss on OS error 32 (a file copy refused while in use by another process), with TMP in the agent's scratch folder; 0 failed, with view::tests::v3_f979_the_live_forms_are_valid passing; ADR 1017's other rows stand with the code unchanged since 0c86d46ff (E1 0 differences on 40 cases, E3 bits equal on 39 runs, refusals with the generator's messages, 6 of 6 mutations caught).

The same entries are in `docs/roadmap/proposals/1019-F-1097.json`. No gap and no follow-up. The golden question stays
open for the maintainer.

D2, measured at 666381b49: `git diff --name-only 45aa0f76b 666381b49` lists only this ADR and
`docs/roadmap/proposals/1019-F-1097.json`, and `git diff 45aa0f76b 666381b49 -- crates` is empty. Met; R is therefore met.

At the same head, `docs_site` gave 2 passed, and the proposal check gave "F-1097: todo -> done".
`python scripts/process_report.py --check` gave one failure, `docs/adr/index.md` not current; that file is generated and
is the lead's (rule 9).
