# Brief: F-1075 (lead, 2026-12-21)

Branch: f1075-list-motions-connectors
Items: F-1075
ADR: 1275
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-21
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal list_features returns the motion kinds and DOFs, every connector type with its parameters, and every technique with the motion kinds it takes, the regions it needs, its validation status and its item, checked against the schema by a test that fails on a wrong path or enumeration; nothing is written.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1075 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1075-list-motions-connectors`, scratch folder
  `E:/projects/cfd/w49i-work/f1075-list-motions-connectors-scratch`.
- Registration ADR 1275 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at a local main, not yet pushed (its hosted gate is running), that already holds, besides main: F-1157, F-1079, F-1080, F-1114, F-1011, F-1061, F-1050, F-1209, F-1071, F-1224, F-1070, F-1111, F-533, F-842, F-1076 and F-1072. Read their ADRs (1250 to 1272) where they touch your files. MCP tests need `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` first. A case file that is refused on purpose must not be named .toml under crates/*/tests. The three techniques now exist: mesh.sliding.motion (F-1069), dynamic_mesh.region_motion with solved translations (F-1070) and sources.<n>.motion with laboratory_walls (F-1071); a rotating frame and the sliding pair refuse a translation. list_features returns every registry feature since F-1114, and its check L6 holds a page under 36,000 bytes: after F-1111 it measured 35,852, so measure the page in the design, before the code, and page or filter the new part rather than move the limit. Take facts from the schema and the registry, never a second list by hand. F-1117 is worked on at the same time in validate_case and inspect_mesh.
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
- Roadmap proposal `docs/roadmap/proposals/1275-F-1075.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1075-list-motions-connectors` only, `gh workflow run gate.yml --ref gate/f1075-list-motions-connectors -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
