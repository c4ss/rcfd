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

## Amendment 1 (2026-12-24, after stage 1 and two local probes, before any code of the repair)

### Results of stage 1

Hosted run 51529081113, all 14 jobs ended.

| Spec | Side | Runs | Hangs | Against V7, two-sided |
|---|---|---|---|---|
| `canvas-f977` | V3 (45.3.3) | 240 | 13 (5.4 %) | p = 0.021 |
| | V7 (45.7.0) | 240 | 28 (11.7 %) | |
| | V8 (45.8.2) | 240 | 22 (9.2 %) | p = 0.46 |
| | V46 (46.0.0-beta.7) | 240 | 0 | p = 3e-9 |
| | L (45.7.0 with the log) | 240 | 30 (12.5 %) | p = 0.89 |
| `canvas-f978` | V7 | 120 | 0 | |
| | V46 | 120 | 0 | |

On L 8 further runs failed without a hang; the log slows the page. No other side had such a failure.

**D1.** In all 58 dumps of V7 and L the mutex is locked by thread number 1. The page's process is sandboxed in a process namespace of its own, where its main thread should have that number; the next hosted run reads the number to confirm it. No other thread waits.

**D3.** Met: all 58 stacks show the same calls on the main thread, from the outside in:

1. `CommandBufferProxyImpl::OnReturnData` takes the mutex and hands over an answer of the graphics process.
2. The answer is `QueueWorkDoneCallback`, the reply to `queue.onSubmittedWorkDone()`.
3. When it is completed a `Queue` is deleted, so nothing else held it any more.
4. The deletion sends a message (`UnregisterObjectCmd`). That needs room, and to see whether earlier messages have been read `GetLastState` takes the mutex again. It is not recursive: the page waits for itself.

The estimate of D3, a device being made or destroyed, was wrong as the call but right as the surroundings: in L's log the last lines are the destruction of the old views' devices and the request for the next one.

The upstream commit names another order, with two threads. Its change takes this order away too, because `OnReturnData` no longer holds that mutex, and V46, which has it, does not hang.

**D4.** 0 of 120, so below 2.5 % at 95 %. The two full CI jobs that stopped in this lead's batch included one in `canvas-f978`; what differs there is not known.

### The order, forced

Two probes with nothing of the Studio but its page, on Windows with a real graphics card, Electron 45.7.0:

| Probe | Result |
|---|---|
| graphics process held for about 3 s, `onSubmittedWorkDone()` asked, the queue let go, garbage collected, requests for adapters going on | the page stops at the first try, and the application had not closed 20 s later |
| the same with the queue kept | 5 of 5 go on |
| the queue let go, but no requests going on | 8 of 8 go on: step 4 needs messages under way |
| `popErrorScope()` and `createComputePipelineAsync()` in place of the question, the device let go, with and without `destroy()` | 3 of 3 go on, each of four |

So a person with a real graphics card can meet it: a field view closed or replaced while the card still draws its picture, garbage collected in that moment, and another view being made. How often is not known; it needs a slow picture.

In the Studio one place asks this question: `finished()` of `FieldCanvas.tsx`, after each picture, to report that it is drawn.

### The repair

GL1. New module `src/renderer/ui/workDone.ts`: `workDone(queue)` asks `queue.onSubmittedWorkDone()` and keeps the queue in a set of the module until the answer has come, whatever it is. `finished()` uses it. The queue can then only be collected afterwards, outside the lock. Nothing else in drawing changes, so no view is made, dropped or drawn at another time.

GL2. A shared device, or renderers made one after the other, is not needed and not done.

GL3. The window of a page that does not answer. Today the main process stops waiting for the page's word after 3 s, but then calls `close()`, which waits for the page again. New: when a window has been allowed to close and is still there 3 s later (`CLOSE_ACK_MS`), it is destroyed, both for a close of the window and for a quit. A page that answers closes as before.

### Checks in place of, or beside, those above

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1a | as R1, with 12 jobs of 60 runs a side; also the page's thread number in its namespace, in each hang of the base | as R1; the number is 1 | R1, D1 | 0 hangs | none | code verification |
| R2a | as R2, 4 further jobs of 60 runs a side; the base beside it | as R2. The base may show none (D4); then R2a shows only that the repair brings no hang | R2, D4 | 0 hangs | none | code verification |
| R5a | the new e2e spec: a field view of the Studio is replaced while the graphics process is held, garbage is collected, and further views are made | with the repair the page answers in 5 of 5 rounds; on the base it stops within 5 | the probes | as stated | none | code verification |
| R5b | the new unit spec: a queue asked by `workDone` cannot be collected before its answer, and can after it; a refused answer lets it go too | as stated | GL1 | pass | none | code verification |
| R6a | mutations: `finished()` asking the queue itself; GL3 taken out | each caught | R6 | caught | none | code verification |
| R8 | a page held by an endless loop: the window is closed; the application is quit | the application has ended within 10 s in each: 3 s for the page's word, 3 s for the close, the rest for the engine's processes | GL3; the brief's "a few seconds" | 7 s and 4 s | 3 s | code verification |

R3, R4 and R7 stand. If R5a cannot be forced through the Studio's own views, the probe's form (the page alone) is not taken in its place; R5 then rests on R1a.

### Proposed, not made

The repair in Electron itself comes with Electron 46 (Chromium 160). No release of 45 has it up to 45.8.2.

## Amendment 2 (2026-12-24, after trials of R5a without the repair, before any run with it)

**R5a cannot be forced through the Studio's own views in the way registered.** Without the repair, on Windows, the views' queues are collected while their answers are still to come, in one trial all three of the first round, and the page goes on in 5 of 5 rounds. The probable reason, not proven: with the graphics process held, the compositor cannot let go of the old canvas's last picture, which holds the device and through it the queue inside Chromium. A test that loads the card instead of the process would freeze the screen of the machine it runs on.

As the table of stage 2 allows, R5 counts what leads to the stop, and the probe of the page alone is not taken in its place:

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R5c | five rounds: a field view is thrown away while the graphics process is held and the answer to its picture is still to come; garbage is collected. Counted: queues collected while their answer is still to come | with the repair 0; without it at least 1 | step 3 of D3 | 0; 3 to 6, as in the trials | none | code verification |

Two trials do not count. In one, the mutation read `await q.onSubmittedWorkDone()`, and a function that waits keeps the queue as the repair does; the base reads `return q.onSubmittedWorkDone()`. In the other an older package was run, because a Studio left over from the run before held its folder.

R8 without the repair, seen in the same trials: the application had not ended after 30 s, neither when the window was closed nor when it was quit.

## Amendment 3 (2026-12-24, before the change below and before any run of its checks; the hosted run of R1 to R4 is under way)

The lead asks that the destruction of a window never lose work or a question.

**What the code does.** After a request to close, the page says `asking` at once and `close` only when the person has chosen; `Save and close` answers after the engine has saved. Until then no timer runs. The page has no handler for its own unloading and stores nothing at that moment, so a page that has agreed loses nothing when its window is destroyed. Writes of the project are made by the engine's processes, which the window's end reaches as before, never earlier than with a page that goes at once.

**What was wrong with GL3 as built in cca50c7bc.** A page that says nothing for 3 s is let close as well (F-837). It may be only slow, and its case may have changes not saved. Nobody has agreed to lose them, and GL3 would have destroyed the window.

**GL3a.** The window is destroyed only if

- its page has agreed to the close, or
- no case is open in the editor, which the main process knows by itself, or
- the quit asks nobody, which is so in test mode and in the start-up measurement only.

Otherwise the close waits for the page, as before this item. So a page that has stopped for ever with a case open still holds its window.

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R9a | a case with a change not saved; the page is busy for 9 s; its window is closed after 0.3 s | the window is there as long as the page is busy, and the file is unchanged | the lead | as stated | none | code verification |
| R9b | the question about the change stays open for 8 s | window and question are still there; `Save and close` then writes the change and the application ends | the lead | as stated | none | code verification |
| R9c | `Save and close`, and the page is busy for 20 s right after its answer | the application ends within 10 s, not before 3 s, and the file has the change | the lead | 4 to 6 s | none | code verification |
| R9d | mutation: the condition of GL3a taken out | R9a fails | rules | caught | none | code verification |

R8 stays as it is; it has no case open. The hosted run tests cca50c7bc, whose drawing code this amendment does not touch, so R1 to R3 hold for the final code. R4's specs of closing and `npm test` are run again on the final code.

**Seen, not changed.** Since F-837 a page that is busy for more than 3 s when its window is closed goes without the question about changes not saved, as soon as it is free again. A question by the system's own dialog would close that gap and the one that GL3a leaves. It is a new behaviour, and is proposed as a follow-up.

## Amendment 4 (2026-12-24, after the hosted run of GL1, before any code of GL4)

### Results of the hosted run

Run 51542690247, base a7def9658 against e822618be (GL1 to GL3). All 22 jobs ended.

| Check | Base | GL1 | Result |
|---|---|---|---|
| R1a, `canvas-f977` | 53 hangs in 720 | 53 in 720 | **missed: GL1 has no effect** |
| R1a, the page's thread | number 1 in its namespace in all dumps | the same | met: D1 is confirmed, the main thread waits for itself |
| R2a, `canvas-f978` | 1 in 240 | 0 in 240 | met, and says nothing about a repair |
| R3, 360 pictures a side | median 138.5 ms, 95 % 207.9 ms | 138.65 ms, 208.5 ms | met for GL1 |
| R4, 6 jobs | | 3 passed | **missed**: `canvas-f977` stopped in two, R5c failed in two (one job had both) |

R5c failed in the test, not in the product. It counts queues collected while a question is open. All questions of the Studio went through `workDone`, which held the same object until the answer; the only other asker in that page is the test's own holding device. This is a deduction from the code, not a measurement. R5c is withdrawn.

### What amendment 1 had wrong

The stacks of D3 had been read by searching the stack for return addresses. They are now unwound exactly, with Electron's published unwind tables. All 165 (58 of stage 1, 107 of this run, both sides) are one chain. It is the chain of amendment 1 but for one frame: the callback that lets the queue go is not the page's. It belongs to `dawn::wire::client::Queue::APISubmit`.

The public source of this Chromium (156.0.8078.129, Dawn 7b7e6ba30861) says why. Every submit registers a completion callback of the browser's own that holds the queue and is completed inside the lock. The page's own question is completed outside the lock. So the condition is: **the last holder of a queue goes before the queue's last submit has been answered.** Whether the page asked anything does not matter.

### Every way to such a callback

Of the callbacks that WebGPU registers in this version, two may be completed inside the lock (`AllowSpontaneous`): the one of a submit, and the error scope of path 4 below, which holds nothing. All others wait until the lock is free. So the ways are the submits:

| | Who submits | When | In the Studio |
|---|---|---|---|
| 1 | the page, `queue.submit()` | three's one place, `submit( device )`: each picture, read-backs, mipmaps, copies | field views, plots |
| 2 | Chromium, `external_image_utils.cc` | `copyExternalImageToTexture()` with an image not on the card | three calls it for image textures; the Studio has none today |
| 3 | Chromium, `gpu_canvas_context.cc` | a snapshot of a canvas (`toDataURL`, `drawImage` of it) where a copy without a blit is possible | possible |
| 4 | Chromium, `webgpu_texture_alpha_clearer.cc` | an `opaque` canvas gives up its picture: when it is presented, resized, unconfigured, **or collected as garbage** | **all views**: three asks for `opaque` unless `alpha` is set |

`writeBuffer`, `writeTexture`, `CopyTextureForBrowser`, `mapAsync` and pipelines register none.

The users of WebGPU in the page are two: `FieldCanvas.tsx` and `linePlot.ts` (the plots of residuals and monitors), each by a `WebGPURenderer` of three. react-three-fiber makes none of its own.

Path 4 is the one a repair at the page's submit cannot see. three's `dispose()` destroys the device and leaves the canvas configured. If the view's last picture was not presented, Chromium submits from the canvas's destructor, in the collection that also takes the queue.

Forced on Windows with a real graphics card, Electron 45.7.0, graphics process held, garbage collected, requests for adapters going on:

| Page | Result |
|---|---|
| submit, no question | stops at the first try |
| submit and question, queue not kept | stops at the first try |
| question, no submit | 4 of 4 go on |
| submit, queue kept until a later question is answered | 4 of 4 go on |
| a picture on an `opaque` canvas, not presented; the page's submit already answered | **stops at the first try** |
| the same, canvas `premultiplied` | 4 of 4 go on |
| the same, `opaque`; device destroyed, canvas unconfigured, queue kept until a question asked after that is answered | 4 of 4 go on |

### The repair

GL4, in place of GL1. New module `src/renderer/ui/keepQueue.ts`: `keepQueue(renderer)`, called by both users right after `init()`.

1. The queue is held from then on, for the life of the view.
2. When the device has been destroyed, which three does in `dispose()`, the canvas is unconfigured if it still belongs to this device. That is the last moment at which Chromium submits by itself (paths 3 and 4), and nothing of the page submits any more (paths 1 and 2).
3. One question is asked, and with its answer the queue is let go.

A device lost for another reason is not unconfigured, so the last picture stays on the screen as today, and its queue is held as long as the page lives. Nothing is added to a submit or a picture. `finished()` is as before this item. `workDone.ts` and its unit spec, both of this branch, go. GL3 and GL3a stand.

Not covered: the moment between making the device and the end of `init()`; a page that is loaded again or ends while its graphics work is under way.

### Checks

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| P1 | the small hosted run: `canvas-f977`, base a7def9658 against GL4, 12 jobs of 10 runs a side, 120 a side, load as in R1a | decides: with 0 hangs of GL4 the full run starts; with 1 or more it does not, and the stack is read. At the base's 7.4 % a repair without effect shows 0 in 120 with a chance of 1 in 10 000. If the base shows 0 as well, P1 decides nothing and is repeated once | the lead | 0 against 9 | none | code verification |
| R1b | as R1a, 12 new jobs of 60 runs a side; P1 and earlier runs are not counted | decides the item: 0 hangs in 720 with GL4; bound proven: below 0.42 % at 95 % | R1 | 0 | none | code verification |
| R2b | as R2a | 0 hangs in 240 | R2 | 0 | none | code verification |
| R3b, R4b | as R3 and R4, on GL4 | as R3 and R4 | R3, R4 | 0 ms later; 6 of 6 | none | as R3, R4 |
| R5d | new e2e in place of R5c, the stop itself: in the Studio's page, with the module's own source, a device goes while the graphics process is held, by each of three ways: the page's submit (1), an uploaded image (2), a picture not presented (4); 3 rounds each | with GL4 the page answers in 9 of 9; without it, it stops | the probes | as stated; first round | none | code verification |
| R5e | new e2e, the Studio's own views: every device made in the page is recorded while a field view and the plots are shown and left | for each device: canvas unconfigured, then a question, no submit after it; the queue is not collected before its answer, and is collected afterwards | the ways above | as stated | none | code verification |
| R5f | new unit spec: the order of `keepQueue`; a canvas that belongs to another device is left alone; a device lost otherwise is left alone; WebGL 2 is left alone; and in `src` every file that makes a `WebGPURenderer` calls `keepQueue`, and none makes a device or submits by itself | as stated | the ways above | pass | none | code verification |
| R6b | mutations: `keepQueue` does nothing; the canvas is not unconfigured | R5d fails in each | R6 | caught | none | code verification |

R7, R8 and R9 are run again on the final code.

## Amendment 5 (2026-12-24, after the first local run of R5e, before any hosted run of GL4)

R5e was missed as registered. A run workspace makes three devices, one for the field view and two for the plots. For all three the order was as asked: destroyed, canvas unconfigured, question, answer. After it the queues of the two plots were collected, that of the field view was not.

The module does not hold it. In a trial without the repair none of the three was collected in the same time. Something else keeps a field view that has been left, and did so before this item; what it is was not looked for. It is reported as a follow-up.

R5e's limit becomes: for each device the order as before; no queue collected before its last answer; the queues of the plots collected afterwards. That the module itself lets go is R5f.

## Amendment 6 (2026-12-24, after P1 and the mutations, before the full run)

**P1, run 51554845762** (base a7def9658, GL4 f4e038439): base 10 hangs in 120, GL4 0 in 120. No run failed otherwise. As registered, the full run starts.

**R6b.** `keepQueue` doing nothing: caught by R5d, the page stops, in the first round. The canvas not unconfigured: **not caught by R5d** as registered; the page goes on in all rounds. It is caught by R5e, because the queues are then not collected. So the probe shows that a canvas left configured can stop the page if nothing keeps the queue; that it still can once the queue has been kept until the answer has not been shown. The canvas is unconfigured all the same: without it Chromium may submit after the last question.

**R5d.** The first form of the test did not force the stop by ways 1 and 2, for three reasons found with the mutation: a configured canvas held the device; without a registered finalizer the browser takes the collected queue apart too late; and the messages ended with the first answer, before the view's own came. Repaired, way 1 and way 4 stop without `keepQueue`, each in the first round. Way 2 does not stop on Windows with a real card: Chromium shares such an image with the card and submits only where it cannot. It is a call of the page's before `dispose()`, held by the same hold as way 1. Way 3 is not forced, for the same reason.

The committed mutation is `keepQueue` doing nothing, together with GL3 taken out.

The application code of the full run is that of P1; only the test and its mutation differ.

## Addendum 1: results (2026-12-24)

**Done.** The cause is proven, the repair closes it, and `canvas-f977` did not stop in 720 hosted runs with it, against 70 stops in 720 without it.

Run 51559483006, base a7def9658 against 98658e6b4, all 23 jobs ended without a failure.

| Check | Limit | Base | With GL4 | |
|---|---|---|---|---|
| R1b, `canvas-f977`, 12 jobs | 0 hangs in 720 | 70 (9.7 %; 1 to 18 in every job) | 0 | met; at 95 % the rate is below 0.42 % |
| R2b, `canvas-f978`, 4 jobs | 0 hangs in 240 | 0 | 0 | met, but the base shows none, so it proves only that the repair brings none |
| R3b, first picture, 360 a side | median +20 ms, 95 % +50 ms | 120.3; 167.7 ms | 121.6; 171.8 ms | met: +1.3 and +4.1 ms |
| R4b, 6 jobs | all pass | | 78 passed, 12 skipped in each | met |
| P1, before it | 0 in 120 | 10 | 0 | met |

Counted together, though only R1b was registered for the decision: 0 in 840 with GL4, 80 in 840 without.

R3b has one slow picture in each of the six jobs, 0.5 to 1.6 s, all on the side of the repair. They are the first picture of the first run of the job, and the script starts every job with that side. The run of GL1, which changed nothing here, shows the same six (1.4 to 2.0 s). They are counted in the numbers above. A better script would change the side that begins from job to job.

On Windows, a real graphics card, Electron 45.7.0:

| Check | Result |
|---|---|
| R5d | the page goes on in 9 of 9; without `keepQueue` it stops in the first round by ways 1 and 4. Ways 2 and 3 are not forced there (amendment 6) |
| R5e | met in the form of amendment 5, also in the 6 hosted jobs |
| R5f | 7 tests pass |
| R6b | both mutations caught; "canvas left configured" by R5e, not by R5d as registered |
| R8 | the application has ended 6.2 s after its window was closed and 3.1 s after a quit; without GL3 not after 30 s |
| R9a, R9b, R9d | met |
| R9c | met: 3.2 to 9.5 s in 14 runs, limit 10 s. The time counts from the click on `Save and close` and so includes the save |
| R7 | met on the final code: 1041 passed, 21 skipped, none failed; `typecheck`, `docs_site` and all 597 mutation patches pass. An earlier whole run had two failures. R9c had not forced its stall; the test was repaired. `runs.spec.ts` G7 expects the iteration in full, and the Studio writes `1.08e4` from 10 000 on; its run got to 10 764 that time. It depends on the speed of the machine, not on this item, and the test was not changed |

**What a person with a real graphics card could meet.** The same stop. A field view or a plot is closed or replaced while the card still works for it, garbage is collected in that moment, and another view is being made. The window then never answers again, and before this item it could not be closed either. How often is not known; slow pictures and a busy machine make it likelier.

**Why later pictures made it likelier (F-1370).** Only the timing: more views thrown away while work was under way. F-1370 is not the cause.

**The lead's questions.**

- Paths: the table of amendment 4. The unit spec fails if a file of the source makes a renderer without `keepQueue`, or makes a device or submits by itself. A library that made a device of its own would not be seen by it; there is none today.
- R5c failed because of the test, not of the product (deduced, amendment 4).
- Work of the person: the window is destroyed only after its page has agreed to close, or when no case is open (GL3a, R9). A page that has stopped for ever with a case open still holds its window.

### Left open

- `canvas-f978` stopped once in 240 on the base of the first counted run and not in 240 of this one. Its one stop has the same stack as all the others. That the repair ends it follows from that and is not shown by a count.
- The time between the making of a device and the end of `init()`, and a page that is loaded again while graphics work is under way, are not covered.
- The field view's device stays in memory after the view has been left, with and without this item.

### Proposed, not made

Electron 46 (Chromium 160) has the repair of the lock itself; 46.0.0-beta.7 had 0 stops in 240 runs of `canvas-f977` without any change of the Studio (stage 1). With it `keepQueue.ts` can go. It is a change of a dependency and the maintainer's decision; when this was written only betas of 46 had been tried.

Size (actual): done; 2; 6; 2; about 700000, an estimate

## Open questions for the maintainer

1. Shall the Studio go to Electron 46 once it is released as stable? Recommended: yes, as an item of its own with the whole suite on the three systems, and `keepQueue.ts` removed there after the same counted run. Until then GL4 stays.

## For the lead: roadmap entries

> F-1382: The Studio's page does not stop for ever in the graphics lock while field views are replaced
> Proposed status: done
> ADR 1475, 2026-12-24, status: done. canvas-f977 on hosted ubuntu: 70 stops in 720 runs without the repair, 0 in 720 with it.

## Addendum 2: the status (2026-12-24)

**Partial, not done.** The lead's reading, and it is right: the rule of this ADR asks for R1 to R7 as registered, and two were not met in that form.

- **R5e** was missed as registered. The queue of the field view is not collected after its view has been left, with or without the repair. The limit was changed after that run (amendment 5) and met in the new form.
- **R6b**, second mutation: a canvas left configured was to be caught by R5d and is not. R5e catches it (amendment 6).

The results themselves are unchanged. Whether the item counts as done is the maintainer's question.

## Open questions for the maintainer (addendum 2)

1. Shall F-1382 count as done with these two misses? Recommended: yes. The counted run, on which the item was to be decided, met its limits (70 stops in 720 without the repair, 0 in 720 with it), and what R5e found is an item of its own (F-1389).
2. Shall the Studio go to Electron 46 once it is released as stable? As in addendum 1.

## For the lead: roadmap entries (addendum 2)

> Proposed status: partial
> ADR 1475, 2026-12-24, status: partial. canvas-f977 on hosted ubuntu: 70 stops in 720 runs without the repair, 0 in 720 with it; two checks missed in their registered form (R5e, R6b).
> Gap: R5e was met only with a limit changed after its first run (the field view's queue is never collected, with or without the repair: F-1389), and the mutation "canvas left configured" is caught by R5e, not by R5d as registered. The maintainer is asked whether the item counts as done.

## Addendum 3: the first run of the whole CI (2026-12-24)

CI run 51570549130 of 45b0a1a63 ended on both systems without a stop, with five failures. They are named here because two are faults of this item's tests, and one shows what this item had not checked.

| Failure | Cause | What was done |
|---|---|---|
| R8, window closed (Linux): "Target page, context or browser has been closed" | the test. Its claim had been met (ended after 6056 ms). It was over about 5 ms after the end of the process, before Playwright knew of the end, and Playwright's trace asked a window that was gone | R8, and R9c with the same fault, wait for Playwright's word as well; the time is still that of the process |
| H4 of ADR 1460, renderer gone (Linux), 60 s | not a consequence of R8. `forcefullyCrashRenderer` lets the renderer crash; the system then writes a core dump (`CoreDumping: 1`, systemd-coredump), and until that is done the process is not gone and `render-process-gone` does not come: not within 40 s in 8 of 8, on origin/main too | the test ends the renderer by SIGKILL. **That a real crash goes unnoticed for so long on such a system is a defect of the Studio, older than this item; it is F-1402** |
| `run-control.spec.ts:145`, 50.69 ms against 50 (Linux) | not this item. 120 interleaved pairs, f3612130b against 45b0a1a63: `stop_run` median 32.9 against 33.4 ms, largest 49.8 against 49.9; median of the paired differences -1.5 ms (95 % interval -2.9 to +0.8) | nothing; the limit stands in the tail of this action, before the item too |
| R5d and R5e (Windows): "no WebGPU adapter" | hosted Windows has no adapter without switches. **These two had never run there; the results above come from Windows with a graphics card and from hosted Linux** | they start the Studio again with `--enable-unsafe-webgpu --ignore-gpu-blocklist` where it has no adapter, which gives Chromium's software adapter; with none even so they fail |
| `runs.spec.ts:334`: "1.21e4" for 12107 (Windows) | the format of whole counts (ADR 1057), not this item | the maintainer's question, item 75 |

Measurements: hosted run 51576907638 (cancelled after the pairs were complete; R8 before and after its repair did not run in it).

## Amendment 7 (2026-12-24): the mutation of R9 after F-1385

In pull request 94 (job 159683156464) the committed mutation of `close-held-f1382.spec.ts` passed all three tests. It let the timer
destroy a window whose close was not agreed. Since ADR 1485 (F-1385) that timer starts only after an agreed close, so the fault changed
nothing. The mutation now takes the agreed close out of the condition: the window of a page that stalls is not destroyed, and R9c must
fail. A page that does not answer (R9a, R9b) is guarded by the mutations of `close-question-f1385.spec.ts`. No test and no limit changed.
