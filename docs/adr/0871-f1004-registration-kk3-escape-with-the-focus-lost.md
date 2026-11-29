# ADR 0871: F-1004 registration, KK3 in whole npm test runs: a trace without the frame recorder, and the remedy RX for an Escape with the focus lost

REGISTERED 2026-11-29, written before any code of F-1004 and before any run of its checks.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1004-kk3-whole-run.md` ([the brief](briefs/f1004-kk3-whole-run.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6 (the brief's header names version 5;
the lead's note and the rules' own date make version 6 the one in force). Branch `f1004-kk3-whole-run`, made by the lead
at the brief's commit aeacc003. Scratch folder `E:/projects/cfd/w49i-work/f1004-kk3-whole-run-scratch`. No crate is
touched. The Studio guardrails ([studio-guardrails.md](../studio-guardrails.md)) touched are G8 (keyboard reach, the focus
always visible) and G17 (provenance one click away); neither changes.

## The item

F-1004's acceptance (read from `docs/roadmap.json` by a script): "Every limit not stated here is registered in the ADR
before the run. The failure of KK3 (tests/e2e/provenance-stall-f1000.spec.ts) in whole npm test runs (the push of
df7afa01 and ADR 0850's run: the popover "residual of u" open and focused after Escape) is shown by a registered trace and
remedied without loosening the case; KK3 then passes alone in at least 10 runs and in at least 5 whole npm test runs,
every one with KK3 passing."

## What was read

AGENTS.md; the rules (version 6); the brief; `docs/studio-guardrails.md`; [ADR 0850](0850-f1000-registration-ra-deterministic.md)
in full; [ADR 0851](0851-f1000-registration-kk3-whole-run-trace.md) in full; [ADR 0853](0853-f1000-registration-kk3-trace-under-load.md)
in full; KK3's spec `apps/studio-web/tests/e2e/provenance-stall-f1000.spec.ts` in full; `src/renderer/provenance/registry.ts`
in full; `useTrigger`, `showPopover` and `hidePopover` of `src/renderer/provenance/Provenance.tsx`; `PaletteHost.tsx`;
`closeThen` and `afterFocusReturns` of `src/renderer/commands/CommandPalette.tsx`; the `provenance.show` cases of
`src/renderer/commands/run.ts`; the npm test part of `scripts/push_main.py`; ADR 0851's `trace_kk3.py`, `t-summary.txt` and
one of its traces (`traces/kk3-1795909419273.json`) in `E:/projects/cfd/w49i-work/f1000-kk3-whole-run-trace-scratch`; the
lines of KK3 in the push logs `w49i-work/push-0854.log`, `push-0859.log`, `push-0859b.log`, `push-0868.log`,
`push-f1000b.log`, `push-f1000c.log`, `push-f1000d.log`, `push-f996.log` (read only), and in the run logs of the scratch
folders of ADR 0845, 0848 (`f1000-kk2-under-load-scratch`), 0850, 0851 and 0853. About 140 000 bytes.

### Arithmetic beforehand, from those logs

Whole `npm test` runs with KK3's result recorded, on the tree with RA, RC and RD, **without the trace and without added
load**: the push of df7afa01 (2 runs: failed, passed), of F-1000's KK6 (1: passed), of F-996 (1: passed), ADR 0850's R6
(failed), the push of ADR 0854's merge (1: passed), of 0859 (3: failed, passed, failed), its second push 0859b (2: failed,
passed) and of F-1003 (0868, 2: failed, passed). That is **6 failures in 13 runs**. With the trace of ADR 0851 and no added
load: **0 in 8**. Were the failure rate of the untraced runs (6/13 = 0.46) that of the traced ones, 8 passes in a row would
have the probability 0.54^8 = 0.007. The trace is therefore not a neutral observer: something it adds hides the failure.

Playwright's durations of KK3 fall into two groups: 3.3 to 3.4 s, and 3.8 to 4.0 s. All 6 failures are 3.3 s. The passes
of the untraced runs above are 3.3 to 3.4 s in 3 (df7afa01's KK6 push, F-996, 0854) and 3.8 s in 4 (the second runs of
the pushes). ADR 0851's traced runs took 5.3 to 5.4 s, which is 3.8 to 3.9 s with the 1500 ms its `finally` waits. In that
trace, the first Ctrl+I's request ran 333 ms after its key (the palette's first, lazy load) and the popover's Engine fact
read about 490 ms; together they put k1 840 ms after k0. The 0.5 s between the two groups lies before k1: a run of the
3.3 s group reaches k1 about 0.4 s after k0. Which group a run falls in is not known beforehand; it is recorded (k1 − k0)
in every trace below.

## The sequence of KK3, as the code holds it, and the order that fails

The row of run RE100 has the focus; Ctrl+I (k0) opens "iterations", whose dialog takes the focus (its token released,
RD1). A listener added after the registry's holds the renderer's thread 2500 ms in the keydown of the next Ctrl+I (k1),
after PaletteHost and the registry have seen it. Then Ctrl+I (k2) and Escape. Each key's request runs `showNow` two
animation frames and a task after its key (`afterFocusReturns`). React Aria's FocusScope, which holds the focus inside an
open dialog, gives it back to the dialog on a frame when it has left to no element.

ADR 0851's trace shows (one run as an example, `kk3-1795909419273.json`): the dialog "iterations" lost the focus to no
element 1 ms before k1's keydown (`focusout` with no `relatedTarget`, seen in 4 of its 8 runs), so k1 was recorded with
the focus on the body; FocusScope gave it back on the first frame after the hold (2500 ms later); k1's request stepped on
the second; k2 and Escape reached the page 2504 to 2518 ms after k1. Three orders follow from where the Escape falls:

- **O1, the Escape after k1's step**: the stepped popover holds a claimed token or has the focus; RD1 or React Aria closes
  it; k2's request is spent. Pass (7 of ADR 0851's 8).
- **O2, the Escape before k1's step, the focus back in "iterations"**: React Aria closes it; both requests are spent
  (their popover closed since). Pass (1 of 8, t-3).
- **O3, the Escape before the first frame after the hold, the focus lost to no element**: no token is set (released at
  k0's open), the focus is outside the popover, so the registry's Escape branch does nothing (it needs `opening`), and React
  Aria never sees the key (it is not in its dialog). Then FocusScope gives the focus back to "iterations", k1's request
  finds its record's popover still open and steps to "residual of u", whose dialog takes the focus, and k2's request is
  spent (its popover "iterations" is no longer the one open). The state after the settle is **"residual of u" open and
  focused**: exactly the recorded failure. This is ADR 0851's class C1, label HK.

## Hypotheses

- **HR (the trace's frame recorder hides O3).** ADR 0851's recorder (kept by ADR 0853) runs a `requestAnimationFrame` loop
  from the row's focus to the end of the test. With it, the compositor produces a frame on every vsync, so the first
  frame after the 2500 ms hold is due at once and runs before Playwright's next key can arrive: O3 cannot occur. Without
  it, the page asks for frames only when something waits for one, and the first frame after the hold is scheduled anew,
  which leaves a window in which k2 and Escape can be handled before it. Predicts: a trace without the frame loop fails as
  often as untraced runs, and its failing runs are O3.
- **HK of ADR 0851 (the cause, C1).** Each failure is O3: at the Escape (the registry's own record of it) no token,
  `opened` "iterations", the focus outside `.pv-host, .pv-pop`; k1's `showNow` after the Escape with the outcome
  "stepped"; the focus lost to no element before k1 (a `focusout` from the popover with no `relatedTarget`, not followed by
  a `focusin` into the popover before the Escape).
- The other classes of ADR 0851 (C2 to C5) stay as defined there; a failing run in one of them is not O3.

## The trace (copy `t`, not committed)

A scratch copy `t` of this registration's commit (`git archive`, its own `npm ci`) in the scratch folder, changed by a
script `trace_f1004.py` of the scratch folder that is ADR 0851's `trace_kk3.py` with one change: the recorder's frame loop
is left out (no `requestAnimationFrame` is asked by the trace; the `frames` list of each trace file is empty). Everything
else is ADR 0851's: the registry's statements (`ask`, `expired`, `setOpened`, `clearOpened`, `released`, the state at
each Escape, each outcome of `showNow`), the recorder's keydowns (time, key, `.pv-pop` count, focus owner, inside the
popover or not, `document.hasFocus()`, visibility), `focusin` and `focusout` with their targets, window `focus` and
`blur`, `visibilitychange`, each `.pv-pop` added or removed, and the `finally` that writes one JSON file per run into
`$RCFD_KK3_TRACE_DIR` 1500 ms after the test. No step, wait or assertion of KK3 changes.

**The runs T**: whole `npm test` in `t`'s `apps/studio-web`, one after another, no added load (other agents' work runs as
it does), each with the CPU load in per cent at its start and end (`Win32_Processor.LoadPercentage`), free memory and its
minutes; `RCFD_BIN` (the path of `rcfd.exe`), `RCFD_MCP_BIN`, `RCFD_RUNNER_BIN`, `RCFD_F447_BENCH` and `CARGO_TARGET_DIR`
on this work's build of the tree's engine and `f447_bench`, and `RCFD_KK3_TRACE_DIR` on the scratch folder's `traces`.
At most 6 runs; the runs stop after the run in which KK3 has failed for the second time. KK3 failed in a run when its
trace's status is not "passed" or the run's failure list names `provenance-stall-f1000.spec.ts`. Each run is made once; a
run that leaves no trace of KK3 is recorded as not deciding.

**How a failing order is told from a passing one** (a script `classify_f1004.py` of the scratch folder, written before
the first run, on every trace): with k1 the recorder's second Ctrl+I keydown and the Escape the registry's `esc` record,

- **O3** (C1, HK): at the Escape no token, `opened` "iterations" (its number's text, `121 iterations`), the focus outside
  the popover, and the first `show` after k1 later than the Escape with the outcome "stepped".
- **C1 other**: at the Escape no token, `opened` set, the focus outside the popover, not O3 (HW or HF of ADR 0851).
- **O1**: the first `show` after k1 before the Escape. **O2**: the Escape before it with the focus in the popover.
- **C2 to C5** as ADR 0851's classification, for a failing run that is none of the above.

For each trace it also lists k1 − k0, whether the popover lost the focus to no element before k1, the times from k1 of
k2, the Escape, the first `show` after k1 and the first `focusin` into the popover after k1 (FocusScope's give-back, the
first frame after the hold), and the run's status.

**Outcomes of T**: **T-1**: KK3 failed in at least one run of T and every failing run is O3: the cause is shown. **T-X**:
a failing run that is not O3: the class and its trace are recorded; RX below is still written if every failing run is C1,
otherwise no code is written and the class is an open question. **T-0**: no failing run in T: the cause is not shown by
the trace; RX and KK8 are still written and judged (KK8 makes O3's order in the browser), and the item is partial by the
rule below. If a trace shows the cause outside the Studio (the engine, the test host), the work stops there and says so in
the open questions.

## The remedy RX (product code)

In `registry.ts`, the registry's second keydown listener, beside RD1: an Escape (not a repeat, not composing) while **no**
token is set (`opening` null), a popover is `opened`, and the focus is outside `.pv-host, .pv-pop` and outside the palette
(`.cp-dialog`): the registry closes that popover (`opened.close()`, the trigger's own close, which gives the focus back to
its number or the row it was opened from) and calls `stopPropagation()` and `preventDefault()`, as RD1 does. This is ADR
0851's RX. An Escape with the focus in the popover stays React Aria's; one in the palette stays the palette's. The Escape
was about the one popover open: while it is open React Aria makes the rest of the page inert, so the only places the
focus can be are the popover, the palette, or no element. A late request that took a record pressed on the popover then
finds it closed and is spent (ADR 0813's rule, unchanged). `Provenance.tsx` is not changed, nor any spec of KK1 to KK7.

## KK8, the browser check of O3 (a new spec, set-up of its own)

A new spec `apps/studio-web/tests/e2e/provenance-unfocused-f1004.spec.ts` (header: F-1004, ADR 0871), launched as KK3's
(the quick-start example, run RE100, the window 1440 by 900). One test, **KK8**: the Runs row focused; Ctrl+I opens
"iterations" and its Engine fact is read (as KK3's `openName`). Then one `page.evaluate` makes O3's order without a timing
race: it takes the focus off the dialog to no element (`blur()` of the active element; the document's active element is
then the body, the popover still open), and in the same task, with only microtasks between them (no frame, no task), it
dispatches on the body the keydowns Ctrl+I, Ctrl+I and Escape, as the page receives them after a hold (each a
`KeyboardEvent` on `document.activeElement`, bubbling, so the window's capture listeners and React's root see it). Then
KK3's settle (ten frames and 200 ms) and one read. Expected: no `.pv-pop` ("a popover open after Escape, the focus lost"),
and the focus on the row. Without RX the Escape closes nothing and k1's request steps to "residual of u": the failure of
KK3, made on purpose. KK8 starts the Studio and the engine's MCP server as KK3 does and ends them in its `afterAll` as
KK3's (`app.close`, `killPid` of the project's MCP pids).

KK8 is the set-up that makes the registered load of the brief's negative control: the order O3, forced.

## Checks

T and R11 to R14 always; R1 to R10 on T-1, on T-0, and on T-X when every failing run is C1. R3 to R5 and R8 follow one
`npm run build` and `npm run package:dir` of the code commit in the worktree (R8's runs build and package themselves).

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T | the traced whole runs (no frame loop), classified | as the outcomes above | F-1004's acceptance ("shown by a registered trace"); the brief | T-1 | not a limit | code verification |
| R1 | KK8 alone (`--project=electron`) on the code commit, 10 runs | 1 passed in each of 10 | the brief ("KK3 alone in at least 10 runs"), taken for the new spec of the remedy | 10 of 10 | pass or fail | code verification |
| R2 | KK8 alone on a scratch copy of the code commit with the committed MX1 applied, built and packaged, 10 runs | KK8 failed in each of 10, a popover open after Escape | the brief ("a negative control: the remedy removed, the failure shown under the registered load") | 10 of 10 | pass or fail | code verification |
| R3 | KK3 alone (`--project=electron`) on the code commit, 10 runs | 10 of 10 passed | F-1004's acceptance ("KK3 then passes alone in at least 10 runs") | 10 of 10 | pass or fail | code verification |
| R4 | KK2 (`provenance-escape-f988.spec.ts`) and KK4 (`provenance-gap-f1000.spec.ts`) alone, 5 runs each | 5 of 5 each | the brief ("KK1 and KK2 and every other spec unchanged"); ADR 0850's R5 (5 runs) | 5 of 5 | pass or fail | code verification |
| R5 | the other provenance e2e specs alone, once: `provenance-f828.spec.ts`, `provenance.spec.ts` | 0 failed | the brief, as R4; rule 7 | 0 failed | pass or fail | code verification |
| R6 | `npm run typecheck` on the code commit | exit 0 | rule 7; the goal | exit 0 | pass or fail | code verification |
| R7 | the unit tests (`npx playwright test --project=unit`) on the code commit, once | 0 failed | rule 7; the goal | 0 failed | pass or fail | code verification |
| R8 | whole `npm test` on the code commit, 5 runs, no added load, CPU at start and end | KK3 passed in each of 5 | F-1004's acceptance ("in at least 5 whole npm test runs, every one with KK3 passing") | 5 of 5 | pass or fail | code verification |
| R9 | the same 5 runs: KK2, KK4, KK8, the unit KK5 to KK6 and the other provenance specs (e2e `provenance-f828`, `provenance`; unit `provenance-f828`, `provenance`, `provenance-focus-f1000`, `provenance-record-f1000`) | 0 failed in each of 5 | the brief ("KK1 and KK2 and every other spec unchanged") | 0 failed | pass or fail | code verification |
| R10 | the same 5 runs: exit status and each failure outside the provenance specs, by name | recorded | the lead's note (known flakes `run-control.spec.ts:268`, `commands.spec.ts:156`, `a11y.spec.ts:427`) | exit 0 or a known flake | not a limit | code verification |
| R11 | every committed `*.mutation.patch` under `apps/studio-web/tests` applies to this work's last commit (`git apply --check`), and MX1 by `verify_patch`'s procedure (`git apply`, its expect-fail command, `git apply -R`) | all apply; MX1's command exits non-zero, `git status --short` empty after | rule 16; the lead's note | as limit | pass or fail | code verification |
| R12 | `cargo test -p rcfd-cli --release --test docs_site` | 0 failed | rule 7; the brief | 0 failed | pass or fail | code verification |
| R13 | `python scripts/roadmap_proposals.py check docs/roadmap/proposals/0871-F-1004.json` | exit 0 | rule 9; the lead's note | exit 0 | pass or fail | code verification |
| R14 | `python scripts/process_report.py --check`, last | no failure but a generated file not current | rule 7 | as limit | pass or fail | code verification |

No crate is touched, so rule 7's `cargo fmt`, `clippy` and `--lib` do not apply and are not a row. The skipped tests of
main are recorded as skipped and decide nothing. A failure in R8 outside the provenance specs decides only R10. No limit
changes after a run; each registered run is made once; no test is ignored, skipped, removed or loosened; KK3's
assertions, steps and waits are not touched (rule 2). The engine binaries and `f447_bench` are built from this tree into
`E:\projects\cfd\w49i-work\f1004-kk3-whole-run-scratch\target` with `CARGO_BUILD_JOBS=8` (ADR 0868 amendment 1).

## Negative controls and mutations (rule 16)

R2 is the negative control: MX1 is the tree without RX, and KK8 failing there in each of 10 shows the failure under the
registered order. Each mutation below is applied alone to a scratch copy `m` of the code commit (`git archive`,
`node_modules` joined to the worktree's), built and packaged, and checked by one run of KK8 (MX1 by R2's ten). Caught
means KK8 failed; a failure beyond it is recorded.

- **MX1** (committed as `apps/studio-web/tests/e2e/provenance-unfocused-f1004.spec.mutation.patch`, first line
  `# expect-fail: cd apps/studio-web && npm run build && npm run package:dir && npx playwright test tests/e2e/provenance-unfocused-f1004.spec.ts --project=electron`):
  RX's branch removed. Expected: KK8 fails ("residual of u" open).
- **MX2**: RX forgets the popover in place of closing it (`opened = null` in place of `opened.close()`). Expected: KK8
  fails ("iterations" left open, the requests spent).

## Size

Size (agent): partial; 0; 2 (T's whole runs, up to 6; R8's five whole runs); 1; 140000

## Decision rule

**Done** for F-1004 if T gives T-1 (the trace shows the cause: every failing traced run O3), R1 to R9 and R11 to R14
hold (the remedy holds in every registered run: KK8 10 of 10, KK3 10 of 10 alone and 5 of 5 in whole runs, KK2 and KK4 5
of 5, the provenance specs passing), R2 shows the failure without RX in each of 10, and MX1 and MX2 are each caught by
KK8. **Partial** otherwise: on T-0 or T-X, or on any miss. This is the brief's rule.

## Not covered

- Why the dialog loses the focus to no element just before k1 (a render of the popover as its facts arrive is the likely
  cause; it is not traced). RX makes the Escape close the popover whether or not the focus is in it.
- Which of the two duration groups a run falls in, and why; it is recorded, not explained.
- KK8 makes O3 with synthetic key events in one task; the browser's own delivery of keys after a hold is covered by KK3 in
  the whole runs.
- The main process is not traced.

## Amendment 1 (2026-11-29): RX narrowed to the focus on no element (RX'), and the copies of R2 with their own npm ci

Written by Claude Opus 5.5 (`claude-opus-5-5`) after T and rows R1 to R7, R2 and MX2 were run on the code commit 4e65e902
(RX as registered, MX1 at bfc6dc05), and before any run below. Their results stand as they came out and are reported in
the results addendum; nothing above is changed.

**Why.** R7 missed: the unit test KK5d of `tests/unit/provenance-focus-f1000.spec.ts` (ADR 0845, "a popover opened by a
click ... is not closed by the registry") failed on RX, since its stand-in moves the focus to the row with a popover open
and no token, and RX closes the popover there. KK5d is an existing test and is not edited (rule 2). RX's own derivation
says the focus can only be in the popover, the palette or on no element while a popover is open (the page is inert); O3,
every failing trace of T and KK8 have it on no element. So RX is narrowed to that case. And R2's ten runs and MX2's one
did not decide: the copies `m1` and `m2` had the worktree's `node_modules` joined by a junction, and
`scripts/package-dir.mjs` failed to move Electron's binary out of it (ENOENT), so no app was packaged and KK8 failed at
its launch, not on a popover open. That is a defect of the set-up.

**RX'** (replaces RX in the code): the registry's branch is taken only when `document.activeElement` is `null` or the body
(the focus on no element), with the other conditions of RX unchanged (no token, a popover `opened`, not a repeat, not
composing). An Escape with the focus on any element outside the popover (a click-opened popover with the focus left on the
row, KK5d) stays as before. MX1 is made again on RX' (`git diff`, same file name and first line); MX2 is RX' forgetting in
place of closing. A further mutation **MX3**: RX' with its focus test widened back to RX's (focus outside the popover and
the palette). Expected: KK5d fails (the unit project), KK8 passes.

**Corrected rows**, each made once on the amended code commit, as R1 to R11 were registered: **R1'** KK8 10 runs, **R2'**
KK8 with MX1' 10 runs in a copy `m1` with its own `npm ci` (no junction), **R3'** KK3 alone 10 runs, **R4'** KK2 and KK4 5
runs each, **R5'** the other provenance e2e specs once, **R6'** typecheck, **R7'** the unit project once, **R8'** to
**R10'** five whole `npm test` runs with the limits of R8 to R10, **R11'** the patches apply and MX1' by `verify_patch`'s
procedure. MX2' and MX3 by one run each in copies `m2` and `m3` with their own `npm ci` (MX3 by the unit project's
`provenance-focus-f1000.spec.ts` and by KK8). The limits are those of the registration. The decision rule is unchanged:
since R7 missed as registered, the item is partial whatever the corrected rows give; they are recorded for the lead.

## Amendment 2 (2026-11-29): RX' moved after RD1's branch, so that MD1's committed patch applies

Written by Claude Opus 5.5 (`claude-opus-5-5`) after the rows of amendment 1 were run on 1ae863e7 (MX1' at 499ed7eb),
before any run below. R11' missed: `apps/studio-web/tests/e2e/provenance-gap-f1000.spec.mutation.patch` (ADR 0845's MD1)
no longer applies, since RX' sits on the lines its hunk has as context. RX'' is RX' written after RD1's branch
(`else if (e.key === 'Escape' && opening)`) in place of before it; the two conditions exclude each other (`opening` set or
not), so the behaviour is RX''s. MX1 is made again on RX'' (MX1'', same file and first line). Rows, each once, on the
amended commit: **R6''** typecheck exit 0; **R7''** the unit project, 0 failed; **R1''** KK8 alone 3 runs, 3 of 3;
**R3''** KK3 alone 3 runs, 3 of 3; **R11''** every committed patch applies, and MX1'' by `verify_patch`'s procedure
(non-zero exit, the tree clean after). The limits are the registration's; the runs of amendment 1 stand for the rest, the
code being the same in behaviour. The decision rule is unchanged (the item is partial since R7 missed).

## Addendum 1: results (2026-11-29)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Commits: c3817e9f (registration), 4e65e902 (RX, KK8), bfc6dc05 (MX1),
fb168064 (amendment 1), 1ae863e7 (RX'), 499ed7eb (MX1'), 4ed28fa6 (amendment 2), 22c40f54 (RX''), 725d9f9a (MX1''), and
this addendum with the proposal file. The engine and `f447_bench` were built from this tree into the scratch target
folder (`CARGO_BUILD_JOBS=8`), with `RCFD_BIN`, `RCFD_MCP_BIN`, `RCFD_RUNNER_BIN`, `RCFD_F447_BENCH` and
`CARGO_TARGET_DIR` on them for every run. Logs, scripts and traces are in the scratch folder (`t.out`, `t-1.log` to
`t-4.log`, `traces/`, `t-classify.txt`, `r.out`, `rr.out` and the per-run logs `r*`, `a-*`, `b-*`).

**T** (whole `npm test` in copy `t`, the trace without the frame loop): 4 runs, then the registered stop after the second
failure.

| Run | Exit | KK3 | Order | k1 − k0 (ms) | Escape; first `show` after k1 (ms from k1) | Other failures |
|---|---|---|---|---|---|---|
| t-1 | 1 | **failed** ("residual of u" open and focused) | O3 | 339 | 2504.6; 2509.9 stepped | `commands.spec.ts:156`, `packaged-solid-run-f1003.spec.ts:164` |
| t-2 | 1 | passed | O2 | 340 | 2506.7; 2525.4 spent | `packaged-solid-run-f1003.spec.ts:164`, `run-control.spec.ts:268` |
| t-3 | 1 | passed | O2 | 341 | 2504.9; 2526.9 spent | `packaged-solid-run-f1003.spec.ts:164` |
| t-4 | 1 | **failed** ("residual of u" open and focused) | O3 | 338 | 2504.5; 2512.6 stepped | `packaged-solid-run-f1003.spec.ts:164` |

Outcome **T-1**: KK3 failed in 2 of 4 traced runs (against 0 of 16 with ADR 0851's frame loop, so HR holds), and both
are O3. In each failing trace the dialog "iterations" lost the focus to no element about 1 ms after the hold ended (2501
ms after k1); k2 and the Escape were handled with the focus on the body, no token and "iterations" opened; FocusScope gave
the focus back 2509 to 2512 ms after k1; k1's request then stepped to "residual of u", and k2's was spent. All four runs
were of the fast group (k1 − k0 about 340 ms). The cause is in the Studio's renderer, not the engine or the test host.

Deviation of T's set-up: `t.sh` counted a failure by line 66 of KK3's spec, but the traced spec has KK3 at line 103, so
it counted none. After t-1, before t-2 ended, `run.sh` was replaced (a new file) by one that applies the registered stop
itself; t-5 and t-6 were not started. `packaged-solid-run-f1003.spec.ts:164` failed in every whole run of this work: it
expects the packaged engine, and the registered set-up's `RCFD_BIN` points the Studio at the scratch build. It is outside
the provenance specs and decides only R10.

| Row | Limit | Measured | Met |
|---|---|---|---|
| T | as the outcomes | T-1: 2 failures in 4 runs, both O3 | T-1 |
| R1 | KK8 1 passed in each of 10 (RX) | 10 of 10 | yes |
| R2 | KK8 failed in each of 10 with MX1, a popover open | 10 failed at launch (no app packaged: the junction) | not deciding (amendment 1) |
| R3 | KK3 alone 10 of 10 (RX) | 10 of 10 | yes |
| R4 | KK2, KK4 5 of 5 each (RX) | 5 of 5, 5 of 5 | yes |
| R5 | `provenance-f828`, `provenance` 0 failed (RX) | 16 passed, 1 skipped | yes |
| R6 | typecheck exit 0 (RX) | exit 0 | yes |
| R7 | the unit project 0 failed (RX) | **1 failed**: KK5d (`provenance-focus-f1000.spec.ts:142`), 588 passed | **no** |
| R1' | KK8 10 of 10 (RX') | 10 of 10 | yes |
| R2' | KK8 failed in each of 10 with MX1' | 10 of 10 failed, each with "Provenance of residual of u" open | yes |
| R3' | KK3 alone 10 of 10 | 10 of 10 | yes |
| R4' | KK2, KK4 5 of 5 each | 5 of 5, 5 of 5 | yes |
| R5' | 0 failed | 16 passed, 1 skipped | yes |
| R6', R7' | exit 0; 0 failed | exit 0; 589 passed | yes |
| R8' | KK3 passed in each of 5 whole runs | 5 of 5 | yes |
| R9' | provenance specs 0 failed in each of 5 | 0 failed in each (KK2, KK3, KK4, KK8 and the rest passed) | yes |
| R10' | recorded | exit 1 in each: `packaged-solid-run-f1003.spec.ts:164` in 5 (set-up), `a11y.spec.ts:427` in 2 (known flake) | recorded |
| R11' | all patches apply | **120 of 121**: MD1 (`provenance-gap-f1000.spec.mutation.patch`) did not apply; MX1' by `verify_patch`'s procedure exit 1, tree clean | **no** (amendment 2) |
| R6'', R7'' | exit 0; 0 failed (RX'') | exit 0; 589 passed | yes |
| R1'', R3'' | KK8 3 of 3, KK3 3 of 3 | 3 of 3, 3 of 3 | yes |
| R11'' | all apply; MX1'' exit non-zero, tree clean | 121 of 121 apply; exit 1; `git status --short` empty | yes |
| R12 to R14 | `docs_site`, `roadmap_proposals.py check`, `process_report.py --check` | run after this addendum is committed; in the report | |

| Mutation | Test | Result |
|---|---|---|
| MX1 (RX removed) | KK8 | not deciding (set-up), see R2 |
| MX1' (RX' removed) | KK8 | caught, 10 of 10 ("residual of u" open) |
| MX1'' (committed, RX'' removed) | KK8 | caught (R11'', exit 1) |
| MX2 (RX forgets the popover) | KK8 | not deciding (set-up) |
| MX2' (RX' forgets the popover) | KK8 | caught ("Provenance of iterations" left open) |
| MX3 (RX' widened back to RX) | KK5d; KK8 | caught by KK5d; KK8 passed, as expected |

Not run: five whole `npm test` runs on RX'' (RX'' is RX' at another place of the same `if` chain; R8' ran on RX'). No
crate was touched. Actual size: partial; 0; 2 (T, 4 whole runs; R8', 5 whole runs); 2; about 150 000 bytes read.

Decision by the registered rule: **partial**. T showed the cause (T-1, both failures O3), and the remedy held in every
corrected run (KK3 10 of 10 alone and 5 of 5 in whole runs, KK8 10 of 10, the control failing 10 of 10 with the recorded
signature, each mutation caught). But R7 missed on the remedy as registered (RX closed a popover that the existing KK5d
says stays open) and R11' missed on RX' (MD1's patch no longer applied); both were corrected by amendments, and a miss
makes the item partial by the rule.

### Open questions for the maintainer

1. F-1004's acceptance is met by the corrected rows (the trace shows the cause; KK3 10 of 10 alone and 5 of 5 in whole
   runs), but the registered rule makes the item partial for two misses on the way. Options: (a) record F-1004 done on
   the corrected rows of amendments 1 and 2, the misses kept as recorded; (b) keep it partial and register one more set
   of five whole runs on RX'' with KK3 passing in each; (c) partial, no further work. Recommendation: (b), since the rule
   was registered before the runs and RX'' itself has had no whole runs; it costs about 70 minutes.
2. `packaged-solid-run-f1003.spec.ts:164` fails whenever `RCFD_BIN` points at an engine outside the package, as every
   agent's registered set-up does. Options: (a) a follow-up in which that spec clears the variables for its own launch;
   (b) the Studio briefs leave `RCFD_BIN` unset for whole runs; (c) leave it. Recommendation: (a).

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 0871, 2026-11-29, partial: a trace without ADR 0851's frame loop caught KK3's failure in 2 of 4 whole npm test runs, both with the Escape handled while the provenance dialog had lost the focus to no element and before the first late key's request; RX'' closes the open popover on such an Escape, and KK3 then passed 10 of 10 alone and 5 of 5 in whole runs, with KK8 and its control (10 of 10 failing with the remedy removed); two registered rows missed on the way and were corrected by amendments.

> Gap: The cause of KK3's whole-run failure is shown and remedied (RX'', ADR 0871), with KK3 10 of 10 alone and 5 of 5 in whole npm test runs on RX'. Missing: a clean pass by the registered rule: R7 (KK5d against the first RX) and R11' (MD1's patch against RX') missed and were corrected by amendments, and RX'' itself has had no whole npm test runs.

## Amendment 3 (2026-11-29): five whole npm test runs on RX'', after the lead's answers

Written by Claude Opus 5.5 (`claude-opus-5-5`) after the lead's message of 2026-11-29 (question 1 of addendum 1, option
(b); question 2, option (a), a follow-up the lead enters), taken on the maintainer's standing instruction of 2026-11-26.
Registered before any run below; the head is 6a30786c (RX'' at 22c40f54, MX1'' at 725d9f9a), and `git merge-tree` shows
no conflict with main at 3f58046b, so main is not merged.

**R8''**: whole `npm test` in the worktree's `apps/studio-web` on 6a30786c, 5 runs, one after another, each once, no
added load, CPU at start and end, under amendment 1's set-up with one change: `RCFD_BIN`, `RCFD_MCP_BIN` and
`RCFD_RUNNER_BIN` are left unset. `CARGO_TARGET_DIR` stays on this work's scratch target folder, which holds the engine
built from this tree, so `npm run package:dir` packages that engine, the tests find `rcfd` and `rcfd-mcp` through
`checkoutRelease` (`$CARGO_TARGET_DIR/release`), and the packaged Studio uses the engine it ships with, as in the lead's
push. `RCFD_F447_BENCH` stays on this work's `f447_bench`. Limit: **KK3 passed in each of 5** (F-1004's acceptance).
**R9''**: the provenance specs as R9, 0 failed in each of 5 (the brief). **R10''**: exit status and each other failure by
name, recorded; `packaged-solid-run-f1003.spec.ts`, `a11y.spec.ts:427`, `commands.spec.ts:156` and `run-control.spec.ts:268`
are outside this work and decide nothing here. The decision rule is unchanged; its verdict is stated again after these
runs.


## Addendum 2: results of amendment 3 (2026-11-29)

Written by Claude Opus 5.5 (`claude-opus-5-5`). The runs were made on c5515266 (amendment 3's commit; its code is
6a30786c's, RX''), with `RCFD_BIN`, `RCFD_MCP_BIN` and `RCFD_RUNNER_BIN` unset as registered (`run3.sh`, `r9.sh`,
`r9.out`, `c-r8-1.log` to `c-r8-5.log` in the scratch folder).

| Row | Limit | Measured | Met |
|---|---|---|---|
| R8'' | KK3 passed in each of 5 whole runs on RX'' | 5 of 5 | yes |
| R9'' | provenance specs 0 failed in each of 5 | 0 failed in each | yes |
| R10'' | recorded | exit 0 in each of 5: 937 passed, 13 skipped, 0 failed (13.1 to 19.0 minutes; CPU 6 to 90 per cent) | recorded |

With the three variables unset, `packaged-solid-run-f1003.spec.ts` passed in all five, as amendment 3 expected. None of
the known flakes failed.

Decision by the registered rule, stated again: **partial**. Every clause of F-1004's acceptance now holds on RX'': the
trace showed the cause (addendum 1, T-1), KK3 passed alone 10 of 10 (RX') and 3 of 3 (RX''), and in 5 of 5 whole
`npm test` runs on RX'' (all exiting 0). The rule makes any miss partial, and R7 and R11' missed before amendments 1
and 2 corrected them. Question 1's option (a) (done on the corrected rows) is still the lead's to take.

### For the lead: roadmap entries (replacing those of addendum 1)

> Status: partial.

> Note: ADR 0871, 2026-11-29, partial: a trace without ADR 0851's frame loop caught KK3's failure in 2 of 4 whole npm test runs, both with the Escape handled while the provenance dialog had lost the focus to no element and before the first late key's request; RX'' closes the open popover on such an Escape, and KK3 then passed 10 of 10 alone and 5 of 5 whole npm test runs on RX'' (all exit 0), with KK8 and its control; partial only because two registered rows (KK5d against the first RX, MD1's patch against RX') missed before amendments corrected them.

> Gap: Every clause of the acceptance holds on RX'' (ADR 0871: the trace shows the cause, KK3 10 of 10 alone and 5 of 5 whole npm test runs, all exit 0). Missing only a clean pass by the registered rule: rows R7 and R11' missed on the earlier forms of the remedy and were corrected by amendments 1 and 2; whether that suffices for done is the lead's decision (question 1, option (a)).

## Answers of the maintainer (2026-11-29), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

1. Q1: option (b). Five whole `npm test` runs on RX'' (amendment 3): KK3 passed in 5 of 5. F-1004 is written partial, as
   proposed: R7 and R11' missed against the remedies RX and RX', defects of those remedies, not of a test's set-up.
2. Q2: option (a). F-1012: `packaged-solid-run-f1003` clears the engine variables for the Studio it starts.

Merged at 0e27263b and pushed at 6aa20d08; the push's whole `npm test` passed in its first run.
