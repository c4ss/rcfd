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

## Addendum 1: results, 2026-12-22

Verdict: **partial.** The three causes are named with evidence. The product fault of part K is fixed. The three faulty
specs need an edit each, which is the maintainer's; G4 waits for one of them.

Hosted diagnosis run 50961956641 (branch `gate/f1164-diag`, commit 7baba7abc, six jobs); local runs on the lead's machine at
80 to 99 % CPU.

| # | Limit | Value | Held |
| --- | --- | --- | --- |
| G1 | over 120 steps a second | ubuntu 1254 to 1265, windows 1075 to 1415 (10 runs each): 120 steps last about 0.1 s | yes |
| G2 | true within 10 s, never falls, never ahead; 10 of 10 | 10 of 10 on each system; the oldest step shown was 1213 ms (ubuntu) and 1308 ms (windows) old, against 1400 | yes |
| G3 | the copies 10 of 10 each | as it is: ubuntu 4 of 10, windows 3 of 10, every failure at line 274; edit (a) 10 of 10 on both; edit (b) 10 of 10 on both | yes |
| G4 | 3 of 3 | not run: G7 cannot be made reliable without the edit | not run |
| Q1 | ubuntu 0 of 5 with, 5 of 5 without; windows 5 and 5 | ubuntu 0 of 5 (each 30 s) and 5 of 5 (83 to 296 ms); windows 5 and 5 | yes |
| Q2 | 3 of 3 | 3 of 3 (its two skips are the registered records of ADR 1056) | yes |
| K1 | 0 lost without a swap | ubuntu 0: 2 key trials, 8 clicks, all with a swap, and 3 clicks that follow from a lost one. windows **1**: 39 key trials and 32 clicks with a swap, 8 that follow from a lost one, and trial 75 "Mesh grid", for which no pointer event was seen in the panel at all | ubuntu yes, windows **no** |
| K2 | 0 clicks; 0 key trials after the focus landed | 0 of 600 and 0 on both; K-b (the test's own) 1 of 200 on ubuntu, 30 of 200 on windows | yes |
| K3 | 20 of 20 | 20 of 20 on both | yes |
| K4 | the copy 20 of 20 | the copy 20 of 20 on both; unchanged: ubuntu 19 of 20, windows 16 of 20, every failure at line 301 | yes |
| K5 | 0 of 200; both taken; 20 of 20 | as the limit, locally and on both systems | yes |
| K6 | 0 failed | 6 passed, 7 skipped (registered records of ADRs 0859 and 1043) | yes |

A click "follows from a lost one" when the trial before lost the choice of the other colour range: the button pressed was
already chosen, a click was made, and there was nothing to change. The script counted it; K1's limit did not foresee it.

**Miss, K1 on windows.** One lost click of 600 is not explained. With the fix it did not come back in 600.

**Mutations.** M1 caught (40 of 200 presses cut), M2 caught (0 of 20). M3 is caught, but **not where registered**: 99c0efc74's
way of holding passes the 200 presses (0 cut, twice) and fails at the Space press, which it does not hold. That it lets a
swap through under a real pointer is shown by the trials only (4 of 600 before the registration, 0 of 600 with this
fix, locally). The reason given above (React's early evaluation of the updater) is therefore a hypothesis, not a finding. M4
**survived** the first form of `runs-f1164.spec.ts`, whose one look came just after the first step was read. Before any
hosted run the spec was made to look after the watch and to allow no 10 s of the watch without a recent step, and P1
to make every second press 0 to 7 ms after the view behind is drawn; the limits are the registered ones. M4 is then caught,
M1 again (41 of 200). Committed: `canvas-f1164.spec.mutation.patch` (M1).

**The causes.**

- G7: the **test** is wrong. Its window of 120 steps was 2.2 s at the 55 steps a second its head names; the runner makes
  1075 to 1415 a second here, and the Studio reads the step about every 1.2 s, as it documents.
- quiet-f995 E2/E3: the **test** is wrong. Chromium on Linux does not paint its transparent window.
- canvas-f1150, f1151: the **product** was wrong (a swap of the two views took the focus and cut the press); fixed. In
  f1150 the **test** is wrong too: `locator.focus()` at line 250 is two steps, and a swap between them leaves the
  focus nowhere. f1151 needs no edit.

**The final code.** After that run the press hold was written another way (the pair stays the decided one, the hold is applied
where the two views are ordered, and the end of a press renews the pair), because the first form broke the context of the
committed mutation patches of canvas-f1148 and canvas-f1151, which are not mine to edit. K2 to K6 were therefore made a second
time, on commit f1d1bffcc (hosted run 50979341103, branch `gate/f1164-diag2`): K2 0 of 600 clicks and 0 key trials after
the focus landed, on both systems (K-b: 2 and 40 of 200); K3 20 of 20 on both; K4's copy 20 of 20 on both; K5 as its
limit on both and locally; K6 6 passed, 7 skipped; M1 caught again (44 of 200). M2 and M3 were not repeated. The table
above is the first, registered run.

**Whole `npm test`, once on each form of the code, as the closing check of the rules** (specs unchanged, this branch's product, the lead's machine at a
mean of 92 and 93 % CPU): 980 passed, 21 skipped, 0 failed, both times. G7 passed in both. They do not count for G4: G4 asks
for three, and with 7 passes in 20 hosted repeats two passes of the unchanged spec show nothing.

D1: no file under `crates/`, no existing spec, golden or hash table is touched. P1: type checks clean; every tracked `*.mutation.patch` applies;
`process_report.py --check` names only `docs/adr/index.md`; `docs_site` 2 of 2.

## Open questions for the maintainer

1. `tests/e2e/runs.spec.ts` lines 262 to 274 (G7). (a) Look every 20 ms: line 272 `{ timeout: 10_000, intervals: [20] }`
   (33875833b, one line, held since 2026-12-20; the assertion unchanged). (b) Hold the step to the Studio's reading period
   in time (the patch in ADR 1244's scratch, about 40 lines). (c) The Studio reads an active run more often.
   Recommendation: (a). Both passed 20 of 20; the promise in time is now held by `runs-f1164.spec.ts`.
2. `tests/e2e/quiet-f995.spec.ts` line 198. (a) `opacity: 0` becomes
   `...(process.platform === 'linux' ? {} : { opacity: 0 })` (83b19957a, held), the exception `src/main/index.ts` has.
   (b) Leave it: the ubuntu job stays red. Recommendation: (a).
3. `tests/e2e/canvas-f1150.spec.ts` line 250. (a) Focus in one call in the page:
   `await page.evaluate(() => document.querySelector<HTMLElement>('[data-canvas-panel="1"] .fv-frame')!.focus());`
   (b) Leave it: it fails 1 of 20 on ubuntu and 4 of 20 on windows. Recommendation: (a).

## For the lead: roadmap entries

> F-1164: partial. The proposal is `docs/roadmap/proposals/1289-F-1164.json`. After the answers to questions 1 to 3, what is left is G4: G7 in 3 of 3 whole `npm test` runs.

> F-1239: this branch's change of `Canvas.tsx` and `FieldViewport.tsx` replaces 99c0efc74 of `f1239-studio-flaky-tests`, which still lost 4 of 600 clicks; when that branch is merged, leave that commit out. a11y:280, run-control:197 and :268 and responsiveness:260 have none of the three causes and stay with F-1239.

## Addendum 2: the three approved edits, and the checks to run again (2026-12-22, written before these runs)

The maintainer approved option (a) of questions 1 to 3 on 2026-12-22, as decisions 18, 19 and 20. The edits are on branch
`f1164-approved-edits`, from main at 5c9d1859b, one commit each: `runs.spec.ts:272` (18), `quiet-f995.spec.ts:198` (19),
`canvas-f1150.spec.ts:250` (20). No other existing spec is edited.

Each spec file is run whole, alone, 20 times, retries 0, on the engine and the Studio built from this branch. Kind: code
verification. Source of the limits: K3 and K4 above, and the lead's order of 20 repeats.

| # | Check | Limit | Estimate | Margin |
| --- | --- | --- | --- | --- |
| R1 | `runs.spec.ts`, the lead's machine (Windows); hosted ubuntu | 20 of 20 each | 20, 20 | at the limit |
| R2 | `quiet-f995.spec.ts`, the same. On Windows edit 19 changes nothing; ubuntu is the check of the edit | 20 of 20 each | 20, 20 | at the limit |
| R3 | `canvas-f1150.spec.ts`, the same | 20 of 20 each | 20, 20 | at the limit |
| G4 | as registered: G7 in 3 whole `npm test` runs on the lead's machine | 3 of 3 | 3 | at the limit |

G4 waits until the lead says that the machine is free. A failure is recorded and not repeated away.

## Addendum 3: results of R1 to R3 (2026-12-22)

Local: Windows, the lead's machine, mean 99 % CPU over 60 samples. Hosted: ubuntu, run 51021103002 (branch `gate/f1164-diag3`,
commit d654b65f9).

| # | Limit | Local | Hosted ubuntu | Held |
| --- | --- | --- | --- | --- |
| R1 `runs.spec.ts` | 20 of 20 each | 20 of 20 | **19 of 20** | **no** |
| R2 `quiet-f995.spec.ts` | 20 of 20 each | 20 of 20 | 20 of 20 | yes |
| R3 `canvas-f1150.spec.ts` | 20 of 20 each | 20 of 20 | 20 of 20 | yes |
| G4 | 3 of 3 | not run, waits for the lead's word | | not run |

**The miss of R1.** Repeat 10 failed at the same assertion (now line 277), in spite of the look every 20 ms. The runner writes
`status.json` once per `poll_ms` = 100 ms (`crates/rcfd-runner/src/runner.rs`). A measurement afterwards (run 51026492309,
branch `gate/f1164-diag4`, 10 repeats on each system) gives the distance of a step when it is first shown: either 0, or
one write, 96 to 110 steps on ubuntu at 1050 to 1060 steps a second and 24 to 73 on windows at 618 to 678. So
above about 1200 steps a second one write is more than the test's 120 steps, and the assertion can hold only while the
step shown is the newest one written. Hosted ubuntu ran at 1254 to 1265 in G1. That this was the case in repeat 10 is
an inference: its step rate was not recorded.

Edit (a) therefore makes the failure rarer (13 of 20 hosted repeats failed without it, 1 of 40 with it) and does not remove it.
The recommendation of (a) in question 1 of Addendum 1 was wrong; its 20 of 20 was too small a sample to show this.

**Open question for the maintainer.** 4. `runs.spec.ts`, G7. (a) Keep decision 18 alone: a rare failure on fast runners stays.
(b) Replace it by edit (b) of question 1, the window in time (`RUN_POLL_MS` + `FEED_POLL_MS`), which does not depend on the step
rate: 20 of 20 hosted in G3, and the oldest step shown in G2 was 1308 ms old against 1400. Recommendation: (b), with 40 hosted
repeats on each system before it counts. It is not applied: it is not what decision 18 approved.

## Addendum 4: question 4 answered (b), and its check (2026-12-22, written before the edit and before its runs)

The maintainer approved option (b) of question 4 on 2026-12-22 (second list, 3). The edit of decision 18 in `runs.spec.ts` (looks
every 20 ms) is taken out and G7's window becomes one in time: the step shown is not behind the step the runner had
`RUN_POLL_MS` + `FEED_POLL_MS` before the look, and not ahead of the runner. The timeout and the default poll intervals stay.

| # | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R4 | `runs.spec.ts` whole, alone, retries 0, 40 repeats on hosted ubuntu and 40 on hosted windows | 40 of 40 on each | question 4 and the lead's order; edit (a) failed 1 of 40 | 40 and 40 | at the limit | code verification |

Recorded with every repeat, without a limit: the solver's steps a second while G7's window is looked at, and the number
of looks. For this the hosted copy of the spec has one more line, a `console.log` in the `finally` of that poll; it is on the
throwaway branch only, and nothing else in the copy differs. The run is made once; a job that breaks before a test
starts is repeated and said so. G4 stays as registered, on the spec as edited here, and waits for the lead's word.

## Addendum 5: result of R4 (2026-12-22)

Hosted run 51047856519 (branch `gate/f1164-diag5`, commit ea8a2b492, the spec of f975df45b). The hosted copy had three added lines,
not the one announced in Addendum 4: the `console.log`, and a counter of the looks (its declaration and its increment).

| # | Limit | Value | Held |
| --- | --- | --- | --- |
| R4 | 40 of 40 on each | ubuntu 40 of 40, 590 to 735 steps a second; windows 40 of 40, 344 to 752 | yes |

**What R4 does not show.** All 80 repeats passed at their first look, 611 to 1168 ms after the test began to note the
runner's step. The window is 1400 ms, so the step "one reading period before" was in every repeat the first one noted, the step
at the close of the Studio. The new lower bound was therefore never in force: what held was `shown > atClose.step` and
`shown <= after`. As edited, G7 shows that the restarted Studio gives a step of the run made after the close, and not one ahead of
the runner; it does not show that the step is recent, although the comment in the spec says so. I did not see this when I
recommended (b), and the 20 of 20 of G3 will have had the same cause. No runner of R4 was above 1200 steps a second either,
the speed at which edit (a) is thought to fail; the assertion as it acts does not depend on the rate.

How recent the step is, is held by `runs-f1164.spec.ts` (G2: 20 s of looks, none older than 1400 ms; mutation M4, a Studio that reads
every 30 s, is caught there).

**Open question for the maintainer.** 5. G7's lower bound. (a) Keep the spec as approved; the age of the step is
`runs-f1164.spec.ts`'s. (b) Let G7 look only after two reading periods (2800 ms) of noting, so that its own bound is in force and a
Studio that does not read again fails; one more edit of the spec, with a new check. Recommendation: (a), since (b) would
test the same promise twice.

## Addendum 6: question 5 answered (a), and the comment corrected (2026-12-22)

The maintainer took option (a) of question 5 on 2026-12-22 (third list, 3): G7 stays as approved. Two comments of
`runs.spec.ts` that claimed more than the test checks now say what is true: the bound in time applies only to a look made at
least `RUN_POLL_MS` + `FEED_POLL_MS` after the noting began, which did not happen in the 80 hosted runs of R4, and how recent the
step is, is checked by `runs-f1164.spec.ts`. No line of code of the test is changed, so nothing is run again. G4 is still open.
