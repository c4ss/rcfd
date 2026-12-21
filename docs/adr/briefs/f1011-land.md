# Brief: F-1011 (lead, 2026-12-21)

Branch: f1011-land
Items: F-1011
ADR: 1256
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-21
Size (lead): done; 0; 0; 0; 16039

## Goal

/goal Land the Cauchy stress and its von Mises value in the report and .vtu of [nonlinear], within 1e-8 of the closed form on the uniaxial box, cases without [nonlinear] bit-identical.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1011 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1011-land`, scratch folder
  `E:/projects/cfd/w49i-work/f1011-land-scratch`.
- This is landing work, not a new design. The older branch `f1011-finite-strain-stress-output` holds registration ADR 1011 with no code yet. It was held only for the maintainer's
  answer, which has been given (below), and main has moved about two weeks of merges since. Your branch starts at today's
  main: first run `git merge --no-commit f1011-finite-strain-stress-output` and commit it after resolving, so the old commits keep their history. The old branch
  itself is not touched. Where a file conflicts, keep main's behaviour and add the item's change to it.
- Registration ADR 1256 comes after that merge and before any new code or run: it names the older ADR(s), what is
  taken from them unchanged (checks, limits), what changed on main since, the maintainer's answers used, and every check
  that is run again on the merged head. A result of the old head is not a result of the new one: run the registered checks
  again once each. No limit is changed. If a new test on the old branch lists families, features, codes or keys, compare
  the list with today's main before the registration.
- The maintainer's answers, to be cited in the ADR as given and used no further than they reach: the digests of the [nonlinear] rows that ADR 1011 names are re-recorded: nonlinear_block8 and nonlinear_tolerances in the tests of ADR 0869 D1, F-1142 B1 (R0_FILES) and F-1144 D1 (R0), ten constants in all (the maintainer's answer of 2026-12-05, recommended option taken), in a commit of its own, after showing that only those rows change and only by the added fields. An eleventh constant is a stop at that step and a report.
- Never edit an existing test, golden or hash table beyond what this brief names; never re-record `baseline_hashes`;
  defaults keep their bits. An edit this brief does name is its own commit and is listed in the report.
- Fourteen agents share the machine: release profile, `CARGO_BUILD_JOBS=2`, one cargo command at a time, CARGO_TARGET_DIR
  under your scratch folder. Before a build check the free memory
  (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1MB"`, in GB): below 8 GB wait and
  look again. A command of more than two minutes runs in the background. Never `taskkill` cargo; stop only what you started.
- `rustfmt --check` on the tracked .rs files of each crate you touched (`cargo fmt -p` can fail here with os error 206), clippy of those
  crates with `-D warnings`, `git apply --check` on every tracked `*.mutation.patch`, `python scripts/process_report.py --check`.
- Roadmap proposal `docs/roadmap/proposals/1256-F-1011.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- No hosted gate of your own and nothing is pushed: the lead runs one joint gate over the landed branches. Your registration
  names your local checks as the registered run.
- No commit trailers. Do not merge into main and do not push to it.
