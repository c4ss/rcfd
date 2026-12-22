# Brief: F-842 (lead, 2026-12-21)

Branch: f842-inertia-in-solid-output
Items: F-842
ADR: 1270
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-21
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal A solid case that opts in to indefinite_retry reports the inertia and the retry flag of every accepted increment, with a warning when an accepted state has nu > 0; the 16^3 block of ADR 0694 run through the case file reports nu = 1 at full load; defaults and hash tables bit-identical.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-842 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f842-inertia-in-solid-output`, scratch folder
  `E:/projects/cfd/w49i-work/f842-inertia-in-solid-output-scratch`.
- Registration ADR 1270 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at a local main, not yet pushed, that already holds F-1157, F-1079, F-1080, F-1114 and F-1011 (ADRs 1251, 1252, 1254, 1255, 1256); F-1011 and F-1080 both changed crates/rcfd-api/src/solid_case.rs and the solid case output. Another agent works in the same file at the same time (F-533): keep your change in a module of its own where the code allows and touch shared lines as little as you can. A solid case file that is refused on purpose must not be named .toml under crates/*/tests: the sweeps of feature_registry_f1112 and _f1113 expect every such file to load. A new key needs its entry in the feature registry or its not_features list if those tests ask for it. Read ADR 0780 (the first registration, stopped before code) and its open question 1, which the maintainer answered on 2026-11-25: the acceptance is amended, the CLI summary went to F-405, and the case file's nonlinear static analysis is F-973, done (ADRs 0867 and 0870). ADR 0780 registered the opt-in key, the report keys, the warning's text and the checks for this issue: take them unless main has moved under them, and say where. The library already returns LoadStep::inertia and LoadStep::retried. The key is an additive schema row (approved in advance); the output of a case without the key keeps its bytes.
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
- Roadmap proposal `docs/roadmap/proposals/1270-F-842.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f842-inertia-in-solid-output` only, `gh workflow run gate.yml --ref gate/f842-inertia-in-solid-output -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
