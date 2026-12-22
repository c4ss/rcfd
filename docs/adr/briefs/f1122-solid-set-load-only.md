# Brief: F-1122 (lead, 2026-12-21)

Branch: f1122-solid-set-load-only
Items: F-1122
ADR: 1282
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-21
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal A solid case can make an element set load-only: no stiffness, mass lumped onto the shared nodes, surface loads mapped conservatively; a bar with a load-only tip block gives the closed-form static tip load and first frequency within registered limits, a region without a deformable neighbour is refused, and defaults keep their bits.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1122 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1122-solid-set-load-only`, scratch folder
  `E:/projects/cfd/w49i-work/f1122-solid-set-load-only-scratch`.
- Registration ADR 1282 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at a local main, not yet pushed (hosted gates running), that already holds, besides main: F-1157, F-1079, F-1080, F-1114, F-1011, F-1061, F-1050, F-1209, F-1071, F-1224, F-1070, F-1111, F-533, F-842, F-1076, F-1072 and F-1117. Read their ADRs (1250 to 1276) where they touch your files. MCP tests need `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` first. A case file that is refused on purpose must not be named .toml under crates/*/tests. Existing tests pin the digests of the solid schemas (s1_schemas_gain_only_the_new_keys in solid_case_nl_transient_f1142.rs, and the tests of F-533 and F-842 name others): find out before the design whether your key can be a schema row; if not, read it beside the schema as fatigue.fields (ADR 1271) and nonlinear.indefinite_retry (ADR 1270) are, document it, and say so. Other agents work at the same time on F-565, F-1120, F-1121 and F-1122 in crates/rcfd-api/src/solid_case.rs: put your code in a module of its own under solid_case/ and keep the hunks in shared lines small. F-1117 (ADR 1276) derives the region roles from one table, ROLE_FEATURES in crates/rcfd-api/src/validate_case/participation.rs, over the feature registry: enter your key in the registry and add its row there, so that the role appears in validate_case and inspect_mesh; its test E1 has a stand-in for the missing keys. If the registry entry breaks an existing test, do not edit the test: report that part as held. Role name: load_only. The semantics are those of open question 8 of ADR 0942; if that question has no recorded answer, take its recommended option and record it.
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
- Roadmap proposal `docs/roadmap/proposals/1282-F-1122.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1122-solid-set-load-only` only, `gh workflow run gate.yml --ref gate/f1122-solid-set-load-only -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
