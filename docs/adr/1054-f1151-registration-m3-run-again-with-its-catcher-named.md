# ADR 1054: F-1151 registration: mutation M3 of ADR 1053 run again with its catcher named

Status: **REGISTERED 2026-12-05, written before any run of its checks.** No code or test is changed by this
registration. What was done before this text: reading (below). Results go in addenda at the end; nothing above them is
changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the lead's word of
2026-12-05 on [ADR 1053](1053-f1151-registration-following-views-share-choices.md) and the brief
`docs/adr/briefs/f1151-following-views-share-choices.md` ([the brief](briefs/f1151-following-views-share-choices.md)),
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6, rule 13 (a follow-up of a
miss, registered under F-1151). Branch `f1151-following-views-share-choices`, at e6c4311f
(`e6c4311f508559bdf88bdc50ee2856ae512076a5`), the head of ADR 1053's work and the code of every run below. The base of
the item is 64944c72 (`64944c7298446812820eb6fba8cf5e1a28fb7393`). Scratch folder
`E:/projects/cfd/w49i-work/f1151-following-views-share-choices-scratch`.

## Why

The lead read ADR 1053's decision rule ("each of M1 to M4 is caught by its registered check") as deciding: M3's row
named E3, and its run failed before E3 was measured, so F-1151 is partial under ADR 1053. Question 1 of ADR 1053 is
answered (a), taken on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): a
`field {case}` panel's choices are kept for one run, a newer run starts with none.

## What was read

ADR 1053 in full (its design, checks, mutations, addenda 1 and 2), the brief, the e2e spec
`apps/studio-web/tests/e2e/canvas-f1151.spec.ts` (lines 255 to 280: the choices and the wait just after them) and M3's
log of ADR 1053's run (`M3-e2e.log` in the scratch folder: a `TimeoutError` of `page.waitForFunction` at spec line 266).
Bytes read: about 60 000.

## Why the catcher is S1, not E3

Under M3 every following panel holds one set of choices. The test makes panel 0's three choices first; panel 1 then
already shows panel 0's mesh grid pressed and its fixed range, so the test's press of panel 1's Mesh grid turns the grid
off, and its press of the Fixed colour range keeps it fixed. S1's reading just after panel 1's choices (spec line 266)
waits for the shown view to show the grid pressed, the range fixed and the streamlines drawn; the grid is off, so the
wait ends in its 60 s timeout and the test fails there. E1 to E3 are computed only after the run's end, past that line,
so under M3 E3 can never be reached: the test as written stops at S1. Naming E3 would need a change of the test (not
allowed here). One catcher is named: **S1**, its reading just after the choices (spec line 266, or S1's `expect` at the
end if the reading were passed).

## Checks (rule 14)

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1 | M3 of ADR 1053 (`Canvas.tsx`: `const choices = useMemo(() => ((globalThis as unknown as { f1151?: SharedChoices }).f1151 ??= new SharedChoices()), [run]);` in place of `const choices = useMemo(() => new SharedChoices(), [run]);`), applied by `mutate.py M3` with its guard (the original text once before, the mutated text present after) to a `git archive` scratch copy of e6c4311f with its own `npm ci`, a fresh `npm run build` and `npm run package:dir`, then `npx playwright test tests/e2e/canvas-f1151.spec.ts --project=electron` once | the test fails, and its failure is S1's: at spec line 266 (the reading just after the choices) or at S1's `expect` | ADR 1053 M3 and rule 16; the lead's word of 2026-12-05 | fails at line 266 (as in ADR 1053's run) | exact | code verification |
| L1 | ADR 1053's L1, unchanged: the 14 e2e spec files in one `npx playwright test ... --project=electron` and the 22 unit spec files in one `npx playwright test ... --project=unit`, on the worktree's Studio built and packaged afresh at this registration's commit (`npm run build`, `npm run package:dir`) | pass (the skips of their own `test.skip` lines as written) | rule 2; rule 3 | pass | exact | unchanged default output |
| L3 | `git diff --name-only e6c4311f508559bdf88bdc50ee2856ae512076a5 <head>` | only this ADR and `docs/roadmap/proposals/1054-F-1151.json` | the lead's word (no code or test change); rule 3 | as stated | exact | unchanged default output |
| L4 | `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --at 64944c7298446812820eb6fba8cf5e1a28fb7393 --start 1152 docs/roadmap/proposals/1054-F-1151.json` | exit 0 each | rule 7; rule 9 | pass | exact | code verification |

Every shell with `CARGO_TARGET_DIR` the scratch target, `CARGO_BUILD_JOBS=8`, and `TMP` and `TEMP` the scratch
folder's `tmp`; the engine is the release build of ADR 1053's set-up (no crate changed). Order: R1, then L1, L3, L4;
then `python scripts/process_report.py --check`, its result reported. Each run is made once. No new mutation: this
registration re-runs one.

## Size

Size (agent): done; 0; 3; 0; 60000

(Expected outcome done; no further registration; three heavy runs: R1's build, package and spec, the L1 e2e run with
its build and package, and docs_site; no question; about 60 000 bytes read.)

## Decision rule

**done** for F-1151 if R1 is caught by S1 as stated, and L1 and L3 are met, with no amendment (ADR 1053's S1, E1 to E3,
U1, L1 to L4 and its catches of M1, M2 and M4 standing); **partial** otherwise, naming the check that missed.

## Not covered

- E3 against M3: unreachable by the test as written (above); a test that measured E3 under M3 would be a test change.
- The whole `npm test`; Linux and macOS.

## Addendum 1: results (2026-12-05)

Written after the runs; nothing above is changed. Commits: 1bea8d3a (this registration, alone), then this addendum with
the proposal. Each check was run once, with no amendment, in the registered order.

| Id | Limit | Measured | Met |
|---|---|---|---|
| R1 | the e2e test fails at S1 (spec line 266 or S1's expect) under M3 | scratch copy of e6c4311f, `npm ci` exit 0; `mutate.py` applied M3 with its guard, the mutated text present once; `npm run build` exit 0, `npm run package:dir` exit 0; the spec: 1 failed, `TimeoutError: page.waitForFunction: Timeout 60000ms exceeded` at spec line 266 (S1's reading just after the choices); M3 restored after | yes |
| L1 | the unedited specs pass | on a fresh `npm run build` (exit 0) and `npm run package:dir` (exit 0) at 1bea8d3a: e2e 60 passed, 1 skipped (the record of `canvas-f1146`, its own `test.skip`), 0 failed, 3.5 min; unit 194 passed | yes |
| L3 | only this ADR and the proposal changed from e6c4311f | addendum 2 | see addendum 2 |
| L4 | docs_site and the proposal check exit 0 | the proposal check exit 0 ("F-1151: todo -> done"); docs_site in addendum 2 | see addendum 2 |

No Studio, `rcfd-mcp`, runner or Electron process of these runs was left (a search of the process list after them).
Deviations: none. Not run: the whole `npm test`, Linux and macOS.

Actual size: done; 0; 3; 0; 60000.

Decision by the registered rule: **done**, if addendum 2 finds L3 and L4 met: M3 caught by S1, its named catcher; L1
met; with ADR 1053's S1, E1 to E3, U1, L1 to L4 and its catches of M1, M2 and M4.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1054, 2026-12-05, done: mutation M3 of ADR 1053 (one set of choices for every following panel), run again on the code of e6c4311f with its catcher named S1, failed the e2e test at S1's reading just after the choices (spec line 266), as E3 cannot be reached under it; ADR 1053's existing specs (60 e2e, 194 unit) pass again; with ADR 1053's checks, M1 to M4 are each caught by their named check.

> Follow-ups: none.

The same entries are `docs/roadmap/proposals/1054-F-1151.json`.

## Addendum 2: the last checks (2026-12-05)

Written after addendum 1 (9a936d21); nothing above is changed. L3: `git diff --name-only
e6c4311f508559bdf88bdc50ee2856ae512076a5 9a936d21` lists this ADR and `docs/roadmap/proposals/1054-F-1151.json`, and
nothing else: met. L4: `cargo test -p rcfd-cli --release --test docs_site` 2 passed (at 9a936d21; this addendum adds no
link); the proposal check exit 0 (addendum 1): met. `python scripts/process_report.py --check`: one failure, "generated
file is not current: docs/adr/index.md", left to the lead (rules 7 and 9). Decision by the registered rule: **done**.
