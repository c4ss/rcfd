# ADR 1515: F-1403 registration: why a stop takes twice as long to be shown

Status: **REGISTERED 2026-12-24, written before any code of F-1403 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (claude-opus-5-6), a background agent of the lead. It answers the brief [f1403-stop-run-shown](briefs/f1403-stop-run-shown.md) and follows [the rules](../process/agent-rules.md), version 7. Branch f1403-stop-run-shown from f1402-linux-crash-noticed, d48483481.

Size (agent): done; 1; 2; 1; 141513

## What is known (hosted run 51576907638, 120 interleaved pairs on 6 machines)

`tests/e2e/run-control.spec.ts` measures, for six actions, the time from the engine's answer in the main process to the note of the request in the run list (limit 50 ms). Medians on the base: run 17.4, queue 16.2, cancel 20.7, pause 18.5, resume 19.0, **stop 32.9 ms** (95th percentile 47.4, largest 49.8). In one CI run stop took 50.69 ms and failed.

The answer itself reaches the page in 1 to 3 ms for all six (the three rounds read by eye). So the time is spent in the page, between its state listener and the commit.

What is special about the stop in that test, read in its source:

- **H1, a new page.** The Studio is closed and started again just before (test G7), so the stop is the first request this page shows. The other five run in a page used for longer; the run is that page's first request too, but follows more work in it.
- **H2, the confirmation.** The strip closes in the same moment as the request is sent. The cancel does this too, and is the slowest of the other five.
- **H3, a running run.** The selected run is running and has the most steps then; its panel is drawn with each state. Pause and resume have the same run selected, with fewer steps.

These are guesses until measured.

## Plan

**Stage 1, the measurement** (gate branch only, a spec file of its own, no product code). In one job, 30 rounds, the order of the cases changed from round to round; each case in its own newly started Studio, over a run that has made at least 300 steps:

| Case | What is done | What it tells |
|---|---|---|
| A | stop, as today | the base |
| B | pause and resume first, then stop | H1: the page has shown requests before |
| C | pause as the first request | H1: another action in a new page |
| D | stop through the same dispatch, without the confirmation | H2 |
| E | stop of a run with less than 50 steps | H3 |

In 5 further rounds of A the page's own profile is taken (CDP `Profiler`) from the answer to the commit, and the time per function is listed.

**A cause is named** if changing it alone takes away at least 60 % of the difference between A and the median of pause and resume in B. If none does, that is said.

**Stage 2, the repair**, is registered in an amendment before its code, with what it changes.

## Checks

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S1 | stage 1 names the cause by the rule above | a cause, or the sentence that none was found | the lead | H1 | none | measurement |
| S2 | with the repair: 60 interleaved pairs of the whole `run-control.spec.ts`, base against branch, on at least 2 hosted Linux machines | stop: median at most 1.3 times the median of pause and resume together on the branch; 95th percentile at most 40 ms; none above 50 ms | the lead; own limits | 20 ms; 30 ms | 4 ms; 10 ms | performance |
| S3 | the same pairs, the other five actions | median of the paired differences at most +1.5 ms each | own limit | 0 | 1.5 ms | unchanged default output |
| S4 | the limit of 50 ms in the test | unchanged; no existing test, golden or mutation patch edited | the lead | none | none | unchanged default output |
| S5 | `npm run typecheck`; the Studio's jobs of ci.yml on the pull request | pass; known failures (ADR 1475, addendum 3) named if they come | rules | pass | none | unchanged default output |

Decision: `done` if S1 names a cause and S2 to S5 are met; `partial` if the cause is named and the repair misses; else `partial` with what was ruled out.

## Amendment 1 (2026-12-24, after stage 1, hosted run 51595865249, before any product code)

**H1, H2 and H3 are not the cause.** 150 rounds in 30 turns on one machine (Xeon 6975P-C). My probe had a fault that turned out useful: every round left a run in the project, so the list grew from about 5 to about 155 runs, and the time grew with it. Fitted over all rounds: **16.3 ms + 0.91 ms for each run made before**. After taking that line off, the medians of the five cases lie between -7.9 and +1.8 ms: A (stop as today) -0.3, C (pause as the first request) -2.9, D (without the confirmation) +1.8, E (few steps) -1.2, B pause +1.4, resume -0.6, stop -7.9. Case A has no excess here: 16 and 20 ms in its first two rounds. So the excess of the stop in `run-control.spec.ts` was not reproduced, and by the rule of the plan no cause is named yet.

**Found besides: the time of every request grows with the number of runs.** With 150 runs in a project a request is shown after about 140 ms, nearly three times the limit of 50 ms, and with about 40 runs it passes it. Read in the source: `RunsView.tsx` gives the table `dependencies` that hold `view.runRequests` and `view.runDetails`, so each request and each new detail makes every row of the list again.

In 10 rounds of profiles no single function stands out; the largest single part, in the slowest round (37.5 ms), was a collection of garbage of 11.5 ms.

**Stage 1b.** What the spec file does and my probe did not, just before the stop: it takes a picture of the window with the confirmation open (H4), and it closes the confirmation by Escape and opens it again (H5). Copies of the whole `run-control.spec.ts`, 20 interleaved rounds each on one hosted Linux machine: (a) as it is, (b) without that picture, (c) without the Escape and the second opening, (d) without both. The cause is named by the same rule: (b), (c) or (d) takes away at least 60 % of the difference between the stop in (a) and the median of pause and resume in (a). In 10 further rounds of (a) the page's profile from the answer to the commit is taken.

**Stage 2 will hold in any case** that a request makes only the rows again that it changes. Additional check:

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S6 | a project with 150 runs, pause and resume 10 times each, hosted Linux, interleaved with the base | median at most 50 ms on the branch; the base's median given beside it | the limit of the spec file; the list's length is my own | 30 ms; base 140 ms | 20 ms | performance |
| S7 | new e2e in the pull request: a request over a list of 150 runs makes at most 3 rows again (rows whose DOM or whose render count changes, counted in the page) | at most 3; on the base all | own limit | 1 | 2 | code verification |

## Amendment 2 (2026-12-24, after stage 1b, hosted run 51602782931, before the pairs)

**A fault of mine:** stage 1b was to run on the base. It ran on this branch, whose repair of the list had been committed meanwhile. So it says nothing about H4 and H5 on the base. What it says of the branch (20 interleaved rounds each on one machine, medians from the answer to the commit, ms):

| | run | queue | cancel | pause | resume | stop |
|---|---|---|---|---|---|---|
| (a) the spec file as it is | 18.8 | 19.2 | 9.7 | 8.0 | 8.4 | **11.8** |
| (b) without the picture | 19.2 | 19.2 | 9.5 | 8.4 | 9.0 | 11.4 |
| (c) without the Escape and the second opening | 20.2 | 19.6 | 10.3 | 8.5 | 8.7 | 11.7 |
| (d) without both | 19.4 | 19.2 | 9.7 | 8.0 | 8.4 | 11.9 |

The stop's excess is 3.6 ms here, against 14 ms on the base in the run of F-1382. Neither the picture nor the second opening makes it. The largest stop of the 80 took 17.0 ms.

**H6, the new guess: the list itself.** Each request made every row again; right after the start of the Studio, where only the stop is measured, that costs more. The pairs of S2 and S3 decide it by the rule of the plan, on the same machines: the cause is named if the repair takes away at least 60 % of the base's difference between the stop and the median of pause and resume. Limits are unchanged. **I expect the ratio of S2 (1.3) to be missed**, at about 1.4, because pause and resume have become twice as fast; a miss is reported as one.

## Amendment 3 (2026-12-24, after the pairs, gate branch `gate/f1403-3`, b42e1ed4a, before the change named here)

60 interleaved pairs, 30 on each of two hosted machines (EPYC 9V74, Xeon 6975P-C), base eca667ae9; every run of `run-control.spec.ts` passed. From the answer to the note, ms:

| | run | queue | cancel | pause | resume | **stop** |
|---|---|---|---|---|---|---|
| Base, median | 17.1 | 17.0 | 15.1 | 13.0 | 14.8 | **19.8** |
| Base, largest | 27.0 | 30.6 | 25.8 | 17.3 | 25.1 | 25.6 |
| Branch, median | 17.3 | 15.9 | 7.9 | 7.2 | 7.2 | **10.0** |
| Branch, largest | 24.4 | 19.2 | 11.5 | 9.4 | 10.2 | **13.4** |
| Median of the paired differences | +0.4 | -1.2 | -7.3 | -5.4 | -7.3 | -10.1 |

- **S2: the ratio is missed**, 1.39 against 1.3. The 95th percentile (12.1 against 40) and the largest (13.4 against 50) are met.
- S3 met: at most +0.4 ms.
- **H6 misses the rule of the cause:** the excess of the stop falls from 6.1 to 2.8 ms, 54 % and not 60 %.
- S6 met: with 155 runs about 33 ms (base about 300 ms).
- **S7 is missed in 5 of 12 rounds:** the first request made 155 to 338 rows, and one later request 13. In all rounds the list never came to rest before the first request.

**Why S7 is missed, read in the source:** the list of the residual columns is a new array whenever any row changes, and the table takes a new array for a new set of columns. So each step of a running run still draws every row again, and a request that meets one is counted with it.

**The change:** that list, too, stays the same object while it says the same. The test then holds what it only printed before:

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S8 | the same project, a run going on, no request | three seconds one after the other with at most 10 rows made in each | own limit | 1 to 4 | 6 | code verification |

The pairs, S6 and S7 are run again in the same way, against the same base. The limits and the rule of the cause stay; both rounds are reported.

## Addendum: results (2026-12-24)

Second round of pairs, hosted run 51618333600 (branch at 5a21b4fc9; 60 interleaved pairs, 30 on each of two machines, Xeon 8573C and Xeon 6975P-C; the same base). From the answer to the note, ms:

| | run | queue | cancel | pause | resume | **stop** |
|---|---|---|---|---|---|---|
| Base, median | 18.0 | 17.4 | 16.2 | 13.5 | 16.3 | **20.1** |
| Base, largest | 23.0 | 25.0 | 25.2 | 17.8 | 22.1 | 28.7 |
| Branch, median | 17.4 | 16.6 | 8.9 | 7.9 | 8.4 | **10.6** |
| Branch, largest | 21.9 | 23.7 | 13.8 | 10.6 | 11.5 | **14.5** |
| Median of the paired differences | -0.6 | -1.5 | -6.8 | -5.6 | -7.5 | -9.5 |

| Check | Result |
|---|---|
| S1 | **no cause is named by the rule.** H1 to H3 were ruled out on the base, H4 and H5 were seen to do nothing on the branch only. H6, the list drawn again, takes away 54 % of the stop's excess in both rounds (6.1 to 2.8 ms, 5.4 to 2.5 ms); the rule asks for 60 %. Machine by machine it is 63, 50, 64 and 65 % |
| S2 | **the ratio is missed by a little:** 1.31 against 1.3 (first round 1.39). 95th percentile 13.9 ms (limit 40) and largest 14.5 ms (limit 50) met |
| S3 | met: at most -0.6 ms (first round at most +0.4) |
| S4 | met: the limit of 50 ms is as it was; no existing test edited |
| S5 | `npm run typecheck` passed; the Studio's jobs run on the pull request |
| S6 | met: median 34 ms with 155 runs, base 294 ms |
| S7 | met: 0 or 1 row for each request, 12 of 12 rounds; base at least 155 |
| S8 | met: 0 to 2 rows in each second |
| Mutation | caught on both machines |

**What it means for the limit of 50 ms.** On the branch the largest stop of 200 is 17.0 ms (120 in pairs, 80 in stage 1b). On these machines the base reached 28.7 ms, and 49.8 and 50.7 ms on others before. So the known tail is expected to be gone, but no machine that showed it was measured again.

**What is left, and is new.** In 9 of the 12 rounds of the long list the first request was shown after 90 to 366 ms, with one row made or none. It is the only request sent while the run had been going on for some seconds, and it met a step of the run. When one row changes, the table of React Aria reads its whole collection again; that this takes the time is my reading, not measured. If it is so, each step of a running run costs the page about 0.3 s with 155 runs. It is so on the base for every request. Two other requests of 228 took 53 ms. No limit here covers it: S6 is a median.

Decision by the registered rule: **partial**. Misses: no cause named (S1's rule, 54 % against 60 %), and S2's ratio.

Size (actual): partial; 1 session; 4 hosted runs; none on this machine.

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> Proposed status: partial
> ADR 1515, 2026-12-24, status: partial. A stop is shown after 10 ms instead of 20 (largest 14.5 of 120), and with 155 runs a request after 34 ms instead of 294, because the run list is no longer drawn again as a whole. Missed: the stop still takes 1.31 times as long as pause and resume (limit 1.3), and the list explains 54 % of the excess, not 60 %.
> Suggested follow-up, needs an id: a step of a running run holds the page for about 0.3 s when a project has 155 runs.

## Amendment 4 (2026-12-24, after the pull request's jobs, CI run 51625068688, before the change named here)

**S7 is missed in CI on both systems:** 4 rows for one request on Ubuntu, 4 and 5 on Windows, limit 3. All other tests passed (1084 and 1078). So the results table above is wrong to call S7 met: it is met on two hosted machines and missed on two others.

**Why, from the printed times.** The requests with several rows are those that met a step of the running run: 275 and 278 ms on Ubuntu, 427 to 477 ms on Windows. The page is held so long by one changed row that several more steps have come when the note is drawn, and each makes the run's row again. It is what the results name as "left, and new". It is not another fault, and a higher limit would hide it.

**The change:** the table is given only what orders and names its rows (id, case, state). What a step changes (state mark, result, residuals) is read by each cell itself, from a store that tells only the cells of the run that has changed. A step then no longer makes the table read its collection.

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S7, unchanged | a request over 155 runs; a row counts when its row or its result cell is made | at most 3 | as registered | 0 to 1 | 2 | code verification |
| S9 | the pairs of S6 again: the first request, which meets a run that has been going on | at most 50 ms in at least 10 of 12 rounds | the limit of the spec file; base about 300 ms | 35 ms | 15 ms | code verification |

S2, S3 and the rule of the cause are measured a third time with it. All rounds are reported.

## Addendum 2: results after amendment 4 (2026-12-24)

It replaces the results table above where the two differ. **S7 was not met there:** CI missed it on both systems (amendment 4).

Third round of pairs, hosted run 51634687543 (branch at db4105bf6; 60 interleaved pairs, 30 on each of two hosted machines, the same base; every run of `run-control.spec.ts` passed). From the answer to the note, ms:

| | run | queue | cancel | pause | resume | **stop** |
|---|---|---|---|---|---|---|
| Base, median | 17.0 | 16.0 | 14.1 | 11.9 | 12.5 | **19.6** |
| Base, largest | 36.4 | 26.7 | 22.2 | 17.1 | 27.9 | 28.9 |
| Branch, median | 16.4 | 16.2 | 7.5 | 6.8 | 6.4 | **10.1** |
| Branch, largest | 25.1 | 26.7 | 11.8 | 9.8 | 9.1 | **16.3** |
| Median of the paired differences | -0.5 | -0.3 | -6.0 | -5.2 | -5.9 | -8.9 |

| Check | Result |
|---|---|
| S1 | **no cause is named by the rule:** the excess of the stop falls from 7.3 to 3.6 ms, 51 % and not 60 % (rounds before: 54 and 54 %; the two machines of this round: 52 and 52 %) |
| S2 | **the ratio is missed:** 1.54 against 1.3 (rounds before: 1.39 and 1.31). 95th percentile 12.7 ms (limit 40) and largest 16.3 ms (limit 50) met |
| S3 | met: at most -0.3 ms |
| S4 | met: the limit of 50 ms is as it was; no existing test edited |
| S5 | `npm run typecheck` passed; the Studio's jobs run on the pull request |
| S6 | met: median 32 ms with 155 runs, base 296 ms; largest 64 ms, base 377 ms. 2 of 240 requests took more than 50 ms |
| S7 | on these machines met: 0 or 1 row for each of 240 requests. CI on the pull request decides |
| S8 | met: 1 row in each second, 12 of 12 rounds |
| S9 | met: the first request was shown within 50 ms in 11 of 12 rounds (26.8 to 49.3 ms; one took 58.6 ms) |
| Mutation | caught on both machines |

**What amendment 4 brought.** A step of a running run no longer holds the page for 0.1 to 0.4 s when a project has 155 runs. So what the first addendum names as "left, and new" is gone, and no follow-up item is needed for it. It did not bring the stop nearer to pause and resume: all three are faster than on the base, and the stop still takes about 3.5 ms more. What those 3.5 ms are is not known.

Decision by the registered rule: **partial**, for the same two misses: no cause named (S1's rule), and S2's ratio.

Size (actual): partial; 1 session; 5 hosted runs; none on this machine.

## Open questions for the maintainer (addendum 2)

None.

## For the lead: roadmap entries (addendum 2, replaces the one above)

> Proposed status: partial
> ADR 1515, 2026-12-24, status: partial. A stop is shown after 10 ms instead of 20 (largest 16.3 of 60), and with 155 runs a request after 32 ms instead of 296, because neither a request nor a step of a run draws the whole run list again. Missed: the stop still takes 1.54 times as long as pause and resume (limit 1.3), and the list explains 51 % of the excess, not 60 %.
> The follow-up suggested above falls away.
