# ADR 1289: F-1164 registration: the red studio-web job: runs G7, quiet-f995 on Linux and the two following-panel specs

Status: **REGISTERED 2026-12-22, written before any code of F-1164 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6, a background agent of the lead. It answers the brief
`docs/adr/briefs/f1164-studio-ci-red.md` ([the brief](briefs/f1164-studio-ci-red.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1164-studio-ci-red`, base
554175b1a. Studio work: [studio-guardrails.md](../studio-guardrails.md) applies.

Size (agent): partial; 0; 1; 3; 700000

(Expected partial: the cause of G7 lies in the spec, whose edit is the maintainer's, so the whole `npm test` runs of the
acceptance cannot be made with the corrected spec. One heavy local run at most. Three questions: one edit per faulty
spec. Hosted runs: one diagnosis run and the gate.)

## The acceptance (F-1164, from `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. The cause of ADR 1094's failure of
> tests/e2e/runs.spec.ts:231 at line 274 [...] is found from the spec's own logs or a registered reproduction, and either
> the Studio is corrected so the step follows status.json within the limit, or the spec's window is shown to be wrong and
> its correction is put to the maintainer (an existing-spec edit); G7 then passes in a registered number of whole npm test
> runs on the lead's machine, with every other spec unchanged.

The brief adds, as parts with their own verdicts, `quiet-f995.spec.ts:371` (part Q) and the pair
`canvas-f1150.spec.ts:167` and `canvas-f1151.spec.ts:193` (part K). G7 is part G.

## What was read, and what was found beforehand

The hosted logs and the report artifacts of runs 50945293978, 50695948185, 50678731966 and 50516826428; ADR 1244 (F-1239,
partial, the same tests), ADR 1246, the unmerged branch `f1239-studio-flaky-tests` (the commits 83b19957a, 33875833b and
99c0efc74), its scratch logs, and the artifacts of its hosted runs 50645570101 to 50666743095; the specs named;
`Canvas.tsx`, `FieldViewport.tsx`, `FieldCanvas.tsx`, `src/main/project/session.ts`, `src/shared/project.ts`,
`src/main/index.ts`; `ci.yml` (its `workflow_dispatch` starts every job, on any ref).

**G.** The poll of line 264 asks that the step shown be at most 120 steps behind `status.json`. The head of the spec gives
the rate it was written for, "about 55 iterations a second": 120 steps were 2.2 s. The Studio reads an active run's step
once per `RUN_POLL_MS` = 1000 ms, looked at every `FEED_POLL_MS` = 400 ms (README, "The run list and run state", decision
D2; ADR 0807), so in fact about every 1200 ms. ADR 1244's diagnosis log `g7-s1.log` (local, loaded) gives, by the
arithmetic made here over 178 pairs of looks, a median of 788 steps a second (224 to 1046): 120 steps are 0.15 s, the step
shown was a median of 404 steps behind, and 42 of 296 looks fell in the window. With the default poll intervals there are
about 13 looks in 10 s, so the test is a draw. Hypothesis: the window is in steps where the product's promise is in time.

**Q.** `openOffline` (line 184) opens the test's own `BrowserWindow` with `opacity: 0`. `src/main/index.ts` line 546 says
of the Studio's own window that Chromium on X11 takes a fully transparent window for a hidden one and stops painting it,
and leaves the opacity out on Linux. ADR 1244: 24 of 24 hosted ubuntu jobs failed before 83b19957a (the same exception in
the spec) and 0 of 10 after it. Not shown there: the two windows side by side in one run.

**K.** A temporary spec (scratch, not committed) repeated the two specs' actions on a live run and recorded in the page
every focus change, key, pointer event and swap of a panel's two field views. The product was unchanged; machine at 87 to
99 % CPU. Of 360 key trials 18 lost all four keys and of 960 clicks 10 were lost by themselves (4 more followed from a
lost one). Every one of them has a swap in it, of three kinds:

- K-a, 11 key trials: `focus()` landed on the shown view's frame; the swap hid that view (`canvas.css` line 46,
  `visibility: hidden`); the focus fell to the body and the keys reached nothing. A user meets this: **product**.
- K-b, 7 key trials: no `focusin` at all. Playwright's `locator.focus()` finds the element in one call and focuses it in a
  second; the swap came between, and `focus()` on a hidden element does nothing: **test**.
- K-c, all 10 clicks: `pointerdown`, swap, `pointerup` on another element 1 to 15 ms later, no `click`. A user meets
  this, more often than a robot, whose press is short: **product**.

ADR 1244's fix (99c0efc74, unmerged) was then tried on the same trials: K-a 0 of 200, K-b 7 of 200, and K-c still 4 of 600.
It asks "is a pointer down?" in the updater given to `setState`; React evaluates such an updater at once when nothing is
queued, so a press that comes after the call and before the commit is not seen. That, with K-b, is why its S2 and S4
missed. These numbers are diagnosis, not checks.

## Design

First principles; no published source and no vendor document is used.

1. **Part K, product.** In `RunFieldPanel` (`Canvas.tsx`): (a) which view is shown is decided in the render that commits
   it: while a press is down in the panel (a pointer, or Enter or Space on a control) the view shown stays, and the two
   views' snapshots are not moved. Render and commit of such an update are one task, so no press can come between.
   (b) The release is acted on in a task after it, so the `click` that follows a `pointerup` comes first. A cancelled
   pointer and a window that loses the focus end the press too. (c) The keyboard focus goes with the view shown, as in
   99c0efc74: the same control of the other view, or its frame. A panel in which nothing is pressed or focused behaves as
   before.
2. **Part G, product.** No change: the Studio keeps the period it documents. New spec `runs-f1164.spec.ts` holds that
   promise in time.
3. **Tests.** No existing spec is edited. The edit each faulty spec needs is written in the addendum and tried on a
   **copy** made at run time by the diagnosis workflow, never on the file.
4. **Hosted evidence.** One run on `gate/f1164-diag`, a throwaway commit above this branch that replaces `ci.yml` by one
   job (both systems) and adds the temporary specs. It is not merged.

## Checks

Kind of every row: code verification, but D1.

| # | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| G1 | Hosted, each system: G7's run (32 x 32 cavity, never converging), the step in `status.json` every 20 ms for 20 s: the median rate | 120 steps last less than the Studio's own reading period, that is a rate over 120 steps in `RUN_POLL_MS` (120 per second) | `runs.spec.ts` line 270; `RUN_POLL_MS` in `src/shared/project.ts` | 800 per second | 6.7 | code verification |
| G2 | The same 20 s: the age of the step shown (now less the time `status.json` first held a later step) | the step shown never falls back and is never ahead of the runner; at the default poll intervals the predicate "no older than `RUN_POLL_MS` + `FEED_POLL_MS`" is true within 10 s, 10 of 10 repeats on each system | the two constants; the timeout of `runs.spec.ts` line 272 | 10 of 10 | at the limit | code verification |
| G3 | Hosted, each system, 10 repeats of the whole file: `runs.spec.ts` as it is, a copy with edit (a) (looks every 20 ms), a copy with edit (b) (the window in time) | the two copies 10 of 10 each; the file as it is: the count is recorded | acceptance ("shown to be wrong") | 10, 10; 5 of 10 as it is | at the limit | code verification |
| G4 | G7 in 3 whole `npm test` runs on the lead's machine | 3 of 3 | acceptance, last clause (the number is registered here) | not run unless the cause is fixed without a spec edit | none | code verification |
| Q1 | Hosted, each system: two offline windows made as `openOffline` makes them, on the same file, one with `opacity: 0` and one without, a screenshot of each, 5 pairs | ubuntu: with opacity 0 of 5 taken in 30 s, without 5 of 5; windows: 5 of 5 both | the messages of the four logs; line 546 of `src/main/index.ts` | as the limit | at the limit | code verification |
| Q2 | Hosted ubuntu: a copy of `quiet-f995.spec.ts` with the edit of 83b19957a, 3 repeats | 3 of 3 | the brief (the cause named with evidence) | 3 of 3 | at the limit | code verification |
| K1 | Hosted, each system, the product unchanged: 200 trials of the temporary spec (4 keys and 3 clicks each) | every lost click has a swap between its press and release, every lost key trial a swap before its first key: 0 lost otherwise | the hypothesis K above, tested | 0 | at the limit | code verification |
| K2 | The same with the fix | 0 of 600 clicks lost; 0 key trials lost after the focus had landed; K-b is counted | a press or a focus that is lost at all is the fault | 0 and 0 | at the limit | code verification |
| K3 | Hosted, each system, with the fix, retries 0: `canvas-f1151.spec.ts` unchanged, 20 repeats | 20 of 20 | the brief; 94 of 100 with 99c0efc74 (ADR 1244 S2) | 20 of 20 | at the limit | code verification |
| K4 | The same for `canvas-f1150.spec.ts`: unchanged, 20 repeats, and a copy whose line 250 focuses in one call in the page, 20 repeats | the copy 20 of 20; the unchanged file's count is recorded | as K3 | 20; 17 of 20 unchanged | at the limit | code verification |
| K5 | New spec `canvas-f1164.spec.ts`, locally and hosted: 200 presses at random moments of a live run, each held 40 ms, no swap during one and a swap after; a real click and a Space press held across a due swap are taken; the focus is in the view shown after each of 20 swaps | 0 of 200; both taken; 20 of 20 | design 1 | as the limit | at the limit | code verification |
| K6 | The other specs that show following panels, unchanged, locally, once: `canvas-f1146`, `-f1148`, `-f1149`, `-f986` where they exist | 0 failed | defaults unchanged (rule 3) | 0 | at the limit | code verification |
| D1 | `git diff 554175b1a..HEAD --stat`: files under `crates/`, existing specs, goldens and hash tables touched | 0 | rule 3; the brief | 0 | at the limit | unchanged default output |
| P1 | `npm run typecheck`; `git apply --check` of every tracked `*.mutation.patch`; `python scripts/process_report.py --check` | clean, or only `docs/adr/index.md` not current | the brief | clean | at the limit | code verification |

Each registered run is made once. The diagnosis run of `gate/f1164-diag` is one run; a run that breaks in its set-up
(before a test starts) is repeated and said so.

## Negative controls and mutations

- M1 (committed, `canvas-f1164.spec.mutation.patch`): the render no longer holds the shown view during a press; K5 must
  fail at the 200 presses. M2: the focus is not carried; K5 must fail at the 20 swaps. M3: 99c0efc74's way of holding (the
  question asked in the updater); K5's 200 presses must fail. M4: the Studio reads an active run every 30 s; G2 must fail.
- K1 is the control of K2.

## Decision rule

Part G: done if G1 to G4 hold; partial if G1 to G3 hold and G4 waits for the maintainer's word on the edit; todo
otherwise. Part Q: the cause is named if Q1 holds; the edit is shown if Q2 holds. Part K: product fixed if K1, K2, K3, K5
hold; the test's own fault is shown if the copy of K4 holds. The item takes the verdict of part G and is never better than
partial while an edit it needs waits.

## Not covered

`a11y:280`, `run-control:197` and `:268`, `responsiveness:260`: no swap of a following panel, no transparent window and
no step window is in them, so none of the three causes explains them; they stay F-1239's. macOS. The licence step of
the job.
