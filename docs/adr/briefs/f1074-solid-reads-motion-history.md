# Brief: F-1074 (lead, 2026-12-22)

Branch: f1074-solid-reads-motion-history
Items: F-1074
ADR: 1300
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal [transient.speed_history] of a solid case may name the motion history of a flow run (a project run and a motion name, or a path); the history used equals the file to round-off at its own times, a differing axis or origin is refused as CP007, a missing run or motion is refused naming the valid ones, and the solid result equals the one from the written-out table bit for bit.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1074 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1074-solid-reads-motion-history`, scratch folder
  `E:/projects/cfd/w49i-work/f1074-solid-reads-motion-history-scratch`.
- Registration ADR 1300 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at the lead's seventh batch, not yet on main; it holds F-1211 (`prestress`, ADR 1296) and the motion history F-1072 writes, results/motions/<name>.csv (ADRs 1260 and 1269: read the columns and units there). `[transient.speed_history]` is read beside the schema in `solid_case/speed_history.rs`; keep the new keys there and hold their schema rows with the others. The reference is a project run and a motion name, or a path: resolve runs as the workspace does (find its function; the solid case in rcfd-api has no project, so decide where the run is resolved and what `rcfd solid` outside a project does), and confine paths to the case's project as other case paths are. Decide by name: a run still going or stopped by an error, a history longer or shorter than the transient, a restart that appended to it, a non-increasing time, angle against speed (integrate or not), units rad/s, and a prescribed as well as a solved motion. The history's acceleration column is not used unless you say why; the slope of the table is what F-1073 uses. CP007 has its code and wording in ADR 0941; validate_case must give it at the key without running anything. A frozen copy or a digest of the read history goes into the report, so that a result can be traced to its input. Digests in tests leave out paths and process ids. 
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
- Roadmap proposal `docs/roadmap/proposals/1300-F-1074.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1074-solid-reads-motion-history` only, `gh workflow run gate.yml --ref gate/f1074-solid-reads-motion-history -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
