# Brief: F-1117 (lead, 2026-12-21)

Branch: f1117-region-roles
Items: F-1117
ADR: 1276
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-21
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal inspect_mesh and validate_case give every region of a case's mesh its role per physics, derived from the attached features by one function, equal to the expected role on every seeded case; two roles in one physics are an error with both paths; nothing is written and defaults keep their bits.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1117 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1117-region-roles`, scratch folder
  `E:/projects/cfd/w49i-work/f1117-region-roles-scratch`.
- Registration ADR 1276 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at a local main, not yet pushed (its hosted gate is running), that already holds, besides main: F-1157, F-1079, F-1080, F-1114, F-1011, F-1061, F-1050, F-1209, F-1071, F-1224, F-1070, F-1111, F-533, F-842, F-1076 and F-1072. Read their ADRs (1250 to 1272) where they touch your files. MCP tests need `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` first. A case file that is refused on purpose must not be named .toml under crates/*/tests. F-1076 (ADRs 1261 and 1272) added setup_graph to the reply of validate_case and holds its pages under 36,000 bytes with 35,999 measured: put the roles where they cannot push a page over, and rerun its tests. The exclusion, rigid-set and load-only keys belong to items that may not be on main yet: check, build the roles of the keys that exist, and name the missing ones as held with their items instead of adding keys. Derive the roles from the feature registry's attachments. F-1075 is worked on at the same time in feature_catalogue.rs.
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
- Roadmap proposal `docs/roadmap/proposals/1276-F-1117.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1117-region-roles` only, `gh workflow run gate.yml --ref gate/f1117-region-roles -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
