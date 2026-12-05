# ADR 1076: F-1006 registration: ADR 1075's checks run again, unamended

Status: **REGISTERED 2026-12-05, written before any run of its checks.** No code, test or spec file is changed by this
work; the code and tests are those of 9f7e055dcb364d1ab7cc1076b38473764a106d4e. Results go in addenda at the end; nothing
above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead, on the lead's word of 2026-12-05 under
rule 13 (a follow-up of F-1006 with no acceptance clause of its own, registered under that item). It answers the brief
`docs/adr/briefs/f1006-export-page-pictures.md` ([the brief](briefs/f1006-export-page-pictures.md)), carries the design of
[ADR 1040](1040-f1006-registration-pictures-mesh-pictures-and-case-field-panels-in-an-exported-page.md) as
[ADR 1070](1070-f1006-registration-adr-1040-on-the-current-base.md) restated it, and runs the checks of
[ADR 1075](1075-f1006-registration-u3-and-m3-with-a-second-run.md) as its amendment 1 corrected them. It follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1006-export-page-pictures`, at
d09697d4c007befea1a949cfc56cb38ec3e12ece (ADR 1075's addendum). The base of the roadmap proposal stays
53edc37ed18da26c19975ddc4ec7da365bc39e5c. Scratch folder `E:/projects/cfd/w49i-work/f1006-export-page-pictures-scratch`.

Size (agent): done; 0; 0; 0; 5000

## Why

ADR 1075 decided **partial**: S and U3 were met and M3 was caught by U3, but only in the run after its amendment 1 (the
test's `list_runs` limit corrected from 1000 to the tool's maximum 100). This registration runs those checks once, as
corrected, with no amendment.

## What was read

ADR 1075 and its amendment and addendum, ADR 1070, ADR 1040, AGENTS.md, the rules and the brief, all earlier in this
conversation. Nothing new was read.

## The set-up and the checks

The test is `crates/rcfd-mcp/tests/export_view_f1006_u3.rs` at 9f7e055d: its function
`u3_f1006_a_case_field_panel_is_the_newest_of_two_runs_a1` (S and U3 of ADR 1075 as corrected; the f1006 project with the
second run `r-20261205T120000-f106` of `cases/cavity-re100.toml`, created 2026-12-05T12:00:00Z); its other function is
ADR 1075's ignored record. Release profile, `CARGO_TARGET_DIR` in the scratch folder, `CARGO_BUILD_JOBS=8`; `cargo build
--release -p rcfd-cli -p rcfd-runner -p rcfd-mcp -p rcfd-workspace` first. HEAD below is this registration's commit.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R | this registration is the first commit of this work, alone, before any run | first and alone | rule 1 | as stated | exact | code verification |
| C0 | `git diff --name-only 9f7e055dcb364d1ab7cc1076b38473764a106d4e HEAD -- crates apps/studio-web/src` | empty | the lead's word (no code or test change); rule 3 | empty | exact | unchanged default output |
| S | the set-up guard of `..._a1` | two runs of `cases/cavity-re100.toml` with different `created`; `want(RE100)` `r-20261205T120000-f106` | ADR 1075 (S, amendment 1) | as stated | exact | code verification |
| U3 | `cargo test --release -p rcfd-mcp --test export_view_f1006_u3` (the `_a1` function; the record ignored) | ADR 1075 U3 unchanged: each case panel's `data-follow-run` the newest run; the wrapper's inner text byte for byte the `field` arm's glance of that run; `norun` `data-follow-run=""` and no `<svg>`; the file 1 passed, 1 ignored | acceptance (a4); ADR 0859 finding 2; ADR 1070 U3 | as stated | exact | code verification |
| L1 | `rcfd-mcp --lib`, `export_view_f980`, `export_view_f996`, `export_fonts_f994`, `canvas_view_f976`, `canvas_live_f979`, `canvas_layout_f977`, `canvas_process_f978`, `show_view_section_f1007`, `show_view_description_f1005`, `project_list_f270`, `tool_list_f275`, `export_view_f1006` | pass (their ignored records as written) | rule 3; rule 7 | pass | exact | unchanged default output |
| L3 | `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1154 docs/roadmap/proposals/1076-F-1006.json`; `git apply --check crates/rcfd-mcp/tests/export_view_f1006_u3.mutation.patch`; `python scripts/process_report.py --check` | pass; only a generated file not current may fail | rule 7; rule 9; rule 16 | pass | exact | code verification |

No crate is changed (C0), so fmt, clippy and `--lib` of crates touched are the empty set; `rcfd-mcp --lib` runs in L1.
Each check is run once. The docs show_view sentence and the quiet-f995 comments stay as they are.

## Mutation (rule 16)

| Id | Mutation | Reach | Catcher |
| --- | --- | --- | --- |
| M3 | `case_field_html` takes the oldest run of the case (the least `created`, then the least id) in place of `followed_run`; the replacement text of ADR 1070's M3, its comment `// MUTATION M3b` | panel 0 of ADR 1075's view Z | U3 (the `_a1` function) |

Applied to a copy of HEAD made by `git archive HEAD` in the scratch folder by the script `mutate.py` of the scratch folder
(id `M3b`), which asserts that the replaced text (`match followed_run(runs, &kase) {`) is present exactly once and the
mutated text, with `MUTATION M3b`, present after; compiled in a fresh target folder (`cargo test --release -p rcfd-mcp
--test export_view_f1006_u3 --no-run`), then the catcher alone, once. The committed patch is ADR 1075's, unchanged; L3
checks that it applies.

## Decision rule

**done** for F-1006 if every check above (R, C0, S, U3, L1, L3) is met in its registered run with no amendment of this
ADR, and M3 is caught by U3; **partial** otherwise, naming the check that missed or M3 not caught.

## What is not covered

ADR 1070's list, unchanged. ADR 1070's other checks are not run again: the product code is that of 7dd53bed, where they
were met (C0 of ADR 1075).
