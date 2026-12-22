# Brief: F-1246 (lead, 2026-12-22)

Branch: f1246-moving-wall-stress
Items: F-1246
ADR: 1305
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal F-1246's acceptance in docs/roadmap.json is met in one unamended registered run: behind an opt-in the wall force takes the tangential part of the transposed velocity gradient from the wall's own velocity, both parts of the torque of the rotating cylinder meet the discrete closed form within the stated limits, and without the option every result keeps its bits.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1246 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1246-moving-wall-stress`, scratch folder
  `E:/projects/cfd/w49i-work/f1246-moving-wall-stress-scratch`.
- Registration ADR 1305 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at the lead's eighth batch (it holds main of 2026-12-22 and F-1211, F-1247, F-1248, F-1252, F-1118, F-1250, not all on main yet). Read ADR 1265 first (F-1050: the discrete closed forms of the rotating and the transversely moving cylinder, their meshes and limits), then how the wall force is evaluated (the transposed-gradient part and its owner-cell gradient). The option belongs to the evaluation of the force and changes no flow solution; say which consumers of the wall force take it (forces and torque report, solved motions, surface loads of a coupling, .vtu wall stress) and which do not. The curvature term of the tangential velocity of a wall moving along itself is what the owner gradient gets wrong; derive it for a rotating cylinder before you code, and check that a flat wall and a wall at rest are unchanged. No case key without need: library option first; report the key as a follow-up. 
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
- Roadmap proposal `docs/roadmap/proposals/1305-F-1246.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1246-moving-wall-stress` only, `gh workflow run gate.yml --ref gate/f1246-moving-wall-stress -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
