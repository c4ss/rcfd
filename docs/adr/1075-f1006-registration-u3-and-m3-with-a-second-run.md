# ADR 1075: F-1006 registration: U3 and M3 with a second run of the case

Status: **REGISTERED 2026-12-05, written before any change of this work and before any run of its checks.** Before this
text no file of the repository was changed by this work. Results go in addenda at the end; nothing above them is changed
after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead, on the lead's word of 2026-12-05 under
rule 13: a follow-up of F-1006 with no acceptance clause of its own, which closes the gap of
[ADR 1070](1070-f1006-registration-adr-1040-on-the-current-base.md) and is registered under that item. It answers the
brief `docs/adr/briefs/f1006-export-page-pictures.md` ([the brief](briefs/f1006-export-page-pictures.md)), carries the
design of [ADR 1040](1040-f1006-registration-pictures-mesh-pictures-and-case-field-panels-in-an-exported-page.md) as
ADR 1070 restated it, and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6.
Branch `f1006-export-page-pictures`, at 74376cc0ab5ef93c21303bd4c04bcf0c91e117ff (ADR 1070's addendum). The product code
is that of ADR 1070's code commit 7dd53bed78d67b7d95245c88caea3ed3f461476e; the base of the roadmap proposal stays
53edc37ed18da26c19975ddc4ec7da365bc39e5c. Scratch folder `E:/projects/cfd/w49i-work/f1006-export-page-pictures-scratch`.

Size (agent): done; 0; 0; 0; 15000

## Why

ADR 1070 decided **partial**: every check was met, but its mutation M3 (`case_field_html` takes the oldest run of the case
in place of `followed_run`) was not caught by its catcher U3, because every case of the registered set has exactly one run,
so the oldest run of a case is its newest. This registration adds, in the test set-up only, a second and later run of
`cases/cavity-re100.toml`, then runs U3 and M3 once each.

## What was read

ADR 1070 in full (written in this conversation, with its addendum), ADR 1040, AGENTS.md, the rules and the brief, earlier
in this conversation; the folder `example-projects/quick-start/runs/r-20261028T152641-f8c2` (its file list; the files that
name its id: `run.json`, `events.jsonl`, `log.txt`); `Workspace::run_entries` (view.rs 2064 to 2067, `list_runs` with
limit 1000) and `followed_run` (the newest `created`, then the greatest id). Bytes read beyond ADR 1070's: about 5 000.

## Design

No product code changes: nothing under `crates/*/src` or `apps/studio-web/src` (check C0). The design is ADR 1070 D4
(and D1 to D3, unchanged), at 7dd53bed.

The set-up change, the only change of this work beside this ADR, its addendum, the proposal file and the committed patch:
a new test file `crates/rcfd-mcp/tests/export_view_f1006_u3.rs`, whose project is ADR 1070's f1006 project (the same copy
as `export_view_f1006.rs` makes) with one addition:

- the folder `runs/r-20261028T152641-f8c2` copied to `runs/r-20261205T120000-f106` (the id later than f8c2 by the id rule
  and by time), in which every occurrence of the text `r-20261028T152641-f8c2` in `run.json`, `events.jsonl` and
  `log.txt` is replaced by `r-20261205T120000-f106`, and `run.json`'s `created` is set to `2026-12-05T12:00:00.000000000Z`
  (the original's is `2026-10-28T15:26:41.560064700Z`). The store and every other file are copied byte for byte.

No existing test or spec is edited. The unit test U3 of `pictures.rs` is not edited either (it is product-crate source
under C0); the U3 of this registration is the same check, with the same limit, through the `rcfd-mcp` binary:

- the f1006 project with the second run, an `rcfd-mcp --project` process;
- set-up guard S: `list_runs` reports exactly two runs of `cases/cavity-re100.toml`, f8c2 and f106, with different
  `created`; `want(case)` is the run of the case that `followed_run`'s rule picks from that reply (the newest `created`,
  then the greatest id), which must be f106 for RE100;
- `export_view` of the view Z of three panels: 0 `field` {case RE100, `p`}, 1 `field` {case
  `cases/fan01-passage-upwind.toml`, `p`}, 2 `field` {case `cases/norun.toml`, `p`}; and `export_view` of the view W of
  two panels: 0 `field` {run `want(RE100)`, `p`}, 1 `field` {run `want(fan case)`, `p`};
- the field arm's glance of a run is read from W's page as the text from `<div class="xv-field"` to the end of its line
  (the glance ends with its newline, ADR 1070 D4).

## Checks (rule 14)

Release profile, `CARGO_TARGET_DIR` in the scratch folder, `CARGO_BUILD_JOBS=8`; `cargo build --release -p rcfd-cli -p
rcfd-runner -p rcfd-mcp -p rcfd-workspace` first. HEAD below is this work's commit that adds the test file and the patch.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R | this registration is the first commit of this work, alone, before any change | first and alone | rule 1 | as stated | exact | code verification |
| C0 | `git diff --name-only 7dd53bed78d67b7d95245c88caea3ed3f461476e HEAD -- crates apps/studio-web/src` | only `crates/rcfd-mcp/tests/export_view_f1006_u3.rs` and `crates/rcfd-mcp/tests/export_view_f1006_u3.mutation.patch`; no file under `crates/*/src` or `apps/studio-web/src` | the lead's word (no product code change); rule 3 | as stated | exact | unchanged default output |
| S | the set-up guard of U3 (above) | two runs of RE100 with different `created`; `want(RE100)` f106 | this ADR's design (the oldest and newest runs differ) | as stated | exact | code verification |
| U3 | `export_view_f1006_u3.rs` `u3_f1006_a_case_field_panel_is_the_newest_of_two_runs`: Z and W exported | ADR 1070 U3 unchanged: each case panel's `data-follow-run` equal to `want`; the wrapper's inner text byte for byte the `field` arm's glance of that run (from W); for `norun` `data-follow-run=""` and no `<svg>` in its wrapper | acceptance (a4); ADR 0859 finding 2; ADR 1070 U3 | as stated | exact | code verification |
| L1 | unedited rcfd-mcp tests of ADR 1070 L1: `rcfd-mcp --lib`, `export_view_f980`, `export_view_f996`, `export_fonts_f994`, `canvas_view_f976`, `canvas_live_f979`, `canvas_layout_f977`, `canvas_process_f978`, `show_view_section_f1007`, `show_view_description_f1005`, `project_list_f270`, `tool_list_f275`; and `export_view_f1006` | pass (their ignored records as written) | rule 3; rule 7 | pass | exact | unchanged default output |
| L3 | `python scripts/fmt_check.py rcfd-mcp`; `cargo clippy -p rcfd-mcp --all-targets -- -D warnings`; `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1154 docs/roadmap/proposals/1075-F-1006.json`; `git apply --check` of the new patch; `python scripts/process_report.py --check` | clean; pass; only a generated file not current may fail | rule 7; rule 9; rule 16 | pass | exact | code verification |

Each check is run once. The docs show_view sentence of `docs/mcp-tools.md` and the comments of `quiet-f995.spec.ts`
stay as they are; that change waits for the maintainer (ADR 1070's follow-up).

## Negative control and mutation (rule 16)

Control: the `norun` panel of U3 (a case with no run draws no picture).

| Id | Mutation | Reach | Catcher |
| --- | --- | --- | --- |
| M3 | `case_field_html` takes the oldest run of the case (the least `created`, then the least id) in place of `followed_run` | panels 0 and 1 of Z | U3 |

M3 is ADR 1070's M3, the same replacement text: applied to a copy of HEAD made by `git archive HEAD` in the scratch
folder by a script that asserts the replaced text is present exactly once and the mutated text present after; compiled in
a fresh target folder (`cargo test --release -p rcfd-mcp --test export_view_f1006_u3 --no-run`), then the catcher alone,
once. It is committed as `crates/rcfd-mcp/tests/export_view_f1006_u3.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-mcp --test export_view_f1006_u3 --target-dir target/mutation`.

## Decision rule

**done** for F-1006 if every check above (R, C0, S, U3, L1, L3) is met in its registered run with no amendment of this
ADR, and M3 is caught by U3; with ADR 1070's checks all met and its M1, M2, M4 and M5 caught, every check and mutation of
F-1006 is then met or caught. **partial** otherwise, naming the check that missed or M3 not caught.

## What is not covered

ADR 1070's list, unchanged. E1 is not run again: the product code is that of 7dd53bed, where E1 was met.

## Amendment 1 (2026-12-05): U3's set-up asked `list_runs` for more than its maximum

Written after the registered run of S and U3 and before any corrected run; nothing above is changed. Under rule 2 (a
defective set-up gets a corrected test by an amendment, committed before the corrected run; the old test stays as an
ignored record).

The registered run of `export_view_f1006_u3` (code commit dd268c9277de5d8eff214463b3d13486286c1aa3) failed in its
set-up, before S or U3 was evaluated: the test called the `list_runs` tool with `limit` 1000, and the tool refuses it
(`-32602`, "'limit' is above the maximum 100"). The design copied `run_entries`'s internal call (`answer("list_runs",
{limit: 1000})`), which does not pass through the tool's argument check. S and U3 were not measured; the run is recorded
as a set-up failure, not as a miss of either limit.

The correction: a new test function `u3_f1006_a_case_field_panel_is_the_newest_of_two_runs_a1` in the same file, equal to
the registered one except that `list_runs` is called with `limit` 100 (the tool's maximum; the project holds 6 runs). The
registered function stays, unchanged in its body, as an ignored record (`#[ignore = "ADR 1075 amendment 1: ..."]`). Every
limit of S and U3 is unchanged. The corrected test is run once; M3 is run once, as registered, with the corrected test as
U3. The committed patch is unchanged (its command runs the file, where only the corrected test is not ignored).

By the decision rule this amendment makes the outcome **partial** whatever the corrected run gives.
