# ADR 0851: F-1000 registration, KK3 in whole npm test runs: a traced diagnosis of the popover left open after Escape

REGISTERED 2026-11-28, written before any code of F-1000 under this ADR and before any run of its checks.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1000-kk3-whole-run-trace.md` ([the brief](briefs/f1000-kk3-whole-run-trace.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 5. It is a follow-up of a miss registered
under F-1000 by rule 13, after [ADR 0850](0850-f1000-registration-ra-deterministic.md), whose question the lead answered
with option (a). Branch `f1000-kk3-whole-run-trace`, made by the lead at the brief's commit ddbe7b76; ADR 0843's RA and RC,
ADR 0845's RD and ADR 0850's KK6 are in its tree. Scratch folder `E:/projects/cfd/w49i-work/f1000-kk3-whole-run-trace-scratch`.

## The item

F-1000's acceptance (read from `docs/roadmap.json` by a script): "Every limit not stated here is registered in the ADR
before the run. The cause of KK2's failure in the first npm test of F-273's push (2026-11-27, "two keys in flight: a
popover open after Escape", the machine at about 100 % CPU) is diagnosed and remedied without loosening the case; KK2
passes in every one of a registered number of whole npm test runs under a registered load (at least 5), and alone in at
least 10." Its gap now: KK3 (`tests/e2e/provenance-stall-f1000.spec.ts`) failed in 2 of the 8 whole `npm test` runs with
recorded results on the code of RA, RC and RD (the push of df7afa01 and ADR 0850's R6), each time with the popover
"Provenance of residual of u" open and focused after the settle, at line 93; it passes in every run alone. This work
traces it in whole runs.

## What was read

AGENTS.md; the rules (version 5); the brief; ADR 0850 in full; ADR 0845 from "The window that RC leaves open" to its
remedy RD, and its Addendum 1 and 2 (U's outcome and classes); `tests/e2e/provenance-stall-f1000.spec.ts` (KK3) in full;
`src/renderer/provenance/registry.ts` in full; `useTrigger`, `showPopover` and `hidePopover` of
`src/renderer/provenance/Provenance.tsx` (lines 81 to 187); `afterFocusReturns` of `src/renderer/commands/CommandPalette.tsx`
(line 85); `tests/unit/provenance-record-f1000.spec.ts` (KK6) in full; `playwright.config.ts`; the headless window of
`src/main/index.ts` (lines 524 to 531, 550, 607); the binary lookups of `tests/support/f447.ts`, `project.ts`, `rcfd.ts`
and `runner.ts`; ADR 0845's `trace_u.py` and `run.sh` in its scratch folder. About 120 000 bytes. No arithmetic was done
beforehand.

## The sequence of KK3, as the code holds it

The row of run RE100 has the focus; a Ctrl+I (k0) opens "iterations", whose dialog takes the focus. A listener added
after the registry's holds the renderer's thread 2500 ms in the keydown of the next Ctrl+I (k1). Then Ctrl+I (k2) and
Escape. Each key's request is `showNow` two frames and a task after its key (`afterFocusReturns`). The pass is the
popover closed and the focus on the row after ten frames and 200 ms (`settle`).

The failure seen twice is "residual of u", the number one step from "iterations", open and focused. So exactly one step
was taken, from "iterations", and no Escape closed its result. With RA, RC and RD in the tree, an Escape closes a popover
in these cases only: with the focus in it (React Aria's key handler), with RC's token unclaimed (the open is cancelled),
or with the token claimed by the popover still `opened` (RD1, the registry closes it). An Escape with the focus outside
the popover and **no token**, while a popover is open, closes nothing (`registry.ts` line 140: the branch needs
`opening`). A popover open with the focus outside it and no token arises when its dialog never had the focus or lost it
after it had it, or when the token expired by its ten frames before the popover took it.

The main process shows the test window with `showInactive()` and background throttling off (`src/main/index.ts` lines
550 and 607): the window does not take the system's focus, but another window that closes or opens can give it or take
it. In a whole run other Electron windows open and close before KK3 (one worker, each e2e file its own Studio).

## Hypotheses, each with what it predicts in the trace

- **HK (the Escape before the first late request, the focus not in "iterations").** The stall delays k1's two frames,
  so k2 and Escape are handled before k1's request; at the Escape the focus is outside the popover (on the row or the
  body), no token, `opened` "iterations"; nothing closes; k1's request then steps to "residual of u". Predicts: at the
  Escape (registry's state) no token, `opened` set, focus outside `.pv-host, .pv-pop`; a `showNow` after the Escape with
  the outcome "stepped".
- **HG (a focus taken by another window).** The window loses or gains the system's focus during the test, and the focus
  of the page moves out of the dialog. Predicts: a window `blur` or `focus`, or a `focusout` from the popover to outside
  it with no Escape or step between, before the Escape; at the Escape as HK or HW.
- **HW (ADR 0845's window W without a token).** k1's request steps before the Escape; "residual of u" takes `setOpened`
  with no token, or its token is released or expired, and the Escape comes before its dialog has the focus. Predicts: at
  the Escape no token, `opened` "residual of u", focus outside the popover; HF when an `expired` of the step's token comes
  before its `setOpened`.
- **HF (the token's frames counted before the popover took it; RA's ten frames while the window is hidden or slow).** A
  sub-case of HW as above.
- **HM (a request after the Escape outside the window RD covers).** A `showNow` after the Escape whose outcome is
  "stepped" or "opened first" while at the Escape the focus was in the popover or a token was set. Predicts: the Escape
  closed or cancelled something, and a later request opened again.
- **HH (an Escape in the focused popover that closed nothing).** Predicts: the Escape with the focus in the popover, and
  no popover removed after it.
- **HL (the 2500 ms hold against the runner's load).** Not a mechanism of its own: it says which order HK, HW or HM
  takes. Read from the frames: the gaps between frames after the stall, and the times of k2, Escape and k1's request.

Each failing run is put in one class by the classification rule below; a run can carry HG and HL as labels beside its
class.

## The trace (copy `t`, not committed)

A scratch copy `t` of this registration's commit (`git archive`, its own `npm ci`), changed only by a script
`trace_kk3.py` of the scratch folder; the branch's code and specs are not changed by it. It adds:

1. In `registry.ts`, statements that push to `globalThis.__kkt` with `performance.now()`: `ask` (a token set); `expired`
   (an unclaimed token let go by its frames); `setOpened` (a token or not, cancelled or not, the return); `clearOpened`;
   `released` (a claimed token released by a focusin); at each Escape keydown in the registry's second listener, the state
   (a token or not, claimed or not, `opened` null or not and which key's entry, the focus inside `.pv-host, .pv-pop` or
   not, the branch taken); each outcome of `showNow` (records dropped, the record taken, whether it had a popover and
   whether that is `opened`, `opened` null or not, the outcome: spent, stepped, opened first, run opener, nothing).
2. In KK3's spec, before the row's `focus`, a recorder in the page: each keydown (time, key, the `.pv-pop` count, the
   focus owner: its tag, role and `aria-label` or `data-run`, inside the popover or not, `document.hasFocus()`,
   `document.visibilityState`); each `focusin` and `focusout` (time, target, inside the popover or not); window `focus`
   and `blur`; `visibilitychange`; each `.pv-pop` added (its dialog's label) or removed; and the time of every animation
   frame from the recorder's start to the end of the test.
3. In KK3's spec, a `finally` that 1500 ms after the test ends or fails writes the log, with the final `.pv-pop` count
   and the focus owner, as one JSON file `kk3-<epoch ms>.json` in `$RCFD_KK3_TRACE_DIR` (the scratch folder). Nothing is
   printed; no step, wait or assertion of KK3 changes.

**The runs T**: whole `npm test` in `t`'s `apps/studio-web`, one after another, no added load (other agents' work runs
as it does), each beside the CPU load in per cent at its start and its end (`Win32_Processor.LoadPercentage`), free
memory and the counts of cargo, rustc, node and electron processes; `RCFD_BIN`, `RCFD_MCP_BIN`, `RCFD_RUNNER_BIN` and
`CARGO_TARGET_DIR` on this work's build of the tree's engine and `f447_bench`. The runs stop after the run in which KK3
has failed for the second time, and at most 8 runs are made. Each run is made once.

**Classification** (a script `classify_kk3.py`, written before the first run; on each trace, failing or not): the
Escape is the recorder's Escape keydown and the registry's state at it.

- **C1** (HK, HW, HF): at the Escape no token, `opened` set, the focus outside the popover. Sub-labelled HK if `opened` is
  "iterations", HW if it is the stepped number, HF if an `expired` lies between the last `ask` and its `setOpened`.
- **C2** (HH): the focus in the popover at the Escape and no popover removed after it.
- **C3** (HM): a token or the focus in the popover at the Escape, and a `showNow` after it that stepped or opened.
- **C4**: no Escape in the registry's trace. **C5**: anything else.
- Labels: **HG** if a window `blur` or `focus`, or a `focusout` from the popover to outside it not caused by an Escape
  or a step (no keydown in the 50 ms before it), lies between k0's popover taking the focus and the Escape; **HL** with
  the largest gap between frames from k1's keydown to the settle.

**Outcomes of T**: **T-1**: KK3 failed in at least one run of T and every failing run is C1: the remedy RX below is
written. **T-X**: a failing run in C2 to C5: no code is written; the class and its trace are recorded, and the remedy
it points to is an open question. **T-0**: no failing run in T: no code is written, and the failure is put to the
maintainer as a question (the trace did not show it).

## The remedy each class points to

- **C1 (RX, written on T-1)**: in `registry.ts`, the registry's second keydown listener: an Escape (not a repeat, not
  composing) while **no** token is set, a popover is `opened` and the focus is outside `.pv-host, .pv-pop` and outside
  the palette (`.cp-dialog`): the registry closes that popover (`opened.close()`, the trigger's own close, which gives the
  focus back to its number or row), and calls `stopPropagation()` and `preventDefault()`, as RD1 does for a claimed token.
  The Escape was about the popover that is open: it is the one lifted surface, and with it open React Aria makes the rest
  of the page inert. Then a late request that took a record pressed on that popover finds it closed and is spent (ADR
  0813's rule, unchanged). An Escape with the focus in the popover stays React Aria's; one in the palette stays the
  palette's. `Provenance.tsx` is not changed.
- C2: the popover's key handling (React Aria) under the hold; no remedy named here.
- C3: a later request that the records do not tie to the closed popover; no remedy named here.
- C4, C5: none named.

## KK7, the unit check of RX (written on T-1 only)

A new spec `apps/studio-web/tests/unit/provenance-unfocused-f1000.spec.ts` (header: F-1000, ADR 0851) in the unit
project, with the stand-in DOM, fake frames and its own registry module (`registry.ts?kk7`) as KK6, and an element of
the palette whose `closest` matches `.cp-dialog`. Default mode, not serial. Each test starts with 12 frames run, the
focus on the row and the logs empty; it opens A by `showNow`, mounts it (`setOpened`), and moves the focus into its
dialog (which releases the token, RD1).

- **KK7a (KK3's failure, HK, fixed in order)**: the focus moves from the dialog to the row (a focusin on the row, as a
  focus taken); a Ctrl+I (r1, `at` A); Escape. Expected: the Escape is stopped by the registry and A's close is called
  once; then 2 frames and the request: nothing opens (only A's first open asked). On the tree without RX the Escape
  closes nothing, the request steps from A to B: KK7a fails.
- **KK7b (the focus in the popover stays React Aria's)**: Escape with the focus in the dialog. Expected: not stopped by
  the registry, A's close not called by it.
- **KK7c (the palette's Escape stays the palette's)**: the focus moves to the palette's element; Escape. Expected: not
  stopped by the registry, A's close not called by it.

KK7 starts no process; ADR 0828's runner teardowns are not needed by it.

## Checks

Rows R1 to R11 are made only on T-1; R12 to R15 always.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T | the traced whole runs, classified | as the outcomes above | the brief (runs until KK3 has failed at least twice or 8 runs) | T-1 | not a limit | code verification |
| R1 | KK7 alone (`--project=unit`, the file), on the code commit, 20 runs | 3 passed in each of 20 | ADR 0850's R1 (20 runs of a unit check) | 20 of 20 | pass or fail | code verification |
| R2 | KK7 on a scratch copy of the code commit with the committed MX1 applied, 20 runs | KK7a failed in each of 20 | ADR 0850's R2 | 20 of 20 | pass or fail | code verification |
| R3 | MX1 by `verify_patch`'s procedure in the worktree (`git apply`, its expect-fail command, `git apply -R`) | exits non-zero, `git status --short` empty after | rule 16 | as limit | pass or fail | code verification |
| R4 | KK3 alone, `--project=electron`, after one build and package of the code commit, 10 runs, CPU recorded | 10 of 10 | the brief ("KK3 alone at least 10") | 10 of 10 | pass or fail | code verification |
| R5 | KK2 (`provenance-escape-f988.spec.ts`) alone, as R4, 5 runs | 5 of 5 | the brief ("KK2 to KK6 alone at least 5 each") | 5 of 5 | pass or fail | code verification |
| R6 | KK4 (`provenance-gap-f1000.spec.ts`) alone, as R4, 5 runs | 5 of 5 | the brief, as R5 | 5 of 5 | pass or fail | code verification |
| R7 | KK5 (`tests/unit/provenance-focus-f1000.spec.ts`) alone, 5 runs | 0 failed in each | the brief, as R5 | 5 of 5 | pass or fail | code verification |
| R8 | KK6 (`tests/unit/provenance-record-f1000.spec.ts`) alone, 5 runs | 0 failed in each | the brief, as R5 | 5 of 5 | pass or fail | code verification |
| R9 | whole `npm test` on the code commit, 5 runs, no added load, CPU at start and end | exit 0 in each of 5 | the brief ("at least 5 whole npm test runs, every one passing") | 5 of 5 | pass or fail | code verification |
| R10 | the same runs: KK2 to KK7 and the other provenance specs (e2e `provenance-f828`, `provenance`; unit `provenance-f828`, `provenance`) | 0 failed in each of 5 | the brief; F-1000's acceptance (KK2 in every whole run) | 0 failed | pass or fail | code verification |
| R11 | `cargo fmt`, `clippy`, `--lib`: no crate is touched | not run | rule 7 (asks them of the crates touched) | | | |
| R12 | every committed `*.mutation.patch` under `apps/studio-web/tests` applies to this work's last code commit (`git apply --check`) | all apply | rule 16; the lead's note | all | pass or fail | code verification |
| R13 | `cargo test -p rcfd-cli --release --test docs_site` | 0 failed | rule 7; the brief | 0 failed | pass or fail | code verification |
| R14 | `python scripts/roadmap_proposals.py check` (`0851-F-1000.json` among the files) | exit 0 | rule 9 | exit 0 | pass or fail | code verification |
| R15 | `python scripts/process_report.py --check`, last | no failure but a generated file not current | rule 7 | as limit | pass or fail | code verification |

R9 includes `npm run build` (its typecheck). The 7 tests that main skips are recorded as skipped and do not decide R9.
A failure in R9 outside the provenance specs is recorded with its name and fails R9. No limit changes after a run. Each
registered run is made once. No test is skipped, removed, ignored or loosened; no wait of KK2 to KK4 is lengthened and
no assertion removed (the brief). The engine and `f447_bench` are built from this tree into this work's target folder.

## Negative controls and mutations (on T-1)

R2 is KK7's negative control: MX1 is the tree before RX, so KK7a failing there shows that KK7 tells RX from the code it
changes. Each further mutation is applied alone to a scratch copy `m` of the code commit (`git archive`, `node_modules`
joined to the worktree's) and checked by one run of the KK7 file. Caught means the named test failed; a failure beyond
it is recorded.

- **MX1** (committed as `apps/studio-web/tests/unit/provenance-unfocused-f1000.spec.mutation.patch`, first line
  `# expect-fail: cd apps/studio-web && npx playwright test tests/unit/provenance-unfocused-f1000.spec.ts --project=unit`;
  KK7 needs no app, so the command does not build or package it): RX's branch removed. Expected: KK7a fails.
- **MX2**: RX's test of the focus in the popover removed. Expected: KK7b fails.
- **MX3**: RX's test of the palette removed. Expected: KK7c fails.

## Size

Size (agent): partial; 1; 3 (T's whole runs, R4 to R8 after one build and package, R9's five whole runs); 1; 120000

## Decision rule

**Done** for F-1000 if T gives T-1 (the cause found in the trace: every failing traced run C1), R1 to R10 and R12 to
R15 hold (RX holds in every registered run: KK3 10 of 10 alone, KK2 and KK4 to KK6 5 of 5 alone, 5 of 5 whole `npm test`
runs passing with KK2 to KK7 in them) and MX1 to MX3 are each caught by the test named. **Partial** otherwise: on T-X,
on T-0, or on any miss. This is the brief's rule.

## Not covered

- RX covers C1 only. A class C2 to C5 is recorded and put to the maintainer; no remedy is written for it here.
- KK7 checks RX's rule in node with a stand-in DOM, not the browser's timing; KK3 and the whole runs cover that.
- No load is added in any run. ADR 0845's runs under its load L stand as recorded.
- The window's system focus is read in the page (`document.hasFocus()`, window `focus` and `blur`); the main process
  is not traced.

## Addendum 1: results (2026-11-29)

Written by Claude Opus 5.5 (`claude-opus-5-5`). The registration is fdba39b0; this addendum is the only commit after it.
No code was written: T gave T-0. The engine and `f447_bench` were built from this tree into this work's target folder
(`cargo build --release --bins -p rcfd-cli -p rcfd-runner -p rcfd-mcp -p rcfd-workspace`, `cargo build --release -p
rcfd-api --example f447_bench`), with `RCFD_BIN`, `RCFD_MCP_BIN`, `RCFD_RUNNER_BIN`, `RCFD_F447_BENCH` and
`CARGO_TARGET_DIR` set to them. No load was added; other agents' work ran throughout. Scripts and logs are in the scratch
folder: `trace_kk3.py`, `classify_kk3.py`, `run.sh`, `t.sh`, `t.out`, `t-1.log` to `t-8.log`, the traces
`traces/kk3-*.json` and their summary `t-summary.txt`. Copy `t` was typechecked (`npm run typecheck`, exit 0) before
the first run, as set-up.

**T** (whole `npm test` in copy `t`, 8 runs, the most registered; KK3 never failed, so the runs did not stop early):

| Run | Exit | Tests | KK3 | CPU at start, end (per cent) | Minutes |
|---|---|---|---|---|---|
| t-1 | 0 | 921 passed, 7 skipped | passed | 44, 40 | 13.2 |
| t-2 | 0 | 921 passed, 7 skipped | passed | 26, 57 | 13.1 |
| t-3 | 0 | 921 passed, 7 skipped | passed | 61, 79 | 13.1 |
| t-4 | 1 | 1 failed (`run-control.spec.ts:268`, the queue with per-run settings), 5 did not run, 915 passed, 7 skipped | passed | 24, 45 | 13.0 |
| t-5 | 0 | 921 passed, 7 skipped | passed | 23, 32 | 14.1 |
| t-6 | 0 | 921 passed, 7 skipped | passed | 13, 100 | 15.1 |
| t-7 | 0 | 921 passed, 7 skipped | passed | 85, 100 | 15.6 |
| t-8 | 0 | 921 passed, 7 skipped | passed | 100, 55 | 13.9 |

Outcome **T-0**: no failing run of KK3 in T, so no class was assigned to a failure, RX and KK7 were not written, and the
rows R1 to R10 were not run (the registration makes them on T-1 only). t-4's failure is outside the provenance specs and
does not decide T.

**What the eight passing traces show** (each run's trace classified by `classify_kk3.py`; all "C5 (passed)"):

- The first late key's request (k1's) ran 2501 to 2527 ms after k1, after the 2500 ms hold, in every run; k2 and the
  Escape were handled 2504 to 2518 ms after k1.
- In 7 of 8 the step was taken (to "residual of u", whose `setOpened` had a token) 2501 to 2502 ms after k1, and the
  Escape came 4 to 9 ms after that `setOpened`, with the focus on the row and the token **claimed**: RD1's branch closed
  the popover, and k2's request was spent through `via`. The Escape fell in ADR 0845's window W each time, and RD1 held
  it.
- In 1 of 8 (t-3) k1's request ran after k2 and the Escape, with the focus in "iterations": React Aria closed it, and
  both requests were spent.
- In 4 of 8 the dialog "iterations" lost the focus to no element (`focusout` with no `relatedTarget`) about 840 ms after
  k0, at the moment of k1's keydown, and k1 was recorded with the focus on the body; the focus came back into the dialog
  after the hold. In every run a later such `focusout` came 3335 to 3353 ms after k0, as the step closed the dialog. No
  window `blur` or `focus` and no `visibilitychange` was recorded in any run; `document.hasFocus()` was true at every key.
- The largest gap between frames after k1 was 2483 ms (the hold) in every run.

What this says: in these 8 runs the failing state did not occur, so the mechanism of the two recorded failures is still
not shown. The traces show that KK3's Escape lands in window W in most runs and that RD1's claimed token is what closes
the popover there. They also show a path the code leaves to class C1: the dialog can lose the focus to no element with a
popover open (seen at k1). If the stepped dialog took the focus (releasing the token) and then lost it so before the
Escape, the Escape would meet no token and no focused popover. This was not seen at the Escape in any run.

| Row | Check | Limit | Measured | Met |
|---|---|---|---|---|
| T | the traced whole runs, classified | as the outcomes | T-0: 8 runs, KK3 failed in 0 | T-0 (not a limit) |
| R1 to R10 | KK7, MX1, KK2 to KK6 alone, 5 whole runs | as registered | not run: made on T-1 only | not run |
| R11 | `cargo fmt`, `clippy`, `--lib` | not run, no crate touched | not run | as registered |
| R12 | every committed `*.mutation.patch` under `apps/studio-web/tests` applies | all | 15 of 15 apply (at fdba39b0; this work changes no code) | yes |
| R13, R14, R15 | `docs_site`, `roadmap_proposals.py check`, `process_report.py --check` | as registered | run after this addendum is committed; in the report | |

Mutations MX1 to MX3: not made (no RX, no KK7). Negative control R2: not made.

Deviations: none from the registered procedure. Each registered run was made once; no limit was changed, no test was
ignored, skipped, removed or loosened. No crate and no code of the Studio was touched, so there was no `cargo fmt`,
`clippy` or `--lib` run and no `npm test` of the branch beyond T (T ran on this registration's tree with the trace).

Actual size: partial; 1 (a traced run under load, below); 1 (T's eight whole runs); 1; about 125 000 bytes read.

Decision by the registered rule: **partial**. T gave T-0: the cause was not found in the trace, so no remedy was written
or checked.

### Open questions for the maintainer

1. KK3's failure in whole `npm test` runs did not occur in 8 traced runs at 13 to 100 per cent CPU; both recorded
   failures were in runs not traced (the push of df7afa01, its load not recorded; ADR 0850's R6, 97 per cent at its
   start). Options: (a) register under F-1000 by rule 13 traced whole runs under ADR 0845's load L (the trace and
   classification of this ADR, with RX and KK7 registered again as the remedy of C1), until KK3 has failed twice or 8
   runs; (b) write RX now as the remedy of a path the code and these traces show (the dialog losing the focus to no
   element with a popover open), as ADR 0843 wrote RA, with KK7 and MX1 to MX3 as registered here, and judge it in whole
   runs; (c) take KK3's whole-run failure out of F-1000 as a new item and judge F-1000 on its acceptance, which ADR 0845
   met; (d) leave it. Recommendation: (a), since the two failures came with the machine loaded and the traces show that
   the outcome depends on the order of the stepped dialog's focus against the Escape, which a load moves; RX is then
   written only if the trace shows C1.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 0851, 2026-11-29, partial: KK3 traced in 8 whole npm test runs without added load passed in all 8 (exit 0 in 7; one unrelated run-control failure), so the failing state was not shown; the traces show the Escape landing in ADR 0845's window W in 7 of 8, closed there by RD1's claimed token, and the provenance dialog losing the focus to no element with a popover open; no remedy was written.

> Gap: KK3 fails in some whole npm test runs (the push of df7afa01 and ADR 0850's run: a stepped popover "residual of u" open and focused after Escape), but 8 traced whole runs without added load did not reproduce it (ADR 0851), so its mechanism is not shown. A traced run under load, and ADR 0851's remedy RX if that trace shows class C1, are still to be registered.

## Addendum 2: amendment, row R11 is not a check (2026-11-29)

Written by Claude Opus 5.5 (`claude-opus-5-5`), after `python scripts/process_report.py --check` named the failure
"r: kind '' is not one of the four, 0851-f1000-registration-kk3-whole-run-trace.md: R11". Row R11 of the registration's
table records that rule 7's `cargo fmt`, `clippy` and `--lib` runs do not apply, since no crate is touched; it is not a
check and has no limit, so it has no kind. The registration is not edited. For the lead: the line
`0851-f1000-registration-kk3-whole-run-trace.md: R11` in `docs/process/exceptions/registration-kind.txt` passes it
over, as for row R1 of ADR 0816. No result or decision changes.

## Answers of the maintainer (2026-11-29), written by the lead

1. KK3's whole-run failure, not shown in 8 traced runs: option (a), traced whole runs under ADR 0845's load L, with the remedy
   RX registered again for class C1, under F-1000 by rule 13; taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

Row R11 is entered in `docs/process/exceptions/registration-kind.txt` (it records that rule 7's runs do not apply). Merged at
95406896 and pushed at cfc7d8f0.
