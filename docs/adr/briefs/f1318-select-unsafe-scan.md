# Brief: F-1318 (lead, 2026-12-23)

Branch: f1318-select-unsafe-scan
Items: F-1318
ADR: 1442
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 129283

## Goal

/goal A changed src/ file selects the scan of every crate's Rust files for unsafe code, and no commit selects less than before.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1322-f1235-f1236-registration-mutation-patches-and-test-files-select-what-they-reach.md 29383
- scripts/select_tests.py 28357
- scripts/select_tests_replay.py 13044
- scripts/test_select_tests.py 17324
- scripts/test_select_tests_f1219.py 11434
- scripts/test_select_tests_f1235.py 7589
- crates/rcfd-gpu/tests/policy.rs 6113

The acceptance is F-1318's in `docs/roadmap.json`. The base is lead-batch20-1223 at dd20a0ecb.

## Task, in the lead's words

> Next item, a light one: F-1318, ADR 1442 (acceptance in docs/roadmap.json of lead-batch20-1223: a changed src/ file selects the scan of every crate's Rust files for unsafe code). New branch f1318-select-unsafe-scan in a new worktree from lead-batch20-1223. Same rules: brief and registration committed alone first, reading list under 194023 bytes; no edit of an existing test, golden or mutation patch (scripts/test_*.py and their patches on origin/main count too; if one has to move, name file, line, old and new text and stop there); mutations; proposal JSON; hand-back with tip, the cost in selected tests per change, and what is not proven. At most 2 build jobs and 2 test threads. No push.

## Standing limits

No edit of an existing test, golden or hash table; no re-recording of `baseline_hashes`; defaults keep their bits; no push,
no merge into main, no commit trailers.
