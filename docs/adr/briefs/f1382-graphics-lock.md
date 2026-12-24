# Brief: F-1382 (lead, 2026-12-24)

Branch: f1382-graphics-lock
Items: F-1382
ADR: 1475
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 1; 0; 138252

The lead gave this work in two messages; the agent filed them here, word for word but for the lead's remarks on other items, because no brief file was issued. The lead gave no size: it is the agent's, and its last value is the sum of the reading list.

## Goal

/goal F-1382, ADR 1475: "The Studio's page does not stop for ever in the graphics lock while field views are replaced".

Acceptance, every other limit registered before the run: the order of calls that leads to the stop is found and forced by a test or a hosted repeat that hangs at a known rate on the base; with the repair, canvas-f977 on hosted ubuntu, the same machines and load as run 51519485643, has 0 hangs in at least 720 runs (at the base's rate of 5 percent or more that is far from chance; say the bound it proves); no field view loses its picture or draws later than before by more than a registered amount; no existing test edited.

Ways to look at, your choice: one view's renderer finished or serialised before the next is made or dropped, no dispose while its device is being made, one shared device for all views, fewer views made again on each state. If the fault is wholly in Electron, look whether a newer patch release of the same major has it repaired (a change of the Electron version is a dependency change: propose it, do not make it) and give the way round it. Say what a person with a real GPU could meet: a local run on Windows with many repeats is welcome if it does not take the user's screen or slow the machine. Should the page still stop, the main process should be able to close the window and end within a few seconds instead of hanging; include that if it is small, otherwise propose it as a follow-up.

The second message: the repeat of the failed studio-web job of CI run 51514536766 stopped again, in canvas-f978.spec.ts:227 E2 (step 9). Two of two full CI jobs on 6b84307c2 stopped in a canvas spec; the CI on 0f0881cba before F-1370 did not in two. Please count canvas-f978 beside canvas-f977 in the repeats, on the base and after the repair.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1460-f1370-registration-run-control-answer.md 29472
- apps/studio-web/src/renderer/field/FieldCanvas.tsx 42394
- apps/studio-web/src/renderer/plots/linePlot.ts 21027
- apps/studio-web/src/renderer/ui/onDemand.ts 2984
- apps/studio-web/tests/e2e/canvas-f977.spec.ts 12328
- apps/studio-web/tests/e2e/canvas-f978.spec.ts 14008

## Task

Same rules as before (docs/process/agent-rules.md, current version); new branch f1382-graphics-lock in a new worktree from f1370-hang merged with lead-batch20-1223, own node_modules; gate branches of the agent's own, deleted afterwards; no other push. At most 2 test workers locally. Hand-back with tip and what is not proven.
