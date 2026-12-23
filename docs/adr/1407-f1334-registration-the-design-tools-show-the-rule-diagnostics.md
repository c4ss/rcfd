# ADR 1407: F-1334 registration: the design tools show the rule diagnostics

Status: **REGISTERED 2026-12-23, written before any code of F-1334 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief [f1334-design-tools-warnings](briefs/f1334-design-tools-warnings.md) (`docs/adr/briefs/f1334-design-tools-warnings.md`) and under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1334-design-tools-warnings` from 3cb7dd40b, the tip of `lead-batch19-1223` (the base). Scratch folder `E:/projects/cfd/w49i-work/f1334-design-tools-warnings-scratch`.

Size (agent): done; 0; 0; 0; 110000

## Acceptance (the lead's, in the brief)

- **a1** Every `design.*` command that runs a case returns the field `rules` of `rcfd study` and `rcfd map` (ADR 1400), in the service and through MCP.
- **a2** For each point the ids equal those of `rcfd check` with that point's setting, in the same order, in and outside project mode, information rules included.
- **a3** Rule errors act as today.
- **a4** Every existing field, table, ledger entry and exit code is unchanged, shown by a comparison of base and branch.
- **a5** A store, ledger or journal written before still reads.
- **a6** Studio shows nothing false where it uses these replies (by reading).
- **a7** A list that is shorter than that of `rcfd check` is named; a missing or unreadable list is never read as "no rule fired".

## Decisions of the lead

- **L1** `rules` is in the reply only when at least one rule fired in the cases the call ran. Reason: `design_journal_f274.tsv` pins whole replies by hash; an always present field would change seven of its rows, and no golden may change. The case of that golden fires no rule. The price: a missing key has to be explained in the docs, as "none fired in the cases this call ran".
- **L2** Project mode does not set up a case a second time: a fan mesh would be built twice, in time and in memory. It reads what the runner's files hold. The agent had first reported that these files hold only warnings. That was wrong: before each launch the runner keeps the output of `rcfd run --check-only --status-json` in `runs/<id>/check.json`, and since F-1320 its `rules` is the whole list of `rcfd check`. The lead then confirmed that file as the source.

## What was read

`design/case_eval.rs`, `design/tools.rs`, `design/study.rs`, `point_rules.rs`, `rcfd-workspace/src/design.rs`, `rcfd-runner/src/runner.rs`, `runctl.rs`, the design tests of `rcfd-mcp`, the branch `f1302-design-tools-ledger` (fd8da18c3), and in `apps/` every use of `design.`. With the cavity of the golden, `rcfd check` was run at eight settings: no rule. No other run was made for this item.

**Commands.** Three run a case: `design.run_study`, `design.evaluate`, `design.run_map` (MCP: `design_run_study`, `design_evaluate`, `design_run_operating_map`). `create_variant`, `create_study`, `record`, `propose` and the ledger tools run none; `design_uq` and `design_sobol` evaluate the reduced-order fan, which has no case.

**Studio (a6).** No code in `apps/` reads a reply of these three commands. Nothing to change.

## Design

- **D1** A collector `CaseRules` (new file `design/case_rules.rs` of `rcfd-api`) is made for the call and handed to the evaluator, in process and to that of the project. Each case files its list under its candidate and condition, or its map point. In process that is `rules::setup_diagnostics` of the simulation the case builds anyway, as ADR 1400 D1. Grouping, text and order are those of `PointRules` (ADR 1400 D2, D3, amendment 1).
- **D2** Field `rules`: the form of ADR 1400 D3. `points` holds `{"index", "condition"}` for a study (the index of the stored evaluation, the label of the condition) and the point index for a map; it is present only when the entry does not apply to every case this call ran. `message_of` names one such point.
- **D3** Project mode: after a run has ended, its list is read from its `check.json`, also for an adopted run, and for a continued run, where it is the list of the cold start, as `rcfd check` shows. A run of a base case outside the project is evaluated in process.
- **D4** When `check.json` is missing, cannot be read or has no `rules`, the set-up warnings of the `start` event of the run's `solver-status.jsonl` are taken: no information rules, no `fix`. When that is missing too there is no list. In both cases the reply has the field `rules_incomplete`, a list of `{"index", "condition"}` or `{"point"}` with `source` (`run_start` or `none`) and `reason`. It is absent when every list is whole.
- **D5** A stored evaluation or map (`cached`, `evaluations_run` 0) is not evaluated again and brings no rules; only cases run in this call count. Nothing is written to the store, tables, ledger or journal.
- **D6** A case that is refused before its rules (a wrong setting, no mesh, too many cells, a run that could not be queued) has none; its record says why, as today. It counts among the cases of the call.
- **D7** The docs of the three commands say all of this. Tool descriptions stay.

## Checks

T is `crates/rcfd-mcp/tests/design_rules_f1334.rs`, through the MCP server on the service (in process) and through `rcfd-mcp --project` with the runner. U is a script with the binaries of the base and of the branch, each from its own tree and target folder.

Family cases as ADR 1400: SV105 (static warning), SV203 (information), MT101, SV301 (computed). "As `rcfd check`": for every case run, the ids that apply to it in `rules` against those of the binary `rcfd check --json` with the case's `--set`.

| Row | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| E1 | a1, a2 | in process, `design_run_study` of three values of `physics.nu` for each family case, and `design_evaluate` of a fourth: as `rcfd check`; each (id, path) once | equal, in order | the acceptance (a2) | equal | exact | code verification |
| E2 | a2 | a study over `solver.tolerance_u` where SV105 fires at some points only, SV203 at all: `points` names those; SV203 has no `points` | as stated | choice (3) of the brief | as stated | exact | code verification |
| E3 | a2 | a study with two conditions where SV105 fires in the second only: `points` holds that condition of each index | as stated | choice (3) of the brief | as stated | exact | code verification |
| E4 | a3 | one condition with the mesh file that SV011 refuses: SV011 (error) in `rules` with its points; the record failed with the text of the base | as stated | the acceptance (a3) | as stated | exact | code verification |
| E5 | a1, a2 | `design_run_operating_map` for each family case and for E2 | as E1, E2, with point indices | the acceptance | equal | exact | code verification |
| E6 | a1 | a clean case: no key `rules`; a repeated call answered from the store or table: no key `rules`, also for a case with a warning | none | L1, D5 | none | exact | code verification (negative control) |
| E7 | a2 | the study with 1 and with 3 workers: the field `rules` | equal | D1 | equal | exact | code verification |
| P1 | a1, a2 | E1, E2, E3, E5 in project mode with the runner; no `rules_incomplete` | as there | the acceptance (a2) | equal | exact | code verification |
| P2 | a3 | E4 in project mode | as E4 | the acceptance (a3) | as stated | exact | code verification |
| P3 | a2 | a chained study whose second run continues from the first (`continue_from` in `runs`), and the same study with its runs adopted: as `rcfd check` | equal | D3 | equal | exact | code verification |
| P4 | a7 | adopted runs whose `check.json` has no `rules`: the warnings are there; `rules_incomplete` names each point with `run_start` | as stated | the acceptance (a7) | as stated | exact | code verification |
| P5 | a7 | the same with `check.json` missing, and cut in the middle: as P4, the reason names the file | as stated | the acceptance (a7) | as stated | exact | code verification |
| P6 | a7 | `check.json` and the status stream both missing: no `rules`, every point in `rules_incomplete` with `none` | as stated | the acceptance (a7) | as stated | exact | code verification |
| P7 | a2 | a base case outside the project (`evaluator` `process`): as E1 for SV105 | equal | D3 | equal | exact | code verification |
| U1 | a4 | base against branch, in process, all cases of E1 to E6: the replies after removing `rules`; `study.json`, `evaluations.jsonl`, `map.json`, `map.csv`, `map.meta.json`; a ledger made with `design_ledger_append` and its query | equal bytes | the acceptance (a4) | equal | exact | unchanged default output |
| U2 | a4 | the same in project mode with one run at a time, and `journal.jsonl` and each run's `run.json`, after run ids, times and folder names are made equal | equal bytes | the acceptance (a4) | equal | exact | unchanged default output |
| O1 | a5 | the folders that the base wrote in U1 and U2, read by the branch and by the base: list, metrics, cached evaluation, cached map, ledger query, journal feed | equal replies | the acceptance (a5) | equal | exact | code verification |
| G1 | a4 | `design_journal_f274` with its golden, unedited | 0 failed | L1 | 0 | exact | unchanged default output |
| B1 | a4 | the design, tool list, golden and documentation tests of `rcfd-mcp`, the design tests of `rcfd-api` and `rcfd-workspace`, `docs_site`, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |
| X1 | a4 | the branch merged with fd8da18c3 in a throwaway tree: conflicts named; it builds, T and G1 pass except what F-1302 itself holds for the maintainer | as stated | the brief | clean | one named conflict | code verification |

Mutations: MU1 (committed) a missing `check.json` is read as an empty list (P5, P6); MU2 a case files only its static rules (E1 with SV301); MU3 project mode takes the warnings of the start event always (P1 with SV203); MU4 every case is named with the first condition (E3).

## Decision rule

**Done** if every row is met in its one run and all four mutations are caught; **partial** if B1, X1 or project mode fails for a named reason; **todo** otherwise. If a golden or an existing test would have to change, the work stops with its text.

## What is not covered

The cost of the computed rules per case in process is not limited; `rcfd study` pays the same (ADR 1400). Runs on a remote site: the design tools never name one.

## Amendment 1, 2026-12-23, written after the first run at the commit "F-1334: format" and before the corrected one

T gave 3 of 5. No limit and no product code changes. Both failures are in E4 (P2) and come from the test.

- **The comparison value was wrong.** `rcfd check --json` prints over several lines, and the test's helper took the first line that is JSON by itself. For a bad mesh that is the text of a mesh error, so the helper found no rules where `rcfd check` shows SV011 and SV306. The reply had both. The helper reads the whole output now, and refuses one without `rules`. The same helper in `point_rules_f1329.rs` never meets such a mesh; it is not changed.
- **The text of the record was assumed wrongly.** A mesh of 86 degrees fails the quality check, whose text (`mesh error: ...`) comes before that of the rule, on the base too. The test expects that text now. No other rule of error level reaches a run: the case refuses them when it is read (ADR 1390 amendment 1; SV007 tried here by hand).

Not reached in the first run: E6, E7 in process and the end of E4. All rows are judged by the corrected run.

## Amendment 2, 2026-12-23, written after the first run of U and before the corrected one

T gave 5 of 5 in its corrected run. U gave 36 differences in 825 comparisons. All read, they are of two kinds, and both are in the script, not in the products: the names of the two working folders (inside JSON text that is escaped twice, and in the hash of a `study.json` that holds the path), and the time stamp `recorded_at_ms` of the ledger entry. No limit changes.

The script now runs both sides in a folder of one name, one after the other, and sets that time stamp to 0 too. In the journal the hashes of the files of the refused case are left out: the message of its record names the run (`runs/<id>`), so they differ with every run. The files themselves are compared with the run ids made equal.

## Amendment 3, 2026-12-23, written after the corrected run of U and before its repetition

U gave 0 differences in 825 comparisons, but its candidate for `design_evaluate` lay outside the bounds in eight of the nine cases, so there both sides refused it and the row compared refusals. The candidate now lies inside the bounds of every case; U runs once more. No limit and no product code changes.
