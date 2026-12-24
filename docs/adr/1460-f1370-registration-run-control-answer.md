# ADR 1460: F-1370 registration: the answer to a run control reaches the page without waiting for a frame

Status: **REGISTERED 2026-12-24, written before any code of F-1370 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1370-run-control-answer.md) (`docs/adr/briefs/f1370-run-control-answer.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1370-run-control-answer` at 6b7530563 (the base of every comparison below), scratch folder `E:/projects/cfd/w49i-work/f1370-run-control-answer-scratch`.

Size (agent): done; 1; 1; 0; 140397

## The acceptance, by clause

(a) The time of each run-control action is measured in its parts on hosted ubuntu. (b) The largest part is reduced: the median and the 95th percentile of the slowest action fall to a registered share of the base's, same machine, in turns. (c) `run-control.spec.ts` passes unedited in at least 6 hosted ubuntu jobs, processors recorded. (d) What is on disk before the answer stays there, as durable. (e) If it is only noise, the measurement shows it and the work stops.

**The limited quantity does not hold the engine's work.** `P2_MS` limits `receivedMs`, which starts at `answeredAt`: the main process already has the engine's answer (`control.ts`, `measured()` in the spec). A faster queue file or lock would not move it. Clause (b) is therefore judged on `receivedMs`, "the way back"; the other parts are measured and reported, also if one of them is longer.

## What was read, and what is known (not blind)

- **ADR 1244, addendum 2** (hosted ubuntu, 2026-12-22) named the cause: after a key press, Chromium's `DeferRendererTasksAfterInput` holds the renderer's tasks until the next frame, and without a GPU that frame is slow. Off: `stop_run` received 17.1 to 1.6 ms, over 20 ms 11 of 29 to 0 of 29. The lead decided against switching the feature off in the product or in the job (addendum 3). This ADR keeps it on.
- **`p2.json` of 12 hosted ubuntu runs** that still exist: `run_case` 0.8 to 1.3 ms, `queue_case` 0.6 to 20.0, `cancel_run` 2.2 to 19.7, `pause_run` 1.5 to 8.8, `resume_run` 2.2 to 24.1, `stop_run` 1.1 to 6.0. No processor model stands out.
- **Chromium 156.0.8078.129** (that of Electron 45.7.0), `third_party/blink/common/features.cc`: the feature is on by default with the policy `all-types`. `frame_scheduler_impl.cc`, `ComputeCanBeDeferredForRendering`: under it every task queue of a frame is held but for a few named types. The comment there says that channel-associated interfaces "typically use the default task queue", which is not a frame's. `message_port.cc`: a port's messages run as `TaskType::kPostedMessage`, a frame's queue, so they are held.
- **Electron 45.7.0**, `shell/renderer/electron_api_service_impl.cc`: the receiver of `webContents.send` is bound to the channel-associated interface with no task runner of a frame.

## Hypotheses

- **H1**: the largest part of `receivedMs` is the wait of the held port message for the next frame. Then the base with the feature off loses most of it, and so does a message that comes by `webContents.send` with the feature on.
- **H2**: it is noise of the machine. Then neither changes it.

## Design

**D1.** What the main process says on the project port (states and replies) goes to the page's preload script by `webContents.send` on one new fixed channel, not over the MessagePort. Requests still come over the port and are checked as today. Both kinds go the new way, so that their order stays.

**D2.** Each port gets a number, which is handed over with it and stands on every message. The preload script drops a message whose number is not that of its port, so a page never gets what was meant for the page before it. The port is handed over before the first state is sent; both ways keep their order.

**D3.** The page's side is unchanged: same bridge, same functions, no new name in the page, no generic listener (G10). `ProjectPortBridge` is unchanged. The other ports are not touched.

**D4.** No Rust file is changed, so what the engine writes, syncs and locks before its answer is the same by construction.

**The price** is that a project state may now run before the frame that answers a key press. ADR 1244 addendum 3 gave limits for that loss; they are used here (T4).

## Checks

Hosted, `ubuntu-24.04`, set up as the `studio-web` job of `ci.yml`, on a gate branch that also holds the measuring files, which are not merged. In each of 6 fresh jobs the unedited spec runs first (T2), then 20 pairs of base and branch in turns; the order in a pair alternates, and the base goes first in the odd jobs, the branch in the even ones. Each launch has a project and a runner of its own and makes, by keyboard, `run_case`, `queue_case`, `cancel_run`, `pause_run`, `resume_run` and `stop_run`. The slowest action of a launch is the largest `receivedMs` of the six.

| check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| D1: base with the feature off over base as shipped, median of the slowest action, 20 pairs in one job | at most 0.35 (H1); else H1 is not shown and the work stops | ADR 1244 addendum 2: 0.09 for `stop_run` | 0.15 | 2.3 | code verification |
| T1a: median of the slowest action, branch over base, in every one of the 6 jobs | at most 0.35 | the same | 0.15 | 2.3 | code verification |
| T1b: 95th percentile of the slowest action over the 120 launches of a side, branch over base | at most 0.50, and at most 10 ms | half of `P2_MS` | 0.25; 6 ms | 2; 1.7 | code verification |
| T2: `run-control.spec.ts` unedited, 6 hosted jobs, processor recorded | 6 of 6 pass | brief | 6 | 0 | code verification |
| T3: `stop_run` and `queue_case` shown (the note in the run list), branch minus base, median, 95 % interval of 10000 resamples of the pairs | upper end below 5 ms | ADR 1244 addendum 3 | -10 ms | 15 ms | code verification |
| T4: typing in the run filter while a case runs, 72 keys a launch, key to the second frame after it, branch minus base, the same interval | median: upper end below 2 ms; 95th percentile: below 8 ms | ADR 1244 addendum 3 | 0 ms; 1 ms | 2; 7 ms | code verification |
| T5: files under `crates/` changed by the branch | 0 | brief (d) | 0 | 0 | unchanged default output |
| T6: `npm run typecheck`, `npm test` locally, the `studio-web` job of `ci.yml` on both systems once | no failure that the base does not have | rules | 0 | 0 | unchanged default output |

**Clause (a), reported and not judged**, 10 launches of the base in one job, through a small program between the Studio and `rcfd-mcp` that notes the time of each line: key press to the main process's dispatch, main to engine, the engine's own time, engine to main, main to page; and in 3 more launches the engine under `strace` for the number and time of `fsync` and `fdatasync`. These launches are in no other line.

Values with no note drawn (a request settled at once, ADR 1244 addendum 4) drop from T3 and are counted. A job lost to the runner, with no result file, is run again and said; a job with a result is never run again.

## Decision rule

`done` if D1 and T1 to T6 are met. If D1 is missed the work stops under clause (e) and the numbers are reported. If T1 or T2 is missed, `partial` with the numbers; if T3 or T4 is missed, the change is not proposed for merging, because it takes from typing what it gives to the answer.

## Controls and mutations

Negative control: the job of D1 also holds 10 pairs of the base against itself; the ratio of the medians is reported, and outside 0.5 to 2 the method is registered again (the values of one side spread from 2 to 24 ms).

A new spec, which names this item, checks the way and not the speed. Planned mutations: MU1, the messages go over the port again (committed as `<spec>.mutation.patch`); MU2, the preload script does not look at the number; MU3, replies stay on the port while states go the new way.

## Not covered

The service, case, run, provenance and data ports, whose messages are held in the same way; a machine with a GPU; the engine's own time, which is reported only.

## Further registrations

One is expected, if a limit or the method needs a correction.

## Amendment 1 (2026-12-24, before any counted run)

The lead asked, having read the registration, for two more things to be shown. So far there is the code of D1 to D3 with its spec, and one hosted smoke run of the measuring script was started, which counts for nothing.

**Only the project's own page gets the messages.** Today a port is handed over only to a page of ours (`isAppUrl` of the window's address) and dies with that page. `webContents.send` goes to the window's main frame, whatever page is there. So the same check is now made for every message: if the window is gone or its page is not ours, nothing is sent and the line is closed. The number (D2) covers the page before a reload.

**Order.** The main process sends nothing over the project port any more, so there is one way and one order. Requests still go the other way over the port. Between the project port and the other ports (service, case, run, provenance, data) no order was ever given, and none is given now.

| check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| T7a: messages of the project channel that reach a second window, and a frame inside a window, while the Studio's own page gets its state and reply; control: one sent to that second window on purpose | 0 and 0; control 1 in its main frame, 0 in the inner frame | the lead | 0 | 0 | code verification |
| T7b: messages sent once the window's address is not ours | 0 | the lead | 0 | 0 | code verification |
| T8a: messages of the main process on the project port itself | 0 | the lead | 0 | 0 | code verification |
| T8b: 200 requests sent at once right after a key press: the order in which the page gets states and replies against the order in which the main process said them | the same | the lead | the same | 0 | code verification |

MU4, for T7b: the check of the address is left out.

## Amendment 2 (2026-12-24, before the run of T1 to T5)

**D1 and the control, as they came out.** Hosted run 51495946949, Xeon 6975P-C, no launch failed.

| | median of the slowest action | 95th percentile | launches over 20 ms |
|---|---|---|---|
| base, 20 launches | 32.2 ms | 37.4 ms | 18 |
| base with the feature off, 20 | 7.3 ms, ratio **0.226**: D1 is met | 39.1 ms | 6 |
| control, base against base, 10 and 10 | 26.2 and 32.2 ms, ratio 1.23: inside 0.5 to 2 | 32.0 and 46.8 ms | 9 and 9 |

**Clause (a)**, the same run, base, median of 10 launches (largest), ms:

| action | key to dispatch | main to engine | the engine | engine to main | main to page |
|---|---|---|---|---|---|
| `run_case` | 7.1 (8.8) | 23.9 (34.5) | 56.9 (263.1) | 0.2 (0.4) | 0.8 (1.9) |
| `queue_case` | 8.3 (13.1) | 0.2 (0.8) | 57.1 (60.9) | 0.2 (0.2) | 0.5 (22.6) |
| `cancel_run` | 13.0 (24.1) | 0.3 (1.0) | 0.8 (3.4) | 0.4 (1.3) | **24.5 (33.4)** |
| `pause_run` | 14.4 (26.7) | 0.2 (0.5) | 0.9 (4.1) | 0.2 (2.1) | 2.1 (14.9) |
| `resume_run` | 2.3 (7.7) | 0.2 (1.6) | 0.5 (4.5) | 0.8 (2.8) | 9.7 (25.8) |
| `stop_run` | 11.1 (20.0) | 0.2 (1.4) | 0.6 (2.0) | 0.2 (0.5) | **16.3 (29.1)** |

`run_case` starts the run-control server, which is its second column. Under `strace`, 3 launches: a start makes 9 or 10 `fsync` and 1 `fdatasync`, 1.4 to 3.1 ms together, so the syncs are not what makes a start take 57 ms; cancel, pause, resume and stop make none.

**The tail has a second cause.** With the feature off `cancel_run` still took 8 to 46 ms in 11 of 20 launches. Two uncounted diagnostic runs on the branch as it was (51498401917 without a readable trace, 51499228031 with one) show it: the main process sends 0.1 ms after the answer, and the page is then in one React render of 17 to 36 ms, begun by an ordinary project state (the run list read again) just before. React does not interrupt that render. A minor garbage collection of 9 to 20 ms is the third, rarer, cause and is not treated.

**D5.** A project state that changes nothing a person has just asked for is rendered as a React transition (`startTransition`), which React does in slices and which a state that must show at once overtakes. A state is urgent if the project's folder, the opening, the failure, the engine or the newest run request differs from the last one, or if it is the first; every other is background. Only `ProjectHome`'s state is treated so: it draws the whole window. What is drawn is the same.

**The checks stay as registered, no limit changed**, on the branch with D1 to D5. Added:

| check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| T9: from the page's receipt of the first state in which the stopped run has ended to the row that says so, branch minus base, median, 95 % interval as in T3 | upper end below 50 ms (`SHOWN_MS`) | the spec's own bound for the run list | 5 ms | 45 ms | code verification |

MU5: every state is urgent. MU6: every state is background, the answer too. Both fail a unit test of the rule, because the effect itself is one of time.

If D5 does not bring T1b under its limits, D1 to D3 stand on their own and the result is `partial`.

**A correction to the size**: further registrations 2, heavy runs 2.

## Amendment 3 (2026-12-24, before the second run of T1 to T5 and T9)

**The first run, as it came out.** Hosted run 51501659135 on fa7035f3c, 6 jobs, 20 pairs each, no launch failed. The slowest action of a launch, base to branch:

| job | processor | median ms | ratio | 95th percentile ms | over 20 ms |
|---|---|---|---|---|---|
| 1 | EPYC 7763 | 38.0 to 5.0 | 0.131 | 68.3 to 21.2 | 16 to 2 |
| 2 | EPYC 9V74 | 33.5 to 4.6 | 0.136 | 44.4 to 14.3 | 17 to 0 |
| 3 | Xeon 8573C | 40.0 to 4.4 | 0.109 | 57.7 to 14.8 | 17 to 0 |
| 4 | EPYC 7763 | 38.8 to 6.4 | 0.165 | 54.4 to 20.4 | 17 to 2 |
| 5 | EPYC 9V45 | 22.2 to 2.3 | 0.104 | 36.6 to 14.9 | 13 to 0 |
| 6 | EPYC 7763 | 36.2 to 4.9 | 0.135 | 45.3 to 10.3 | 15 to 0 |
| all | | 34.8 to 4.8 | 0.137 | 59.1 to 16.1 | 95 to 4 |

| check | measured | met |
|---|---|---|
| T1a | 0.104 to 0.165 | yes |
| T1b | ratio 0.273; **16.1 ms against 10 ms** | ratio yes, **time no** |
| T2 | 6 of 6 | yes |
| T3 | `queue_case` -0.5 [-1.3, +0.2] ms, 15 of 120 pairs without a note; **`stop_run` +1.3 [-5.6, +9.0] ms** | `queue_case` yes, **`stop_run` no** |
| T4 | median -0.1 [-0.3, +0.1] ms; 95th percentile -0.5 [-1.5, +0.5] ms | yes |
| T5 | 0 files | yes |
| T9 | -7.7 [-9.6, -5.8] ms | yes |

By the decision rule this change is not proposed for merging.

**Why T3 is missed.** The answer comes 20 ms sooner and is drawn no sooner: from received to shown `stop_run` takes 19 ms in the base, 40 ms on the branch and 15 ms with the feature off. The traces show React's render of the answer beginning right after the next frame. React starts a render through a `MessageChannel`, and that message is held like the port's. So the wait was only moved.

**Why T1b is missed.** What is left in the traces before a late answer are single tasks of 5 to 12 ms (a key's handlers, a frame, the end of a background render) and garbage collections of 9 to 20 ms. No one of them is long enough to treat here.

**D6.** An urgent state is drawn in the task that brings it (`flushSync`), so that no message of React's own is waited for. Background states stay as in D5.

**The second run**, once: 6 fresh jobs exactly as the first, all checks and limits as registered, on the branch with D1 to D6. The first run's misses stay on record. No limit is changed, T1b's 10 ms neither, although D6 is not expected to reach it (estimate 15 ms). Its miss gives `partial` by the rule; it does not touch merging, which hangs on T3 and T4.

Reported and not judged: from the key that confirms a cancel or a stop to the second frame after it, which D6 may lengthen by the render it moves before the frame.

MU7: an urgent state is not drawn in its own task. The unit test of D5 is changed with the code it reads; it is of this item.

**A correction to the size**: further registrations 3, heavy runs 3.

## Amendment 4 (2026-12-24, before the third run of T1 to T5 and T9)

**The second run, as it came out.** Hosted run 51504329118 on 08fae13d3, 6 jobs (Xeon 8573C twice, EPYC 9V45, EPYC 7763 three times), 20 pairs each, no launch failed.

| check | measured | met |
|---|---|---|
| T1a | 1.01 to 1.20 | **no** |
| T1b | 52.7 to 48.4 ms, ratio 0.918 | **no** |
| T2 | 0 of 6, on the 20 ms | **no** |
| T3 | `stop_run` -17.5 [-20.8, -11.9] ms; `queue_case` +0.4 [-0.0, +1.0] ms, 12 of 120 pairs without a note | yes |
| T4 | median +0.1 [-0.1, +0.3] ms; 95th percentile -1.5 [-2.4, -0.3] ms | yes |
| T9 | -7.1 [-10.0, -4.2] ms | yes |

Reported: shown, branch minus base: `cancel_run` -17.0, `pause_run` -4.0, `resume_run` -7.8, `run_case` -0.9 ms. Key to the second frame: `cancel_run` +3.9 [-1.6, +7.8], `stop_run` -6.6 [-12.3, +0.2] ms (values exist in 107 and 69 pairs; in the others the frame had not come when it was read).

**The cause.** The person sees the answer 17 ms sooner, but D6 draws inside the window's own state listener, and the preload script calls the listeners one after another. Every listener after it, the spec's among them, got the state when the render was over.

**D7.** The window draws an urgent state in a microtask of the same task: all listeners have the state first, then it is drawn, and no frame and no message is waited for. `receivedMs` then means what it meant in the base, where the render also came after the listeners.

**The third run**, once, exactly as the second, all checks and limits as registered. The CI run and the local `npm test` of T6, begun on the code of D6, were stopped by me and are made on the code of D7.

| check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| T10: a listener added after the window's own is called before the state is drawn, and the state is drawn when that task's microtasks have run, without a frame between | both | this amendment | both | 0 | code verification |

MU7 (an urgent state drawn by React's own task) and MU8 (drawn inside the listener) must fail T10.

**A correction to the size**: further registrations 4, heavy runs 4.

## Addendum 1 (2026-12-24): results

**The third run.** Hosted run 51508293983 on 485559abf (D1 to D7), 6 jobs, 20 pairs each, no launch failed. The slowest action of a launch, base to branch:

| job | processor | median ms | ratio | 95th percentile ms | over 20 ms |
|---|---|---|---|---|---|
| 1 | EPYC 9V74 | 34.5 to 4.3 | 0.123 | 46.3 to 9.6 | 20 to 0 |
| 2 | Xeon 8573C | 37.1 to 5.1 | 0.138 | 66.9 to 12.3 | 16 to 0 |
| 3 | EPYC 9V45 | 26.2 to 4.3 | 0.165 | 53.0 to 8.3 | 14 to 0 |
| 4 | EPYC 9V45 | 27.3 to 5.3 | 0.195 | 40.9 to 17.2 | 14 to 0 |
| 5 | EPYC 9V74 | 27.4 to 3.9 | 0.141 | 40.5 to 13.6 | 15 to 1 |
| 6 | EPYC 9V74 | 36.9 to 4.4 | 0.120 | 48.2 to 11.2 | 17 to 0 |
| all | | 29.7 to 4.5 | 0.150 | 55.9 to 12.9 | 96 to 1 |

| check | measured | met |
|---|---|---|
| D1 | 0.226 (amendment 2) | yes |
| T1a | 0.120 to 0.195 | yes |
| T1b | ratio 0.231; **12.9 ms against 10 ms** | ratio yes, **time no** |
| T2 | 6 of 6 | yes |
| T3 | `stop_run` -22.5 [-24.5, -18.3] ms; `queue_case` -0.0 [-0.7, +0.7] ms, 10 of 120 pairs without a note | yes |
| T4 | median -0.2 [-0.4, -0.0] ms; 95th percentile -0.3 [-1.2, +0.5] ms | yes |
| T5 | 0 files | yes |
| T6 | type checks pass; `npm test` on Windows 1008 passed, 0 failed, 21 skipped; the `studio-web` job of CI run 51508310321 passes on ubuntu and on Windows | yes |
| T7a, T7b, T8a, T8b, T10 | pass, locally and in that CI run | yes |
| T9 | -7.4 [-9.3, -4.9] ms | yes |

In that CI run the job of the script self-tests fails on one line only: `docs/adr/index.md` is not current. The lead writes that file.

**Reported and not judged.** Shown, branch minus base: `cancel_run` -16.4, `resume_run` -9.4, `pause_run` -2.7, `run_case` -0.3 ms. Shown later than the spec's 50 ms: `cancel_run` 44 launches of 120 in the base and 2 on the branch, `stop_run` 27 and 0. Key to the second frame: `pause_run` **+10.8 [+9.1, +13.8]** and `queue_case` **+5.0 [+0.9, +7.3]** ms later, `cancel_run` -6.1 and `resume_run` -2.9 ms sooner, `stop_run` and `run_case` within the noise.

**One failure outside the counted run.** A smoke run of the same code on a slow EPYC 9V74 (not counted, made to try the script) failed the spec once: `stop_run` was shown after 52.7 ms against the spec's 50 ms. The base's median there was 57 ms. So the spec's other limit, `SHOWN_MS`, can still be passed on a slow machine, though less often than before.

**Mutations.** MU1 to MU8 are caught. MU1 and MU5 are committed as patches; every existing patch still applies.

**Why T1b's time is missed.** As in amendment 3: single tasks of 5 to 12 ms and garbage collections of 9 to 20 ms. No part of the way is left that is long and that this item could take away. The brief asks for a share of the base's, and that is met; the 10 ms was this ADR's own addition and is not changed after the run.

**Durability.** No file under `crates/` changed. What the engine writes before it answers, and how it is synced, is as before.

**Deviations.** Three counted runs instead of one, each after an amendment; the first two missed T1b, and also T3 (first) or T1a and T2 (second).

Size (actual): partial; 4; 5; 0; about 260000

**Decision.** By the decision rule: `partial`, because of T1b's 10 ms alone. T3 and T4 are met, so the change is proposed for merging.

**Not shown.** The other ports (service, case, run, provenance, data), whose messages are held in the same way; a machine with a GPU; the engine's own 57 ms for a start, which the 20 ms limit does not contain.

## Open questions for the maintainer

1. T1b's 10 ms was the agent's own limit, half of the spec's 20. Is the measured 12.9 ms enough to close F-1370? Recommended: yes; the brief's share of the base is met, and 1 launch of 120 passes 20 ms where 96 did.

## For the lead: roadmap entries

> Proposed status: partial

> ADR 1460, 2026-12-24, partial: states and replies of the project port go to the Studio's page by webContents.send, which Chromium does not hold until the next frame after a key press; a state nobody waits for is drawn in slices, and an answer is drawn in the task that brings it. On hosted ubuntu (run 51508293983, 6 jobs, 120 pairs) the slowest run control falls from 29.7 to 4.5 ms in the median and from 55.9 to 12.9 ms at the 95th percentile; run-control.spec.ts passes unedited in 6 of 6; launches over 20 ms fall from 96 to 1. Only the project's own page gets the messages, in the order they were sent. The engine is unchanged.

> Gap: the 95th percentile is 12.9 ms against the 10 ms the ADR had set for itself; what is left are single tasks and garbage collections. In one uncounted run on a slow machine stop_run was shown after 52.7 ms against the spec's 50 ms.

## Amendment 5 (2026-12-24, before the runs that look for a hang)

CI run 51514536766 on 6b84307c2 (this item merged, F-1372 not) failed in `canvas-f977.spec.ts` E6. The lead asks whether this item is the cause.

**What its trace shows.** The message names the trace fixture, but the body of E6 ran. `show_view` was answered ("general, 3 panels"), and the first wait on the page began. In the 30 ms after it the page wrote `THREE.Clock` three times: the three field views of E5 were just making their WebGL roots. Nothing came from the page again. Neither the wait's own limit of 20 s nor `app.close()` in `afterAll` ended. No stack was taken, so the trace cannot tell a page that runs for ever from one that waits, for the graphics process for example.

**The run.** `canvas-f977.spec.ts`, unedited, as in CI (`ubuntu-24.04`, xvfb, the same switches, traces on). Side A is 0860c3ad0, the lead's branch just before this item was merged; side B is 6b84307c2, the merge. They differ in this item only, and have the same engine. 12 jobs with 60 runs of each side, in turns: 720 a side. In jobs 9 to 12 four busy processes load the machine. A run that prints nothing for 20 s counts as a hang; then the native stacks of the main, renderer and graphics processes are taken with `gdb`, the main thread's six times, and the processor time of each thread twice.

| check | how it is judged | source | estimate | kind |
|---|---|---|---|---|
| H1: hangs of B and of A | B has hangs and A has none, Fisher's exact test at most 0.05 (5 against 0): this item brings them. Both have hangs and the test is above 0.05: not shown to be this item's. None in either: below 0.42 % a run each, at 95 % | the lead | unknown | code verification |
| H2: the stacks of each hang | what the page's main thread does: runs or waits, and for what | the lead | unknown | code verification |
| H3: states that keep coming, one every 5 ms for 10 s, while the canvas changes: the last canvas is drawn | at most 6 s after it was sent, since React ends a transition's patience after 5 s; and at most 1 s after the last state | React 19.3.1, `computeExpirationTime` | below 1 s | code verification |
| H4: an answer sent while the page is closing, reloading or its renderer is gone | the main process answers within 1 s, and the application ends within 10 s | the lead | 0.1 s | code verification |

H1 decides nothing without H2 if the counts are small. If the stacks show this item's code or a drawing in slices, it is repaired whatever the counts are.

## Amendment 6 (2026-12-24, after H3's first local runs, before H3b)

**H3 is missed as registered, and says nothing about the drawing in slices.** On Windows, on 26353c386: 1615 states sent, longest time without a drawing 10.5 s, the last drawn 10.6 s after it was sent; a second run 4.3 and 2.7 s. The same page with a plain `setState` in place of `startTransition` stands still in the same way: 5.3 and 5.8 s. In both, some 190 states a second are drawn for the first 3 to 5 s, each with nothing left out, and then the page stands still. H3 gives the canvas a new id with every state, so each drawing throws the 3D field view away and makes a new one, with a WebGL context of its own. It measures that, not starvation.

**H3b.** As H3, but the canvas keeps its id and only its title changes, so that nothing is made anew. Judged at H3's limits: at most 6 s without a drawing, the last at most 1 s after it was sent. The committed test is H3b. The page with a plain `setState` is run beside it and reported.

What H3 shows by itself is reported to the lead: canvases that follow each other quickly, each with a field view, can hold the page for seconds, with and without this item.

## Addendum 2 (2026-12-24): the hang is a deadlock in Chromium's graphics client, with and without this item

**H1.** Hosted run 51519485643, 12 jobs, 720 runs a side. Side A, without this item: 37 hangs, 5.1 %. Side B, with it: 62, 8.6 %. Fisher's exact test, two-sided: p = 0.012. By job, A/B: 0/4, 4/4, 1/2, 3/2, 7/8, 1/3, 3/12, 1/1, 1/11, 6/3, 6/3, 4/9; the last four under load. Three of the 99 (one of B, two of A) stood still for 20 s and still ended with exit code 0; they are counted, as registered.

The rule did not foresee this outcome: both sides hang, one more often. Read here as: this item does not bring the hang, and it probably makes it likelier, by its timing.

**H2.** All 99 stacks are the same in the point that matters: the page's main thread waits for a mutex and uses no processor time in 2 s. The addresses were named with the symbols Electron publishes for 45.7.0. The waiting function is `base::Lock::Acquire` in all 99. In 82 its callers are `gpu::CommandBufferHelper::HasTokenPassed` and `gpu::CommandBufferProxyImpl::GetLastState`; in the other 17 the stack ends before them. In all 99 the page's other threads are idle, its IO thread among them; the graphics process was read in one dump and is idle there. No stack shows this item's code, React or a drawing in slices, so nothing of this item is repaired. Who holds the lock is not known, nor whether a machine with a real GPU can meet it.

Amendment 5 says that the field views were making their WebGL roots. That was a guess from three warnings of three.js. The hosted runner has a software WebGPU adapter (ADR 0804, amendment 1), and the field view asks for WebGPU first.

**H3, H3b, H4**, on Windows only:

| check | result |
|---|---|
| H3 | missed, see amendment 6 |
| H3b | met: 657 states in 10.0 s, 53 drawn, longest time without a drawing 0.32 s, the last drawn 0.16 s after it was sent. Earlier runs: 0.41 to 0.64 s, and 0.31 to 0.43 s |
| H4 | met: reload, closing window and lost renderer; the main process answers within 1 s, the application ends after 109 and 134 ms (earlier runs 137 to 208 ms) |

After those earlier runs the canvas of the test was changed: a case panel and a table instead of a field view, a plot and a table. It then needs no graphics and cannot meet the deadlock. The limits are the same. The mutation (states put off by a timer) is caught with both forms; with the second: 1 drawing in 10 s, the longest time without one 10.3 s against 6 s.

The deadlock is taken up as F-1382 (ADR 1475).

## Open questions for the maintainer (addendum 2)

None beyond the one of addendum 1.

## For the lead: roadmap entries (addendum 2)

Status of F-1370 unchanged.
