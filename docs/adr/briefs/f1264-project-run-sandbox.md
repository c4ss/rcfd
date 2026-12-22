# Brief: F-1264 (lead, 2026-12-22)

Branch: f1264-project-run-sandbox
Items: F-1264
ADR: 1310
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal A run started in a project cannot read a case file's inputs from outside the project, each refused at its key, while `rcfd run` by hand and cases inside the project keep their bytes (F-1264); and solid_run refuses with 1004 every output file that leads outside the root before anything is written, from one list of output keys that a test keeps complete (F-1265).

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1264 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1264-project-run-sandbox`, scratch folder
  `E:/projects/cfd/w49i-work/f1264-project-run-sandbox-scratch`.
- Registration ADR 1310 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at your own F-1261 (7531a1053). F-1264 and F-1265 are not in this branch's `docs/roadmap.json` yet: the lead enters them under these numbers. F-1264, the first and more important one, a project run keeps the files its case reads inside the project; acceptance: Every limit not stated here is registered in the ADR before the run. A run started through the runner (start_run) has the project as its Case::sandbox: each file key of ADR 1303's table, with restart.from, restart.source_case and the source of a mesh recipe behind a link, is refused at its key when it leads outside the project, on at least two seeded cases per key; `rcfd run` started by hand without the option and cases inside the project keep their bytes. Find out first where the runner builds the command of a run (all callers: start_run, solid runs, chains, sweeps, studies, restarts, the Studio) and whether an option of `rcfd run` or an environment variable is the smaller way; the option's CLI help line is an additive golden edit, reported as such. A project whose cases read shared files outside it stops working with this: say in the refusal how to bring the file in (import_mesh or a copy), check that no shipped example, evaluation case or Studio fixture depends on it, and list any that does. validate_case refuses such files already, so a case that validates must run, and one that does not must not. F-1034 (branch f1034-land, being landed by another agent) binds start_run to a validated revision: do not touch its files' logic, and name the lines where both meet. F-1265, the second one, with its own rows in the same registration and its own proposal file: solid_run asks the sandbox for every file it writes; acceptance: Every limit not stated here is registered in the ADR before the run. The tool solid_run refuses with 1004 at the key, before anything is written, a mass_properties.file, random_vibration.table or random_vibration.stress_table that leads outside the root, on at least two seeded cases each; the list of output keys comes from one place in rcfd-api, and a test fails when an output key is missing from it; files inside the root keep their bytes. 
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
- Roadmap proposal `docs/roadmap/proposals/1310-F-1264.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1264-project-run-sandbox` only, `gh workflow run gate.yml --ref gate/f1264-project-run-sandbox -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
