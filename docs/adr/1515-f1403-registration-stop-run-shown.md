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
