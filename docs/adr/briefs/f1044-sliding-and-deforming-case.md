# Brief: F-1044 (lead, 2026-12-22)

Branch: f1044-sliding-and-deforming-case
Items: F-1044
ADR: 1294
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal A flow case runs [mesh.sliding] with a prescribed deformation of the rotor wall patches (an expression of the rotor-frame position and t) on the full annulus generator and on an imported mesh with declared rotor zone, axis and interface pair; the tree run equals the library run of F-1043 within 1e-12, generator and imported mesh agree within 1e-12, the refusals the acceptance lists come with the key, and a case without the combination keeps its bytes.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1044 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1044-sliding-and-deforming-case`, scratch folder
  `E:/projects/cfd/w49i-work/f1044-sliding-and-deforming-case-scratch`.
- Registration ADR 1294 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at a local main, not yet pushed, that holds F-1043 (`motion_mesh::DeformingRotorJoin`, ADRs 1290 and 1291, no case key), F-1047 (BDF2 on the sliding mesh, library), F-1070 to F-1072, F-1067, F-1030/F-1031 (named interface pairs) and F-1119. Read ADR 0932, ADRs 1290 and 1291 and `docs/dynamic-mesh.md`. Starting points: `crates/rcfd-api/src/sim/sliding.rs` (the refusals; line numbers of the acceptance have moved), `crates/rcfd-fv/src/motion_mesh/deforming.rs`. Lift the refusal for this combination only. F-1251 (branch f1251-keep-interface-flux) edits `rcfd-fv` `sliding.rs`, `sliding_periodic.rs` and `motion_mesh.rs` at the same time: stay in rcfd-api where you can, small hunks elsewhere. Find out first, on a scratch copy, which existing tests expect sliding with a deformation to be refused, and which a new schema row or registry change breaks: an additive schema golden row and an additive Studio inventory row are allowed; anything else is held and reported with test, line and options, and the part is built and checked behind the library API. The displacement expression is evaluated at rotor-frame positions of the undeformed wall and at t; validate_case, inspect_mesh and the set-up graph must describe the combination truthfully or say nothing wrong. Refuse by key what F-1043 refuses: sector and planar pairs, BDF2, turbulence, solved rotation, fractional step, turning walls at rest, shaft walls, radial inlet, a displacement of interface faces, a patch outside the rotor zone.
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
- Roadmap proposal `docs/roadmap/proposals/1294-F-1044.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1044-sliding-and-deforming-case` only, `gh workflow run gate.yml --ref gate/f1044-sliding-and-deforming-case -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
