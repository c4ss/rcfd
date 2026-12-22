# Brief: F-1050 (lead, 2026-12-21)

Branch: f1050-energy-method-mode-shape
Items: F-1050
ADR: 1265
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-21
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal A wall patch moves in a mode shape given per wall point, and the oscillating cylinder in translation and rotation gives the closed-form added mass and damping within registered limits at two Stokes numbers, with the superposition, amplitude and complex-shape checks.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1050 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1050-energy-method-mode-shape`, scratch folder
  `E:/projects/cfd/w49i-work/f1050-energy-method-mode-shape-scratch`.
- Registration ADR 1265 first and alone, naming every check and limit before any run, each limit with its source.
- F-421 (ADR 0446), F-444, F-530 (ADR 0451) and F-531 (ADR 0455), its dependencies, are partial: read their gaps first. The default time step is known to diverge without the consistent correctors, so fix the solver keys and their reason in the registration, before any run. The tests of sa_aerodamp pass unedited. F-1070 changes the dynamic-mesh case path at the same time: work in the library entry and leave its files alone.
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
- Roadmap proposal `docs/roadmap/proposals/1265-F-1050.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1050-energy-method-mode-shape` only, `gh workflow run gate.yml --ref gate/f1050-energy-method-mode-shape -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
