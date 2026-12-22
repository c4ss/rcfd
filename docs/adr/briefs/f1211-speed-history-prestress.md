# Brief: F-1211 (lead, 2026-12-22)

Branch: f1211-speed-history-prestress
Items: F-1211
ADR: 1296
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal With an opt-in key of [transient.speed_history] the solid transient adds F-396's pre-stress K_sigma scaled by omega(t)^2 and the skew term rho alpha(t) a x u; at constant speed the run settles to the static result of F-396's K_eff within a registered limit, an independent closed form checks both terms, unsupported combinations are refused at the key, and a case without the key keeps its bytes.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1211 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1211-speed-history-prestress`, scratch folder
  `E:/projects/cfd/w49i-work/f1211-speed-history-prestress-scratch`.
- Registration ADR 1296 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at the lead's sixth batch, not yet on main (F-1040, F-1041, F-1119 to F-1122, F-565, F-842). Read the ADRs of F-1073 (`[transient.speed_history]`, partial: read what is missing and why), F-396 (K_eff: stress stiffening and spin softening), F-842 and F-709 first. The table is read beside the schema or in it: find out which, keep the new opt-in key beside it, and hold the schema row and registry entry with the others if an existing test would break. The stiffness now depends on time: decide by name how the integrator refactorises (every step, or on a change of omega^2 beyond a stated tolerance), and record the cost of both on one model. Say whether spin softening is already in the transient and is counted once. K_sigma scaled by omega^2 holds for the linear pre-stress of the centrifugal load alone: with other static loads, a nonlinear transient, contact, shells, rigid or load-only sets decide by name, a check or a refusal at the key. The skew term rho alpha a x u is not symmetric in general: say which solver takes it and prove it in a test. Check energy or a closed form as an independent row beside the settling to the static result, for example a radially vibrating point on a spinning-up arm. Set-ups: check them against symmetry and zero loads before you register a row. 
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
- Roadmap proposal `docs/roadmap/proposals/1296-F-1211.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1211-speed-history-prestress` only, `gh workflow run gate.yml --ref gate/f1211-speed-history-prestress -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
