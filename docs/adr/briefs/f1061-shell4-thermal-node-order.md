# Brief: F-1061 (lead, 2026-12-21)

Branch: f1061-shell4-thermal-node-order
Items: F-1061
ADR: 1264
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-21
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal The free Shell4 strip of ADR 0937 under a non-uniform temperature gives the same displacement when every facet is shifted cyclically, within a limit from a rounding analysis, or the term that depends on the order is named and corrected by an opt-in.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1061 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1061-shell4-thermal-node-order`, scratch folder
  `E:/projects/cfd/w49i-work/f1061-shell4-thermal-node-order-scratch`.
- Registration ADR 1264 first and alone, naming every check and limit before any run, each limit with its source.
- The diagnosis is in ADR 0937. This is rcfd-fem work: read F-525's gap in docs/roadmap.json first, whose known miss (a rounding rigid in-plane rotation of 2.1e-10 at the clamped node) may bound the limit you can register. Two outcomes are allowed by the acceptance: the limit met, or the node-order-dependent term named with its correction as an opt-in. F-1011 changes the solid case output at the same time: do not touch `crates/rcfd-api/src/solid_case.rs`.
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
- Roadmap proposal `docs/roadmap/proposals/1264-F-1061.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1061-shell4-thermal-node-order` only, `gh workflow run gate.yml --ref gate/f1061-shell4-thermal-node-order -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
