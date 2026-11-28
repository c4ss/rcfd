# ADR 0850: F-1000 registration, a deterministic check of RA (a key's record lives ten frames), with MA1 committed beside it

REGISTERED 2026-11-28, written before any code of F-1000 under this ADR and before any run of its checks.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1000-ra-deterministic.md` ([the brief](briefs/f1000-ra-deterministic.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 5. It is a follow-up of a miss registered
under F-1000 by rule 13, after [ADR 0845](0845-f1000-registration-escape-until-focus.md), whose question the lead answered
with option (b). Branch `f1000-ra-deterministic`, made by the lead at the brief's commit 0f029f4c (main with the brief);
ADR 0843's RA and RC and ADR 0845's RD are in its tree. Scratch folder `E:/projects/cfd/w49i-work/f1000-ra-deterministic-scratch`.

## The item

F-1000's acceptance (read from `docs/roadmap.json` by a script): "Every limit not stated here is registered in the ADR
before the run. The cause of KK2's failure in the first npm test of F-273's push (2026-11-27, "two keys in flight: a
popover open after Escape", the machine at about 100 % CPU) is diagnosed and remedied without loosening the case; KK2
passes in every one of a registered number of whole npm test runs under a registered load (at least 5), and alone in at
least 10." ADR 0845 met the clauses of the acceptance (KK2 10 of 10 alone, 5 of 5 in whole `npm test` under its load L)
and left the item partial on one registered row only: ADR 0843's mutation MA1 was caught by KK3 in 2 of 3 runs. Its gap
asks for a deterministic check of RA with MA1 committed beside it. That is this work.

## What was read

AGENTS.md; the rules (version 5); the brief; ADR 0845 in full; ADR 0843 from "The path of a Ctrl+I" to its mutations
(RA, KK3, MA1, MA2) and its Addendum 2's rows; `apps/studio-web/src/renderer/provenance/registry.ts` in full (as at
0f029f4c); `tests/unit/provenance-focus-f1000.spec.ts` (KK5) in full; `tests/e2e/provenance-stall-f1000.spec.ts` (KK3) in
full; MA1's patch as committed at e6e09749; `afterFocusReturns` of `src/renderer/commands/CommandPalette.tsx` (lines 84
to 86); `playwright.config.ts`; the head of `tests/unit/provenance-f828.spec.ts` and lines 70 to 90 of
`tests/unit/field-surface-values.spec.ts` (a module imported afresh by a query); `verify_patch` of
`scripts/push_main.py`; the push logs `w49i-work/push-f1000b.log` and `push-f1000c.log` (lines 1170 to 1398). About
90 000 bytes. No arithmetic beyond the numbers below was done beforehand.

## RA's rule as the code holds it

In `apps/studio-web/src/renderer/provenance/registry.ts` at 0f029f4c:

- line 45: `pressedOn`, one record per Show provenance key pressed, the oldest first: `at` (the popover open at the
  press, `opened`), `t` (its `performance.now()`), `frames` (the frames it has seen), `via` (RD2).
- line 47: `PRESS_LIFE_MS = 2000`; line 52: `PRESS_LIFE_FRAMES = 10`.
- lines 54 to 62: `countFrames`, a chain of animation frames that counts a record's frames up to `PRESS_LIFE_FRAMES` and
  then stops.
- line 125: the first keydown listener (window, capture) pushes the record `{ at: opened, t: performance.now() }`.
- lines 133 to 136: the second keydown listener starts the record's frame count (`countFrames(r)`) when it has none.
- line 274, in `showNow`: a record is dropped only when it is older than `PRESS_LIFE_MS` **and** has seen
  `PRESS_LIFE_FRAMES` frames: `pressedOn.filter((r) => now - r.t <= PRESS_LIFE_MS || (r.frames ?? 0) < PRESS_LIFE_FRAMES)`.
  Then the oldest record is taken (line 275), and a key pressed on a popover that has closed since is spent (line 276).

A key's request runs two animation frames and a task after its key (`afterFocusReturns`,
`CommandPalette.tsx` line 85). So a record that has seen fewer than 10 frames cannot have lost its request to the
deferral, however slow the frames are (ADR 0843's derivation of RA). MA1 is the form before RA: the frame condition
removed, a record dropped by time alone.

## Why KK3 does not catch MA1 every time

KK3 holds the renderer for 2500 ms at the first late key, then presses a second key and Escape. MA1 is caught only when
both keys are recorded before the first key's request runs. Then the first record is dropped by age, the first request
takes the second key's record and is spent, and the second request finds no record and opens "iterations". When the first
request runs before the second key is recorded, MA1 and RA give the same outcome (ADR 0845, Addendum 2). Which comes
first depends on the timing of frames against Playwright's key events. A unit check with a fake clock and frames fixes
the order.

## KK6, the unit check of RA

A new spec `apps/studio-web/tests/unit/provenance-record-f1000.spec.ts` (header: F-1000, ADR 0850) in the unit project,
beside KK5. It holds:

- **A fresh registry.** The spec imports `registry.ts` with a query of its own (`registry.ts?kk6`), as
  `field-surface-values.spec.ts` imports its worker. KK5 and `provenance-f828.spec.ts` import the same module in the same
  worker, and the registry adds its listeners once per module (`listening`). The query gives this file its own module and
  its own listeners.
- **A stand-in DOM** as KK5's, installed on `globalThis` before the import and removed after the file: an `EventTarget`
  window and document, an element class with `closest` (matching the popover only), `contains` and
  `compareDocumentPosition`. A row holds three numbers A, B and C.
- **Fake frames.** `requestAnimationFrame` queues its callback. The test's `frame()` runs the callbacks queued before it,
  and a callback queued while they run waits for the next `frame()`.
- **A fake clock.** `performance.now` is replaced for the file by the real clock plus an offset that the test advances
  (`advance(ms)`), and is restored after. So the clock never goes back, and a stall is an advance with no `frame()`.
- **The request of a key** is `showNow()` called by the test after `frame()` twice, as `afterFocusReturns` defers it.
  **Escape with the focus in the popover** is the window keydown (the registry leaves it, since the focus is in the
  popover) followed by the trigger's own close, which is React Aria's close (`clearOpened`, the focus back on the row).

The file runs in Playwright's default mode, not serial, so a failing test does not stop the others (ADR 0845,
amendment 1). Each test starts with 12 frames run (a token left by an earlier test expires), the focus on the row and
the logs empty. It opens A by `showNow`, mounts it (`setOpened`) and moves the focus into its dialog. The three tests:

- **KK6a (the frame condition; KK3's order fixed).** A Ctrl+I (record r1, `at` A); the clock advanced 2500 ms with no
  frame (KK3's `STALL_MS`, against `PRESS_LIFE_MS` 2000: margin 1.25); a second Ctrl+I (r2, `at` A); Escape in the
  popover (A closed). Then 2 frames and the first request, then 2 frames and the second request. Expected: no trigger's
  open is called after A's first one ("the second key's request opened nothing"). On MA1, r1 is dropped by age at the
  first request, the first request takes r2 and is spent, and the second finds no record and opens A: KK6a fails.
- **KK6b (both conditions: a lost record is let go).** A Ctrl+I (r1, `at` A) whose request never runs; 12 frames (r1 has
  seen 10, the chain then stops) and the clock advanced 2500 ms; Escape in the popover (A closed). A Ctrl+I on the row
  (r2, `at` null); 2 frames; its request. Expected: A's open is called again (r1 dropped, r2 taken, nothing open, the row's
  first number opened). With no record ever dropped, r1 is taken and spends the key: KK6b fails.
- **KK6c (the time condition: a young record is kept however many frames it has seen).** A Ctrl+I (r1, `at` A); 12
  frames, the clock not advanced; Escape in the popover (A closed); 2 frames; its request. Expected: no open after A's
  first. With a record dropped by frames alone, r1 is dropped, the request takes none and opens A: KK6c fails.

KK6 starts no process; ADR 0828's runner teardowns are not needed by it. No renderer code changes: this work registers
no fix, so `registry.ts` is not edited (the brief).

## MA1, committed beside KK6

ADR 0843's MA1 hunk applies to this tree with an offset (its line is 274 here, 238 there). It is made again with
`git diff` on this tree, with the same change (line 274's filter by time alone:
`pressedOn.filter((r) => now - r.t <= PRESS_LIFE_MS)`). It is committed as
`apps/studio-web/tests/unit/provenance-record-f1000.spec.mutation.patch`, with the first line
`# expect-fail: cd apps/studio-web && npx playwright test tests/unit/provenance-record-f1000.spec.ts --project=unit`.
KK6 needs no app, so the command does not build or package it. KK3's e2e patch is not committed again.

## KK3's failure in the push of F-1000's merge

Recorded from `w49i-work/push-f1000c.log` (the push of df7afa01): in the first whole `npm test` (run 1 of at most 3),
with no mutation patch applied (the app built and packaged by `npm test` itself), KK3 failed at line 93 of its spec,
"held renderer, two keys in flight: a popover open after Escape", `.pv-pop` count 1 where 0 was expected, after 3.3 s.
`a11y.spec.ts:427` (reduced motion, a 30.1 s timeout of a visible element) failed in the same run; 910 passed, 7 skipped,
2 did not run, 14.5 min. The second run passed (914 passed), and the push recorded `npm test` as flaky.

What this work can say: the failure was on the tree with RA, RC and RD (the tree of this branch). Its outcome is the one
MA1 produces in KK3, a popover open after the settle. But the tree had RA, and a popover open after the settle is also
the outcome of the windows that ADR 0843 and 0845 diagnosed (HC, HE). What it cannot say: which mechanism. No trace was
made in the push, the error context it names is not on disk, and the CPU load of that run is not recorded. KK6 checks
RA's rule in node and not KK3's timing, so a pass of KK6 says nothing of that failure. This work registers no diagnosis
or remedy of it. KK3's 5 runs alone and its run in the whole `npm test` below sample it again, without a trace. A
diagnosis is put to the maintainer as a question of scope.

## Checks

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1 | KK6 alone (`--project=unit`, the file), on this work's code commit, 20 runs | 3 passed, 0 failed in each of 20 | the brief ("KK6 at least 20 times ... passing in every one without it") | 20 of 20 | pass or fail | code verification |
| R2 | KK6 alone on a scratch copy of the code commit with the committed MA1 patch applied, 20 runs | KK6a failed in each of 20 | the brief ("MA1 caught in every one") | 20 of 20 | pass or fail | code verification |
| R3 | the committed MA1 patch by `verify_patch`'s procedure in the worktree (`git apply`, its expect-fail command, `git apply -R`), 1 run | the command exits non-zero, and `git status --short` is empty after | rule 16 (the push script applies it) | as limit | pass or fail | code verification |
| R4 | KK3 (`provenance-stall-f1000.spec.ts`) alone, `--project=electron`, after one build and package of the code commit, 5 runs, no added load, CPU recorded | 5 of 5, 0 failed | the brief ("KK3 and KK4 at least 5 each"; the decision rule) | 5 of 5 | pass or fail | code verification |
| R5 | KK4 (`provenance-gap-f1000.spec.ts`) alone, as R4, 5 runs | 5 of 5, 0 failed | the brief (as R4) | 5 of 5 | pass or fail | code verification |
| R6 | one whole `npm test` in `apps/studio-web`, no added load, CPU at its start and end | exit 0 | the brief ("one whole npm test"; "npm test passes") | exit 0 | pass or fail | code verification |
| R7 | the same run: KK2, KK3, KK4, KK5, KK6 and the other provenance specs (e2e `provenance-f828`, `provenance`; unit `provenance-f828`, `provenance`) | 0 failed | the brief (KK2, KK3 and KK4 pass in every registered run); rule 7 | 0 failed | pass or fail | code verification |
| R8 | every committed `*.mutation.patch` under `apps/studio-web/tests` applies to the code commit (`git apply --check`) | all apply | rule 16; the lead's note (the committed patches still apply) | all | pass or fail | code verification |
| R9 | `cargo test -p rcfd-cli --release --test docs_site` | 0 failed | rule 7; the brief | 0 failed | pass or fail | code verification |
| R10 | `python scripts/roadmap_proposals.py check` (all proposal files, `0850-F-1000.json` among them) | exit 0 | rule 9 | exit 0 | pass or fail | code verification |
| R11 | `python scripts/process_report.py --check`, last | no failure but a generated file not current | rule 7 | as limit | pass or fail | code verification |

R6 includes `npm run typecheck` (its build). The 7 tests that main skips are recorded as skipped and do not decide R6. A
failure in R6 outside the provenance specs is recorded with its name and fails R6: the brief's rule asks that `npm test`
pass. No limit changes after a run. Each registered run is made once. No test is skipped, removed, ignored or loosened,
and no wait of KK2, KK3 or KK4 is lengthened. No crate is touched, so there is no `cargo fmt`, `clippy` or `--lib` run
(rule 7 asks them of the crates touched). The engine binaries the e2e specs need (`RCFD_BIN` and the others) are built
from this tree into this work's own target folder.

## Negative controls and mutations

R2 is KK6's negative control: MA1 is the rule of the tree before RA (ADR 0813's V2), so KK6a failing there shows that
KK6 tells RA from the rule it replaced. Each of the further mutations below is applied alone to the scratch copy `m` of
the code commit (`git archive`, `node_modules` joined to the worktree's) and checked by one run of the KK6 file, all three
tests. Caught means the named test failed. A test failing beyond the one named is recorded.

- **MA1** (committed): line 274 by time alone. Expected: KK6a fails (R2, 20 runs); KK6b and KK6c pass.
- **MA2** (ADR 0843's): `PRESS_LIFE_FRAMES` 1 in place of 10. Expected: KK6a fails (r1 has seen 1 frame, the limit, and
  is older than 2000 ms).
- **MA3**: the frame count not started (`countFrames(r)` at line 136 removed): a record's `frames` stays undefined and it
  is never dropped. Expected: KK6b fails.
- **MA4**: line 274 by frames alone (`pressedOn.filter((r) => (r.frames ?? 0) < PRESS_LIFE_FRAMES)`). Expected: KK6c fails.
- **MA5**: line 274 removed (no record is dropped). Expected: KK6b fails.

## Size

Size (agent): done; 0; 2 (R4 with R5 after one build and package, R6's whole `npm test`); 1; 90000

## Decision rule

**Done** for F-1000 if R1 to R11 hold (KK6 catches MA1 in every one of 20 runs and passes in every one of 20 without
it, KK3 and KK4 pass 5 of 5, the whole `npm test` passes with KK2, KK3 and KK4 in it, and the patches apply) and each
of MA2 to MA5 is caught by the test named. **Partial** otherwise. This is the brief's rule, with the rows of rule 7 and
the further mutations of rule 16 added.

## Not covered

- KK3's failure in the push is not diagnosed (above).
- KK6 checks the registry's rule with a fake clock and frames. It does not check that `afterFocusReturns` defers a
  request by two frames, nor any timing of the browser. KK3 covers those.
- RD (ADR 0845) is checked by KK5 and is not changed or checked again here except in R6 and R7.
- No load is added in R4 to R6. ADR 0845's runs under load L stand as they were recorded.

## Addendum 1: results (2026-11-28)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Commits after the registration (7dcbeb03): cd19ce3d (KK6 and the MA1
patch). Every run was made on cd19ce3d. The engine binaries came from this tree, built into this work's target folder
(`cargo build --release --bins -p rcfd-cli -p rcfd-runner -p rcfd-mcp -p rcfd-workspace`), with `RCFD_BIN`,
`RCFD_MCP_BIN` and `RCFD_RUNNER_BIN` set to them. No load was added; other agents' work ran throughout. Logs are in the
scratch folder: `r1.out`, `r2.out`, `mut.out`, `r3.log`, `r45.out`, `r6.out`, `r6.log`, `r8.out` and the per-run logs
they name; KK3's error context of R6 is in `r6-kk3-error-context/`. The CPU load in per cent was taken
(`Win32_Processor.LoadPercentage`) at the start and the end of each run.

| Row | Check | Limit | Measured | CPU (per cent) | Met |
|---|---|---|---|---|---|
| R1 | KK6 alone, 20 runs | 3 passed in each of 20 | 3 passed in each of 20 | 39 to 85 | yes |
| R2 | KK6 with the committed MA1 applied, 20 runs | KK6a failed in each of 20 | KK6a failed in each of 20 ("the second key's request opened nothing": A opened again); KK6b and KK6c passed in each | 35 to 97 | yes |
| R3 | MA1 by `verify_patch`'s procedure in the worktree | the command exits non-zero, the tree clean after | exit 1 (KK6a failed), `git status --short` empty after | | yes |
| R4 | KK3 alone, 5 runs | 5 of 5 | 5 of 5 | 35 to 91 | yes |
| R5 | KK4 alone, 5 runs | 5 of 5 | 5 of 5 | 37 to 99 | yes |
| R6 | one whole `npm test` | exit 0 | **exit 1**: 3 failed, 890 passed, 7 skipped, 28 did not run, 13.5 min | 97 at the start, 60 at the end | **no** |
| R7 | the provenance specs in R6 | 0 failed | **1 failed**: KK3 (`provenance-stall-f1000.spec.ts:66`); KK2 1 of 1, KK4 1 of 1, KK5 4 of 4, KK6 3 of 3, e2e `provenance-f828` 6 passed and 1 skipped (one of main's 7), e2e `provenance` 10, unit `provenance-f828` 7, unit `provenance` 16 passed | as R6 | **no** |
| R8 | every committed mutation patch under `apps/studio-web/tests` applies | all | 15 of 15 apply | | yes |
| R9, R10, R11 | `docs_site`, `roadmap_proposals.py check`, `process_report.py --check` | as registered | run after this addendum is committed; in the report | | |

| Mutation | What | Test named | Measured | Caught as registered |
|---|---|---|---|---|
| MA1 (committed) | line 274 by time alone | KK6a | KK6a failed 20 of 20; KK6b and KK6c passed | yes |
| MA2 | `PRESS_LIFE_FRAMES` 1 | KK6a | KK6a failed; the others passed | yes |
| MA3 | `countFrames(r)` of line 136 removed | KK6b | KK6b failed; the others passed | yes |
| MA4 | line 274 by frames alone | KK6c | KK6c failed; the others passed | yes |
| MA5 | line 274 removed | KK6b | KK6b failed; the others passed | yes |

**R6's failures.** (1) `data-routes.spec.ts:94` (P12, tiny raw: `lengthUnit` null where "m" was expected) and
`data.spec.ts:73` (the service route's `lengthUnit` null where "m" was expected). After them, 28 tests of these serial
files did not run. Cause, from `tests/support/f447.ts` lines 23 to 31: the `f447_bench` example was not in this work's
target folder, since the registered build named `--bins` only, so the spec took the main checkout's
`target/release/examples/f447_bench.exe` (built 2026-11-16), which predates ADR 0738's length unit. This is a defect of
this work's set-up, not of the code; R6 is missed as registered and the run is not made again. (2) KK3, at line 93,
"held renderer, two keys in flight: a popover open after Escape", `.pv-pop` count 1, 3.3 s. The page snapshot of its
error context shows the dialog "Provenance of residual of u" open and focused (`[active]`) after the settle. "Residual
of u" is the number a step from "iterations" opens. So a late key's request stepped from "iterations" before the Escape,
and the stepped popover was open and focused after it. This is the outcome of the push's failure as well. No trace was
made, so the mechanism is not shown. The code admits at least two: the step's token expired by its 10 frames before the
popover took it, so the Escape met no token (HF of ADR 0845), or the Escape was handled before the step's request ran.
Neither is tested here.

**What this says of KK3.** KK3 has now failed in 2 of the 8 whole `npm test` runs with recorded results on the code
of RA, RC and RD: the push's first and R6. It passed in ADR 0845's 5 under L and in the push's second. Alone it passed
in ADR 0845's 5 under L and in R4's 5. KK6 shows that RA's rule holds in node in every one of 20 runs and that MA1 is caught in every one of 20. So
KK3's failure in a whole run is not RA's rule. It is a timing of the whole run that this work did not trace.

Deviations: none from the registered procedure. R6 was made once, with the set-up defect above. No limit was changed,
no test was ignored, skipped, removed or loosened, and no run was made again. The durations Playwright reports for KK6a
and KK6b (about 2.5 s) include the fake clock's 2500 ms, since Playwright reads `performance.now` too. No crate was
touched, so there was no `cargo fmt`, `clippy` or `--lib` run. Not run: a traced run of KK3, and a whole `npm test` with
`f447_bench` built from this tree.

Actual size: partial; 1 (a traced diagnosis of KK3 in whole runs); 2 (R4 with R5, R6); 1; about 100 000 bytes read.

Decision by the registered rule: **partial**. R1 to R5 and R8 hold, and every mutation was caught by the test named:
KK6 catches MA1 in every one of 20 runs and passes in every one of 20 without it. But R6 and R7 missed. The whole
`npm test` failed: KK3 failed in it, and two data specs failed on a stale `f447_bench` of the set-up.

### Open questions for the maintainer

1. KK3 fails in whole `npm test` runs (the push of df7afa01 and R6 here, both with a stepped popover "residual of u"
   open and focused after Escape), though it passes alone and KK6 shows RA's rule holds. Options: (a) register under
   F-1000 by rule 13 a traced diagnosis of KK3 in whole `npm test` runs (ADR 0845's trace of U in KK3, at least 3 whole
   runs, the mechanism classified before any remedy), F-1000 staying partial; (b) take KK3's failure in a whole run as
   a new item, and judge F-1000 on its own acceptance, which ADR 0845 met; (c) leave it. Recommendation: (a), since a
   popover open after Escape is the outcome F-1000's acceptance asks to remedy, and ADR 0845's trace classified every
   failure it saw.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 0850, 2026-11-28, partial: KK6, a unit check of RA with a fake clock and frames, passed in 20 of 20 runs and caught MA1 (now committed beside it) in 20 of 20, with MA2 to MA5 each caught; KK3 and KK4 passed 5 of 5 alone, but in the one whole npm test KK3 failed (a stepped popover open and focused after Escape, as in the push of df7afa01) and two data specs failed on a stale f447_bench of the set-up.

> Gap: RA's rule is checked deterministically (KK6 20 of 20, MA1 caught 20 of 20, ADR 0850). Missing: KK3 fails in whole npm test runs (the push of df7afa01 and ADR 0850's run: the popover a late key stepped to, "residual of u", open and focused after Escape), though it passes alone 5 of 5; its mechanism in a whole run is not traced.

## Answers of the maintainer (2026-11-28), written by the lead

1. KK3's failures in whole `npm test` runs: option (a), a traced diagnosis under F-1000 by rule 13, F-1000 staying partial;
   taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

The set-up note is taken: a Studio brief's build line now adds `cargo build --release -p rcfd-api --example f447_bench`. The
two `lengthUnit` failures of ADR 0848's addendum 2 had the same cause (a stale `f447_bench.exe`).

Merged at c4ac9ab2 and pushed at fbb00f09; the push's whole `npm test` passed in its first run and MA1's patch failed as expected.
