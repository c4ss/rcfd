# Brief: F-1074 and the held schema rows (lead, 2026-12-22)

Branch: f1307-solid-keys-in-schema
Items: F-1074 and the held schema rows
ADR: 1307
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal Every solid key named by the maintainer is in the schema with its registry entry, no named key is read beside it any more, every solid case that loaded before gives equal settings, hash and results, refusals sit at their keys, only the listed tests and digests are edited, and F-1074 gets its verdict.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1074 and the held schema rows in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1307-solid-keys-in-schema`, scratch folder
  `E:/projects/cfd/w49i-work/f1307-solid-keys-in-schema-scratch`.
- Registration ADR 1307 first and alone, naming every check and limit before any run, each limit with its source.
- This is decision 14 of the maintainer's answers of 2026-12-22 and number 1 of the second list of that day; use both no further than their text. Decision 14: one merge moves all solid keys read beside the schema into the schema with registry entries, re-records the schema digests and edits the listed tests. Keys: fatigue.fields, nonlinear.indefinite_retry, rotating.campbell, mesh.prisms, transient.speed_history with prestress, the random_vibration keys, mesh.excluded_sets, rigid_sets.*.element_set, load_only, shell_sections, constraints.<name>.rotations, and the ply keys: strengths, ply_stresses, criteria, vtu_plies, loads.*.torque_free. Second list, 1: also run, motion, file and flow_case of [transient.speed_history] (your F-1074). Tests that may be edited, only where the move makes it necessary: feature_registry_f1108.rs, list_features_f1114.rs, list_features_f1026.rs, the f1109, f1110, f1111, f1112, f1113, f1140 and f1230 tests, participation.rs:368, solid_case_nl_transient_f1142.rs s1, the s0 check of f973, the a1 check of f1028, the g1 check of f1080. The schema digests are R0_SCHEMAS (f1142) and S0_SCHEMA (solid_case_elastic_bbar_f1010.rs) and what these tests hold. A test not in this list that breaks is reported, not edited. Find the complete list of keys read beside the schema yourself first (every place where solid_case takes a key out of the table before the schema sees it) and register it: a key found that is not named above is left where it is and reported. What must hold: every solid case that loaded before loads with equal settings, materialised text, hash and results (all shipped cases, the docs examples and the cases of the existing tests); a wrong type, unknown key or value outside its range is refused at its path, with today's text where a test names it; the Studio inventory gets the additive rows (`npm run capabilities`, RCFD_BIN pinned to your own build), and docs/solid-case-file.md has no key described as outside the schema. F-1074's status is part of your verdict: its only open part is this. 
- If a registered key, reply field or design choice would break an existing test, stop at that step, build and check
  everything else, and report the test, the line and the options. Additive rows of apps/studio-web/capabilities/inventory.json
  and appended enum values are allowed (the maintainer's standing answer of 2026-12-17): regenerate with
  `npm run capabilities` and RCFD_BIN pinned to your own build. Additive schema golden rows are reported as "additive golden edit".
- Never edit an existing test, golden or hash table beyond what this brief names; never re-record `baseline_hashes`;
  defaults keep their bits. An edit this brief does name is its own commit and is listed in the report.
- About ten agents share the machine: release profile, `CARGO_BUILD_JOBS=2`, one cargo command at a time, CARGO_TARGET_DIR
  under your scratch folder. Before a build check the free memory
  (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1MB"`, in GB): below 8 GB wait and
  look again. A command of more than two minutes runs in the background. Never `taskkill` cargo; stop only what you started.
- `rustfmt --check` on the tracked .rs files of each crate you touched (`cargo fmt -p` can fail here with os error 206), clippy of those
  crates with `-D warnings`, `git apply --check` on every tracked `*.mutation.patch`, `python scripts/process_report.py --check`.
- Roadmap proposal `docs/roadmap/proposals/1307-F-1074 and the held schema rows.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1307-solid-keys-in-schema` only, `gh workflow run gate.yml --ref gate/f1307-solid-keys-in-schema -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
