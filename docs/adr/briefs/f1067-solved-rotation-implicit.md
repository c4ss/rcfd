# Brief: F-1067 (lead, 2026-12-21)

Branch: f1067-solved-rotation-implicit
Items: F-1067
ADR: 1274
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-21
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal A solved rotation on the sliding mesh can be sub-iterated to a torque tolerance with fixed, Aitken, least-squares or added-inertia relaxation; it converges every step where the explicit run diverges, meets the D10 decay, balance and oscillation limits, stops with the state restored when it does not converge, and equals the explicit run bit for bit with one sub-iteration.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1067 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1067-solved-rotation-implicit`, scratch folder
  `E:/projects/cfd/w49i-work/f1067-solved-rotation-implicit-scratch`.
- Registration ADR 1274 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at a local main, not yet pushed (its hosted gate is running), that already holds, besides main: F-1157, F-1079, F-1080, F-1114, F-1011, F-1061, F-1050, F-1209, F-1071, F-1224, F-1070, F-1111, F-533, F-842, F-1076 and F-1072. Read their ADRs (1250 to 1272) where they touch your files. MCP tests need `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` first. A case file that is refused on purpose must not be named .toml under crates/*/tests. F-1046 is worked on at the same time and also edits crates/rcfd-api/src/sim/sliding.rs and crates/rcfd-fv/src/motion_mesh.rs: put the sub-iteration in a module of its own and keep the edits of shared lines small. F-1070 (ADR 1258) already extracted the strong loop as strong_step_motion in rcfd-fv/src/fsi.rs and strongly couples a solved rotation on a dynamic mesh with [dynamic_mesh.region_coupling]: reuse it where it fits, and take the key names under motions.<n>.coupling from ADR 0941. A test, ROWS in motions_connectors_f1069.rs, lists every key under case:motions.*: motions.*.coupling.scheme exists, further keys there would break that list, and its edit is a question already with the maintainer. If you need more keys, build and check everything that does not break it and report that step as held. F-1072 (ADR 1260) records coupling_iterations and coupling_residual_nm in the motion history: feed them.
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
- Roadmap proposal `docs/roadmap/proposals/1274-F-1067.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1067-solved-rotation-implicit` only, `gh workflow run gate.yml --ref gate/f1067-solved-rotation-implicit -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
