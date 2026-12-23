# ADR 1400: F-1329 registration: `study`, `map` and `workflow run` show the rule diagnostics

Status: **REGISTERED 2026-12-23, written before any code of F-1329 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief [f1329-study-map-warnings](briefs/f1329-study-map-warnings.md) (`docs/adr/briefs/f1329-study-map-warnings.md`) and under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1329-study-map-warnings` from 92dd56582, the tip of `f1320-landing` (the base). Scratch folder `E:/projects/cfd/w49i-work/f1329-study-map-warnings-scratch`.

Size (agent): done; 0; 0; 0; 90000

## Acceptance (the lead's, in the brief)

- **a1** `rcfd study`, `rcfd map` and `rcfd workflow run` show the same rule codes as `rcfd check` for the case they run.
- **a2** Each warning once, not once per design point; with the points it applies to, if they differ.
- **a3** In the plain output and in a new additive field of the JSON output.
- **a4** `rcfd validate` says that computed warnings are shown by `rcfd check`.
- **a5** Exit codes, existing fields and tables unchanged.

## What was read

`study.rs`, `design/case_eval.rs`, `design/opmap.rs`, `design/tools.rs` (the map of the service), `service.rs` (`headless`, `workflow_run`, `execute_task`), `rules.rs`, `runctl::check_only`, `cmd_study.rs`, `cmd_map.rs`, `main.rs` (`cmd_validate`, `workflow run`). Nothing was run for this item. ADR 1390 measured what each command shows today.

A study point and a map point build the simulation and check the mesh; they evaluate the static rules and keep only the errors, as the failure message. A `solve` task of a workflow evaluates the whole list (`headless`), keeps the warnings as events and returns the last three events, so they are lost.

**Existing tests** (`study_w20c`, `study_build_parameter_f1101`, `map_w32c`, `map_warm_f329`, `run_control`, `workflow`, those of `rcfd validate`): they read exit codes, the tables, single JSON keys, or look for a text in standard error. None found by reading that pins a whole output that changes. If the run shows one, the work stops with its text.

## Design

- **D1** One collector, `PointRules` (new file `point_rules.rs` of `rcfd-api`): each point run in this launch files its list of `rules::setup_diagnostics`, the list of `rcfd check`, taken from the simulation the point builds anyway, before its first step. No second build. The library functions without a collector do not evaluate anything more than before.
- **D2** Grouping: two entries are the same warning when rule id and path agree (and the count of that pair within one point). The text is that of the lowest point; computed rules have numbers in their text that differ from point to point.
- **D3** The JSON field is `rules`, always present, of the form of the `check` event (`id severity category path message`, `fix`). `points` (for a workflow `tasks`) is added only when the entry does not apply to every point run in this launch; `message_of` (a point or task) only when the texts of its points differ. All severities, as `rcfd check`.
- **D4** Study: in the summary of `--json`. Map: in the table printed by `--json`. Workflow: in the reply of the service method `workflow.run`, one entry per solved case, which `--json` prints. `table.json`, `table.csv`, `map.json`, `map.csv`, the task results and the workflow document keep their bytes.
- **D5** Plain: on standard error, where `rcfd run` prints them, once at the end before the summary, in the form of `rcfd check` and, if they differ, with `(points 1, 2)`. Not with `--quiet`, not with `--json`.
- **D6** Points taken from an existing table by `--resume` are not run, so their rules are not evaluated; a plain line says how many, only when there are any.
- **D7** A point refused before the rules (a wrong setting, a failed build) has none, as in `rcfd check`.
- **D8** `rcfd validate`, after the rules: one line on standard error that warnings computed from the built simulation are shown by `rcfd check`. Standard output and the exit code stay.
- **D9** Not here: the service's own design tools (`design.map`, `design.study` and the MCP tools on them), and workflows without a `solve` task, which run no case.

## Checks

T is `crates/rcfd-cli/tests/point_rules_f1329.rs`. U is a script with the binaries of the base and of the branch, each from its own tree and target folder.

The family cases: SV105 (static warning), SV203 (static information), MT101, SV301 (computed, the cylinder of ADR 1390 with two steps). The differing cases: `solver.tolerance_u` over 1e-7, 0.05, 0.05.

| Row | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | a1, a2 | study of three points for each family case: for every point, the ids that apply to it in `rules` against those of `rcfd check` with the point's `--set`; each (id, path) once | equal, in order | the acceptance (a1, a2) | equal | exact | code verification |
| S2 | a2 | the differing study: SV105 with `points` [1, 2]; an entry for all points has no `points` key | as stated | the acceptance (a2) | as stated | exact | code verification |
| S3 | a3 | plain output: the same ids once each on standard error, `(points 1, 2)` for the differing one | equal to S1, S2 | the acceptance (a3) | equal | exact | code verification |
| S4 | a2 | the study with `--parallel 1` and `--parallel 3`: the `rules` field | equal bytes | D1 | equal | exact | code verification |
| S5 | a1 | a point that a rule error refuses (SV011 as one value of the mesh file) beside a clean one: the error is in `rules` with its point | as stated | the acceptance (a1) | as stated | exact | code verification |
| S6 | a3 | `--resume` on a complete table: `rules` is empty and the line of D6 is shown | as stated | D6 | as stated | exact | code verification |
| M1 | a1, a2, a3 | map: S1, S2 and S3 with `--axis`, for the SV105, SV301 and differing cases | as S1 to S3 | the acceptance | equal | exact | code verification |
| M2 | a2 | map with `--warm-start extended`, and with a point repeated cold: each warning once | once | the acceptance (a2) | once | exact | code verification |
| W1 | a1, a3 | workflow run of each family case, plain and `--json`: ids against `rcfd check` | equal | the acceptance (a1) | equal | exact | code verification |
| W2 | a2 | a workflow with a `solve`, a `set` that brings SV105, and a second `solve`: SV105 once with the second task's id | as stated | the acceptance (a2) | as stated | exact | code verification |
| V1 | a4 | `rcfd validate` on a clean case and on the SV301 case: standard error names `rcfd check`; standard output is the verdict line; exit 0 | as stated | the acceptance (a4) | as stated | exact | code verification |
| Q1 | a5 | `--quiet` of study and map shows no rule line | none | D5 | none | exact | unchanged default output |
| U1 | a5 | base against branch, study and map, on every family and differing case, plain, `--json`, `--quiet`: exit code; standard output, with `--json` after removing the key `rules`; standard error without its rule lines; `table.json`, `table.csv`, `map.json`, `map.csv` | equal bytes | the acceptance (a5) | equal | exact | unchanged default output |
| U2 | a5 | the same for `workflow run`, and for `validate` on every shipped case | equal bytes | the acceptance (a5) | equal | exact | unchanged default output |
| N1 | a1 | negative control: the base shows no id in study, map and workflow run on the SV105 case; both sides show none on a clean case, with `rules` empty | none | ADR 1390 | none | exact | code verification (negative control) |
| B1 | a5 | the existing test files named above, those that call `rcfd validate`, the design and workflow files of `rcfd-api`, the workflow and design files of `rcfd-mcp`, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Paths and times in outputs are made equal before U compares them (the same output folder name in two working folders); any other difference counts.

Mutations: MU1 (committed) a point files only the static rules (S1 with SV301); MU2 every point's entry is listed by itself, without grouping (S1, S2); MU3 `workflow.run` does not hand its rules on (W1).

## Decision rule

**Done** if every row is met in its one run and all three mutations are caught; **partial** if B1 or one command fails for a named reason; **todo** otherwise.

## What is not covered

The cost of the computed rules per point is not limited; `rcfd run` pays the same once per run. The stages of a chain within a point: a study or map point runs the base case, as before.

## Amendment 1, 2026-12-23, written after the first run at 08be800f2 and before the corrected one

T gave 4 of 6; U, B1 and the mutations were not reached (the run was stopped for the lead's pause). No limit changes.

- **S2 missed, a defect of the code.** With SV203 at every point and SV105 at points 1 and 2 the list was SV203, SV105, where `rcfd check` shows SV105, SV203 for point 1. Codes and points were right. D2 left the order of the entries open and the code took that of the first appearance. **New rule of D2:** the lists of the points are merged so that the entries of each point stand in the order of its own list; among the entries free to stand next, the one of the lowest point comes first.
- **M2, a wrong set-up.** The second point asked for `solver.tolerance_p = 1e-15`, below the smallest value the setting accepts, so it was refused and not repeated cold. It asks for 1e-14 now. The run with `--warm-start extended` was not reached.
- S1, S5, W1, W2, V1 and the family cases of M1 were met; all rows are judged by the corrected run.

## Addendum 1: results (2026-12-23)

Run at e573995a8, base 92dd56582.

| Row | Result | Verdict |
|---|---|---|
| S1, S3, N1 | SV105, SV203, MT101, SV301: for each of three points the ids of `rcfd check`, each once, plain and `--json`; the clean case shows none and has `rules` empty | met |
| S2, S4, S6 | first run: wrong order (amendment 1); corrected: SV105 with points 1 and 2 before SV203, as `rcfd check`; equal with one and three workers; the line of `--resume` | met |
| S5 | SV011 (error) with point 1 | met |
| M1, M2 | as S1 to S3; a point repeated cold, with `flow` and `extended`: once | met |
| W1, W2 | the ids of `rcfd check`; SV105 with the task `second` | met |
| V1, Q1 | as registered | met |
| U1, U2, N1 | 7 cases in study, map and workflow run, 24 shipped cases in validate: 339 comparisons, 0 differences; the base shows no rule | met |
| B1 | 0 failed, no existing test or golden edited | met |
| MU1, MU2, MU3 | caught by S1; by S1, S2 and M1; by W1 | 3 of 3 |

**Verdict: done.**

Left as D9 says: the design tools of the service and of `rcfd-mcp` (`design.*`) still keep only rule errors. The reply of `workflow.run`, and with it the MCP tool `run_workflow_task`, has the new field.

When F-1223 lands, SV305 reaches study, map and workflow run without a change here if it is part of `rules::setup_diagnostics`; the line of `rcfd validate` names SV301 as an example only.

Size (actual): done; 0; 2; 0; 120000

### For the lead: roadmap entries

> F-1329: done. ADR 1400, 2026-12-23: rcfd study, rcfd map and rcfd workflow run list the rule diagnostics of rcfd check for the cases they run, each once and with the points or tasks where they differ, on standard error and in the new field rules of --json (workflow.run too). rcfd validate says that computed warnings are shown by rcfd check. Tables, exit codes and existing fields keep their bytes (339 comparisons, 0 differences); three of three mutations caught. The design tools of the service still keep only rule errors.
