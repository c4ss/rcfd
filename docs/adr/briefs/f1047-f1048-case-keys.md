# Brief: F-1047, F-1048, F-1259 (lead, 2026-12-22)

Branch: f1047-f1048-case-keys
Items: F-1047, F-1048, F-1259
ADR: 1308
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal A case file with bdf2 and [mesh.sliding], and one with [dynamic_mesh] and k_omega_sst, run with the bits of the library runs, everything else stays refused at its key, and one clean registered run each of the checks of ADR 1286 and ADR 1295 with unchanged limits gives F-1047, F-1048 and F-1259 their verdicts.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1047, F-1048, F-1259 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1047-f1048-case-keys`, scratch folder
  `E:/projects/cfd/w49i-work/f1047-f1048-case-keys-scratch`.
- Registration ADR 1308 first and alone, naming every check and limit before any run, each limit with its source.
- Two parts on one branch, each with its own ADR and proposal: part 1 is F-1047 with ADR 1308, part 2 is F-1048 and F-1259 with ADR 1309. Your branch starts at F-1262's tip 312cd9ad5. The maintainer's answers of 2026-12-22, used no further than their text. Decision 16: remove the bdf2 entry of `crates/rcfd-api/tests/sliding_case_f303.rs:672`; then one clean re-run closes F-1047. Decision 17: the seed row `dm_turbulence` of `crates/rcfd-api/tests/feature_registry_f1111.rs:112-119` uses `k_epsilon`; the refusal, the registry condition and the schema text except SST. Each test edit in a commit of its own. Part 1: a case file with solver.time_scheme = bdf2 and [mesh.sliding] runs and gives the bits of the library run (Simulation::set_sliding_time_scheme); what ADR 1286 lists as refused with BDF2 stays refused at its key. Read ADR 1286 and its amendments, then register one run of all its checks with the corrected set-ups on this head, limits unchanged; ADR 1304 moved some SST values in the last digits. Acceptance of F-1047: Every limit not stated here is registered in the ADR before the run. solver.time_scheme = bdf2 runs with [mesh.sliding], lifting sliding.rs:115-118 and moving.rs:135 for BDF2: the three-level time derivative on the rotor's rigid motion with the old fluxes of two steps projected onto the rebuilt interface faces. This takes over the part "BDF2 for step_sliding" of F-345's gap. Checks: a uniform flow stays uniform within 1e-10 on the turning annulus and sector; on a registered laminar rotor case the time error against a reference the registration names falls by a ratio of at least 3.5 when the step halves (the Euler run is recorded beside it); with sst-on-sliding-mesh the same case runs and its ratio is reported; Euler sliding runs keep their bits. Part 2: acceptance of F-1259: Every limit not stated here is registered in the ADR before the run. With the maintainer's word on the seed row dm_turbulence of feature_registry_f1111.rs and the schema text of dynamic_mesh, a case file with [dynamic_mesh] (prescribed motion, rigid or smoothing, piso or pimple) and turbulence.model = k_omega_sst runs and gives the bits of the run made with Simulation::set_dynamic_mesh_of; six-DOF, solved motions, layering and the other turbulence models stay refused at their key; the feature registry fires exactly where the check refuses; a case without the combination keeps its bits. The api rows of ADR 1295 held only after amendments: register them once more in ADR 1309 with the corrected set-ups, limits unchanged, so that F-1048 can close. A default that changes for a case that ran before is a miss: both combinations were refused until now. If another existing test, golden or digest breaks, stop there and report it. 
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
- Roadmap proposal `docs/roadmap/proposals/1308-F-1047, F-1048, F-1259.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1047-f1048-case-keys` only, `gh workflow run gate.yml --ref gate/f1047-f1048-case-keys -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
