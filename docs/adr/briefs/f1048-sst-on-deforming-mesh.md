# Brief: F-1048 (lead, 2026-12-22)

Branch: f1048-sst-on-deforming-mesh
Items: F-1048
ADR: 1295
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal k-omega SST runs with a prescribed dynamic mesh (piso or pimple) and on the composed step of the turning rotor with deforming walls, its equations taking both volume levels and the flux relative to the mesh: the free stream of ADR 0931 D7 stays uniform within 1e-10 and equals the run at rest within 1e-12 under the G2 deformations and the composed motion, a channel whose interior points move keeps the wall shear of the mesh at rest within a registered limit, the breathing-cylinder run keeps the GCL row, and a case without the model keeps its bits.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1048 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1048-sst-on-deforming-mesh`, scratch folder
  `E:/projects/cfd/w49i-work/f1048-sst-on-deforming-mesh-scratch`.
- Registration ADR 1295 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at the lead's sixth batch, not yet on main: it holds F-1043 (ADRs 1290, 1291), F-1046 (k-omega SST on the sliding annulus and sector pairs, ADR 1273, `rcfd-turb` `sst.rs` and `sst/moving.rs`), F-1047 (BDF2 on the sliding mesh) and F-1251 (`set_keep_interface_flux`, ADR 1292). Read ADR 0931 D7, ADR 0033 G2, ADRs 1273 and 1290 to 1292 first. The refusal the acceptance names (dynmesh.rs:537-540) has moved: find it by its text. Before the registration find out, on a scratch copy, which existing tests expect a dynamic mesh with a turbulence model to be refused; an edit of such a test is the maintainer's, so then hold the case-file part, reach the model through a library or `Simulation` call, and report test, line and options. The model equations need the old and new cell volumes (GCL-consistent) and the flux relative to the mesh; the wall distance changes with the deformation: decide by name how it is updated and what a frozen distance costs, as a recorded number. F-1044 (branch f1044-sliding-and-deforming-case) works in `rcfd-api` `sim/sliding.rs` and the dynamic-mesh case reading at the same time: small hunks there, no refactoring. Decide by name, a check or a refusal: layering, six-DOF and solved motions, wall functions against resolved walls, BDF2, the keep-interface-flux opt-in, sector pairs with deforming walls. Interface rows on the full annulus take six non-orthogonal correctors (ADR 0216 amendment 2b). A case without the combination keeps its bits. 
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
- Roadmap proposal `docs/roadmap/proposals/1295-F-1048.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1048-sst-on-deforming-mesh` only, `gh workflow run gate.yml --ref gate/f1048-sst-on-deforming-mesh -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
