# ADR 1447: F-1364 registration: opening the workspace of a run blocks the window for less than 100 ms

Status: **REGISTERED 2026-12-24, written before any code of F-1364 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1364-workspace-tab-task.md) (`docs/adr/briefs/f1364-workspace-tab-task.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1364-workspace-tab-task` at 817813d5b (the base of every comparison below), scratch folder `E:/projects/cfd/w49i-work/f1364-workspace-tab-task-scratch`.

Size (agent): done; 1; 1; 0; 170782

## The acceptance, by clause

(a) What the task of `workspace.tab` does is measured by function, in a trace of the packaged app. (b) The longest task of that step falls to at most 60 percent of the base's on the same machine, base against branch in turns, at least 10 passes each. (c) `responsiveness.spec.ts` passes unedited in at least 6 hosted runs, the processor of each recorded. (d) What the person sees stays: the present tests and pictures pass unedited, and no panel is newly empty for longer than one frame at the limit. (e) If the cause cannot be split, the trace shows it and the work stops there.

Not touched: `LONG_TASK_LIMIT_MS`, `LONG_FRAME_LIMIT_MS`, the number of passes, the spec.

## What was read, and what is known (not blind)

ADRs 0787, 1373 and parts of 0818 and 1244; the spec and its recorder; the field canvas, the plots and the workspace; three 0.187's `Renderer.compileAsync` and `NodeManager`. The `long-tasks.json` of the 12 hosted Windows runs whose artifacts still exist was read before this text. All draw with three's WebGL 2 fallback (no WebGPU adapter). The longest `longtask` of `workspace.tab`, per pass:

| run | processor | ms, by pass |
|---|---|---|
| 51320334374 | EPYC 7763 | 89 |
| 51434015337 | EPYC 7763 | 216, 114, 112 |
| 51434075283 | EPYC 7763 | 214, 209, 90 |
| 51335426146 | EPYC 9V74 | 72 |
| 51434142513 | EPYC 9V74 | 79 |
| 51436018945 | EPYC 9V74 | 72 |
| 51442332978 | EPYC 9V74 | 163, 169, 162 |
| 51365173404 | EPYC 9V45 | 70 |
| 51415850469 | Xeon 8573C | 92 |
| 51433879248 | Xeon 8573C | 133, 133, 88 |
| 51458730662 | Xeon 8573C | 90 |
| 51441699199 | Xeon 6973P-C | 166, 170, 159 |

So the processor's model does not explain it: the same model has 72 and 169 ms. In every one the task starts where the frame's rendering starts (`renderStart`, to the millisecond), and a second task of 50 to 74 ms follows about 200 to 300 ms later. The recorder names no script for it. ADR 0787 found the largest task to be a plot's `requestAnimationFrame` draw, in which three builds a shader, and ADR 0818 inferred, without measuring, the first draw of the fallback.

## Hypotheses, decided by the trace

- **H1**: the task is the first `render()` of the line plots (`linePlot.ts`, `requestDraw`): three builds the node material and its program synchronously, for each material, in one animation-frame callback.
- **H2**: it is the first `render()` of the field (`FieldCanvas.tsx`, the values effect).
- **H3**: it is not the Studio's or three's script but a wait: for the GPU process (compile or link status), or the browser's own style, layout, paint or commit.

## Design

**D1, the trace.** A scratch script drives the packaged app as the spec does, with a Chromium trace of the renderer's main thread and the GPU process and a sampling profile. It gives, for the longest task of the step, the time by function: node building, program creation and link, waits on the GPU process, buffer uploads, layout and paint, the rest.

**D2, the change if H1 or H2.** The first draw of a set of materials goes through three's own `compileAsync`, which yields to the page between pieces and builds the same programs, and the draw follows when it is done. The draws of the several plots are not started in one task. A draw asked for meanwhile is kept and made once, with the newest data. Nothing that is drawn changes: same materials, same buffers, same order. If one piece alone is over the limit of T1, the pieces are divided further, or built once and shared.

**D3, if H3.** A wait on the GPU process that `compileAsync` avoids (parallel link) is treated as D2. One that no order of the calls avoids is clause (e): the trace is shown and the work stops.

**D4, a failure in the new path** (a rejected compile, a lost or disposed renderer) falls back to the draw as it is today, so no view stays empty.

## Checks

The step `workspace.tab` is the spec's: from the click on the tab to the small run drawn and 300 ms more. Tasks are the trace's main-thread tasks, because `longtask` does not report under 50 ms and a floor of 50 would hide the result on a fast machine. Hosted runs are on `windows-latest`, on a gate branch of this item that also holds the measuring files, which are not merged.

| check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| D: share of the longest task's time that the trace gives to named functions or named browser work, base, median of at least 10 passes | at least 80 % | this ADR | 90 % | 10 points | code verification |
| T1: median over passes of the longest task, branch over base, in turns in one job, 10 passes each, in every one of 6 hosted jobs | at most 0.60 | brief | 0.45 | 0.15 | code verification |
| T2: `responsiveness.spec.ts` unedited in 6 hosted runs of the branch, processor recorded | 6 of 6 pass | brief | 6 | 0 | code verification |
| T3: the whole Playwright suite unedited, hosted, Windows and Ubuntu, once each | no failure that the base does not have | brief | 0 | 0 | unchanged default output |
| T4: the canvases of the plots and the field at rest, branch against base, same project, same machine | 0 pixels differ | G3 | 0 | 0 | unchanged default output |
| T5: time for which a panel of the workspace is shown without its drawing, branch median minus base median, in the passes of T1, for the field and for the plots | at most 150 ms (`LONG_FRAME_LIMIT_MS`) | brief | 40 ms | 110 ms | code verification |
| T6: `npm run typecheck`, `npm test` locally | no failure that the base does not have | rules | 0 | 0 | unchanged default output |

Reported and not judged: the largest task over all passes, the `long-animation-frame` entries, the local ratio (this machine runs other agents' work and has a GPU), and the time to the field drawn.

T1 is judged in every job, not pooled. A hosted job lost to the runner (no result file) is run again and said; a job with a result is never run again.

## Decision rule

`done` if D and T1 to T6 are met. `partial` with the numbers if T1 is met in some jobs only or T2 fails, and the change is kept only if no other check fails. Stopped under clause (e) if the trace shows a single wait or driver call that is more than 60 percent of the base's longest task and that cannot be taken off the main thread.

## Controls and mutations

Negative control of the measurement: base against base, in turns, must give a ratio between 0.85 and 1.15 (one hosted job); otherwise T1's method is not used and is registered again.

Planned mutations: MU1, the first draw made synchronously again (committed as `<spec>.mutation.patch`); MU2, a draw asked for during the build is dropped; MU3, a rejected build leaves the view empty. A new spec, which names this item, must fail with each and must not depend on the speed of the machine.

## Further registrations

One is expected: if the trace chooses a remedy that D2 does not describe, an amendment is committed before its code is measured.

## Amendment 1 (2026-12-24, before the second hosted run)

**The first run, as it came out.** Hosted run 51473990572 on 4c1607a8d (the plots' first draw through `compileAsync`, after a draw of an empty scene that makes the output pass), 6 jobs, 10 passes of each copy in turns:

| job | processor | median ms, base to branch | ratio | largest ms, base to branch | field empty | plots empty |
|---|---|---|---|---|---|---|
| 1 | EPYC 9V74 | 66.4 to 32.8 | 0.494 | 269 to 53 | -45 ms | +95 ms |
| 2 | EPYC 7763 | 91.0 to 48.3 | 0.531 | 209 to 71 | -24 ms | +207 ms |
| 3 | EPYC 9V74 | 68.9 to 47.9 | **0.696** | 288 to 55 | -11 ms | +187 ms |
| 4 | EPYC 7763 | 94.8 to 61.0 | **0.643** | 211 to 71 | -26 ms | +176 ms |
| 5 | EPYC 9V45 | 65.9 to 32.5 | 0.493 | 146 to 46 | -40 ms | +97 ms |
| 6 | EPYC 7763 | 97.7 to 48.6 | 0.498 | 221 to 72 | -29 ms | +237 ms |

**T1 is not met** (jobs 3 and 4) and **T5 is not met** (the plots, jobs 2, 3, 4 and 6). T2 is met, 6 of 6. **T3 is not met**: `idle-frames.spec.ts:153` failed on Windows in run 51474034524, by a defect of the change. A plot closed while its shader was compiled deleted the program, and three then asks for its state in every frame for ever. The control (base against base, run 51474013325) gave 0.988.

**The corrected design.** (1) The empty scene is drawn in the first pause of `compileAsync` and not before it. (2) One small plot with a solid and a dashed line is drawn and thrown away while the start page is idle (`plots/ahead.ts`), as ADR 0787 does for the 2D canvas: the graphics process keeps its programs, and the page's code that builds shaders is compiled by then. A workspace opened before that is done goes the way of (1). (3) Nothing a running compilation uses is disposed of before it has ended.

Tried on the shared machine and not taken: one shader per task without three's pauses inside it, by a patch of an internal method of three (no gain that shows).

**The second run**, once, on the corrected branch: T1 to T6 as registered, no limit changed, and

| check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| T7: a plot closed during its compilation: line programs deleted before they are complete, and questions for their state after it | 0 and 0 | this amendment | 0 | 0 | code verification |
| T8: the longest `longtask` from the start of the page to the click on the tab, largest over the 10 passes of a job, every job | at most the larger of 100 ms (`LONG_TASK_LIMIT_MS`) and the base's | this amendment | 70 ms | 30 ms | code verification |

MU4, for T7: what the compilation uses is disposed of at once.

**A correction to the size**: heavy runs 2, further registrations 1.

## Amendment 2 (2026-12-24, before the third hosted run)

**The second run, as it came out.** Hosted run 51481230838 on 417693efe, 6 jobs, 10 passes of each copy in turns:

| job | processor | median ms, base to branch | ratio | field empty | plots empty |
|---|---|---|---|---|---|
| 1 | EPYC 9V45 | 62.0 to 20.2 | 0.326 | -17 ms | +37 ms |
| 2 | EPYC 7763 | 154.7 to 31.4 | 0.203 | -47 ms | +75 ms |
| 3 | EPYC 9V74 | 68.7 to 21.8 | 0.318 | -22 ms | +40 ms |
| 4 | EPYC 9V45 | 70.8 to 23.4 | 0.331 | -39 ms | +55 ms |
| 5 | EPYC 9V45 | 60.8 to 20.4 | 0.336 | +1 ms | +37 ms |
| 6 | Xeon 8573C | 93.5 to 31.4 | 0.336 | -80 ms | +77 ms |

T1 and T5 are met in every job, and the spec passes in 6 of 6. **Three faults of the measurement were seen in it**, and they are why there is a third run:

1. The base went first in every job, so the job's cold first launch was always the base's. The largest values of the two copies, and T8 (base 149 to 549 ms, branch none), compare a cold launch with a warm one. T8 is not taken from this run.
2. The spec ran after 20 launches on the same machine. T2 is to be shown on a fresh one.
3. The time to the small run drawn, as the script saw it, was 1040 to 1080 ms in many branch passes of jobs 1, 3 and 5, against about 750 ms in the base and 680 to 735 ms in the other branch passes. Playwright asks at growing intervals, which can make such steps; it is not shown that this is the reason.

**The third run**, once, on the same code: in each of 6 fresh jobs the unedited spec first, then 10 passes of each copy in turns, the base first in jobs 1 to 3 and the branch first in jobs 4 to 6. T1, T2, T4 and T5 as registered. T8 as registered, with the first launch of each copy left out, and the first launches reported. And

| check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| T9: from the click on the tab to the small run drawn, as the page itself sees it in its frames, branch median minus base median, every job | at most 150 ms (`LONG_FRAME_LIMIT_MS`) | this amendment | -50 ms | 200 ms | code verification |

**A correction to the size**: heavy runs 3, further registrations 2.
