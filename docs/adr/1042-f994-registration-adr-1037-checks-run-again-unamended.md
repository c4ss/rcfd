# ADR 1042: F-994 registration: the checks of ADR 1037 run again unamended, with the tests as amended

Status: **REGISTERED 2026-12-05, written before any run of its checks.** Rule 13 applies: this registration has no clause
of its own and remedies the verdict of ADR 1037. Before this text the branch was at
426bad2353db17ad138fd81ac912e0ae1d6937c7, and `df -h /e` gave 408 GB free on E:. Step 0 was run at that commit:
`python scripts/fmt_check.py rcfd-workspace rcfd-mcp` exit 0, `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets
-- -D warnings` exit 0. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the lead's message of
2026-12-05 (rule 13), within the brief `docs/adr/briefs/f994-export-page-archivo-fonts.md`
([the brief](briefs/f994-export-page-archivo-fonts.md)), and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f994-export-page-archivo-fonts`. Scratch folder
`E:/projects/cfd/w49i-work/f994-export-page-archivo-fonts-scratch`; `CARGO_TARGET_DIR` is its `target`, set in every
shell; `CARGO_BUILD_JOBS=8`.

Size (agent): done; 0; 2; 0; 20000

## Why

[ADR 1037](1037-f994-registration-archivo-fonts-embedded-in-an-exported-page.md) met every check of F-994's acceptance and
caught M1 to M4, but two checks held only after amendments of the tests' own set-up (amendment 1: K1 to K3 read the
page's style to its end; amendment 2: F3's ranges compared as code points, F3a). Its rule asked for no amendment, so its
verdict was partial. This registration runs ADR 1037's checks once more at 426bad23, with the tests as they now stand,
no limit changed, and no code or test changed.

## What was read

The rules (version 6), AGENTS.md and the brief, read in full at the start of this conversation; ADR 1037 in full, as
written in this conversation; the lead's message. No source beyond those; no reference value. Compilation beforehand:
each of M1 to M4 was compiled on a `git archive` copy of e0ad77ee (ADR 1037 addendum 1), and
`git diff e0ad77ee3 426bad23 -- crates/rcfd-workspace apps/studio-web/src apps/studio-web/scripts apps/studio-web/package.json`
is empty, so the mutated code is the same.

## Checks (rule 14)

The tests are those of ADR 1037 as they stand at 426bad23. The records stay records and are not checks: the ignored
`k1_k2_k3_z1_the_page_carries_the_studio_fonts_as_data` and the skipped F3 of `export-fonts-f994.spec.ts`. Each check
is run once. Limits, sources and estimates are ADR 1037's.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K1 | `cargo test --release -p rcfd-mcp --test export_fonts_f994` (the test `k1_k2_k3_z1_a1_...`): the page of X1's `@font-face` rules | 9 of 9 as ADR 1037 K1 | F-994 acceptance; ADR 1037 K1 | 9 of 9 | exact | code verification |
| K2 | the same test: references, the CSP literal, the control | as ADR 1037 K2 | F-994 acceptance; ADR 1037 K2 | pass | exact | code verification |
| K3 | the same test: the licence | as ADR 1037 K3 | OFL 1.1 condition 2; ADR 1037 K3 | equal | exact | code verification |
| S1 | `npm run fonts:export` in `apps/studio-web`, then `git status --short` | exit 0; empty | ADR 1037 S1 | empty | exact | code verification |
| F1 | e2e `export-fonts-f994.spec.ts`, F1 | 3 of 3 as ADR 1037 F1 | F-994 acceptance; ADR 1037 F1 | 3 of 3 | exact | code verification |
| F2 | the same run, F2 | 0 other requests; 9 faces, none in error, one loaded per weight | F-994 acceptance; ADR 1037 F2 | 0; 9; 0 | exact | code verification |
| F3a | the same run, F3a | 9 of 9 both ways, ranges as code points | F-994 acceptance; ADR 1037 amendment 2 | 9 of 9 | exact | code verification |
| F4 | the same run, F4 (negative control) | 3 of 3 not Archivo without the faces | F-994 acceptance; ADR 1037 F4 | 3 of 3 | exact | code verification |
| Z1 | the sizes printed by K1's test and the e2e | recorded | ADR 1037 Z1 | about 414 000 bytes | - | code verification |
| L1 | `export_view_f980`, `export_view_f996`, `canvas_process_f978`, `canvas_follow_f986`, `canvas_picture_f984`; `rcfd-mcp --lib`, `rcfd-workspace --lib` | pass, the ignored records ignored | rule 2; tolerance table "Bit-identity of default output" | pass | exact | unchanged default output |
| L2 | `export-view-f980.spec.ts` and `export-view-f996.spec.ts`, unedited, in the same Playwright run as F1 to F4 | every test passes | rule 2; ADR 0823 E1 to E6 | pass | exact | unchanged default output |
| L3 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table "Bit-identity of default output" | pass | exact | unchanged default output |
| L4 | `git apply --check` of the nine committed mutation patches that touch `view.rs` (the eight of ADR 1037 L4 and `export_fonts_f994.mutation.patch`) | 9 of 9 apply | rule 16 | 9 of 9 | exact | unchanged default output |
| L5 | `python scripts/fmt_check.py rcfd-workspace rcfd-mcp`; clippy of both `--all-targets -D warnings`; `npm run typecheck` in `npm run build`; `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1148 docs/roadmap/proposals/1042-F-994.json`; `python scripts/process_report.py --check` | clean; pass; only a generated file that is not current may fail | rule 7; rule 9 | pass | exact | code verification |
| N1 | `git diff --name-only 426bad23 <head>` at the end, both fixed commits | only this ADR and `docs/roadmap/proposals/1042-F-994.json` | rule 13 (no code or test change) | 2 files | exact | unchanged default output |

The e2e run: `npm run build && npm run package:dir` in `apps/studio-web` (after S1), then one `npx playwright test` of
the three spec files with `RCFD_MCP_BIN`, `RCFD_BIN` and `CARGO_TARGET_DIR` set to the scratch target, built at 426bad23.
CPU load recorded at each timed run.

### Mutations (rule 16)

M1 to M4 of ADR 1037, unchanged, each on a `git archive` copy of 426bad23 in the scratch folder with a fresh target
folder of its own (`target-m1` to `target-m4`, made empty before the build), so the mutated code is what is built and
run: `cargo test --release -p rcfd-mcp --test export_fonts_f994 --target-dir <its folder>`. Each must fail: M1 (latin
700 payload the latin 400 file) K1; M2 (CSP without `font-src data:`) K2; M3 (no font faces) K1; M4 (no licence) K3.
M1 stays committed as `export_fonts_f994.mutation.patch`.

## Decision rule

**done** if K1 to K3, S1, F1, F2, F3a, F4 and L1 to L5 and N1 are met in this run with no amendment, Z1 is recorded and
M1 to M4 are each caught by the check named; **partial** otherwise, naming the check that missed or did not run.

## Open questions for the maintainer

None.
