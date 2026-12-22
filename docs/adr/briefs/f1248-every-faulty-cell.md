# Brief: F-1248 (lead, 2026-12-22)

Branch: f1248-every-faulty-cell
Items: F-1248
ADR: 1298
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal Where a mesh read fails Mesh::validate, validate_case reports MG007 with the number of faulty cells and the first of them, found by validate's own checks; on seeded meshes the count equals the registered number; Mesh::validate's result and message, the quality report and all defaults are unchanged, and nothing is written.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1248 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1248-every-faulty-cell`, scratch folder
  `E:/projects/cfd/w49i-work/f1248-every-faulty-cell-scratch`.
- Registration ADR 1298 first and alone, naming every check and limit before any run, each limit with its source.
- F-1079 (done) gave validate_case its mesh topology findings MG001 to MG006 where they apply; read its ADRs and its three test files `validate_case_mesh_topology*_f1079.rs` first, and `Mesh::validate` in rcfd-mesh. MG007 is this item: when the read of a mesh fails `Mesh::validate`, today only the first fault is known. The readers must give the topology read before the build (points, owner, neighbour, faces or cells), without changing what a good file gives; rcfd-mesh gives the fault of every cell by the same checks validate makes, from one shared function so that the two cannot drift apart; validate's own result, its message and its order stay byte for byte. Bound the work and the output on a mesh where every cell is faulty (a count and the first cells). Decide by name for each mesh source (rcfdmesh, Gmsh, CGNS, OpenFOAM or whatever the readers are): supported or reported as not available. The text of the `validate_case` tool description and its golden stay as they are; if MG007 should be named there, report it as held. The tests of F-1079 once shared a temporary folder and failed in parallel: every test takes a folder of its own. 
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
- Roadmap proposal `docs/roadmap/proposals/1298-F-1248.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1248-every-faulty-cell` only, `gh workflow run gate.yml --ref gate/f1248-every-faulty-cell -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
