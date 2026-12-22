# Brief: F-1274 (lead, 2026-12-22)

Branch: f1274-project-run-writes-inside
Items: F-1274
ADR: 1317
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal A project run, solid or flow, writes no file outside its run's folder by a name taken from the case, each refused at its key before the solve; validate_case and a run agree on links that stay inside; a site run carries the solid case of inertia_from; names that stay inside and runs by hand keep their bytes.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1274 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1274-project-run-writes-inside`, scratch folder
  `E:/projects/cfd/w49i-work/f1274-project-run-writes-inside-scratch`.
- Registration ADR 1317 first and alone, naming every check and limit before any run, each limit with its source.
- F-1274 is not in this branch's `docs/roadmap.json` yet: the lead enters it under this number. Title: A project run of a solid case writes its files inside its run folder. Acceptance: Every limit not stated here is registered in the ADR before the run. A run of a solid case started through the runner refuses, at the key and before the solve, every file of solid_case::OUTPUT_KEYS that leads outside the run's output folder, on at least two seeded cases for each key such a run writes; solid cases whose names stay inside, and rcfd-solid-run started by hand without the option, keep their bytes. Your branch starts at your 3d2a14b33. Look at the flow runs too: list every file a project run of a flow case can write by a name taken from the case or its options, and say for each where it can lead; close those that leave the run's folder in the same way, or report them. With it, as rows of the same registration, the two gaps you reported: validate_case accepts a mesh.file behind a link that stays inside, as a run does; and `rcfd check --inputs` lists the solid case of inertia_from with its mesh and superelement files, so that a site run carries them (each file once, sizes and hashes as for the others). 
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
- Roadmap proposal `docs/roadmap/proposals/1317-F-1274.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1274-project-run-writes-inside` only, `gh workflow run gate.yml --ref gate/f1274-project-run-writes-inside -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
