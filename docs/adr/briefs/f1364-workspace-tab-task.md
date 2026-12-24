# Brief: F-1364 (lead, 2026-12-24)

Branch: f1364-workspace-tab-task
Items: F-1364
ADR: 1447
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 1; 0; 170782

The lead gave this work in a message; the agent filed it here, word for word, because no brief file was issued. The lead gave no size: it is the agent's, and its last value is the sum of the reading list.

## Goal

/goal F-1364, ADR 1447: "Opening the workspace of a run blocks the window for less than 100 ms".

Why: apps/studio-web/tests/e2e/responsiveness.spec.ts:260 makes main's CI red again and again on hosted Windows (51441699199 and 51442332978, step "Playwright"): longtask 159 to 170 ms and frame 184 to 216 ms, always in the step workspace.tab, in all three passes; other hosted runs of the same content pass (70 to 90 ms), so it hangs on the machine, and one task is simply near the limit. Not the cure: moving LONG_TASK_LIMIT_MS or LONG_FRAME_LIMIT_MS, more passes, skipping, or any edit of that spec; it is an existing test and the maintainer's.

Acceptance: every limit not stated here is registered in the ADR before the run. What the task of workspace.tab does is measured by function (trace of the packaged app); the work is split, deferred or avoided so that the longest task of that step falls to at most 60 percent of the base's on the same machine, measured base against branch in turns, at least 10 passes each; the spec passes unedited in at least 6 hosted runs, with the processor model of each recorded; what the person sees when the tab opens stays the same (the present tests and pictures pass unedited), with no new flash of an empty panel longer than one frame at the limit; if the cause is one that cannot be split (for example the graphics driver's first compile), that is shown by the trace, and you stop and say so.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/0787-f890-registration-workspace-tab-long-task.md 58026
- docs/adr/1373-f992-registration-playwright-traces-on-failure.md 16657
- docs/adr/0818-f823-registration-the-studio-job-on-the-hosted-runners.md 6917 (lines 70 to 131 and 385 to 400 only)
- apps/studio-web/tests/e2e/responsiveness.spec.ts 15551
- apps/studio-web/tests/support/longtasks.ts 7668
- apps/studio-web/src/renderer/field/FieldCanvas.tsx 19589 (lines 1 to 200, 560 to 760 and 960 to 1010 only)
- apps/studio-web/src/renderer/plots/PlotFrame.tsx 7443
- apps/studio-web/src/renderer/plots/linePlot.ts 17913
- apps/studio-web/src/renderer/ui/onDemand.ts 2984
- apps/studio-web/src/renderer/ui/canvasContext.ts 1995

## Task

Rules as in docs/process/agent-rules.md (current version): new branch f1364-workspace-tab-task in a new worktree from lead-batch20-1223, with its own node_modules (npm ci), never linked to another tree's; brief and registration committed alone first, reading list under 194023 bytes; earlier Studio performance ADRs (F-992 and what it names) read first; no edit of an existing test, golden or mutation patch; proposal JSON; hand-back with tip and what is not proven. The machine runs nine other agents, so local times are noisy: measure in turns and say so, and use hosted runs on your own gate branch for the verdict (delete it afterwards; push nothing else). At most 2 build jobs locally.
