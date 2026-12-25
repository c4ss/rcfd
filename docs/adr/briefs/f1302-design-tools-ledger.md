# Brief: F-1302 (the lead's message of 2026-12-23)

The lead gave this work by message; the agent filed it here word for word before the registration. The lead gave no size: the fifth value is
the sum of the reading list, which the agent wrote; the others are open.

Branch: f1302-design-tools-ledger
Items: F-1302
ADR: 1376
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): not given; not given; not given; not given; 173461

## Goal

/goal Meet it. Order: brief filed with my words, registration alone before code, code, tests with negative controls, mutation patches. The two goldens are the maintainer's: do not edit them in the branch; put the exact entries into a patch in your scratch folder, as F-1124 did, and prove it in a copy later. No build until my word. No push.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1371-f1292-registration-the-design-loop-varies-a-build-parameter.md 22031
- crates/rcfd-api/src/design/study_ledger.rs 11858
- crates/rcfd-api/src/design/ledger.rs 62028
- crates/rcfd-api/src/design/store.rs 15491
- crates/rcfd-api/src/design/study.rs 46014

## The message

> F-1292 at f4f2809d4 is accepted as done and in batch 16. Next, write only: F-1302 with your acceptance, ADR 1376, branch and worktree f1302-design-tools-ledger off lead-batch16-1223 (ee62a9bc5).
> /goal Meet it. Order: brief filed with my words, registration alone before code, code, tests with negative controls, mutation patches. The two goldens are the maintainer's: do not edit them in the branch; put the exact entries into a patch in your scratch folder, as F-1124 did, and prove it in a copy later. No build until my word. No push.

## The acceptance

From `docs/roadmap/proposals/1371-F-1292.json`, the follow-up `design-tools-ledger`:

> Every limit not stated here is registered in the ADR before the run. design_run_study, design_evaluate and design_record take one optional argument that names a design ledger file and gives the unit of every parameter and of every metric that is an objective, a constraint or recorded; a missing unit, or a path outside the sandbox, is refused by name before anything is evaluated or written. With the argument, every (record, condition) pair of the study's store has exactly one entry in the ledger, also for records stored before the argument was given and after a repeated call, and each entry equals the one that the library's LedgerSink writes for the same study, but for the time stamp, with geometry_hash and settings.mesh for a study with a build parameter, whose mesh can be built again from the entry alone. Without the argument the three tools give the same results, study.json, evaluations.jsonl, entries of runs and journal lines, byte for byte, as before. The goldens that change are crates/rcfd-mcp/tests/golden/tools_list_default.json and crates/rcfd-mcp/tests/golden/tools_list_project_f270.json, only in the input schema and description of these three tools; the exact text of each edit, and of any other pinned list found to change, is given to the maintainer before it is made.
