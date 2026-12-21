# ADR 1250: F-1034 registration: landing case revisions and the start_run gate on today's main

Status: **REGISTERED 2026-12-21, written before any code of F-1034 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1034-land.md` ([the brief](briefs/f1034-land.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1034-land`, started at main 9a7278cef; the fixed base of
the checks is the merge commit 04f6fa9af ("the base" below; its code is main's). Worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1034-land`, scratch folder `E:/projects/cfd/w49i-work/f1034-land-scratch` with its
own `CARGO_TARGET_DIR` (`target`), `TMP` and `TEMP` (`tmp`), `CARGO_BUILD_JOBS=2`.

Size (agent): partial; 1; 0; 3; 350000

## What this record replaces

[ADR 1081](1081-f1034-registration-case-revisions-and-the-start-run-gate.md) registered the item and stays. The older
branch's second registration of the item was numbered 1097. That number is F-1130's on main, so the merge commit
04f6fa9af removed the file `1097-f1034-registration-case-revisions-and-the-gate-with-an-opt-in-reply-field.md` and its
proposal `docs/roadmap/proposals/1097-F-1034.json`; both stay readable in the history (34c2b47ed). This record carries
its design and checks. "The older record" below is that file. Neither record had any code or any run of a check.

**The maintainer's answers used**, as the brief gives them, and no further: of 2026-12-05 (recommended option taken),
question 1 option (b): the gate always runs and the reply gains `validation` when the call gives `validation: true`; of
the goldens only `start_run_project_f1002.json` gains exactly that input property. Of 2026-12-05, question 2 option (a):
reruns are not gated. Of 2026-12-07 (recommended option taken): the a2 strip block of `project_list_f270.rs` may gain
`start_run`'s `validation` property, in a commit of its own.

**Main since the older branch's base** (c7260ba40): `git diff` over `crates/rcfd-workspace`, `crates/rcfd-mcp`,
`crates/rcfd-project` and `validate_case` changes no file this design edits but `crates/rcfd-mcp/src/project.rs`, one line
(a tool description). No check of the older record lists tools or families; its lists of existing test files were
compared with today's main by a search for the seven command names in `crates/*/tests`, which gives the E1 list below.

## What was read, and what was run beforehand

The brief, AGENTS.md, the rules, ADR 1081 and the older record in full; F-1034 in `docs/roadmap.json`. Code at the base:
`rcfd-workspace` `lib.rs`, `write.rs`, `create.rs`, `cases.rs`, `trash.rs` (all), `recipes.rs` from line 30, `runs.rs`
lines 1 to 80 and 290 to 792, `examples.rs` in part; `rcfd-project` `trash.rs` and `atomic.rs` in part; `rcfd-mcp`
`project.rs` from line 420, `policy.rs`, `lib.rs` lines 669 to 870; `rcfd-api` `validate_case.rs` lines 1 to 190, 681 to
725, 840 to 880 and `page`; and the existing tests named under "Findings". No published source is needed: the item is
bookkeeping, derived in ADR 1081 from first principles, with the project's own FNV-1a 64 hash (`hash_bytes`).

Run before this text: the set-up build of the base (`cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`), its
programs copied to `base-bin` in the scratch folder; `git apply --check` of the 353 committed mutation patches (all
apply); and a survey (`survey.py` in the scratch folder) of what the **base** `validate_case` answers, which is no check
of the item: the 10 shipped examples and `lid_driven_cavity` have 0 errors; of the seeded cases of
`tests/validate_case_corrected_f1032/` 13 have errors (b01 to b07, b10 to b12, s01 to s03) and 4 have none (b08, b09, c01,
s00); the fixture `cavity` of `tests/common` and the five cantilever solid cases have none; `this is = [not a case` has
one, VC100 at the empty path.

## Findings before any code: three existing tests forbid parts of the older design

Both older records list these tests as passing unedited (E1), and missed that they cannot with D1 to D4 as written:

1. **`validate_case` writes nothing.** `v9_nothing_is_written` of `validate_case_f1032.rs` and of
   `validate_case_corrected_f1032.rs` compares every file of the project, `.rcfd/` included, before and after the calls.
   The older D3 kept the bytes checked and wrote a record on every call. Resolved by D3' below: the cases of V9 are copied
   in by the test, no accepted write made them, so they are no revisions and nothing is stored.
2. **`define_region` changes only the recipe and the journal.** `c4_define_region_appends_one_step_and_one_journal_line`
   of `define_region_f1027.rs` (`three_calls`) requires that no other file of the project changes. A revision file kept by
   `define_region` (c1) breaks it, wherever in the project it lies.
3. **A text that is no case is queued with `store: "none"`.** The last control of `default_plan_case_by_case` in
   `start_run_default_plan_adr0741.rs` starts `this is = [not a case` with `store: "none"` and requires that it is queued
   and does not finish. c3 refuses it: `validate_case` gives VC100, an error.

Findings 2 and 3 need edits of existing tests that the brief does not name, so by rule 3 everything else is built, those
two steps are left out, and they are open questions 1 and 2. **The item is therefore partial at best by this
registration**, whatever the other checks give.

## Design

ADR 1081's D1, D2, D4 and D5 with the older record's D4', D6' and D7, changed only as follows.

- **D1** unchanged: `.rcfd/revisions/<16 hex>`, created by `keep`, never replaced; other bytes under the name are an error.
- **D2'** `edit_case`, `new_case` and `start_run {new_case}` keep the bytes they wrote. `define_region` does not (finding 2).
- **D3'** `validate_case` stores its result as `.rcfd/revisions/<16 hex>.validation.json` (`{revision, case, kind, ok,
  counts, diagnostics}`, atomically, replacing the earlier result of that revision) when the bytes it checked are a kept
  revision, and otherwise writes nothing. This is c2 as it is written: the result is stored with the revision; a file no
  accepted write made has none until `start_run` keeps it. A server started read-only stores nothing (`policy.rs`: "Read
  tools never change state" and the read-only mode refuses every write). The reply is unchanged.
- **D4''** The gate runs for `case` and `new_case`, flow and solid, not for `dry_run` or `from_run`, after the refusals of
  the arguments, the site, the path and `set` (codes and messages of today) and before the case is read for its plan: the
  file's bytes are read, kept, validated and recorded. A case text that today's reading refuses with 1003 is now refused by the gate, with the same code and with
  `validate_case`'s coded diagnostics. A refusal is `1003`, `data: {revision, errors, warnings, diagnostics}`, `diagnostics`
  the error-level ones (as many as fit half of `TEXT_BUDGET`, the rest counted in `diagnostics_omitted`), `created` when
  the call made the case (the case stays; it was an accepted write). The message names the first ten. A revision that
  cannot be kept is an error and nothing is queued. The text is read as JSON when it starts with `{`, as `rcfd run` and
  the start plan read it. **Left out** (finding 3): with `store: "none"`, a text that is no TOML or JSON document at all is
  still queued as today, where the solver refuses it. Nothing can be computed from such a text.
- **D4' reply**, **D6'** (the input property and its text) and **D7** (the a2 strip block: `validation` taken out, type
  `boolean`) as the older record. `validation` with `from_run` is -32602; with `dry_run` it is ignored.
- **D5** `Workspace::trash_revision(hash, reason)`: the revision and its record go as one trash item (path
  `.rcfd/revisions`, the two files as its parts, kind `revision`), so `restore_trash` brings both back.

Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): D3', the read-only rule in it,
and the form of the trash item. Each keeps existing tests unedited and follows the acceptance's words.

## Checks

New test file `crates/rcfd-mcp/tests/case_revisions_f1034.rs` (header `ADR 1250`, `F-1034`), through the `rcfd-mcp` binary
in project mode with the real runner, and a unit test in `crates/rcfd-workspace/src/revisions.rs`. Each prints its
numbers and `met` or `MISSED` before its assertion. No limit of the older records is changed; R1's eleven writes and R4's
"all" are split into a part that is built and a part that is a known miss.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | c1 | `r1_every_accepted_write_keeps_its_revision`: `new_case` by each of its 5 sources, 3 `edit_case`, 1 `start_run {new_case}`: the journal line's hash names a revision whose bytes equal the file written; a refused `edit_case` (1200), a refused `define_region` and an `edit_case` dry run add none | with R1b 11 of 11 (here 9 of 9); 0 added by the 3 refused or dry calls | the acceptance (c1) | 9 of 9; 0 | 1 | code verification |
| R1b | c1 | `r1b_define_region_keeps_its_revision_known_miss` (ignored): 2 `define_region` writes (create, append) as R1 | 2 of 2 | the acceptance (c1) | 0 of 2, a miss | 0 | code verification |
| R2 | c1 | `revisions::tests::keep_never_replaces` (unit): equal bytes leave the file's bytes and modified time; other bytes under the name are an error and write nothing | as stated | the acceptance (c1, immutable) | as stated | 1 | code verification |
| R3 | c2 | `r3_validate_case_result_is_stored_with_its_revision`: c01 and b05 made by `new_case`: the record's revision is the hash of the bytes checked, its counts and diagnostics the reply's; a copied-in case and a read-only server store nothing | equal; 0 files | the acceptance (c2) | equal; 0 | 1 | code verification |
| R4 | c3 | `r4_start_run_refuses_a_revision_with_an_error`: every seeded case with `ok` false, with and without `validation: true`: 1003, `data.diagnostics` equal to `validate_case`'s error-level ones (code and path), no run folder, no run line in the journal, no runner; b08 and b09 are started; a text that is no document is refused without `store` | all refused; 0 queued; 0 differences | the acceptance (c3) | 13 of 13, twice | 1 | code verification |
| R4b | c3 | `r4b_a_text_that_is_no_document_is_refused_with_store_none_known_miss` (ignored) | refused with 1003; 0 queued | the acceptance (c3) | queued, a miss | 0 | code verification |
| R5 | c4 | `r5_clean_cases_start_with_the_same_bytes_as_the_base` (ignored, needs `F1034_BASE_BIN`, the folder of the base programs): the 11 cases, each started by the base, by the head, and by the head with `validation: true`, in equal projects: `run.json` without `id`, `created`, `case_source` and `case_dir`, `case.snapshot` and the files of `cases/` equal; the head reply without `validation` equal to the base reply but for the run id; with it, the base keys plus `validation`, `revision` the hash of the case bytes, `errors` 0, `warnings` `validate_case`'s count; sod run to its end in base and head, its `residuals.jsonl` and field store equal; `validate_case` of the 11 and the 17 seeded cases: head reply equal to the base reply | 11 of 11; 28 of 28; 0 differences | the acceptance (c4, c2); the tolerance table, row "Bit-identity of default output" (exact) | 11 of 11; 28 of 28 | 1 | unchanged default output |
| R6 | c5 | `r6_a_revision_leaves_only_through_the_trash`: `trash_case` leaves the revisions; `trash_revision` moves one with its record; `list_trash` lists it, kind `revision`; `restore_trash` brings back equal bytes; `empty_trash` removes it for good; `revisions.rs` above its tests has no `remove_file`, `remove_dir`, `remove_dir_all` or `rename` | as stated; 0 calls | the acceptance (c5) | as stated | 1 | code verification |
| R7 | c4 | `r7_the_reply_field_is_opt_in`: without `validation` and with `false` equal reply keys, no `validation`; with `true` one key more; with `from_run` -32602 and nothing queued | as stated | the maintainer's answer of 2026-12-05 | as stated | 1 | code verification |
| G1 | c6 | `git diff` base to head of `golden/start_run_project_f1002.json`, parsed: without `inputSchema.properties.validation` the head text equals the base text byte for byte as serialised | 1 key added; 0 other differences | the acceptance (c6) | as stated | 1 | unchanged default output |
| E1 | c4, c6 | the existing files below, each once, unedited but for G1 and D7 | 0 failed; ignored as at the base | rule 2; rule 7 | 0 failed | 1 | unchanged default output |
| DE | c4 | `cargo test --release --lib -p rcfd-workspace -p rcfd-mcp`; `cargo test -p rcfd-api --release --test baseline_hashes` | 0 failed; ignored as at the base | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| N1 | c4, c6 | `git diff --name-only` base to head names only the owned files; of existing files under `crates/*/tests` only G1's golden and D7's block differ | as stated | rule 2; rule 3 | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

**E1**, every existing test file of the two crates that calls one of the seven commands, and the list tests. `rcfd-mcp`:
`build_mesh_f1088`, `canvas_live_f979`, `canvas_process_f978`, `case_facts_adr0737`, `define_region_f1027`,
`edit_case_refused_f978`, `edit_hook_f275`, `export_view_f996`, `feed_f273`, `golden_every_tool_f1001`,
`inspect_mesh_recipe_f1089`, `list_features_f1026`, `new_simulations_f271`, `project_list_f270`, `project_runs_w48f`,
`project_w48f`, `replace_hold_f978`, `rotor_rules_f1033`, `run_records_adr0734`, `runner_stdio_w48l`, `sites_adr0739`,
`start_run_default_plan_adr0741`, `start_run_golden_f1002`, `start_run_store_description_f862`, `structural_run_f990`,
`tool_list_f275`, `trash_adr0736`, `validate_case_corrected_f1032`, `validate_case_f1032`,
`validate_case_feature_rules_f1116`. `rcfd-workspace`: `feed_replay_f275`, `journal_f273`, `mesh_f272`, `new_case_f271`,
`new_case_file_f998`, `save_f270`, `stop_f834`, `store_runs_f834`.

**Owned files, and no other:** this ADR; `crates/rcfd-workspace/src/` `revisions.rs` (new), `lib.rs` (module line and
text), `write.rs`, `create.rs`, `runs.rs`, `trash.rs`; `crates/rcfd-mcp/src/project.rs` and `lib.rs` (the read-only rule);
`crates/rcfd-mcp/tests/case_revisions_f1034.rs` and `case_revisions_f1034.mutation.patch` (new);
`crates/rcfd-mcp/tests/golden/start_run_project_f1002.json` (G1) and `crates/rcfd-mcp/tests/project_list_f270.rs` (D7),
each in a commit of its own; `docs/mcp-tools.md` (the rows of `validate_case` and `start_run`);
`docs/roadmap/proposals/1250-F-1034.json`.

**The registered run** is local, each command once, on the head after the G1 and D7 commits; no hosted run of its own.
Light test binaries that do not depend on each other may run side by side. Set-up: `cargo build --release -p rcfd-cli -p
rcfd-runner -p rcfd-mcp` and `-p rcfd-workspace --bins`. Then R2, R1, R3, R4, R6, R7; R5, R1b and R4b by name with
`--ignored`; E1; DE; the mutations; `python scripts/fmt_check.py rcfd-workspace rcfd-mcp`; `cargo clippy -p rcfd-workspace
-p rcfd-mcp --all-targets -- -D warnings`; `git apply --check` of every `*.mutation.patch`; `docs_site`; G1; N1; the
proposal check; `python scripts/process_report.py --check`.

## Negative controls and mutations (rule 16)

Controls: the refused and dry calls of R1, the copied-in case and the read-only server of R3, b08 and b09 in R4, and R7.
Each mutation is run once in one `git archive` copy of the code commit in the scratch folder, with a target folder of its
own that is empty at the start, the text checked present, compiled first, and restored before the next.

| Id | Mutation | Caught by |
|---|---|---|
| MU1 | `edit_case` does not call `keep` | R1 |
| MU2 | the gate counts only VC100 as an error | R4 |
| MU3 | `validate_case` does not store its result | R3 |
| MU4 | `keep` replaces an existing file | R2 |
| MU5 | the reply's `validation.revision` is the hash of the empty text | R7 (it compares the hash too) |
| MU6 | `trash_case` also removes the case's revision | R6 |
| MU7 | the reply gains `validation` on every call | R7 |
| MU8 | `validate_case` stores a result for bytes that are no revision | R3 |

MU2 is committed as `crates/rcfd-mcp/tests/case_revisions_f1034.mutation.patch`.

## Decision rule

Done if every clause holds in the registered run with no amendment, the defaults are bit-identical and each mutation is
caught; partial otherwise. R1b and R4b are misses by findings 2 and 3, so the outcome expected is partial.

## Not covered

Entries of `set`: the gate checks the case file, so an error a `set` entry brings is found by the run as today, and a file
error that a `set` entry would mend is refused. A write of the file between the gate's reading and the submission. The
Studio's `save_case`, `from_run`, and the runs of design studies (they submit without `start_run`). The Studio's own tests
are not run (no file of it is touched). The gate builds the case's mesh, so `start_run` answers later on a large mesh.

## Open questions for the maintainer

1. **`define_region` revisions (c1).** (a) approve one line in `three_calls` of `define_region_f1027.rs` that leaves
   `.rcfd/revisions/` out of the files that may not change, and `define_region` calls `keep`; (b) leave `define_region` out
   of c1. Recommended: (a), the revision is this item's purpose and the test's meaning (no other project file changes) holds.
2. **A text that is no document with `store: "none"` (c3).** (a) approve that the last control of
   `default_plan_case_by_case` in `start_run_default_plan_adr0741.rs` expects 1003 and no new run folder, and the exception
   in D4'' goes; (b) keep the exception. Recommended: (a), it is the answer "the gate always runs" without a remainder.
3. **The description of `validate_case`** says "without running it or writing anything", which D3' makes inexact: it may
   write its result under `.rcfd/revisions/`. (a) approve the changed sentence in `project.rs` and in
   `golden/tools_list_project_f270.json` (a changed golden entry, not an additive one); (b) leave it. Recommended: (a).

## Addendum 1: amendment, two defective test set-ups (2026-12-21)

Written after the first run of R1 to R7 at d5f8cc359 and before any corrected run. Nothing above is changed, no limit is
changed and no library code is changed. Two registered runs missed:

- **R6**: `emptied` false, every other part as stated. The test trashes the case with `trash_case` first and at the end
  requires `.rcfd/trash` to hold no file at all; `empty_trash` was asked for the revision's token only, so the case's own
  item was rightly still there (the folder listing of the run shows that one token, `a.toml`, and not the revision's).
- **R5**: `validate_case` replies equal 27 of 28; the 11 cases, the replies of `start_run`, the records and sod's results
  equal. The one reply is b03's (a mesh file that does not exist), whose message holds the absolute path of the project
  folder, and the two projects lie in two folders. Asked with one project (`diff28.py` in the scratch folder), the base
  program against itself on the two folders differs in the same one reply, and base and head on one folder in none.

Both are defects of the set-up. Corrected tests, limits as registered: `r6a_a_revision_leaves_only_through_the_trash`
requires that after `empty_trash` no file of the revision's token is left and that the case's item is;
`r5a_clean_cases_start_with_the_same_bytes_as_the_base` asks the base program's `validate_case` about the head's project.
`r6_...` and `r5_...` stay as ignored records of these runs. MU6 is caught by R6a. Each corrected test is run once.
