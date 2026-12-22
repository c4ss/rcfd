# Brief: F-1271 (lead, 2026-12-22)

Branch: f1271-wall-velocity-consumers
Items: F-1271
ADR: 1313
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal An opt-in takes the velocity gradient along the wall from the wall's own velocity in body-motion loads, force and torque reports and the written wall shear, on moving meshes and on walls that spin over a fixed mesh; the steady flow between a turning and a resting cylinder gives the closed-form torque within 1e-2 both in the report and as the integral of the written wall shear; what today's outputs lack is measured on a fan or rotor case; defaults keep their bits.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1271 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1271-wall-velocity-consumers`, scratch folder
  `E:/projects/cfd/w49i-work/f1271-wall-velocity-consumers-scratch`.
- Registration ADR 1313 first and alone, naming every check and limit before any run, each limit with its source.
- F-1271 is not in this branch's `docs/roadmap.json` yet: the lead enters it under this number. Title: The wall-velocity stress in body motions, force reports and the wall shear output, and its case key. Acceptance: Every limit not stated here is registered in the ADR before the run. An opt-in takes the velocity gradient along the wall from the wall's own velocity (ADR 1305) in the load of solved body motions, in the force and torque reports and in the wall shear of the output files, on moving meshes and on a wall that spins by its boundary condition over a fixed mesh. The steady flow between a turning inner and a resting outer cylinder gives the closed-form torque on the inner one within 1e-2 on a registered mesh in the report and as the integral of the written wall shear, which today has no transposed part. With the maintainer's word an additive case key selects it, also for the wall of [cosim]; a case without the key keeps its bits. Your branch starts at the lead's ninth batch (b601ed074); first merge your own dfbfaa549 (F-1246) into it. Measure first, before the registration, on a scratch copy: how much the written wall shear (`rcfd_post::derived::wall_shear`), y+ and the reported torque lack today, on the turning cylinder of the acceptance and on one shipped fan or rotor case, and which outputs, reports and tools use each. Put the numbers in the ADR: they decide how much this item matters for the fan work. The case key: an additive key with its golden row is pre-approved and reported as an additive golden edit; if it breaks any other test, golden or schema digest, leave the key out, finish the library part and report the test, the line and the options. 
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
- Roadmap proposal `docs/roadmap/proposals/1313-F-1271.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1271-wall-velocity-consumers` only, `gh workflow run gate.yml --ref gate/f1271-wall-velocity-consumers -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
