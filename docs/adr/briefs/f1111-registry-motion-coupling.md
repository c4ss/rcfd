# Brief: F-1111 (lead, 2026-12-21)

Branch: f1111-registry-motion-coupling
Items: F-1111
ADR: 1266
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-21
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal The feature registry holds mesh motion, interfaces and coupling (dynamic mesh and six-DOF, layering, sliding, mixing plane, periodic and interface pairs, adaptation, co-simulation, the coupled case, overset) with the mesh properties each needs, ADR 0947's A3b met on the extended registry, defaults bit-identical.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1111 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1111-registry-motion-coupling`, scratch folder
  `E:/projects/cfd/w49i-work/f1111-registry-motion-coupling-scratch`.
- Registration ADR 1266 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at a local main that already holds F-1157, F-1079, F-1080 and F-1114 (ADRs 1251, 1252, 1254, 1255), not yet pushed. The pattern to follow is groups 1 and 2 of the registry (F-1109, F-1110, F-1112, F-1113) and F-1230, which entered the transient coupled keys. Run ADR 0947's A3b again on the registry you extend, as the item's note asks. Since F-1114 list_features returns every registry feature with its conflicts: its check L6 holds a page under 36,000 bytes and measured 35,488, with boundary_conditions alone about 26 kB, so measure the page in the design, before the code. Existing tests that count features (70: 42 flow, 28 solid) are to be looked for before the registration. F-1070 (dynamic_mesh.region_motion) and F-1071 (sources.<n>.motion) are adding keys on their own branches: leave those keys to a follow-up.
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
- Roadmap proposal `docs/roadmap/proposals/1266-F-1111.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1111-registry-motion-coupling` only, `gh workflow run gate.yml --ref gate/f1111-registry-motion-coupling -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
