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

## Addendum 1 (2026-12-24): results

Run on this branch at 95e83d33a (code) and on `f1369-monitor-sentence` (M1), engine in `--release`, Windows.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| L1 | first row only | diverged: `true`; failed without diverging, finished, defined: no member | yes |
| L2 | first row only | runner: guard trips `true`; refused before launch, finished: no member. Written by hand: `failed` with finish `diverged` `true`; the five others, among them `cancelled` with finish `diverged`: no member | yes |
| B1 | equal bytes | `list_runs` with 4 sets of arguments (2849, 659, 1207, 1483 characters; one failed and one finished run of this folder beside the stored ones) and `session.list` (finished, failed, defined, ready): equal | yes |
| S1 | as stated | 2 tests pass | yes |
| S2 | "failed, diverged" at each | palette for a session and a run, settings select and list, plots select: said; the finished session reads "finished" | yes |
| M1 | the sentence; no failure but the pinned line | unit and packaged test pass; unit project 588 passed, 0 failed; of `diverged-f1367` and `plots`, line 135 of the first fails and nothing else | yes |
| R1 | 0 failed | rcfd-workspace 35, rcfd-api 13, rcfd-mcp 31 passed; unit project 587 passed, 29 skipped; e2e `diverged-f1367` 2, `commands` 10, `settings` 10, `settings-rcfd` 6, `plots` 5, `runs` 3 passed; 0 failed | yes |
| Q | clean | rustfmt, typecheck, `docs_site`: clean; clippy of rcfd-api and rcfd-workspace: 0 warnings; 564 mutation patches apply; `process_report.py --check` names `docs/adr/index.md` only, which the lead generates | yes |

Mutations: MA and MB caught by L1, MC by L2 (the records written by hand), MD by L2 (both tests), ME by S1. MA and MC are beside the tests.

### Deviations

- S2 failed in its first run: the test typed into the palette before its field had the focus. It now waits for the focus. No limit changed.
- After R1, clippy named one line of the new L2 test (`then` for `then_some`). It was changed, and L1, L2 and clippy of that test ran again, clean.
- P1 of `diverged-f1367.spec.ts` stops at line 135 on the second branch, and P2 then does not run. A copy of the file with only the edit named below, not committed, passed both.

Size (actual): done; 0; 1; 0; about 200000

Decision: every row is met and every mutation caught. **done** with `f1369-monitor-sentence` and the edit below; **partial** without them, with clause (d) open. The proposal file on this branch says partial, the one on the second branch says done.

### Not shown

- The words with a run that a user function or a crash ended were checked for `session.list` only through a coupling that did not converge.
- `list_runs` marks a run only when the solver wrote its finish event. A solver that is killed in the step in which it diverges is not marked.
- A Studio of this branch with an engine from before it: the lists say "failed" as they did. This follows from the unit test S1 and was not run.
- Platforms other than Windows, and the hosted gate.

## Open questions for the maintainer

1. May this existing line be edited, so that the second branch can be merged? `apps/studio-web/tests/e2e/diverged-f1367.spec.ts`, line 135. Recommended: yes. The line pins the sentence that F-1369 is to replace.

Old:

```ts
      await expect(none).toHaveText(`No monitor values: session ${session} diverged before it recorded any: ${status.error!.replace(/\.$/, '')}.`);
```

New:

```ts
      await expect(none).toHaveText(`No monitor values: session ${session} recorded only residuals before it diverged: ${status.error!.replace(/\.$/, '')}.`);
```

## For the lead: roadmap entries

> Proposed status of F-1369: partial with this branch alone; done with `f1369-monitor-sentence` and the edit above.

> ADR 1456, 2026-12-24, partial: `session.list` of the service and the tool `list_runs` have `diverged: true` in the row of a run that diverged and no such member in any other row; the command palette, the settings page and the plots page say "failed, diverged" for such a session or run. For `list_runs` the mark comes from the solver's finish event in the run's record, so runs recorded before this change have it too. With no diverged run in the list, both replies have the same bytes as before. Checked in the packaged app with real diverged runs. The sentence of the monitor plot waits on branch f1369-monitor-sentence.

> Gap: The monitor plot of a steady run without monitors that diverged still says "diverged before it recorded any". The new sentence is made and tested on branch f1369-monitor-sentence; it needs an edit of one existing line, apps/studio-web/tests/e2e/diverged-f1367.spec.ts line 135, which pins the old sentence.

> With the second branch, in place of the two paragraphs above: ADR 1456, 2026-12-24, done: `session.list` of the service and the tool `list_runs` have `diverged: true` in the row of a run that diverged and no such member in any other row; the command palette, the settings page and the plots page say "failed, diverged" for such a session or run. For `list_runs` the mark comes from the solver's finish event in the run's record, so runs recorded before this change have it too. With no diverged run in the list, both replies have the same bytes as before. The monitor plot of a failed run that recorded residuals and no monitor says that it "recorded only residuals before it diverged", in place of "diverged before it recorded any". Checked in the packaged app with real diverged runs.

> Follow-ups: none.
