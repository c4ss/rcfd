# ADR 0845: F-1000 registration, an Escape held until the provenance dialog has the focus

REGISTERED 2026-11-28, written before any code of F-1000 under this ADR and before any run of its checks.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1000-escape-until-focus.md` ([the brief](briefs/f1000-escape-until-focus.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 5. It is a follow-up of a miss registered
under F-1000 by rule 13, after [ADR 0843](0843-f1000-registration-kk2-under-load.md). Branch `f1000-escape-until-focus`;
the base of this work is 064ef99c, ADR 0843's branch head b5fceafa with `origin/main` ecac9eec merged into it by the lead,
so ADR 0843's remedies RA and RC and its specs KK3 and KK4 are in the tree. Scratch folder
`E:/projects/cfd/w49i-work/f1000-escape-until-focus-scratch`.

## The item

F-1000's acceptance (read from `docs/roadmap.json` by a script): "Every limit not stated here is registered in the ADR
before the run. The cause of KK2's failure in the first npm test of F-273's push (2026-11-27, "two keys in flight: a
popover open after Escape", the machine at about 100 % CPU) is diagnosed and remedied without loosening the case; KK2
passes in every one of a registered number of whole npm test runs under a registered load (at least 5), and alone in at
least 10."

## What was read

AGENTS.md; the rules (version 5); the brief; ADR 0843 in full (T, amendment 1 with RC and KK4, Addendum 2 with its
diagnosis, the maintainer's answer); `src/renderer/provenance/registry.ts` and `Provenance.tsx` in full (as at 064ef99c);
`tests/e2e/provenance-gap-f1000.spec.ts` (KK4) in full, `provenance-stall-f1000.spec.ts` (KK3) and
`provenance-escape-f988.spec.ts` (KK2) from their test bodies on, and the three committed mutation patches of these specs
(ADR 0813's M3 on KK2, ADR 0843's MA1 on KK3 and MC1 on KK4); ADR 0843's scripts `load.mjs`, `run.sh`, `t.sh`, `rows.sh`,
`trace_patch.py` and `classify.py` (in its scratch folder); `useDialog.mjs` and `focusSafely.mjs` of `react-aria` 3.53.1
(`node_modules/react-aria/dist/private/`, in ADR 0843's copy `t`); `eventChord` and `globalCommandFor` of
`src/shared/commands/shortcuts.ts`; the head of `tests/unit/provenance-f828.spec.ts` (the unit project imports
`registry.ts` in node). About 110 000 bytes. No arithmetic beyond the counts below was done beforehand.

## The window that RC leaves open, traced in the code

A Ctrl+I pressed with the popover "iterations" open on the RE100 row steps (ADR 0795): `showNow` calls `opened.close()`,
which empties the popover root at once (`flushSync`) and gives the focus back to the row, then `askOpen(next.open)`, which
sets RC's token `opening` and the next trigger's state. React renders that trigger in a later task; its passive effect
calls `setOpened`, which takes the token (RC: a cancelled token makes it return false and nothing is shown), then
`showPopover` renders the popover root, again in a later task; the `.pv-pop` mounts; and the dialog takes the focus in a
passive effect of that root (`useDialog.mjs`: "Focus the dialog itself on mount (or once it has entered)", through
`focusSafely`). Escape closes a popover only through React Aria's key handler inside it, that is only with the focus in
it. So between `setOpened` and the dialog's focus there is a window **W** in which an Escape meets no token and no
focused popover: it reaches the row, closes nothing, and the stepped popover mounts after it. Under load each of these
tasks can wait for tens of milliseconds, and KK4 holds the thread in the step's gap so that the queued Escape is handled
after it.

## Hypotheses for RC's miss, each with what it predicts

- **HE (the window W).** KK4's Escape (and the Escape of a failing KK3) is handled after `setOpened` took the token and
  before the focus is in the new dialog. Predicts: at the Escape, the registry's state is no token (`opening` null, not
  cancelled), `opened` set to the stepped number, the focus outside `.pv-host, .pv-pop`; a `setOpened` returning true
  before the Escape, and the stepped popover added, or still there, after it, with a `focusin` into it after the Escape.
- **HF (the token's life ran out).** The token was cleared by its 10 frames before `setOpened`. Predicts: a token expired
  between the step and the Escape with no `setOpened` between them; at the Escape no token and `opened` null.
- **HJ (a key in the gap).** For KK3 (RA's 3 of 5) and KK2 (c): the first late request steps before the next key, the next
  key is pressed while that open is in flight with `opened` already null (its record has no popover), the Escape then
  closes or cancels the stepped open, and that key's request, run after the Escape, finds nothing open and opens the
  row's first number. Predicts: a `showNow` after the Escape that took a record with no popover, dropped none by age, and
  "opened first"; the popover added after the Escape is "iterations".
- **HH (an Escape in a focused popover that closed nothing).** Predicts: the Escape's keydown with the focus inside the
  popover, and that popover still there after it.
- **HA (ADR 0843's, a record dropped by age).** Should not occur with RA. Predicts: a `showNow` after the Escape that
  dropped a record by age.

## U, the control (on RC's tree, before any remedy of this ADR)

A scratch copy `u` of 064ef99c (`git archive`, its own `npm ci`, built and packaged), changed only by a trace written by
a script `trace_u.py` of the scratch folder:

1. In `registry.ts`, statements that push to `window.__kkt`: each outcome of `showNow` as T's (its time, the number of
   records dropped by age, the record taken and whether it had a popover, whether `opened` was null, the outcome: spent,
   stepped, opened first, run opener, nothing); each `askOpen` (time); a token expired by its frames (time); each
   `setOpened` (time, whether it had a token, whether that was cancelled, what it returned); and in RC's Escape listener
   the state at each Escape (time, a token set or not, cancelled now or not, `opened` null or not, the focus inside the
   popover or not).
2. In the copy's KK4 and KK3 specs, before the test's first `focus`, T's recorder (each key with its time, the `.pv-pop`
   count and whether the focus is inside `.pv-host, .pv-pop`; each `.pv-pop` added with its dialog's label or removed,
   with its time), and a `focusin` record (time, inside the popover or not). In a `finally`, 1500 ms after the test ends
   or fails, the log is printed as one line `KKTRACE <json>`. No step or assertion of KK3 or KK4 changes.

Load **L** is ADR 0843's: `load.mjs` (copied into this scratch folder unchanged), `os.availableParallelism()` busy worker
threads at normal priority, started by the run script before each run and ended after it, with its own end set to the
run's minutes; beside every run the CPU load in per cent at its start and at its end
(`Win32_Processor.LoadPercentage`, L running), free memory and the counts of cargo, rustc, node and electron processes
(ADR 0843's `run.sh`, with this scratch folder's paths).

Arms: **U1**, the copy's KK4 alone under L, 5 runs; **U2**, the copy's KK3 alone under L, 5 runs. Every failing run is
classified by its trace as **UE**, **UF**, **UJ**, **UH** or **UA** by the predictions above (a run can be UE and UJ),
else **UX**.

Rule, fixed now:

- **U-E**: at least one failing run in U1 and U2 together, and every failing run UE or UJ (or both): the remedy RD below
  (RD1 and RD2) is written as registered.
- **U-X**: any UF, UH, UA or UX: work stops after U; an amendment registers the remedy from the trace before any code.
- **U-0**: no failing run in U1 and U2: RD is written as the remedy the code points to, and F-1000 is at most partial
  (RC's miss was not reproduced under the trace).

U is a control, not a row; none of its runs is made again. If U-E gives no UJ, RD2 is still written, as the remedy of a
mechanism the code shows (as ADR 0843 wrote RA).

## The remedy RD, in `src/renderer/provenance/registry.ts` only

**RD1, the token held until the dialog has the focus.** RC's token `opening` gains `claimed` (the `opened` record that
took it, or null):

1. `setOpened`: a cancelled token makes it return false, as RC; otherwise `opened` is set as before and, when a token was
   set, the token records `claimed = opened` and stays in `opening`.
2. Its chain of frames clears it after `PRESS_LIFE_FRAMES` (10) frames only while it is not claimed (RC's life).
3. A claimed token is released (`opening` null) by a `focusin` into `.pv-host, .pv-pop`, and by `clearOpened` of the
   number that claimed it.
4. An Escape (not a repeat, not composing) with the focus outside `.pv-host, .pv-pop` while a token is set: not claimed,
   it is cancelled (RC); claimed by the popover still `opened`, the registry closes it (`opened.close()`, the trigger's
   own close, which gives the focus back) and releases the token. In both cases the key was the popover's, so the
   listener calls `stopPropagation()` and `preventDefault()`, as React Aria's handler does with the focus in the popover.

An Escape with the focus in the popover is left to React Aria, as before. A popover opened by a click or by Enter (no
token) acts as before.

**RD2, a key pressed while an open is in flight is about that open.** In ADR 0843's second keydown listener, the record of
a Ctrl+I pressed while a token is set gets `via` (that token). In `showNow`, after the branch that steps an open popover
(so with `opened` null), a record with `via` whose open was cancelled or claimed (its popover has closed since) is
spent: nothing opens. Every other record acts as before.

`Provenance.tsx` is not changed (its effect already shows nothing when `setOpened` returns false). The first keydown
listener (ADR 0813's M3 patch) and the drop line of `showNow` (ADR 0843's MA1 patch) keep their text and context.

**KK5, the unit check of RD**, a new spec `tests/unit/provenance-focus-f1000.spec.ts` (header: F-1000, ADR 0845) in the
unit project: the registry in node with a minimal stand-in DOM installed on `globalThis` before it is imported and
removed after (an `EventTarget` window and document, an `HTMLElement` class with `closest` and `contains`, a
`requestAnimationFrame` that queues and is not run, so no token expires by frames). Four tests, each with a row holding
three numbers A, B, C as in KK2:

- **KK5a (RD1)**: A opened by `showNow`, its `setOpened` true, no focus in the popover yet, Escape on the window: A's close
  is called once, and the event's propagation was stopped. On RC's tree A's close is not called.
- **KK5b (RD2)**: A open and focused; a Ctrl+I keydown then `showNow` steps to B (A closed, B asked); a Ctrl+I keydown
  while B is in flight (no `opened`); Escape (cancels B); B's `setOpened` returns false; `showNow` for the second key opens
  nothing (no trigger's open called). On RC's tree A's open is called (the first number opened).
- **KK5c (RC kept)**: A opened by `showNow`, Escape before its `setOpened`: `setOpened` returns false.
- **KK5d (no token, as before)**: A's `setOpened` called without `showNow` (a click), Escape with the focus outside the
  popover: A's close is not called; and after a `focusin` into the popover of an open by `showNow`, an Escape is not
  taken by the registry.

## Checks

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1 | `provenance-escape-f988.spec.ts` (KK2) alone after RD, under L, 10 runs, CPU recorded | 10 of 10 runs, 0 failed | F-1000 acceptance ("alone in at least 10") | 10 of 10 | pass or fail | code verification |
| R2 | whole `npm test` in `apps/studio-web` after RD, under L (its end 90 min), 5 runs, CPU recorded | KK2 passes in 5 of 5 | F-1000 acceptance ("every one of ... whole npm test runs under a registered load (at least 5)") | 5 of 5 | pass or fail | code verification |
| R3 | the same 5 runs: the provenance specs (e2e `provenance-f828`, KK2, KK3, KK4; unit `provenance-f828`, `provenance`, KK5) | 0 failed in each of 5 | F-1000 acceptance (not loosened); the brief (KK2, KK3 and KK4 pass in every run); rule 7 | 0 failed | pass or fail | code verification |
| R4 | `provenance-stall-f1000.spec.ts` (KK3) alone after RD, under L, 5 runs | 5 of 5, 0 failed | the brief ("KK3 and KK4 at least 5 each ... every one passing") | 5 of 5 | pass or fail | code verification |
| R5 | `provenance-gap-f1000.spec.ts` (KK4) alone after RD, under L, 5 runs | 5 of 5, 0 failed | the brief (as R4) | 5 of 5 | pass or fail | code verification |
| R6 | KK5 alone (`--project=unit`), after RD, 1 run | 4 passed, 0 failed | the brief (the remedy's check); rule 16 | 4 of 4 | pass or fail | code verification |
| R7 | each committed mutation patch of the provenance specs (M3 of KK2, MA1 of KK3, MD1 of KK4) applies to RD's tree (`git apply --check`) | 3 of 3 apply | rule 16 (the push script applies them) | 3 of 3 | pass or fail | code verification |
| R8 | `npm run typecheck` in `apps/studio-web` | exit 0 | rule 7 | exit 0 | pass or fail | code verification |
| R9 | `cargo test -p rcfd-cli --release --test docs_site` | 0 failed | rule 7; the brief | 0 failed | pass or fail | code verification |
| R10 | `python scripts/roadmap_proposals.py check docs/roadmap/proposals/0845-F-1000.json` | exit 0 | rule 9 | exit 0 | pass or fail | code verification |
| R11 | `python scripts/process_report.py --check`, last | no failure but a generated file not current | rule 7 | as limit | pass or fail | code verification |

Other failures of the 5 whole runs are recorded with their names as they come; they are in code this work does not touch
and do not decide R2 or R3. No limit changes after a run; each registered run is made once; no test is skipped, removed,
ignored or loosened, and no wait of KK2, KK3 or KK4 is lengthened. No crate is touched, so there is no `cargo fmt`,
`clippy` or `--lib` run (rule 7 asks them of crates touched). The KK specs start no runner, and KK5 starts no process;
ADR 0828's teardowns are not needed by them.

## Negative controls and mutations

U1 is KK4's on RC's tree under L (ADR 0843's R4b gave 0 of 5 without L). **U3**, KK5's negative control: KK5 copied
unchanged into the copy `u` (RC's tree, the trace left in), 1 run of the unit project spec. Expected: KK5a and KK5b fail,
KK5c and KK5d pass. If KK5a or KK5b passes there, KK5 does not show what RD changes: recorded, and the item is partial.

Mutations of RD, each applied alone to a scratch copy `m` of RD's commit (own `npm ci`), no L:

- **MD1** (committed; it replaces ADR 0843's MC1 as `apps/studio-web/tests/e2e/provenance-gap-f1000.spec.mutation.patch`,
  since RD1 rewrites the lines MC1 changes, so MC1 would no longer apply; made with `git diff`, first line `# expect-fail:
  cd apps/studio-web && npm run build && npm run package:dir && npx playwright test tests/e2e/provenance-gap-f1000.spec.ts
  --project=electron`): the Escape branch of the registry's listener removed (neither RC's cancel nor RD1's close).
  Built and packaged, KK4 alone 3 runs; and KK5 1 run. Expected: KK4 caught 3 of 3; KK5a and KK5c fail.
- **MD2**: RD1's close of a claimed token removed (RC's cancel kept). Built and packaged, KK4 alone 3 runs; KK5 1 run.
  Expected: KK4 caught 3 of 3 (by HE the Escape falls in W); KK5a fails.
- **MD3**: RD2's spent test removed. KK5 1 run. Expected: KK5b fails. (KK3 is not a registered catcher of MD3: whether
  its second key falls in the gap depends on the timing.)
- **MC1'**: ADR 0843's MC1 made again on RD's tree (`setOpened` ignores a cancelled token). KK5 1 run. Expected: KK5c
  fails.
- **MA1** (ADR 0843's committed patch of KK3, unchanged): built and packaged, KK3 alone 3 runs. Expected: caught 3 of 3.

Caught means the named test failed in that run.

## Size

Size (agent): done; 0; 5 (U, the mutations, R1 with R4 and R5, R2's five whole runs, U3 with R6); 0; 110000

## Decision rule

**Done** if U gives U-E, R1 to R11 hold, U3 gives KK5a and KK5b failing and KK5c and KK5d passing, and every registered
mutation is caught as expected (MD1 and MD2 by KK4 in 3 of 3 and by KK5, MD3 and MC1' by KK5, MA1 by KK3 in 3 of 3).
**Partial** otherwise: U-X, U-0, a missed row, U3 not as expected, or a mutation not caught. This is the brief's rule
(the remedy holds in every registered run, KK2, KK3 and KK4 pass in every one, each mutation is caught), with the
control's outcome and KK5 added.

## Not covered

- Other specs that press Ctrl+I and Escape back to back are not searched; only the provenance specs are rows.
- A key whose request runs while the open it was pressed in is still in flight and not claimed acts as before (it is
  neither stepped from that open nor spent); it is not seen in ADR 0843's traces.
- The palette's deferral (`afterFocusReturns`) and React Aria's focus on mount are not changed.
- Load L is one form of load (CPU threads in one process); a load of disk or memory is not registered.

## Addendum 1: amendment 1, U's outcome and the corrected negative control of KK5 (2026-11-28)

REGISTERED 2026-11-28, written after U, after RD and KK5 (519b08b7, MD1 at 411d2bdf), after the runs U3 and R6, and
before the corrected runs it registers; committed alone. Written by Claude Opus 5.5 (`claude-opus-5-5`).

**U's outcome** (copy `u` of 064ef99c with the trace; scripts `u.sh`, `trace_u.py`, `classify_u.py`, log `u.out` and the
logs it names, in the scratch folder; CPU 100 per cent at the start and the end of every run). U1 (KK4 under L): 2
passed, 3 failed (runs 1, 4, 5). U2 (KK3 under L): 1 passed, 4 failed (runs 1, 3, 4, 5). All 7 failures **UE**: at the
Escape no token, `opened` set to the stepped number, the focus outside the popover; `setOpened` had returned true 1500 ms
before it in KK4 (the hold began after it) and 5 to 38 ms before it in KK3; the stepped popover was added after the
Escape, or was already there unfocused (KK3 runs 1, 4, 5: `.pv-pop` count 1 at the Escape), and took the focus 4 to 16 ms
after it. In KK3's failures the first late key's request stepped to "residual of u" before the second key, which then
stepped to "residual of p" (0843's diagnosis of RA's 3 of 5): the Escape fell in p's window W. No UF, UJ, UH, UA or UX.
Outcome **U-E**; RD1 and RD2 were written as registered (RD2 as the remedy of a mechanism not seen).

**The defect.** KK5 is declared `mode: 'serial'`, so a failure of one of its tests stops the file: in U3 (KK5 on copy
`u`) KK5a failed as expected ("the registry closed the popover that had no focus yet") and KK5b, KK5c and KK5d did not
run. U3 therefore cannot show what it was registered to show, and a whole-file run of KK5 on a mutation shows only its
first failing test. R6 (on RD's tree, 4 of 4 passed) is not affected. The test is not changed; the procedure is
corrected. U3 stays recorded as made.

**Corrected runs**, each of KK5's four tests alone (`npx playwright test tests/unit/provenance-focus-f1000.spec.ts
--project=unit -g "KK5a"`, and so for KK5b, KK5c, KK5d), one run each:

- **U3'**, on copy `u`: expected KK5a and KK5b fail, KK5c and KK5d pass (U3's expectation).
- **KK5 on each mutation**, on copy `m` with the mutation applied alone (MD1, MD2, MD3, MC1'): all four tests. Expected
  as registered: MD1 fails KK5a and KK5c; MD2 fails KK5a; MD3 fails KK5b; MC1' fails KK5c. A test that fails beyond
  those is recorded. The whole-file runs of KK5 on the mutations, already in the rows script, are made and recorded as
  they come and do not decide.

The decision rule is unchanged, with U3' in place of U3 and the per-test runs as KK5's reads of the mutations.

## Addendum 2: results (2026-11-28)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Commits after the registration (1c2334bb): 519b08b7 (RD1, RD2, KK5),
411d2bdf (MD1 committed in place of MC1), 2de40f18 (amendment 1). Every run with `RCFD_BIN`, `RCFD_MCP_BIN`,
`RCFD_RUNNER_BIN` and `CARGO_TARGET_DIR` on this scratch folder's build of the tree's engine and `f447_bench`; the CPU at
the start and the end of each run, free memory and the process counts in `u.out`, `rows.out` and `r2.out` of the scratch
folder (scripts `u.sh`, `rows.sh`, `r2.sh`, `run.sh`, logs they name). Other agents' work ran throughout.

**Correction to amendment 1**: in KK3's failures of U, `setOpened` had returned true 0.5 to 21 ms before the Escape (runs
1, 3, 4, 5: 9.8, 0.5, 10.8, 21.4 ms), not "5 to 38 ms"; the classification does not change.

**U**: U-E (amendment 1). **U3** (whole file, on copy `u`): KK5a failed, the rest did not run (the defect of amendment 1).
**U3'** (test by test, on copy `u`): KK5a failed, KK5b failed, KK5c passed, KK5d passed: as expected.

| Row | Check | Limit | Measured | CPU (per cent) | Met |
|---|---|---|---|---|---|
| R1 | KK2 alone after RD, under L, 10 runs | 10 of 10 | 10 of 10 | 100 at start and end of each | yes |
| R2 | KK2 in whole `npm test` under L, 5 runs | 5 of 5 | 5 of 5 | 100 at start and end of each | yes |
| R3 | the provenance specs in the same 5 runs | 0 failed in each | 0 failed in each of 5 | 100 | yes |
| R4 | KK3 alone after RD, under L, 5 runs | 5 of 5 | 5 of 5 | 100 | yes |
| R5 | KK4 alone after RD, under L, 5 runs | 5 of 5 | 5 of 5 | 100 | yes |
| R6 | KK5 alone after RD, 1 run | 4 passed | 4 passed | 97 to 99 | yes |
| R7 | the committed patches M3, MA1, MD1 apply to RD's tree | 3 of 3 | 3 of 3 | | yes |
| R8 | `npm run typecheck` | exit 0 | exit 0 | | yes |
| R9, R10, R11 | `docs_site`, `roadmap_proposals.py check`, `process_report.py --check` | as registered | run after this addendum is committed; in the report | | |

Whole runs (R2), every failure (none in a provenance spec; all in specs this work does not touch): run 1 (1.3 h), 6 failed,
907 passed: case-file-adr0737:121, close-guard:220, service:145, service:177, service:229, workspace-first-open:59; run 2
(1.3 h), 5 failed, 907 passed: claude-code:159, close-guard:220, service:145, service:229, workspace-first-open:59; run 3
(1.3 h), 6 failed, 906 passed: claude-code:159, close-guard:220, service:145, 177, 229, workspace-first-open:59; run 4
(1.3 h), 5 failed, 907 passed: claude-code:159, close-guard:220, service:177, 229, workspace-first-open:59; run 5 (1.4 h),
5 failed, 907 passed: claude-code:159, close-guard:220, service:177, 229, workspace-first-open:59. 7 skipped in each.

| Mutation | What | KK4 or KK3 (3 runs, no L) | KK5, test by test | CPU (per cent) | Caught as registered |
|---|---|---|---|---|---|
| MD1 (committed) | the registry's Escape branch removed | KK4 3 of 3 | KK5a, KK5c fail (and KK5b) | 18 to 97 | yes |
| MD2 | RD1's close of a claimed token removed | KK4 3 of 3 | KK5a fails | 20 to 87 | yes |
| MD3 | RD2's spent test removed | (not a registered catcher) | KK5b fails | 37 to 70 | yes |
| MC1' | `setOpened` ignores a cancelled token | (not run) | KK5c fails (and KK5b) | 14 to 54 | yes |
| MA1 (ADR 0843's, committed) | the drop by time alone | KK3 **2 of 3** (run 1 passed) | (not a catcher) | 57 to 100 | **no** |

Diagnosis of MA1's run 1, from U's traces only (no traced run of the mutation was made): in every U2 run KK3's first late
request ran after the stall and 24 to 56 ms before the second key, with no other record queued; under MA1 that record is
dropped by age, the request takes none and steps from `opened`, the same outcome as with RA. MA1 then changes nothing in
that order, and KK3 catches it only when the second key is recorded before that request runs. KK3 is a timing-dependent
catcher of RA; ADR 0843 recorded MA1 caught 3 of 3 in another load.

Deviations: amendment 1 (KK5's serial mode; U3 test by test as U3'); its wrong number above; the whole-file runs of KK5 on
the mutations were made as scripted and do not decide (MD3 and MC1' failed KK5b, MD1 and MD2 KK5a, the rest not run). No
registered run was made again. Not run: a traced run of MA1. No crate was touched: no `cargo fmt`, `clippy` or `--lib`.

Actual size: partial; 0; 5 (U, the mutations, R1 with R4 and R5, R2's five whole runs, U3 and U3'); 0; about 110 000
bytes read.

Decision by the registered rule (amendment 1): **partial**. U gave U-E, R1 to R8 hold, U3' is as expected and MD1, MD2,
MD3 and MC1' were caught as registered, but MA1 was caught by KK3 in 2 of 3, not 3 of 3. The remedy held in every
registered run: KK2 10 of 10 alone and 5 of 5 in whole `npm test` under L, KK3 and KK4 5 of 5 each under L.

### Open questions for the maintainer

1. MA1, ADR 0843's committed patch of KK3, is not caught by KK3 every time, so the push script's expect-fail of it can
   pass. Options: (a) keep it, and accept that a push may report it as not caught; (b) register a deterministic check of
   RA in node, as KK5 is of RD, under F-1000 by rule 13, and commit MA1 beside it in place of KK3's; (c) drop MA1 as a
   committed patch and keep MD1 as this item's one. Recommendation: (b), since KK3 depends on whether the second key
   comes before the first request, and a unit check does not.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 0845, 2026-11-28, partial: a traced control of RC's tree under load showed every miss of KK4 (3 of 5) and KK3 (4 of 5) to be an Escape after the stepped popover took its open and before its dialog had the focus; the remedy RD (an Escape closes a Show provenance popover until its dialog has the focus, and a key pressed while an open is in flight is about that open) held in every run: KK2 10 of 10 alone and 5 of 5 in whole npm test under load, KK3 and KK4 5 of 5, KK5 4 of 4; ADR 0843's MA1 was caught by KK3 in 2 of 3.

> Gap: The remedy holds: KK2 passed 10 of 10 alone and 5 of 5 in whole npm test under load, KK3 and KK4 5 of 5 each (ADR 0845). Missing: ADR 0843's committed mutation MA1 (a key's record dropped by time alone) was caught by KK3 in 2 of 3 runs, since KK3 catches it only when the second key comes before the first request; a deterministic check of RA, with MA1 committed beside it, is still to be registered.

## Answers of the maintainer (2026-11-28), written by the lead

1. MA1's committed patch: option (b), a deterministic check of RA (the key's record lives ten frames), as KK5 is for RD, is
   registered under F-1000 by rule 13, and MA1 is committed beside it; taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Until then MA1's patch is not on main: the push's
   first attempt stopped because KK3 passed with it applied, so the lead took it out of the merge, and it stays on branch
   f1000-escape-until-focus.

Merged at 72842580 and pushed at df7afa01 (without MA1's patch). In the push's first whole `npm test` KK3
(`provenance-stall-f1000.spec.ts:66`) and `a11y.spec.ts:427` (reduced motion) failed; the second run passed.
