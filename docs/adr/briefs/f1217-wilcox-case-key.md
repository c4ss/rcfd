# Brief: F-1217 (lead, 2026-12-24)

Branch: f1217-wilcox-case-key
Items: F-1217
ADR: 1478
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 1; 155655

Written down by the agent from the lead's message of 2026-12-24, which is the order.

## Goal

/goal The case tree accepts turbulence.model = "k_omega_wilcox" with turbulence.low_re (default false) and turbulence.omega_initial, a case without them keeps its bytes, and the wall-resolved Re_tau = 395 channel is compared with the Moser-Kim-Mansour DNS with low_re on and off against limits registered before the run.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1126-f043-registration-wilcox-k-omega-low-re-toggle.md 39106
- crates/rcfd-turb/src/komega_wilcox.rs 19808
- crates/rcfd-turb/tests/channel_sst.rs 5531
- crates/rcfd-turb/tests/f043_wilcox_low_re.rs 11738
- crates/rcfd-api/src/turb.rs 60455

## Task

> New item for you: F-1217, ADR 1478: "Wilcox k-omega and its low_re toggle in the case tree, checked on the Re_tau 395 channel". Read the whole entry, notes and dependencies in docs/roadmap.json (say which open points of partial dependencies touch you) and any earlier work (git log --all --grep F-1217). Rules: brief and registration committed alone first, every limit registered before its run, reading list under 194023 bytes; clean-room, open references cited, no numbers from memory; new keys opt-in, defaults keep their bits; no edit of an existing test, golden or mutation patch (additive inventory rows and appended enum values are allowed); all *.mutation.patch checked with --check at the end; at least two mutations; a miss stays on record with its limit; "no failure that the base does not have" for existing tests; proposal JSON; hand-back with tip and what is not proven, questions with a recommendation. New branch f1217-wilcox-case-key in a new worktree from lead-batch20-1223 (if the name exists, add -2), own CARGO_TARGET_DIR. At most 1 build job and 2 test threads locally, one cargo command at a time; heavy runs on a hosted gate branch of your own, at most 2 jobs at a time, deleted afterwards. No other push. While you only wait for a background run, no report is needed.
