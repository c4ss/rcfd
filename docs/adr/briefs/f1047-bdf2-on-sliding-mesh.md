# Brief: F-1047 (lead, 2026-12-22)

Branch: f1047-bdf2-on-sliding-mesh
Items: F-1047
ADR: 1286
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal solver.time_scheme = bdf2 runs with [mesh.sliding]: a uniform flow stays uniform within 1e-10 on the turning annulus and sector, the time error of a registered laminar rotor case falls by at least 3.5 when the step halves with the Euler run beside it, the same case with SST runs and its ratio is reported, and Euler sliding runs keep their bits.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1047 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1047-bdf2-on-sliding-mesh`, scratch folder
  `E:/projects/cfd/w49i-work/f1047-bdf2-on-sliding-mesh-scratch`.
- Registration ADR 1286 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at a local main, not yet pushed, that already holds, besides main: F-1050, F-1070, F-1071, F-1072, F-1111, F-1209, F-1046 (SST on the sliding mesh, ADR 1273) and F-1067 (the sub-iterated solved rotation, ADRs 1274 and 1283). Read those ADRs where they touch your files, and ADR 0379 (F-345: BDF2 on the moving mesh, `set_moving_mesh_time_scheme`, `fix_ddt_bdf2`) and ADR 0359. The starting points are `crates/rcfd-fv/src/pimple/moving.rs` and the refusals in `crates/rcfd-api/src/sim/sliding.rs` (about lines 282 and 325). The old fluxes of BOTH earlier steps are projected onto the rebuilt interface faces; the first step has one old level only, and a changed time step needs the variable-step weights or a refusal. State that BDF2 adds must be decided by name in the registration for each feature that repeats, saves or restarts a step: the sub-iteration of F-1067 (its save and rewind must cover the second old level of the flow, the fluxes, k and omega, or refuse bdf2), restart files, adaptive time steps, the solved rotation of F-1066 and overset. A combination without a check is refused at its key, not left silent. Order is the point of the item: name the reference solution and the step sizes before any run, choose the case so that the time error is well above the solver tolerance and the interface error at every step size, and show that in the registration by an estimate. A ratio below 3.5 is a miss, recorded as one. Search the existing tests for one that expects bdf2 to be refused with [mesh.sliding]: if there is one, the case key is held, the library part is done and checked, and the test, line and options are reported. No other item works in the sliding-mesh files now, but F-1119 edits the flow case's validation at the same time: keep hunks small there. MCP tests need `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` first. A case file refused on purpose must not be named .toml under crates/*/tests.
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
- Roadmap proposal `docs/roadmap/proposals/1286-F-1047.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1047-bdf2-on-sliding-mesh` only, `gh workflow run gate.yml --ref gate/f1047-bdf2-on-sliding-mesh -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
