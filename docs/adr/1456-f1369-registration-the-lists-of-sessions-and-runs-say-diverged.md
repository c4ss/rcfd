# ADR 1456: F-1369 registration: the lists of sessions and runs say diverged

Status: **REGISTERED 2026-12-24, written before any code of F-1369 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1369-lists-say-diverged.md) (`docs/adr/briefs/f1369-lists-say-diverged.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1369-lists-say-diverged` at 28609cfaf (lead-batch20-1223, which holds F-1367), scratch folder `E:/projects/cfd/w49i-work/f1369-scratch`.

Size (agent): done; 0; 1; 0; 200000

## The acceptance, by clause

(a) `session.list` and `list_runs` have `diverged: true` for a run that diverged. (b) Both are unchanged for every other run. (c) The Studio's session lists and command palette say it. (d) A run without monitors that diverged does not say "diverged before it recorded any". (e) No existing test, golden or patch is edited. (f) At least one mutation.

## Design

**D1, `session.list`**: a row has `diverged: true` when its session has it in `run.status` (ADR 1436), else no such member.

**D2, `list_runs`**: a row has `diverged: true` when its state is `failed` and `metrics.json` has a `solver_finish` with state `diverged`. That is the solver's finish event, which the Studio reads for one run (ADR 1451 D2). `list_runs` opens this file today for the metrics, so nothing more is read. Runs recorded before this change are told apart too. `compare_runs` and the tool's description are left as they are; the description is in a golden.

**D3, the Studio**: the command palette's choices of a session and of a run, the session select and the list of the settings page and the select of the plots page say "failed, diverged" for "failed".

**D4, the sentence**: when a failed run has residuals and no monitor, the monitor plot says "No monitor values: session s1 recorded only residuals before it diverged: <message>." ("failed" for a failure that is no divergence). This is true whether or not a monitor was to come. Without residuals the sentence stays.

**An existing test pins the old sentence**: `apps/studio-web/tests/e2e/diverged-f1367.spec.ts`, in P1, for the steady run. It is not edited. D4 is therefore made in one commit on its own branch, `f1369-monitor-sentence`, on top of this one, with its own new test; the needed edit is named in the addendum, and the lead decides on it.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| L1 | a, b | `session.list` with a diverged session, one that failed without diverging, one finished and one defined | `diverged: true` in the first row only; no such member in the others | D1 | as stated | exact | code verification |
| L2 | a, b | `list_runs` through `rcfd-mcp` and the runner: a run whose guard trips, one refused before its launch, one that finished; and hand-written records: finish `diverged` with state `cancelled`, no `metrics.json`, `solver_finish` null | `diverged: true` in the row of the first only | D2 | as stated | exact | code verification |
| B1 | b | replies of `session.list` and `list_runs` by the binaries of 28609cfaf and of the tip, on the same project folder and the same sessions, none diverged | equal bytes | brief | equal | exact | unchanged default output |
| S1 | c | unit: the run entry the Studio keeps, and the palette's words | the member only when it is `true`; "failed, diverged"; other texts as before | D3 | as stated | exact | code verification |
| S2 | c | the packaged app with a real diverged session and run: palette, settings list and select, plots select | "failed, diverged" at each; screenshots | D3 | as stated | exact | code verification |
| M1 | d | on `f1369-monitor-sentence`: unit, and the packaged app with the steady run | D4's sentence; no failure but the pinned line | D4 | as stated | exact | code verification |
| R1 | b, e | unedited: `--lib` of rcfd-workspace; `service_diverged_f1357`, `service_tcp`, `session_journal_adr0735` of rcfd-api; `project_runs_w48f`, `project_w48f`, `run_records_adr0734`, `tool_list_f275`, `trash_adr0736`, `service_diverged_f1357` of rcfd-mcp; the Studio's unit project; e2e `diverged-f1367`, `commands`, `settings`, `settings-rcfd`, `plots`, `runs` | 0 failed; a failure is shown on the base too | rule 3 | 0 | exact | unchanged default output |
| Q | e | rustfmt, clippy of the two crates, typecheck, `process_report.py --check`, `docs_site`, `git apply --check` of all tracked mutation patches | clean, but for generated pages | rules 7, 9 | clean | exact | code verification |

### Mutations

MA the member is left out of `session.list`: L1. MB every failed session has it: L1. MC `list_runs` does not look at the state: L2. MD `list_runs` writes `diverged: false` for the others: L2. ME the palette ignores the member: S1. **MA and MC are committed beside the tests.**

## Decision rule

**done** when every row is met in its registered run and every mutation is caught. A miss becomes an ignored `*_known_miss` and the item is **partial**. If the edit named under Design is not wanted, clause (d) stays open and the item is **partial** without its second branch.
