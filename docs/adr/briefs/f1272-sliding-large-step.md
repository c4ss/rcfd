# Brief: F-1272 and F-1273 (lead, 2026-12-22)

Branch: f1272-sliding-large-step
Items: F-1272 and F-1273
ADR: 1315
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal The divergence of the sliding order case at steps of 8 q720 has an isolated cause and is removed or warned of by name above a limit checked from both sides (F-1272); and the pressure-lag check follows a growing eddy viscosity on every moving mesh with bit-identical fields and at most 5 percent cost (F-1273).

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1272 and F-1273 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1272-sliding-large-step`, scratch folder
  `E:/projects/cfd/w49i-work/f1272-sliding-large-step-scratch`.
- Registration ADR 1315 first and alone, naming every check and limit before any run, each limit with its source.
- Two items on one branch, each with its own ADR and proposal; neither is in this branch's `docs/roadmap.json` yet, the lead enters them under these numbers. Your branch starts at your F-1269 (d75c895ed). First F-1272 with ADR 1315: The divergence of the sliding order case at steps of 8 q720. Acceptance: Every limit not stated here is registered in the ADR before the run. The divergence noted in ADR 1286 (order case, 2 rad/s, steps of 8 q720 and more, nu_eff about 0.012, below the limit of ADR 1311) is reproduced and its cause isolated by switching one part of the step at a time, with a fixed mesh as control. Either it is removed, behind an opt-in if default bits would change, or the run is warned of by name above a limit checked from both sides. Isolate the cause on a scratch copy before the registration; say whether the shipped sliding cases and a rotor at a fan's Courant numbers lie near it. Then F-1273 with ADR 1316: The pressure-lag check follows a growing eddy viscosity and covers every moving mesh. Acceptance: Every limit not stated here is registered in the ADR before the run. A run with one pressure corrector whose eddy viscosity carries the ADR 0073 estimate past 1 after its first step is warned of by name before the velocity error has grown by a factor of 1000, on a mesh at rest, a [mesh.sliding], a [dynamic_mesh] and a [mesh.overset] run. A run whose estimate stays below 1 gets no warning, fields are bit-identical with warn and off, and the estimates cost at most 5 percent of the run time of a 1000-step case. The check is on by default (warn): the new warnings must not appear in the logs of any shipped case or existing test that compares log text; list the shipped cases that would now warn. 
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
- Roadmap proposal `docs/roadmap/proposals/1315-F-1272 and F-1273.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1272-sliding-large-step` only, `gh workflow run gate.yml --ref gate/f1272-sliding-large-step -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
