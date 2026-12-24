# Brief: F-1402 (lead, 2026-12-24)

Branch: f1402-linux-crash-noticed
Items: F-1402
ADR: 1514
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 1; 0; 129293

The lead gave this work in a message; the agent filed it here because no brief file was issued. The lead gave no size: it is the agent's, and its last value is the sum of the reading list.

## Goal

/goal F-1402, ADR 1514: "On Linux a renderer that is dumping core is noticed: the Studio says so instead of showing a stopped window". Weigh ending the process against telling the person from the outside (the main process knows that the page does not answer) without losing the core dump; if ending it is needed, say after what time and why; a renderer that is only busy must never be ended, and unsaved work is treated as in F-1385.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1475-f1382-registration-graphics-lock.md 35404
- docs/adr/1485-f1385-registration-close-question.md 12241
- apps/studio-web/src/main/index.ts 37555
- apps/studio-web/src/main/closeQuestion.ts 9613
- apps/studio-web/tests/e2e/close-question-f1385.spec.ts 20139

## Task

Rules as before (docs/process/agent-rules.md, current version), with the change of 2026-12-24: no test on the maintainer's machine, tests run hosted and in a draft pull request based on f1385-close-question.
