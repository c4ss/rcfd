# Brief: F-1367 (lead, 2026-12-24)

Branch: f1367-studio-says-diverged
Items: F-1367
ADR: 1451
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 0; 74804

The lead gave this work in a message; the agent filed it here word for word, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

Where the Studio shows the end of a run, it says that the run diverged and gives the guard's message.

## Reading list

- AGENTS.md 1698
- PRODUCT.md 6390
- DESIGN.md 22639
- docs/ui-restart-plan.md 14860
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1436-f1357-registration-the-service-reports-a-diverged-run-as-diverged.md 11898

## Task

F-1357 is taken in as done and merging into batch 20; keeping the state word `failed` is right. Next item: your follow-up studio-says-diverged, now F-1367, ADR 1451: the Studio shows that a run diverged and the guard's message, wherever it shows the end of a run (acceptance in docs/roadmap/proposals/1436-F-1357.json; every other limit registered before the run). Words short and plain, in the Studio's present style and components (read PRODUCT.md, DESIGN.md and docs/ui-restart-plan.md as far as the parts you touch). New branch f1367-studio-says-diverged in a new worktree from your 942a99abf merged with lead-batch20-1223, with its own node_modules (npm ci), never linked to another tree's. Same rules: brief and registration committed alone first, reading list under 194023 bytes; no edit of an existing test, golden or mutation patch (additive inventory rows allowed); a run that ends well looks the same as before; mutations; every *.mutation.patch checked at the end; a real diverged run opened in the packaged app as one of the rows, with a screenshot in your scratch folder; proposal JSON; hand-back with tip and what is not proven. F-1364 (a70805d4) works on the plots' drawing (linePlot.ts) at the same time: keep out of that file, or say so if you cannot. At most 2 build jobs and 2 test threads. No push.

The acceptance of the proposal: Every limit not stated here is registered in the ADR before the run. The run status of a session has error and, for a diverged run, diverged: true (ADR 1436); the Studio's plots say only that the session has failed. The sentence beside the pictogram says that the run diverged and gives the message of the engine; a run that ended well keeps its words. Existing tests are not changed. At least one mutation.
