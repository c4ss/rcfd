# Brief: F-1385 (lead, 2026-12-24)

Branch: f1385-close-question
Items: F-1385
ADR: 1485
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 1; 0; 153425

The lead gave this work in a message; the agent filed it here because no brief file was issued. The lead gave no size: it is the agent's, and its last value is the sum of the reading list.

## Goal

/goal F-1385, ADR 1485: a page busy for more than 3 s when its window is closed goes without the question about unsaved changes (since F-837): ask by the system's own dialog, also for a stopped page with a case open; unsaved work must never be lost silently, and a test must show it for a slow page, a stopped page and a page that answers just as the dialog opens. It comes first because it can lose a person's work.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1475-f1382-registration-graphics-lock.md 31636
- apps/studio-web/src/main/index.ts 35788
- apps/studio-web/src/main/case/editor.ts 30916
- apps/studio-web/src/renderer/case/closeGuard.tsx 15222
- apps/studio-web/src/shared/ipc.ts 4887
- apps/studio-web/tests/e2e/close-guard.spec.ts 13229
- apps/studio-web/tests/e2e/close-held-f1382.spec.ts 5708

## Task

Rules as before (docs/process/agent-rules.md, current version): a separate branch from lead-batch20-1223 after F-1382's merge, no push to main, at most 2 test workers locally, gate branches of the agent's own, deleted afterwards. In the same branch the wording of F-1382 (ADR 1475 and docs/roadmap/proposals/1475-F-1382.json) becomes partial, with both misses named.
