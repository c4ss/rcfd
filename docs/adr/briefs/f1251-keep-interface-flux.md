# Brief: F-1251 (lead, 2026-12-22)

Branch: f1251-keep-interface-flux
Items: F-1251
ADR: 1292
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal Behind an opt-in with bit-identical defaults, a sliding step keeps the old flux and its defect on interface faces that did not change: at zero angular velocity the runs Z1 to Z4 of ADR 1273 and the same four laminar equal the frozen join within 1e-12, and the uniform-flow, GCL and interface-flux checks of ADR 0637 and ADR 0646 hold at their limits with the opt-in on.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1251 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1251-keep-interface-flux`, scratch folder
  `E:/projects/cfd/w49i-work/f1251-keep-interface-flux-scratch`.
- Registration ADR 1292 first and alone, naming every check and limit before any run, each limit with its source.
- The item is not in docs/roadmap.json yet: it is the follow-up `keep-interface-flux` of `docs/roadmap/proposals/1273-F-1046.json`, entered as F-1251 when the third batch lands. Its acceptance there is the target: behind an opt-in, defaults bit-identical, a sliding step keeps the old flux and its defect on interface faces that did not change; at zero angular velocity the runs Z1 to Z4 of ADR 1273 and the same four laminar equal the frozen join within 1e-12 (ADR 1273 measured 5.6e-3 to 1.2e-3 in velocity); the uniform-flow, GCL and interface-flux checks of ADR 0637 and ADR 0646 hold with the opt-in at their limits. ADR 1291 found the cause: `remap_flux` gives interface faces no old Rhie-Chow (ddt) defect, and the pressure part of the jump grows as 1/dt. Consider in the registration, and measure as recorded rows, what the opt-in does for a rotor that DOES turn (faces that changed cannot keep a flux): the size of the pressure pulse at a start from rest, with and without, and whether a defect mapped from the old interface faces by overlap is possible later; do not widen the acceptance. With the opt-in on, decide by name for BDF2 on the sliding mesh (F-1047, two old levels), the sub-iterated solved rotation (F-1067), SST (F-1046) and DeformingRotorJoin (F-1043, whose D4 switch could then go): a check or a refusal. Library first; a case key only if no existing test breaks, else held. 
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
- Roadmap proposal `docs/roadmap/proposals/1292-F-1251.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1251-keep-interface-flux` only, `gh workflow run gate.yml --ref gate/f1251-keep-interface-flux -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
