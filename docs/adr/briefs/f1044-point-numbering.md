# Brief: F-1044 (lead, 2026-12-22)

Branch: f1044-point-numbering
Items: F-1044
ADR: 1297
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal The volume swept by a moving edge has an opt-in form that does not depend on the numbers of the mesh points; with it every row of ADR 1294, the registered axial wave included, is met in one unamended run: a generated mesh and the same mesh imported from Gmsh agree within 1e-12, every cell's volume balance stays at 1e-12, and all existing paths keep their bits.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1044 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1044-point-numbering`, scratch folder
  `E:/projects/cfd/w49i-work/f1044-point-numbering-scratch`.
- Registration ADR 1297 first and alone, naming every check and limit before any run, each limit with its source.
- This continues F-1044, which you wrote; the lead recorded it as partial (note in ADR 1294), and it is merged in the lead's sixth batch, where your branch starts. Open is the row P3 as first registered, axial wave included: generator and Gmsh import differ by 1.2e-5 because `swept_volumes_about` cuts the ribbon swept by an edge along a diagonal chosen by the numbers of its points. Take the opt-in your own proposal names: a cut whose volume does not depend on the numbers (for example the mean of the two diagonals), equal and opposite on the two faces that share the edge, so that the volume balance of every cell stays at rounding. Defaults bit-identical: every existing path keeps the old cut. `[dynamic_mesh.wall_displacement]` is new and unpushed, so it may take the new form without a key; say so, and set the library runs it is compared with to the same form. Show first, before the registration, whether anything else depends on the numbering (cell geometry, interface overlap, the smoothing solve, the order of sums): exploratory numbers on the registered P3, marked as such. The registration takes over every row of ADR 1294 with its limit, P3 in its first form with the axial wave, all set-ups as last corrected there, and new rows: the balance of every cell with the new cut, the closed form of a volume swept by a sheared edge, and two random renumberings of the points of one mesh giving the same step within 1e-12. One unamended run of all rows makes F-1044 done. 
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
- Roadmap proposal `docs/roadmap/proposals/1297-F-1044.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1044-point-numbering` only, `gh workflow run gate.yml --ref gate/f1044-point-numbering -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
