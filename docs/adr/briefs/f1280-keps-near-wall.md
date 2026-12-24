# Brief: F-1280 (lead, 2026-12-24)

Branch: f1280-keps-near-wall
Items: F-1280
ADR: 1481
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 178811

The lead gave this work as a message, not as a file; the agent filed it here. The lead's words stand under "Task". The reading list is the agent's, in the form of [the briefs](README.md).

## Goal

/goal Every near-wall treatment of the k-epsilon family meets the flat-plate clauses of F-1280, or its miss stands on record with its cause; non-equilibrium wall functions exist as an opt-in.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/0015-turbulence-finishing.md 37720
- crates/rcfd-turb/src/wall.rs 29228
- crates/rcfd-turb/src/kepsilon.rs 36468
- crates/rcfd-turb/src/model.rs 39401
- crates/rcfd-api/src/wall_opts.rs 6241
- crates/rcfd-turb/tests/near_wall_catalogue.rs 6030
- crates/rcfd-turb/tests/common/plate.rs 9382

## Task

> F-1280, ADR 1481: "Near-wall treatments of the k-epsilon family: each treatment meets the flat-plate clauses, and ..."; read the whole entry, notes and dependencies in docs/roadmap.json (say which open points of partial dependencies touch you) and any earlier work (git log --all --grep F-1280). Neighbours at work now: F-1217 (Wilcox k-omega in the case tree, branch f1217-wilcox-case-key) and F-1221 (SA flat plate, branch f1221-sa-flat-plate, whose mesh study you may reuse); do not change their files. Rules: brief and registration committed alone first, every limit registered before its run, reading list under 194023 bytes; clean-room, open references cited, no numbers from memory; new behaviour opt-in, defaults keep their bits; no edit of an existing test, golden or mutation patch (additive inventory rows allowed); all *.mutation.patch checked with --check at the end; at least two mutations; a miss stays on record with its limit; "no failure that the base does not have"; proposal JSON; hand-back with tip, what is not proven and questions with a recommendation. New branch f1280-keps-near-wall in a new worktree from lead-batch20-1223 (if the name exists, add -2), own CARGO_TARGET_DIR, at most 2 build jobs and 2 test threads, one cargo command at a time; long runs on a hosted gate branch of your own, at most 2 jobs at a time, deleted afterwards. No other push.
