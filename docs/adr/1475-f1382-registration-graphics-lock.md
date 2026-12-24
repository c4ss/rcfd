# ADR 1475: F-1382 registration: the page stops for ever in the graphics lock

Status: **REGISTERED 2026-12-24, written before any code of F-1382 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1382-graphics-lock.md` ([the brief](briefs/f1382-graphics-lock.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1382-graphics-lock` from a7def9658. Scratch folder `E:/projects/cfd/w49i-work/f1382-graphics-lock-scratch`.

Size (agent): done; 1; 1; 1; 190000

## The question

`canvas-f977.spec.ts` on hosted ubuntu stops for ever in 5.1 % of the runs before F-1370 and in 8.6 % after it (ADR 1460, addendum 2). In all 99 stacks the page's main thread waits for a mutex inside Electron. What locks it, and how does the Studio keep clear of it?

## What is known before the first run

**The lock.** In 82 stacks the waiting call is `CommandBufferProxyImpl::GetLastState`, which takes the mutex `shared_state_lock_` of the client side of a WebGPU device. No other thread of the page waits for a lock, and the IO thread is idle. So the holder is the main thread itself, or a thread that is gone, or the mutex's memory is no longer a mutex.

**Upstream.** Chromium commit 60cf978a88d1 (30 October 2026, first in 159.0.8134.0), "Split the GpuControlClient lock in CommandBufferProxyImpl", repairs a deadlock on this very mutex: the IO thread holds it while it hands WebGPU's answers to the client and there wants Dawn's lock; the main thread takes the two in the other order. Its author saw 5 to 50 % of a WebGPU test set time out. In that order both threads would wait. Our dumps show only one that does, so this commit is a near match and not yet the explanation.

| Electron | Chromium | the upstream repair | two later backports to the same code (8f02a7f058ce, a4d25b86544f) |
|---|---|---|---|
| 45.3.3 (the Studio until 18 December) | 156.0.8078.100 | no | no |
| 45.7.0 (now) | 156.0.8078.129 | no | yes, since 45.6.1 |
| 45.8.2 (newest 45) | 156.0.8078.159 | no | yes |
| 46.0.0-beta.7 | 160.0.8195.45 | yes | by its base |

This was read in Electron's published patches and Chromium's public source.

**The Studio.** Each field view and each plot makes a `WebGPURenderer`, and each of those asks for an adapter and a device of its own, and destroys the device when it is disposed of. The canvas specs replace views quickly.

## Stage 1: diagnosis

One hosted run, `ubuntu-24.04`, the switches of CI, 14 jobs. Every run that prints nothing for 20 s is a hang; its processes are dumped as in ADR 1460, amendment 5, and in addition the four words of the mutex (its owner is the third) and 16 KiB of the main thread's stack, whose return addresses are named with Electron's symbols.

Jobs 1 to 10: `canvas-f977.spec.ts`, 24 runs of each of five sides in turn, 240 a side. Jobs 11 to 14: `canvas-f978.spec.ts`, 30 runs each of V7 and V46, 120 a side. Jobs 7 to 10 and 13 and 14 run with four busy processes.

| Side | What |
|---|---|
| V3, V7, V8, V46 | the sources of this branch's base with Electron 45.3.3, 45.7.0, 45.8.2 and 46.0.0-beta.7 |
| L | V7 with a log of every call to WebGPU, written by the main process as the page makes it |

The other Electron versions are installed on the gate branch only. No dependency of the Studio is changed.

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| D1 | who holds the mutex | the owner is named in each hang of V7: the main thread, another live thread, a thread that is gone, or no thread's number | glibc's `pthread_mutex_t` | the main thread | none | code verification |
| D2 | hangs of V3, V8 and V46 against V7 | each by Fisher's exact test, two-sided, 0.05; no difference is claimed above it | this ADR | V7 and V8 alike, V46 none, V3 unknown | none | code verification |
| D3 | the call the page is in, by the stack and by L's last line | the same kind of call in at least 80 % of the hangs | this ADR | the making or destroying of a device | none | code verification |
| D4 | hangs of `canvas-f978.spec.ts` on V7 | the count and its 95 % interval | the lead | 5 % | none | code verification |

If V7 does not hang at all, the run is void and is made once more after an amendment.

## Stage 2: the repair

Its design is chosen after stage 1 and registered by an amendment before its code. It is judged by these limits, which are fixed now:

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1 | `canvas-f977.spec.ts` unedited with the repair, 12 jobs as in run 51519485643, the last four under load, the base beside it | 0 hangs in 720 runs, which proves less than 0.42 % a run at 95 %; the base hangs at least once in its runs, else the run says nothing | the brief | 0 | none | code verification |
| R2 | `canvas-f978.spec.ts` unedited, the same way | 0 hangs in 240 runs (less than 1.3 %) | the lead | 0 | none | code verification |
| R3 | the time from a field view's mount to its first picture, repair against base, in pairs on hosted ubuntu, at least 60 pairs | median later by at most 20 ms, 95th percentile by at most 50 ms | one frame at 60 Hz is 16.7 ms; 50 ms is the Studio's limit for an answer (G9) | earlier | none | code verification |
| R4 | every field view and plot shows its picture: all existing field, plot and canvas specs, unedited | pass locally on Windows and once in 6 hosted ubuntu jobs | the brief | pass | none | unchanged default output |
| R5 | a new test that forces the order found in stage 1, or, if it cannot be forced, counts the calls that lead to it | fails on the base, passes with the repair | the brief | as stated | none | code verification |
| R6 | a mutation that takes the repair out | caught | rules | caught | none | code verification |
| R7 | `npm run typecheck`, `npm test` whole, `docs_site`; every existing mutation patch applies | pass | rules | pass | none | unchanged default output |

**A page that stops all the same.** Whether the main process can close such a window and end within 5 s is tried with a page that is held by force. If the change is small it is made here with a test, else it is proposed as a follow-up.

## Decision

`done` if R1 to R7 are met and D1 or D3 names the cause. `partial` if R1 and R2 are met and the cause is not named: the repair is then an avoidance whose reason is not proven. A change of the Electron version is proposed, not made.

## Not covered

macOS; a real GPU on Linux. Windows with a real GPU is tried locally within the limits of the brief, and its count is reported without a limit.
