# Brief: F-1212 (lead, 2026-12-24)

Branch: f1212-shard-machine-scaling
Items: F-1212
ADR: 1459
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 160080

The lead gave this work as a message, not as a file; the agent filed it here. The lead's words stand under "Task". The reading list is the agent's, in the form of [the briefs](README.md).

## Goal

/goal A shard on downloaded test binaries records a measure of its machine's speed that costs it at most a minute and orders real machines rightly, and `gate_test.py --order-dir` scales by it when every folder of the order run has it.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1140-f1190-registration-the-gates-build-measured-and-built-once-for-all-shards.md 40964
- docs/adr/1156-f1201-registration-the-split-from-times-scaled-by-build-time.md 26906
- .github/workflows/gate.yml 23330
- scripts/gate_test.py 46119
- scripts/test_gate_order_dir_f1201.py 8420

## Task

> Next item, again scripts only: F-1212, ADR 1459: "Gate shard split: per-machine scaling for shards that run downloaded test binaries"; acceptance in docs/roadmap.json. Read ADR 1140, 1156 and those they rest on. The measure of a machine's speed must cost a shard little (register the limit, at most about a minute) and be shown to order real machines rightly: artifacts of finished gates (for example run 51458735494, four windows shards) may be read, not changed. F-1201's tests are not edited, .github/workflows only if the measure cannot be recorded without it; then the change is additive and a gate without --order-dir behaves as before. New branch f1212-shard-machine-scaling in a new worktree from lead-batch20-1223. Rules as before: registration alone first, reading list limit, at least two mutations, all mutation patches checked, proposal JSON, hand-back with tip and what is not proven. One hosted gate of your own with -f only, small, is allowed to show that the measure is recorded; delete the branch afterwards. No local cargo builds.
