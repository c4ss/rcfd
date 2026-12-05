# ADR 1050: F-1147 registration: ADR 1048's checks run again, unamended

Status: **REGISTERED 2026-12-05, written before any run of its checks.** No code and no test is written for it. Before this
text only a dry run of the mutation guards was made (below, "What was done before"); nothing was compiled or run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. A follow-up of a miss, registered under
its item by rule 13 of `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. It answers the
brief `docs/adr/briefs/f1147-planar-pair-in-preview.md` ([the brief](briefs/f1147-planar-pair-in-preview.md)) and the
lead's instruction of 2026-12-05 that took [ADR 1048](1048-f1147-registration-planar-pair-in-the-mesh-tools.md)'s
questions Q1 (b) and Q2 (b) on the maintainer's standing instruction of 2026-11-26 (go with the recommended option
always). Branch `f1147-planar-pair-in-preview`; the code and tests run are those of `e46b2d4e`
(`e46b2d4e9738e6b55a48dea35f35a50744cc2b09`), unchanged. Scratch folder
`E:/projects/cfd/w49i-work/f1147-planar-pair-in-preview-scratch`.

## Why

ADR 1048 (F-1147) came out partial: CA1, NG1 and S1 were met only after its amendment 1 (a defective set-up), and D2
missed because `rcfd-mcp`'s `case_facts_adr0737` test `c2_dry_run_writes_nothing_and_its_set_is_the_runs` panicked in
its set-up: `rcfd-runner.exe` was not built beside `rcfd-mcp` in the agent's target folder. This registration runs ADR
1048's checks as amended (the corrected tests `k0b_`, `cab_`, `ngb_`; the registered `k0_`, `ca_`, `ng_` stay ignored
records), with the limits, set-ups and expected values of ADR 1048 unchanged, after building the binaries first. The
acceptance of F-1147 and its clauses b1 to b6 are those of ADR 1048.

## What was read

AGENTS.md, the rules (version 6) and the brief, each in full, at the start of this work; ADR 1048 in full (written in
this work); `crates/rcfd-mcp/tests/common/mod.rs` at `binaries()` (lines 141 to 154: `rcfd` and `rcfd-runner` must be
beside `rcfd-mcp`).

## What was done before

A dry run of the guards, no compile: a `git archive` copy of `e46b2d4e` in the scratch folder (`mut2`, made a git
repository); MU1's patch `git apply --check` passes; each of MU2 to MU8's text anchors occurs exactly once in its file and
its mutated text is not yet present; the copy is clean. The target folder of the mutation runs, `target-mut2`, does not
exist yet (fresh).

## Checks

All in release, `CARGO_TARGET_DIR` the scratch folder's `target`, `CARGO_BUILD_JOBS=8`. The tests and their limits are ADR
1048's (its table and amendment 1); each row below is run once.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B0 | set-up | `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`, then `rcfd.exe`, `rcfd-runner.exe` and `rcfd-mcp.exe` present in `target/release` | exit 0; the three present | `crates/rcfd-mcp/tests/common/mod.rs` `binaries()`; ADR 1048 addendum 1 (the cause of D2's miss) | as stated | 1 | code verification |
| PV1 | b1 | `pv_mesh_preview_is_the_run_mesh` | ADR 1048 PV1 | ADR 1048 PV1 | met | 1 | code verification |
| PV2 | b1, b3 | `pv_mesh_preview_is_the_run_mesh` | ADR 1048 PV2 | ADR 1048 PV2 | met | 1 | code verification |
| NC1 | b1 (control) | `pv_mesh_preview_is_the_run_mesh` | ADR 1048 NC1 | ADR 1048 NC1 | held | 1 | code verification |
| RF1 | b2 | `rf_refine_doubles_both_blocks` | ADR 1048 RF1 | ADR 1048 RF1 | met | 1 | code verification |
| RF2 | b2 | `rf_refine_doubles_both_blocks` | ADR 1048 RF2 | ADR 1048 RF2 | met | 1 | code verification |
| FC1 | b3 | `fc_case_facts_count_the_run_mesh` | ADR 1048 FC1 (`h` relative `<= 1e-12`) | ADR 1048 FC1 | met | 1 | code verification |
| FC2 | b3 | `fc_case_facts_count_the_run_mesh` | ADR 1048 FC2 | ADR 1048 FC2 | met | 1 | code verification |
| CA1 | b4 | `cab_catalogue_names_the_generators_the_run_accepts` | ADR 1048 CA1 | ADR 1048 CA1, amendment 1 | met | 1 | code verification |
| CAN | b4 (control) | `cab_catalogue_names_the_generators_the_run_accepts` | ADR 1048 CAN | ADR 1048 CAN | held | 1 | code verification |
| NG1 | b5 | `ngb_cases_without_the_pair_keep_the_old_rule` | ADR 1048 NG1 | ADR 1048 NG1, amendment 1 | met | 1 | unchanged default output |
| S1 | b5 | `k0b_outputs_of_cases_without_the_planar_pair` on `e46b2d4e` (command 1) against the same file on a `git archive` copy of 57cceefd with the file copied in, in a fresh target folder `target-base2`; the `K0 ` lines compared by the scratch script `s1.py` | ADR 1048 S1: the same number of lines, exactly one differs, `K0 catalogue sliding`, by the need text only | ADR 1048 S1; rule 3 | met | 1 | unchanged default output |
| D1 | b5 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass, unedited | rule 3 | pass | 1 | unchanged default output |
| D2 | b5 | `cargo test -p rcfd-api --release --lib` and the named files of ADR 1048 commands 3 and 4, unedited | 0 failed | rule 2, rule 3 | 0 failed | 1 | unchanged default output |
| S2 | b6 | `git diff --stat e46b2d4e <head>` | only this ADR and `docs/roadmap/proposals/1050-F-1147.json` | the lead's instruction (no code or test change) | as stated | 1 | unchanged default output |
| P1 | b5 | every committed `*.mutation.patch` of `crates/rcfd-api/tests` applies to the head (`git apply --check`) | all apply | rule 16 | all apply | 1 | code verification |
| MU | b1 to b5 | MU1 to MU8 of ADR 1048 (with amendment 1's catchers) on the copy `mut2` of `e46b2d4e`, fresh target folder `target-mut2`, each guarded (the mutated text present after it is applied), shown by `git diff --stat`, compiled, run once with `cargo test -p rcfd-api --release --target-dir <scratch>/target-mut2 --test planar_pair_tools_f1147 --no-fail-fast -- --nocapture`, restored | each caught by a test ADR 1048 names for it | rule 16; ADR 1048 | caught | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case.

The run, each command once, in this order:

0. B0; then `python scripts/fmt_check.py rcfd-api` and `cargo clippy -p rcfd-api --release --all-targets -- -D warnings`
   (rule 7; not checks of the table)
1. `cargo test -p rcfd-api --release --test planar_pair_tools_f1147 --test planar_pair_defaults_f1147 --no-fail-fast --
   --nocapture`
2. `cargo test -p rcfd-api --release --lib`
3. `cargo test -p rcfd-api --release --no-fail-fast --test baseline_hashes --test mesh_preview_adr0732 --test
   case_facts_adr0737 --test case_facts_estimate_adr0812 --test case_facts_estimate_files_adr0844 --test
   case_facts_estimate_cgrid_adr0846 --test sliding_planar_case_f729 --test sliding_case_f303 --test sliding_sector_case_f711
   --test ui_byte_identity_adr0730`
4. `cargo test -p rcfd-mcp --release --no-fail-fast --test list_features_f1026 --test case_facts_adr0737` and `cargo test
   -p rcfd-cli --release --test check_refine_adr0737`
5. S1's base side; S2; P1; the mutations (`python mutate2.py` in the scratch folder).

After the addendum: `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check
--start 1151 docs/roadmap/proposals/1050-F-1147.json` and `python scripts/process_report.py --check`.

## Size

Size (agent): done; 0; 0; 0; 60000

(Expected done: the code met every row of ADR 1048 once corrected; the one failure was a binary not built. No further
registration, no heavy run, no question. Bytes read: ADR 1048 and the test helper, about 60000.)

## Decision rule

- **done** for F-1147: B0, PV1, PV2, RF1, RF2, FC1, FC2, CA1, NG1, S1, D1, D2, S2, P1 met in this one run with no
  amendment of this registration; the controls NC1 and CAN held; each of MU1 to MU8 caught by a test ADR 1048 names for it.
- **partial**: otherwise (a row missed, recorded with its number and cause; a row not run; a row met only after an
  amendment; a control not held; a mutation not caught).

## What is not covered

What ADR 1048 does not cover. The registry's `sliding` entry (ADR 1048 Q1, answered (b)) is the lead's next registry
item, not this branch's.

## For the lead: roadmap entries

Written in the addendum after the run.

## Addendum 1: results (2026-12-05)

The run was made once, with no amendment, on the registration commit `8e05a2f5`
(`8e05a2f584865d278d9247012a778c4fbecea334`, over `e46b2d4e`: no code or test changed). B0's build exited 0 in 4 s: the three binaries were already in
the target folder (`rcfd-runner.exe` and `rcfd.exe` written at 06:43 by an earlier cargo command of this work, after ADR
1048's D2 run). fmt (`scripts/fmt_check.py rcfd-api`, 336 files) and clippy (`-D warnings`, all targets) exited 0.

| Id | Limit | Measured | Met |
|---|---|---|---|
| B0 | exit 0; three binaries | exit 0; `rcfd.exe`, `rcfd-runner.exe`, `rcfd-mcp.exe` present | met |
| PV1 | ADR 1048 PV1 | PA, PB, PC0, PD: the preview is the run's mesh (288, 34, 48, 48 cells; the same hashes as ADR 1048's run) | met |
| PV2 | ADR 1048 PV2 | counts 288, 34, 48, 48 equal the run's; zone `rotor` 160, 20, 24, 24 | met |
| NC1 | differs | 320 against 288; 40 against 34 | met (control held) |
| RF1 | ADR 1048 RF1 | all four as registered; `cells_after` 1152, 136, 192, 192 | met |
| RF2 | ADR 1048 RF2 | 288 to 1152, three edits, `stator_nx` 32, the preview 1152 cells equal to the refined run mesh | met |
| FC1 | equal; `h` `<= 1e-12` | equal; largest relative `h` difference 2.5e-15 | met |
| FC2 | as stated | facts at 288; `TooLarge { cells: 288, limit: 287 }` | met |
| CA1 | sets equal; phrases | named = accepted = the three generators; both phrases | met |
| CAN | sets differ | the base's need names two | met (control held) |
| NG1 | ADR 1048 NG1 | 32, 40, 128, 128; facts and refine 32, 40; `has_planar_sliding` false | met |
| S1 | one line, the need only | 181 and 181 `K0 ` lines (base in the fresh `target-base2`); one differs, `K0 catalogue sliding`, by the need text only | met |
| D1 | pass | `baseline_hashes` 3 passed, 1 ignored | met |
| D2 | 0 failed | `--lib` 160 passed; command 3: 10 files, 0 failed; command 4: `list_features_f1026` 7, `case_facts_adr0737` (rcfd-mcp) 3, `check_refine_adr0737` 1 passed, 0 failed | met |
| S2 | this ADR and the proposal | `git diff --stat e46b2d4e 8e05a2f5`: this ADR only (the proposal is added in this addendum's commit) | met |
| P1 | all apply | 60 of 60 | met |
| MU | each caught | MU1 `pv_`, `fc_`; MU2 `rf_`; MU3 `rf_`; MU4 `fc_`; MU5 `cab_`; MU6 `ngb_`; MU7 `ngb_`; MU8 `pv_`, `fc_` (copy `mut2` of `e46b2d4e`, fresh `target-mut2`, each guarded, compiled, run once, restored clean) | met |

Deviations: none. Not run: `npm test` (not touched).

Size (actual): done; 0; 0; 0; 60000

Decision by the registered rule: **done** for F-1147. Every row met in this one run with no amendment, the controls held,
each of MU1 to MU8 caught by a test ADR 1048 names for it; the defaults are bit-identical (D1, D2, NG1, S1).

### For the lead: roadmap entries

> Status of F-1147: done.

> Note: ADR 1050, 2026-12-05, done: ADR 1048's checks as amended run again unamended with rcfd-runner built: the mesh preview, the case facts and refine x2 read a case with the planar sliding pair as the run's mesh (288, 34, 48, 48 cells, refinements 4x exactly, stator_nx doubled), list_features names box_2d as the run accepts it, cases without the pair give the same bytes (181 lines at base and head, the catalogue's need the one change; baseline_hashes and the named suites pass); MU1 to MU8 caught.
