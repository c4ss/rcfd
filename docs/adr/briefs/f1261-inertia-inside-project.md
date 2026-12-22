# Brief: F-1261 (lead, 2026-12-22)

Branch: f1261-inertia-inside-project
Items: F-1261
ADR: 1303
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal Behind the project sandbox a flow case cannot read a solid case, or that case's mesh or superelement files, from outside the project, in validate_case and in a run; each is refused at its key without quoting content; cases inside the project and cases without a sandbox keep their bytes.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1261 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1261-inertia-inside-project`, scratch folder
  `E:/projects/cfd/w49i-work/f1261-inertia-inside-project-scratch`.
- Registration ADR 1303 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at the lead's eighth batch (it holds main of 2026-12-22 and F-1211, F-1247, F-1248, F-1252, F-1118, F-1250, not all on main yet). The item is not in this branch's `docs/roadmap.json` yet: the lead enters it under this number. Its acceptance, which is the target: With a sandbox set (Case::sandbox), motions.<name>.inertia_from.solid_case and the mesh and superelement files of that solid case are refused at the key when they lie outside the project, in validate_case and in a run, on at least two seeded cases each; the refusal does not quote the file's content; a case inside the project, and a case without a sandbox, keep their bytes. You found this gap in F-1118 (ADR 1301). Look first how the other file keys of a flow case are confined (the mesh file, tables, set-up files) and use that one place; list in the ADR every file key that a flow or solid case can name, directly or through a linked case, with the check that confines it, and say which others are open: a further gap of the same kind is fixed here if it is the same few lines, else reported. Decide by name for symbolic links, `..`, absolute paths, UNC paths and a path that differs only in case. Your own confinement in `linked_solid` should then use the same function. 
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
- Roadmap proposal `docs/roadmap/proposals/1303-F-1261.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1261-inertia-inside-project` only, `gh workflow run gate.yml --ref gate/f1261-inertia-inside-project -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
