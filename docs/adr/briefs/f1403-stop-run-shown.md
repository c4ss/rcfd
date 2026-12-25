# Brief: F-1403 (lead, 2026-12-24)

Branch: f1403-stop-run-shown
Items: F-1403
ADR: 1515
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 1; 0; 141513

The lead gave this work in a message; the agent filed it here because no brief file was issued. The lead gave no size: it is the agent's, and its last value is the sum of the reading list.

## Goal

/goal F-1403, ADR 1515: why project.stop_run takes about twice as long as the other five actions until it is shown, limit 50 ms kept, no existing test edited. Until then a failure of run-control.spec.ts at that line with a value just above 50 is the known tail, not a reason to repeat a job until it is green: name it each time.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1475-f1382-registration-graphics-lock.md 35404
- apps/studio-web/tests/e2e/run-control.spec.ts 28863
- apps/studio-web/src/renderer/runs/RunControls.tsx 20217
- apps/studio-web/src/renderer/runs/RunsView.tsx 23520
- apps/studio-web/src/main/project/control.ts 19168

## Task

Rules as before (docs/process/agent-rules.md, current version), with the change of 2026-12-24: no test on the maintainer's machine, tests run hosted and in a draft pull request based on f1402-linux-crash-noticed.
