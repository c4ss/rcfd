# Brief: F-1252 (lead, 2026-12-22)

Branch: f1252-sst-true-seams
Items: F-1252
ADR: 1302
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal F-1252's acceptance in docs/roadmap.json is met in one unamended registered run: k and omega of a rotating sector are solved with the true periodic seams at the new time level behind an opt-in, the sector equals the full annulus within the acceptance's limits, and every default keeps its bits.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1252 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1252-sst-true-seams`, scratch folder
  `E:/projects/cfd/w49i-work/f1252-sst-true-seams-scratch`.
- Registration ADR 1302 first and alone, naming every check and limit before any run, each limit with its source.
- It is the follow-up `seams-new-level` of your sliding work's neighbour F-1046 (ADR 1273), entered as F-1252. Your branch starts at the lead's seventh batch, not yet on main; it holds F-1046, F-1048 (yours), F-1251 (yours), F-1067 with `rotational_periodic_implicit` (ADR 0664, ADR 1283). Find out first how the momentum equation gets its implicit periodic partner on a sector (ADR 0664) and whether the scalar transport of k and omega can take the same path; say which cost it adds per outer iteration (a cyclic matrix, or one more sweep). Behind an opt-in with bit-identical defaults, unless the acceptance says otherwise. Decide by name for the interface partner of the sliding pair as against the periodic seam, the keep-interface-flux opt-in, BDF2, and wall distance at the seam. Set-ups: check them against symmetry and zero loads before you register a row, and on the full annulus take six non-orthogonal correctors (ADR 0216 amendment 2b). 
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
- Roadmap proposal `docs/roadmap/proposals/1302-F-1252.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1252-sst-true-seams` only, `gh workflow run gate.yml --ref gate/f1252-sst-true-seams -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
