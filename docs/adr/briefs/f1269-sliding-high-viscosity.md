# Brief: F-1269 (lead, 2026-12-22)

Branch: f1269-sliding-high-viscosity
Items: F-1269
ADR: 1311
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal The cause of the uniform flow diverging on the turning annulus with a large eddy viscosity is isolated; either it stays uniform within 1e-10 over 100 steps at the recorded step sizes with Euler and BDF2 (behind an opt-in if default bits would change), or the run is refused or warned of by name above a derived step limit checked from both sides.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1269 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1269-sliding-high-viscosity`, scratch folder
  `E:/projects/cfd/w49i-work/f1269-sliding-high-viscosity-scratch`.
- Registration ADR 1311 first and alone, naming every check and limit before any run, each limit with its source.
- F-1269 is not in this branch's `docs/roadmap.json` yet: the lead enters it under this number. Title: A uniform flow on the turning annulus diverges with a large eddy viscosity. Acceptance: Every limit not stated here is registered in the ADR before the run. The cause of the divergence recorded in ADR 1304 amendment 2 (uniform flow (1, 0.5, 0), annulus pair of ADR 1286 F1, k/omega 0.5, 3 outer iterations: velocity error of order 1 after 24 steps of 0.0075 with Euler and BDF2, 0 with the rotor at rest) is isolated by switching one part of the sliding step at a time. Either the uniform flow stays uniform within 1e-10 over 100 steps at those step sizes with Euler and BDF2, behind an opt-in if default bits would change, or the run is refused or warned of by name above a derived step limit that the ADR checks from both sides. Start from the facts of ADR 1304 amendment 2. Isolate the cause on a scratch copy first, one part of the sliding step at a time (the interface's diffusive flux and its deferred correction, the transposed-gradient part of the stress with a non-uniform or uniform nu_t, the velocity history turned with the rotor, the pressure correction, the outer iterations), and find how the growth per step depends on nu_t dt/h^2 and on the rotor speed. Say which shipped cases and evaluation runs lie in the range where it grows. Euler sliding runs keep their bits by default; a fix that would change them is an opt-in and the report says what the default would gain. 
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
- Roadmap proposal `docs/roadmap/proposals/1311-F-1269.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1269-sliding-high-viscosity` only, `gh workflow run gate.yml --ref gate/f1269-sliding-high-viscosity -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
