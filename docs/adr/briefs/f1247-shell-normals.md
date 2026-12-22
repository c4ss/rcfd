# Brief: F-1247 (lead, 2026-12-22)

Branch: f1247-shell-normals
Items: F-1247
ADR: 1299
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal validate_case reports MG004 (error) with the misoriented_edges count of rcfd_mesh::surface::diagnose for each shell element set and coupling surface; it fires on a seeded set with one flipped element at that set and on none of the evaluation set's meshes, the generator meshes or the shipped examples; defaults bit-identical and nothing written.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1247 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1247-shell-normals`, scratch folder
  `E:/projects/cfd/w49i-work/f1247-shell-normals-scratch`.
- Registration ADR 1299 first and alone, naming every check and limit before any run, each limit with its source.
- Its premise is met since F-1040: a solid case reads shell element sets (`[shell_sections.<name>]`, ADR 1288, which you wrote). Read F-1079's ADRs and `validate_case_mesh_topology*_f1079.rs` (MG001 to MG006, where MG004 was left out for want of shells) and `rcfd_mesh::surface::diagnose` first. F-1248 (branch f1248-every-faulty-cell, MG007) edits the same part of validate_case at the same time: small hunks, a function of its own, no refactoring. Find out which coupling surfaces a case can name today (cosim, FSI patches, tie or contact surfaces of the solid case) and decide each by name: checked, or not applicable with the reason; the flow mesh's patches are oriented by construction, so say what a check there could find. Shell sets with free edges, T-junctions (three faces on an edge) and several disconnected parts are legitimate: MG004 counts misoriented edges only, never open or non-manifold ones; decide how an edge shared by three faces counts. Sections with an offset or an unsymmetric layup make the orientation physical; say so in the message. The texts of the validate_case tool description and its golden stay as they are; report as held what should be named there. The evaluation set, generator meshes and shipped examples must give no MG004. Every test takes a temporary folder of its own. 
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
- Roadmap proposal `docs/roadmap/proposals/1299-F-1247.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1247-shell-normals` only, `gh workflow run gate.yml --ref gate/f1247-shell-normals -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
