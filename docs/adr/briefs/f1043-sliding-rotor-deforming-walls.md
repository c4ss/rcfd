# Brief: F-1043 (lead, 2026-12-22)

Branch: f1043-sliding-rotor-deforming-walls
Items: F-1043
ADR: 1290
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal A step of rcfd-fv turns the rotor zone of a sliding interface rigidly while points of its walls move by a prescribed displacement in the rotor frame: swept volumes match every cell's volume change within 1e-12, a uniform flow stays uniform within 1e-10 on the full annulus pair, zero displacement gives step_sliding bit for bit, zero turning gives the deforming step within 1e-12, the breathing cylinder of ADR 0931 D7 gives u_r = a a'/r within a registered limit with and without rotation, and the sector passes the same checks or is refused by name.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1043 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1043-sliding-rotor-deforming-walls`, scratch folder
  `E:/projects/cfd/w49i-work/f1043-sliding-rotor-deforming-walls-scratch`.
- Registration ADR 1290 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at a local main, not yet pushed, that holds, besides main, F-1070 to F-1072, F-1046, F-1067 and F-1047 (BDF2 on the sliding mesh, ADR 1286: it moved the mesh-flux closure and the flux remap of `sliding.rs` and `sliding_periodic.rs` into shared functions, `close_mesh_flux` and `remap_flux`). Read ADR 0931 D5 and D7, the ADRs of F-250, F-304, F-710, F-063 and F-290, and ADR 1286 where it touches your files. The starting points are `crates/rcfd-fv/src/motion_mesh.rs`, `sliding.rs`, `sliding_periodic.rs` and `pimple/moving.rs`. This is library work: no case key. Put new code in a module of its own and reuse the shared functions; the existing sliding step keeps its path and its bits. Decide by name in the registration, a check or a refusal, none left silent: the sector pair (the smoothing's cyclic limit, smoothing.rs:12), BDF2, SST and its wall distance (stale when walls move), the sub-iterated solved rotation (its save and restore must cover the deformed points, or it is refused), turning walls and shaft walls, and a step that inverts a cell. No other item works in the sliding files now.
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
- Roadmap proposal `docs/roadmap/proposals/1290-F-1043.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1043-sliding-rotor-deforming-walls` only, `gh workflow run gate.yml --ref gate/f1043-sliding-rotor-deforming-walls -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
