# Brief: F-1079 (lead, 2026-12-21)

Branch: f1079-land
Items: F-1079
ADR: 1251
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-21
Size (lead): done; 0; 0; 0; 16039

## Goal

/goal Land the mesh-topology diagnostics of validate_case (ADR 1082), its registered checks met again on today's main.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1079 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1079-land`, scratch folder
  `E:/projects/cfd/w49i-work/f1079-land-scratch`.
- This is landing work, not a new design. The older branch `f1079-validate-case-mesh-topology` holds the finished work of ADRs 1077 and 1082 (done by ADR 1082). It was held only for the maintainer's
  answer, which has been given (below), and main has moved about two weeks of merges since. Your branch starts at today's
  main: first run `git merge --no-commit f1079-validate-case-mesh-topology` and commit it after resolving, so the old commits keep their history. The old branch
  itself is not touched. Where a file conflicts, keep main's behaviour and add the item's change to it.
- Registration ADR 1251 comes after that merge and before any new code or run: it names the older ADR(s), what is
  taken from them unchanged (checks, limits), what changed on main since, the maintainer's answers used, and every check
  that is run again on the merged head. A result of the old head is not a result of the new one: run the registered checks
  again once each. No limit is changed. If a new test on the old branch lists families, features, codes or keys, compare
  the list with today's main before the registration.
- The maintainer's answers, to be cited in the ADR as given and used no further than they reach: the e_cad clause is read as the mesh under a well-posed case, so F-1079 is done by ADR 1082's rule, and a later record adds a well-posed cad_export case (the maintainer's answer of 2026-12-05, recommended option taken). The MG codes may be added to the validate_case tool description in its golden, one re-record, in a commit of its own (the maintainer's answer of 2026-12-05, recommended option taken). MG004 and MG007's full count stay follow-ups: propose them.
- Never edit an existing test, golden or hash table beyond what this brief names; never re-record `baseline_hashes`;
  defaults keep their bits. An edit this brief does name is its own commit and is listed in the report.
- Fourteen agents share the machine: release profile, `CARGO_BUILD_JOBS=2`, one cargo command at a time, CARGO_TARGET_DIR
  under your scratch folder. Before a build check the free memory
  (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1MB"`, in GB): below 8 GB wait and
  look again. A command of more than two minutes runs in the background. Never `taskkill` cargo; stop only what you started.
- `rustfmt --check` on the tracked .rs files of each crate you touched (`cargo fmt -p` can fail here with os error 206), clippy of those
  crates with `-D warnings`, `git apply --check` on every tracked `*.mutation.patch`, `python scripts/process_report.py --check`.
- Roadmap proposal `docs/roadmap/proposals/1251-F-1079.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- No hosted gate of your own and nothing is pushed: the lead runs one joint gate over the landed branches. Your registration
  names your local checks as the registered run.
- No commit trailers. Do not merge into main and do not push to it.
