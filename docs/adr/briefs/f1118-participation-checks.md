# Brief: F-1118 (lead, 2026-12-22)

Branch: f1118-participation-checks
Items: F-1118
ADR: 1301
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal validate_case reports, with stable codes at the expected path, the participation faults of F-1118's acceptance, each on at least two seeded cases and never on the correct counterpart, without duplicating the codes of ADR 0941, defaults bit-identical; and F-1250: no VC200 at mesh.sliding.rotor_walls on its four cases while an unknown patch name still gives it.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1118 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1118-participation-checks`, scratch folder
  `E:/projects/cfd/w49i-work/f1118-participation-checks-scratch`.
- Registration ADR 1301 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at the lead's seventh batch, not yet on main; it holds F-1248 (yours), F-1247 (MG004) and the region features: excluded and load-only regions of flow and solid cases, rigid sets, roles (F-1117, F-1119 to F-1123; ADRs 1276, 1279 to 1287). Read ADR 0941 (codes MO, CP, MG, SD, TS: what is not to be duplicated) and ADR 0942 first. Put the checks into a module of their own under `validate_case/`, one function per code, driven by the roles F-1117 derives. Several of the set-ups are already refused by the build with a key: find out which on a scratch copy before the registration, and give a new code only where the build says nothing or less; list the others with their existing diagnostic. No false report on any shipped example, the evaluation set or the generator cases. F-1068 is partial: a flow motion has no inertia_from key yet, so the rigid region with a solved motion is checked for what a case can say today. The validate_case tool description and its golden stay as they are; hold the codes for it. SECOND, SMALL ITEM in the same branch: F-1250. Its cause is corrected (ADR 1266 D3); write the test its acceptance asks for, on the four cases of ADRs 1262 and 1114, with a row in the same registration under its own item number, and a proposal file for each item. 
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
- Roadmap proposal `docs/roadmap/proposals/1301-F-1118.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1118-participation-checks` only, `gh workflow run gate.yml --ref gate/f1118-participation-checks -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
