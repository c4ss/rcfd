# Brief: F-1370 (lead, 2026-12-24)

Branch: f1370-run-control-answer
Items: F-1370
ADR: 1460
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 1; 0; 140397

The lead gave this work in a message; the agent filed it here, word for word but for the lead's remarks on another item, because no brief file was issued. The lead gave no size: it is the agent's, and its last value is the sum of the reading list.

## Goal

/goal F-1370, ADR 1460: "The engine answers the run controls well below the 20 ms limit".

Seen again and again on hosted ubuntu, each time one of the actions of apps/studio-web/tests/e2e/run-control.spec.ts (lines 268, 277, 372): "engine answer to the renderer, ms" 20.04 in run 51486113861 (project.queue_case), 23.2 in 51219082517, limit P2_MS = 20. Not the cure: any edit of that spec or its limits, retries, skipping.

Acceptance, every other limit registered before the run: the time of each run-control action is measured in its parts (renderer to main, main to engine, the engine's own work such as writing and syncing files, the way back) on hosted ubuntu; the largest part is reduced so that the median and the 95th percentile of the slowest action fall to a registered share of the base's on the same machine, base and branch in turns; the spec passes unedited in at least 6 hosted ubuntu jobs, processor models recorded; nothing is made unsafe: what is written to disk before the answer today (queue file, cancel, locks) is still written and as durable before the answer, unless the ADR shows that it need not be, and then you stop and name it as a question. If it is only the machine's noise (one slow file sync, one scheduler gap), show that by the measurement and stop there.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1244-f1239-registration-studio-flaky-tests.md 13869 (lines 280 to 460 only)
- docs/adr/1373-f992-registration-playwright-traces-on-failure.md 16657
- apps/studio-web/tests/e2e/run-control.spec.ts 28863
- apps/studio-web/src/main/project/bridge.ts 13341
- apps/studio-web/src/main/project/control.ts 19168
- apps/studio-web/src/preload/index.cts 15178 (lines 1 to 372 only)
- apps/studio-web/scripts/measure-input-defer.mjs 15051
- apps/studio-web/src/main/index.ts 2231 (lines 330 to 395 only)

## Task

New branch f1370-run-control-answer in a new worktree from lead-batch20-1223, own node_modules. Rules as before (docs/process/agent-rules.md, current version); gate branches of your own, deleted afterwards; no other push. At most 2 build jobs locally. Hand-back with tip and what is not proven.
