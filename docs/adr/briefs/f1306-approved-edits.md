# Brief: the approved edits of 2026-12-22 (lead, 2026-12-22)

Branch: f1306-approved-edits
Items: F-1070, F-1076, F-1111, F-1072, F-1075, F-1117, F-1247, F-1248, F-1067, F-565, F-1119
ADR: 1306
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal Every edit of the list below is on the branch, each as its own commit and no wider than its text, every check that was held for it is run on the merged code, and each item has a proposal with its status by its own registered rule.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then the ADR of each item (find it by `git grep -l "F-NNNN" docs/adr`; its last addendum or the lead's note says what is held, often with the exact diff).

## Task

- Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1306-approved-edits`, scratch folder `E:/projects/cfd/w49i-work/f1306-approved-edits-scratch`.
- These items are built and merged; only edits of existing tests, goldens and descriptions were held. The maintainer approved them on
  2026-12-22 ("i approve all 22 decisions"). Cite that in ADR 1306 with the number of the decision, and use no answer further than its text.
  An edit that turns out to need more than its text says is left out and reported with the diff.
- Registration ADR 1306 first and alone: per decision the file, the edit, the checks run after it, the limits of the older ADR unchanged, and
  the status rule of the item. Then the edits, one commit each:
  - 6 (F-1070): the rows of its new keys are added to `ROWS` in `motions_connectors_f1069.rs`.
  - 7 (F-1076): the `validate_case` description and the golden `tools_list_project_f270.json` name `setup_graph`.
  - 8 (F-1111): K2 and K3 of `feature_registry_f1230.rs` check only F-1230's own conflict.
  - 9 (F-1072): the four added lines in `s4a` of `runner_w47b.rs`, the diff in ADR 1269.
  - 10 (F-1075): the `list_features` description and golden name the motion, connector and technique lists (ADR 1275).
  - 11 (F-1117, F-1247, F-1248): the `validate_case` and `inspect_mesh` descriptions and golden name the region roles, VC260 and solid cases, and
    MG007 (ADR 1298) and MG004 (ADR 1299); `docs/mcp-tools.md` with them. VC261 to VC265 of F-1118 are NOT part of the answer: leave them out.
  - 12 (F-1067): `motions_connectors_f1069.rs` near line 987 (`scheme = "implicit"` refused) and `ROWS` change so that the implicit coupling of
    a solved rotation can be switched on from a case file (ADR 1283); the case keys themselves are F-1253: build only what the answer needs, say what is left.
  - 13 (F-565): the report of `[random_vibration]` has the new key `response`; the `random_bar_force` digests in
    `solid_case_nl_transient_f1142.rs` and `solid_nl_transient_f1144.rs` change with it. Show that nothing else of these reports changes.
  - 15 (F-1119): the row `("excluded_zones", "excluded")` in `ROLE_FEATURES`, the e2 assert `(2, 1)` to `(3, 1)` in
    `crates/rcfd-api/src/validate_case/participation.rs`, and `h1_the_zone_has_the_role_excluded` of `excluded_zone_f1119.rs` no longer ignored.
- Decision 5 (the revision sentence in the same description) belongs to F-1034 on `f1034-land`: do not take it. The schema move (decision 14) is
  its own merge: move no solid key into the schema here.
- Never edit any other existing test, golden or hash table; never re-record `baseline_hashes`; defaults keep their bits.
- Run the tests that read the docs pages, the tool list and the registry, every test file you edited, and `baseline_hashes`. MCP tests need
  `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp -p rcfd-workspace` first.
- About ten agents share the machine: release profile, `CARGO_BUILD_JOBS=2`, one cargo command at a time, CARGO_TARGET_DIR under your scratch
  folder. Below 8 GB of free memory wait before a build. A command of more than two minutes runs in the background. Never `taskkill` cargo;
  stop only what you started. Never use `git stash`.
- `rustfmt --edition 2021 --check` on the .rs files you touched, clippy of those crates with `-D warnings`, `git apply --check` on every tracked
  `*.mutation.patch`, `python scripts/process_report.py --check`.
- One proposal per item, `docs/roadmap/proposals/1306-F-NNNN.json`, only where the status, note or gap changes (form: `scripts/roadmap_proposals.py`,
  note at most 1200 characters, gap at most 500). You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1306-approved-edits` only, `gh workflow run gate.yml --ref gate/f1306-approved-edits -f os=windows-latest
  -f shards=4`, then report with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed, nothing to main, no commit trailers.
