# Brief: F-1040 (lead, 2026-12-22)

Branch: f1040-shell-sections-in-solid-case
Items: F-1040
ADR: 1288
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal Optional tables [shell_sections.<name>] of the solid case file give an element set of shells a thickness and material or a layup, with an optional orientation reference; static, modal, buckling, prestressed modal and rotating analyses with gravity and centrifugal loads equal the library set-up within 1e-12, F-591's rotating layup strip is reproduced from a case file within its limit, the refusals the acceptance lists come with key and line, and a case without the tables gives the bytes it gave before.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1040 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1040-shell-sections-in-solid-case`, scratch folder
  `E:/projects/cfd/w49i-work/f1040-shell-sections-in-solid-case-scratch`.
- Registration ADR 1288 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at a local main, not yet pushed, that already holds, besides main: F-1067, F-1117, F-1119, F-565, F-1120 (`mesh.excluded_sets`, ADR 1279), F-1121 (`rigid_sets.<name>.element_set`, ADRs 1280 and 1284) and F-1122 (`[load_only.<name>]`, ADR 1282). Read those where they touch `crates/rcfd-api/src/solid_case.rs` and `solid_case/`. Read also the ADRs of the dependencies: F-1038 and F-1039 (layup orientation reference, shell import), F-541, F-647, F-403, F-435, F-591. `solid_case.rs` is long and shared: put the new code in a module of its own, `solid_case/shell_sections.rs`, with small hunks elsewhere; F-1122's agent edits `solid_case/load_only.rs` at the same time. Schema: the acceptance allows added entries of the schema golden, but recent items found that a new solid key in the schema, or in the feature registry, also breaks digests or lists in existing tests (feature_registry_f1108, f1112, f1113 and others), which wait for the maintainer. Find out first, on a scratch copy, which existing tests a schema row for `shell_sections` breaks. If only the additive golden changes, enter it in the schema; if an existing test breaks, read the table beside the schema as `load_only` does, hold the schema and registry entry, and report tests, lines and options. Decide by name, in the registration, what `shell_sections` does with mesh.excluded_sets, load_only, rigid_sets.<name>.element_set, nonlinear, fatigue, random_vibration, cyclic, reduction and transient: a check or a refusal at key and line, none left silent. The region state of a shell set in validate_case and inspect_mesh must not become wrong. MCP tests need `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` first. A case file refused on purpose must not be named .toml under crates/*/tests. A git pathspec such as `crates/*/src` matches nothing: write `:(glob)crates/*/src/**`.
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
- Roadmap proposal `docs/roadmap/proposals/1288-F-1040.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1040-shell-sections-in-solid-case` only, `gh workflow run gate.yml --ref gate/f1040-shell-sections-in-solid-case -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
