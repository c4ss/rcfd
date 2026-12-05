# ADR 1036: F-993 registration: the checks of ADR 1032 run again unamended

Status: **REGISTERED 2026-12-05, written before any run of its checks.** Rule 13 applies: this registration has no clause of
its own; it follows a miss of F-993. Before this text the branch was at 4e8a38fd
(`4e8a38fdf8ff7ca30f3cd85f5600ad010303a879`), and `df -h /e` gave 417 GB free on E:. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the lead's message of
2026-12-05 (rule 13), within the brief `docs/adr/briefs/f993-export-page-integer-steps.md`
([the brief](briefs/f993-export-page-integer-steps.md)), and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f993-export-page-integer-steps`. Scratch folder
`E:/projects/cfd/w49i-work/f993-export-page-integer-steps-scratch`; `CARGO_TARGET_DIR` is its `target`, set in every shell
that builds, tests or packages; `CARGO_BUILD_JOBS=8`.

Size (agent): done; 0; 2; 0; 20000

## Why

[ADR 1032](1032-f993-registration-export-page-integer-steps-and-the-whole-e2e.md) met every check of the acceptance in its
registered run. Its verdict was partial for one reason: the registered `cargo fmt -p rcfd-workspace --check` missed on
the new test file `view_f993.rs`, and amendment 1 formatted it (whitespace only, a69a07f0). This registration runs ADR
1032's checks once more on the head 4e8a38fd, with their limits unchanged. It changes no code and no test.

## What was read

The rules (version 6), AGENTS.md and the brief, read in full at the start of this conversation; ADR 1032 in full, as
written in this conversation, with its amendment 1 and addendum 1; the lead's message; `scripts/fmt_check.py` lines 1 to
40 (it does what `cargo fmt -p <crate> -- --check` does, in batches). Its spelling was tested on another crate
(`python scripts/fmt_check.py rcfd-tsstore`, exit 0). `git diff --stat a69a07f08 4e8a38fdf -- crates apps` is empty: the
code and tests at the head are those formatted by amendment 1 of ADR 1032.

## Checks (rule 14)

Each run once, in this order, at the head that commits this file (whose code and tests are 4e8a38fd's). Every row of ADR
1032 keeps its check, limit, source and kind; the only change is step 0's command for the format, which the lead named.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S0a | `python scripts/fmt_check.py rcfd-workspace` | exit 0 | ADR 1032 L5; rule 7 | pass | exact | code verification |
| S0b | `cargo clippy -p rcfd-workspace --all-targets -- -D warnings` | exit 0 | ADR 1032 L5; rule 7 | pass | exact | code verification |
| T1 | in `cargo test --release -p rcfd-workspace --lib` | as ADR 1032 T1: 11 of 11 | ADR 1032 T1 | pass | exact | code verification |
| T2 | the same run | as ADR 1032 T2 | ADR 1032 T2 | pass | exact | code verification |
| L2 | the same `--lib` run; `cargo test --release -p rcfd-mcp --test export_view_f980 --test export_view_f996 --test canvas_process_f978 --test canvas_follow_f986 --test canvas_picture_f984` | 0 failed; ignored records stay ignored | ADR 1032 L2 | pass | exact | unchanged default output |
| L3 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | ADR 1032 L3; rule 3 | pass | exact | unchanged default output |
| F1 to F6, N1, L1 | after `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp -p rcfd-workspace`, `npm run build` and `npm run package:dir` in `apps/studio-web`: `npx playwright test tests/e2e/export-view-f993.spec.ts tests/e2e/export-view-f980.spec.ts tests/e2e/export-view-f996.spec.ts --project=electron`, `RCFD_MCP_BIN` the target's `rcfd-mcp.exe` | as ADR 1032 F1 to F6, N1 and L1 (17 tests, 0 failed) | ADR 1032 D3 of ADR 0823; F-993 acceptance | pass | exact | code verification |
| L4 | `git diff --name-only 4e8a38fdf8ff7ca30f3cd85f5600ad010303a879 <head>`, and `git diff --name-only d61db7d5aaaed4d46651dc28346a9e539159c710 <head>` | the first: only this ADR and `docs/roadmap/proposals/1036-F-993.json`; the second: ADR 1032's D1 files, ADRs 1032 and 1036 and the two proposals | ADR 1032 L4 | as stated | exact | unchanged default output |
| L5 | `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1147 docs/roadmap/proposals/1036-F-993.json`; `python scripts/process_report.py --check` | pass; pass; only a generated file not current | ADR 1032 L5; rule 7; rule 9 | pass | exact | code verification |

### Mutations (rule 16)

As registered in ADR 1032, each on a new `git archive` copy of the head, restored after: M1 (the committed patch, with its
`expect-fail` command, `--target-dir target/mutation` in the copy) must fail T1 and T2; M2 (M1's `rcfd-mcp` built in the
copy, the new spec run with `RCFD_MCP_BIN` set to it) must fail F1 to F5; M3 (the field's `data-step` with `.0`) must
fail T2.

## Decision rule

**done** for F-993 if every check above is met in its one run with no amendment and M1 to M3 are each caught;
**partial** otherwise, naming the check.

## Addendum 1: results (2026-12-05)

Written after the runs; nothing above is changed. Written by Claude Opus 5.5 (`claude-opus-5-5`). Release profile,
`CARGO_TARGET_DIR` the scratch folder's `target` in every shell that built, tested or packaged (the packaging took the
engine from it), 8 build jobs. Commits: 091027f8 (this registration, alone), then this addendum and the proposal. CPU
load (`LoadPercentage`): 71 to 90 % at S0a, 66 to 73 % at clippy, 87 to 99 % at `--lib`, 97 to 99 % at the named tests,
97 to 100 % at `baseline_hashes`, 100 % at the builds and the packaging, 100 % at the start and 96 % at the end of the
Playwright run, 13 to 99 % at the mutations. Deviations: none; each check run once, no amendment.

| Id | Limit | Measured | Met |
|---|---|---|---|
| S0a | exit 0 | exit 0 (25 target files in 1 batch) | yes |
| S0b | exit 0 | exit 0 | yes |
| T1, T2 | as ADR 1032 | both passed (`rcfd-workspace --lib` 30 passed, 0 failed) | yes |
| L2 | 0 failed | `--lib` 30 passed; `canvas_follow_f986` 1, `canvas_picture_f984` 1, `canvas_process_f978` 1 (1 ignored), `export_view_f980` 4 (2 ignored), `export_view_f996` 2 (1 ignored) passed | yes |
| L3 | pass | `baseline_hashes` 3 passed, 1 ignored | yes |
| F1 to F5 | 0 differ, integers, 0 other requests | each 0, 0, 0; 78 values compared | yes |
| F6 | theme equal; 0 literals | `Archivo, "Helvetica Neue", Arial, sans-serif`, `rgb(29, 58, 95)`, `rgba(0, 0, 0, 0)` on both; 0 | yes |
| N1 | at least 1 | 1 | yes |
| L1 | the two unedited specs pass | 6 and 4 passed; the run 17 passed, 0 failed, 44.0 s | yes |
| L4 | as stated | from 4e8a38fd to the head: this ADR and `docs/roadmap/proposals/1036-F-993.json` only; from d61db7d5: ADR 1032's D1 files, ADRs 1032 and 1036 and the two proposals | yes |
| L5 | pass; pass; only a generated file not current | in the report (run after this addendum) | see the report |

| Mutation | Caught by |
|---|---|
| M1 (the committed patch and its command, on a `git archive` copy of 091027f8) | T1 (8 of 11) and T2; exit 101 |
| M2 (M1's `rcfd-mcp`, the new spec) | F1 to F5, each at the monitor's step (e.g. "page panel 5 monitor step: 278.0"); E6 and N1 passed; 5 failed, 2 passed |
| M3 (the field's `data-step` with `.0`) | T2 (`X1 data-step=278.0` and three more); exit 101 |

Actual size: done; 0 further registrations; 2 heavy runs (the Playwright run with the Studio's build; the copy's build and
M2's run); 0 questions; about 20 000 bytes read.

Decision by the registered rule: **done**. Every check was met in its one run with no amendment, and M1 to M3 were each
caught.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1036, 2026-12-05, done: ADR 1032's checks run again unamended on its head (rule 13): fmt (scripts/fmt_check.py) and clippy clean; T1, T2 and the existing tests pass; baseline_hashes unchanged; the new spec runs ADR 0823's E1 to E6 on X1 to X5 each on its own, 78 values equal, every step and count integer text, 0 requests beyond the page's file, the theme equal, N1 counted; ADR 0823's spec passes unedited; M1 to M3 caught.

The same entries are `docs/roadmap/proposals/1036-F-993.json`.

## Open questions for the maintainer (addendum)

None.
