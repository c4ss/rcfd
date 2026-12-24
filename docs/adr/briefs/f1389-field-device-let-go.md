# Brief: F-1389 (lead, 2026-12-24)

Branch: f1389-field-device-let-go
Items: F-1389
ADR: 1495
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 1; 0; 171631

The lead gave this work in a message; the agent filed it here because no brief file was issued. The lead gave no size: it is the agent's, and its last value is the sum of the reading list.

## Goal

/goal F-1389, ADR 1495: the field view's device that stays in memory after a workspace is left. What keeps the field view's device after its workspace has been left is named; after ten changes between the workspace and another page and a collection of garbage at most one device of a field view is left; no picture changes; every limit not stated here is registered in the ADR before the run.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1475-f1382-registration-graphics-lock.md 35404
- apps/studio-web/src/renderer/ui/keepQueue.ts 2360
- apps/studio-web/src/renderer/field/FieldCanvas.tsx 42481
- apps/studio-web/src/renderer/field/FieldViewport.tsx 60238
- apps/studio-web/tests/e2e/graphics-lock-f1382.spec.ts 16807

## Task

Rules as before (docs/process/agent-rules.md, current version), with the change of 2026-12-24: no test on the maintainer's machine, tests run hosted and in a draft pull request based on f1403-stop-run-shown.
