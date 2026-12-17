# ADR 1147: F-1009 and F-1161 registration: show_view's description and docs/mcp-tools.md name plot {case} and field {case, field}; the section says the exported page draws the picture kinds

Status: **REGISTERED 2026-12-16, written before any code of F-1009 and F-1161 and before any run of their checks.**
Before this text nothing of either item was written, compiled or run. Results go in the addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1009-show-view-names-panels.md` ([the brief](briefs/f1009-show-view-names-panels.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1009-show-view-names-panels`,
base `0f060bf39564766c0ab196215671c1075fe3beb2` (the brief's commit). Scratch folder
`E:/projects/cfd/w49i-work/f1009-show-view-names-panels-scratch`, its `target` folder the cargo target of this work alone.
Parents: [ADR 0859](0859-f986-registration-plot-and-field-panels-that-follow-a-cases-newest-run.md) (F-986, the two forms;
its question 3, option (a), entered F-1009), [ADR 0862](0862-f1007-registration-show-view-section-names-every-panel-form.md) (F-1007,
the section's test), [ADR 0860](0860-f1005-registration-show-view-description-names-picture-and-mesh-picture.md) (F-1005, the description's
test) and [ADR 1070](1070-f1006-registration-adr-1040-on-the-current-base.md) (F-1006, whose follow-up is F-1161).

Size (agent): done; 0; 0; 0; 160000

## How this work came to cover two items

The agent first stopped before registering (twice, reported to the lead): every way of naming the two forms breaks
existing tests that pin show_view's description and the section byte for byte or count their forms, F-1161's acceptance
asks for an edit of an existing spec's comments, and three committed mutation patches carry the pinned text as context.
The lead put the questions to the maintainer and relayed the answers, which this registration quotes:

- The maintainer, 2026-12-16, to the lead's question "May I have the pinned texts and form counts in
  `crates/rcfd-mcp/tests/show_view_description_f1005.rs` and `crates/rcfd-mcp/tests/show_view_section_f1007.rs` edited,
  so one agent can do F-1009 and F-1161 together?": "yes, edit the show_view tests and do F-1009 with F-1161".
- The maintainer, 2026-12-16, to the lead's question "May I have the comments at lines 11, 43 and 381 of
  `apps/studio-web/tests/e2e/quiet-f995.spec.ts` edited, and the three `show_view` mutation patches plus
  `crates/rcfd-fv/tests/vof_dambreak_amg.mutation.patch` re-made against the changed code with the same mutation?"
  (the lead's recommendation: both yes): "take your reccomendations".

The allowance, as the lead set it out: the pinned texts (`OLD`, `T`, `I`, `FORMS`) and the form counts of the two test
files, changed only as far as the two new forms and F-1161's sentence require, each line listed below as old and new
value, no assertion removed, no comparison loosened; the comments (comments only) at lines 11, 43 and 381 of
`quiet-f995.spec.ts`, its line 44 and every other line untouched; the three show_view patches re-made against the new
text with the same mutation and the same `# expect-fail:` line, each shown to apply and to fail its test at the head. The
dam-break patch is another agent's and is not touched here.

## The items

F-1009, its acceptance read from `docs/roadmap.json` with a script (the item's record only):

> Every limit not stated here is registered in the ADR before the run. The description of show_view and the show_view section of docs/mcp-tools.md name the forms plot {case} and field {case, field} of ADR 0859 with their keys; the project golden changes only in show_view's entry, its diff shown in the ADR and re-recorded by the lead; every other entry and every default unchanged.

Clauses: **a1** the description names `plot {case}` and `field {case, field}` with their keys; **a2** the section names
them with their keys; **a3** the project golden changes only in show_view's entry, its diff in this ADR; **a4** every
other entry and every default unchanged.

F-1161 (no note; named by ADR 1070's follow-up, line 310, from its finding 3):

> Every limit not stated here is registered in the ADR before the run. With the maintainer's allowance to edit pinned text and an existing spec's comments: the sentence of the show_view section of docs/mcp-tools.md that says export_view refuses the picture kinds, and the comments of quiet-f995.spec.ts that say so, state that the exported page draws them (ADR 1070), with show_view_section_f1007.rs's pinned text and its other sections byte for byte unchanged as the maintainer allows, and docs_site passing.

Clauses: **b1** the section's sentence says the exported page draws the picture kinds (ADR 1070); **b2** the comments of
`quiet-f995.spec.ts` say so; **b3** `show_view_section_f1007.rs`'s pinned text and its other sections byte for byte
unchanged as the maintainer allows; **b4** `docs_site` passes.

What F-1161 asks beyond F-1009: b1 (a different sentence of the same section), b2 (a Studio spec's comments) and b4.
Where they overlap, one edit serves both: the section's text and `show_view_section_f1007.rs`'s `OLD` and `I` are each
edited once, for both items, and b3 is the same check as the line list of D4 below.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. Of `docs/roadmap.json` the records of F-1009, F-1161, F-1006,
F-986 and F-1007. ADR 0859 findings 1 to 7 and D1 to D3 (the forms' keys: `plot` {`kind`, `title`?, `case`};
`field` {`kind`, `title`?, `case`, `field`}, no `snapshot`; `export_view` draws `plot {case}` for the newest run); ADR
1070 findings 1 to 7 and D1 to D5 (the exported page draws `picture`, `mesh_picture` and, by D4, a field panel of a case
for its newest run); `crates/rcfd-mcp/src/project.rs` lines 610 to 634; `crates/rcfd-mcp/tests/show_view_section_f1007.rs`
whole; `show_view_description_f1005.rs` lines 1 to 20 and 72 to 80 and its outline; `show_view_description_f987.rs` lines
1 to 12 and its outline; the three mutation patches of those files (each applies at the base, `git apply --check`;
the F-987 patch deletes " or mesh {case} (the mesh of a case under cases/)" from the description, the F-1005 patch
deletes ", mesh_picture {mesh: an entry of list_meshes that reads as a mesh} (the picture of that mesh)", the F-1007
patch deletes the `setting` phrase of the section's three lines from "`monitor`: a report" to "under `settings`);");
`docs/mcp-tools.md` lines 292 to 321; `apps/studio-web/tests/e2e/quiet-f995.spec.ts` lines 1 to 50 and 371 to 385;
`apps/studio-web/package.json` scripts; the golden `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` (one line,
no final newline; show_view's description, as `json.dumps` writes it without ASCII escapes, occurs in it once).

### The search for other pins (before this registration)

`git grep -l -F` over `crates`, `apps/studio-web` and `docs/mcp-tools.md` for "Each panel is {kind, title?}",
"plot {run} (the residuals)", "followed in the case's newest run", "Claude's canvas). view is a view", "`plot`" and
"The view specification of": the source (`project.rs`, `docs/mcp-tools.md`, `crates/rcfd-workspace/src/view.rs` for
"`plot`" in its own messages, not a pin of the description), the golden, `show_view_description_f987.rs` (phrase checks
only, all still present after this work; its `OLD` is the text before F-987 and is not compared with the live text),
`show_view_description_f1005.rs`, `show_view_section_f1007.rs` and the three mutation patches. Nothing under
`apps/studio-web` holds the description's or the section's text. Every pin found is inside the allowance.
`quiet-f995.spec.mutation.patch` (under `tests/unit`) patches another file and is not affected.

## Design

### D1. The description (`crates/rcfd-mcp/src/project.rs`, show_view's `description` string only)

Two insertions, nothing else changed:

- after `field {run, field: a stored field, snapshot?: index, default the last}` (its first occurrence, the `field`
  panel; the `picture` panel's text has `last,` not `last}`), insert
  ` or field {case, field: a field the case stores, no snapshot} (the latest snapshot of the case's newest run)`;
- after `plot {run} (the residuals)`, insert ` or plot {case} (the residuals of the case's newest run)`.

The keys are ADR 0859 D1's. The panel forms of the description, as `show_view_section_f1007.rs`'s parser reads them,
become 15: `case`, `run`, `field` (`run`), `field` (`case`), `mesh` (`mesh`), `mesh` (`case`), `plot` (`run`), `plot`
(`case`), `monitor` (`run`), `monitor` (`case`), `table`, `setting`, `process`, `picture`, `mesh_picture`.

### D2. The section (`docs/mcp-tools.md`)

- F-1161 (b1): the two lines
  "`mesh_picture` {`mesh`: an entry of `list_meshes` that reads as a mesh}; `export_view` refuses both (1003 at" /
  "`panels[i].kind`)." become
  "`mesh_picture` {`mesh`: an entry of `list_meshes` that reads as a mesh}; the page `export_view` writes draws both" /
  "(`[ADR 1070](adr/1070-f1006-registration-adr-1040-on-the-current-base.md)`, F-1006)."
- F-1009 (a2): after the line "(the panels chosen for the category of the run's case); `run` and `panels` together are
  refused at `panels`." four lines are inserted:

```
[ADR 0859](adr/0859-f986-registration-plot-and-field-panels-that-follow-a-cases-newest-run.md) (F-986) adds `plot`
{`case`: a `.toml` or `.json` file under `cases/`, in place of `run`} (the residuals of the case's newest run) and
`field` {`case`, `field`: a field the case stores, in place of `run`, with no `snapshot`} (the latest snapshot of the
case's newest run, followed while it runs); the page `export_view` writes draws each for the case's newest run.
```

No other line of `docs/mcp-tools.md` changes.

### D3. The spec's comments (`apps/studio-web/tests/e2e/quiet-f995.spec.ts`, F-1161 b2)

| line | old | new |
|---|---|---|
| 11 | `// - E3: each of those views but the picture kinds' (shown in the Studio only, F-984) exported by export_view, opened offline in a window of 1440 by 900 and read the same way.` | `// - E3: each of those views but the picture kinds' (the exported page draws them since ADR 1070, F-1006; this spec does not export them) exported by export_view, opened offline in a window of 1440 by 900 and read the same way.` |
| 43 | `/** Whether export_view draws the view: every view but the picture kinds' (F-984, shown in the Studio only). */` | `/** Whether this spec exports the view: every view but the picture kinds' (F-984; the exported page draws them since ADR 1070, F-1006, but this spec does not export them). */` |
| 381 | `    // the picture kinds are shown in the Studio only (F-984): export_view refuses them` | `    // the picture kinds (F-984): the exported page draws them since ADR 1070 (F-1006); this spec does not export them` |

Line 44 (`EXPORTED`) and every other line stay: the spec still does not export the picture view, so its behaviour is
unchanged; the comments now say why without saying the page refuses them.

### D4. The edited lines of the two pinned test files (the maintainer's allowance)

`crates/rcfd-mcp/tests/show_view_description_f1005.rs`:

- line 13, `OLD`: the text gains D1's two insertions at the same places (old: the description at 44dfba15; new: that
  text with ` or field {case, field: a field the case stores, no snapshot} (the latest snapshot of the case's newest
  run)` after the field panel's `default the last}` and ` or plot {case} (the residuals of the case's newest run)` after
  `plot {run} (the residuals)`). `T` is unchanged (D1 inserts nothing inside it). d2 still compares byte for byte.

`crates/rcfd-mcp/tests/show_view_section_f1007.rs`:

- `OLD`, its lines 35 and 36 (file lines): old "`mesh_picture` {`mesh`: an entry of `list_meshes` that reads as a mesh};
  `export_view` refuses both (1003 at" / "`panels[i].kind`)."; new: D2's two F-1161 lines.
- `I`: the four lines of D2's F-1009 insertion appended after its last line (before `"#;`). u1 still compares byte for
  byte.
- `FORMS`: the type `[(&str, &str); 13]` becomes `[(&str, &str); 15]`; `("field", "case"),` inserted after
  `("field", "run"),` and `("plot", "case"),` after `("plot", "run"),`.
- `n1_flat`: the expected missing forms of `OLD`, 4 to 6: `[("mesh","case"), ("monitor","case"), ("setting","case"),
  ("process","case")]` becomes `[("field","case"), ("mesh","case"), ("plot","case"), ("monitor","case"),
  ("setting","case"), ("process","case")]` (the description's order; the two new forms are in `I`, not in `OLD`).
- `n2_flat`: `assert_eq!(forms.len(), 14)` becomes `assert_eq!(forms.len(), 16)`.

Not edited, as rule 2 keeps them: the ignored records `n1_old_section_misses_the_new_forms_known_miss` (its 4) and
`n2_added_form_is_missed_known_miss` (its 14), which stay ignored with their limits as recorded; the head comment and
`s1`'s doc comment ("the 13 forms of finding 1"), which are comments outside the allowance and keep the number of
ADR 0862's finding. Nothing else of either file changes.

### D5. The three mutation patches, re-made

Each patch is made again with `git diff` after applying the same deletion by hand to the head's file, with its first
line unchanged: `show_view_description_f987.mutation.patch` (delete " or mesh {case} (the mesh of a case under
cases/)"), `show_view_description_f1005.mutation.patch` (delete ", mesh_picture {mesh: ... (the picture of that mesh)"),
`show_view_section_f1007.mutation.patch` (the `setting` phrase as before). The old and new diffs are given in the
addendum.

### D6. A new test file, `crates/rcfd-mcp/tests/show_view_case_forms_f1009.rs`

It checks the keys in full (the edited tests check a form's first key only) and F-1161's texts:

- `c1_description_names_plot_and_field_of_a_case`: the live project-mode description (from the `rcfd-mcp` binary, as
  the F-1007 test reads it) contains `plot {case} (the residuals of the case's newest run)` and
  `field {case, field: a field the case stores, no snapshot} (the latest snapshot of the case's newest run)`.
- `c2_section_names_them_with_their_keys`: the section, its whitespace made single spaces, contains
  "`plot` {`case`: a `.toml` or `.json` file under `cases/`, in place of `run`}" and
  "`field` {`case`, `field`: a field the case stores, in place of `run`, with no `snapshot`}".
- `c3_section_says_the_page_draws_the_pictures`: the flat section contains "the page `export_view` writes draws both
  (`[ADR 1070](adr/1070-f1006-registration-adr-1040-on-the-current-base.md)`, F-1006)." and not "`export_view` refuses
  both".
- `c4_quiet_spec_comments_say_the_page_draws_them`: in `quiet-f995.spec.ts`, "ADR 1070" 3 times, "shown in the Studio
  only" 0 times (3 at the base), "export_view refuses them" 0 times (1 at the base).
- `n1_negative_controls`: the checks' functions report both phrases missing from the live description with D1's two
  insertions removed, both missing from the section with D2's four lines removed, and c3's failure on the section with
  F-1161's old sentence put back.

### D7. The golden (its own last commit)

In `tools_list_project_f270.json` show_view's description is replaced by the new one (the same string as the source,
written as `json.dumps` writes it without ASCII escapes); the file's other bytes are unchanged. The diff is the two
insertions of D1 in that string; the addendum shows it. This is the last commit of the work, alone.

No Rust code other than the description string, no schema, no other tool's entry, no CLI text, no case or solver file
changes; `baseline_hashes` is not run because no solver source changes.

## Checks (rule 14)

Base `0f060bf39`, head the last commit. Every row is run once, at the head, in release, `CARGO_BUILD_JOBS=2`, the
scratch target.

| row | clause | check | limit | source of the limit | estimate | margin | kind |
|---|---|---|---|---|---|---|---|
| R1 | a1 | `show_view_case_forms_f1009` c1 | 0 of 2 phrases missing | F-1009 acceptance | 0 | exact | code verification |
| R2 | a2 | c2 | 0 of 2 missing | F-1009 acceptance | 0 | exact | code verification |
| R3 | a1, a2 | `show_view_section_f1007` s1, s2_flat, s3, s4_flat, u1, n1_flat, n2_flat (D4's values) | all pass: 15 forms exactly, 0 of 15 missing, section minus `I` equal to `OLD` byte for byte | F-1007 acceptance and the maintainer's allowance | pass | exact | code verification |
| R4 | a1, a4 | `show_view_description_f1005` d1, d2, d3, n1; `show_view_description_f987` all | all pass (d2: the description minus `T` equal to `OLD` byte for byte) | F-1005 and F-987 acceptances | pass | exact | unchanged default output |
| R5 | a3, a4 | a script over `git show <base>:` and the head's golden: parsed, every tool entry but show_view equal, show_view's entry equal but for `description`, which equals the source's string; the file's bytes outside that string equal | 0 differences | F-1009 acceptance | 0 | exact | unchanged default output |
| R6 | a3, a4 | every test of rcfd-mcp, `cargo test -p rcfd-mcp --release` (the golden tests among them) | every test passes, or a failing test also fails at the base `0f060bf39` with the same message (then not this work's) | the brief (registered run); rule 7 | 0 failures | exact | unchanged default output |
| R7 | b1 | c3 | pass | F-1161 acceptance | pass | exact | code verification |
| R8 | b2 | c4, and a script over `git diff -U0 <base> HEAD -- quiet-f995.spec.ts`: changed lines exactly 11, 43 and 381, each old and new line a comment (after leading spaces, `//` or `/**`) | 3 lines, all comments | F-1161 acceptance; the maintainer's allowance | 3 | exact | code verification |
| R9 | b3 | a script over `git diff -U0 <base> HEAD` of the two pinned test files: the changed lines are D4's list and no others | 0 lines outside D4 | F-1161 acceptance and the maintainer's allowance | 0 | exact | code verification |
| R10 | b4 | `cargo test -p rcfd-cli --release --test docs_site` | pass | F-1161 acceptance | pass | exact | code verification |
| R11 | a4 | `git diff --stat <base> HEAD`: only the files of D1 to D7, this ADR and the two proposal files | no other file | the brief's owned files and the allowance | 0 | exact | unchanged default output |
| R12 | rule 7 | `cargo fmt -p rcfd-mcp --check`, `cargo clippy -p rcfd-mcp --all-targets -- -D warnings` | clean | rule 7 | clean | exact | code verification |
| R13 | rule 9 | `python scripts/roadmap_proposals.py check --start 1209` | pass | rule 9; the lead's start number | pass | exact | code verification |
| R14 | rule 7 | `python scripts/process_report.py --check` | no failure but a generated file not current | rule 7 | pass | exact | code verification |

Not run, with the reason: `baseline_hashes` (no solver source changes, rule 3); the Studio's `npm test` and its
typecheck (the only change under `apps/studio-web` is the text of three comment lines, which R8 checks as comments; no
line of code changes; the e2e suite needs a built Studio and the shared machine); a full gate on GitHub (registered as not
needed by the brief: the hosted runners are saturated; the registered run is this local one; nothing is pushed).

## Negative controls and planned mutations (rule 16)

Each on a scratch copy of the head (`git worktree`-free: the change is applied in the worktree, the named tests run,
then `git checkout` of the file restores it), run once:

| id | mutation | expected to fail |
|---|---|---|
| M1 | delete ` or plot {case} (the residuals of the case's newest run)` from the description | `show_view_section_f1007` s1 (15 forms) and n2_flat (16); `show_view_description_f1005` d2; `show_view_case_forms_f1009` c1 |
| M2 | delete ` or field {case, ...} (the latest snapshot of the case's newest run)` from the description | as M1 |
| M3 | delete "`plot`" / "{`case`: ... in place of `run`} (the residuals of the case's newest run) and" from the section (the form dropped) | `show_view_section_f1007` s2_flat and u1; c2 |
| M4 | delete the `field` form's line from the section | `show_view_section_f1007` s2_flat and u1; c2 |
| M5 | put back F-1161's old sentence in the section | c3; `show_view_section_f1007` u1 |
| M6 | put back line 381's old comment in the spec | c4 |

N1 is the test `n1_negative_controls` (D6). M1 is committed as
`crates/rcfd-mcp/tests/show_view_case_forms_f1009.mutation.patch`, its first line
`# expect-fail: cargo test -p rcfd-mcp --release --target-dir target/mutation --test show_view_case_forms_f1009`. The
three re-made patches (D5) are each applied at the head and their named test run, which must fail.

## Decision rule

Done for F-1009 if R1 to R6, R11 and R12 are met at the head with no amendment, each of M1 to M4 is caught by a test
named in its row, and the committed and re-made patches apply and fail their tests; partial otherwise. Done for F-1161 if
R7 to R10 are met with no amendment and M5 and M6 are caught; partial otherwise. The golden's show_view entry is this
work's edit; the lead accepts or re-records it at the merge (the brief).

## What is not covered

The Studio's behaviour (no code there changes), the e2e spec run, any wording of show_view's description beyond the two
forms, the head comment of `show_view_section_f1007.rs` (it keeps ADR 0862's count of 13), and the dam-break patch.

## Amendment 1 (2026-12-16): R6's set-up, written before the corrected run

**The run as registered.** R6, `cargo test -p rcfd-mcp --release --no-fail-fast` in the scratch target at the head
`9439300af` with D7's golden edit in the working tree (its bytes as committed later), made once: 279 passed, 44 failed,
58 ignored; exit 101. The four test files of this work passed: `show_view_case_forms_f1009` 5 of 5,
`show_view_section_f1007` 7 of 7 (4 ignored records), `show_view_description_f1005` 4 of 4,
`show_view_description_f987` 3 of 3. Each of the 44 failures, read in the log, panics in `tests/common/mod.rs:147` with
"`<target>\release\rcfd.exe` missing: the project run tools need it next to rcfd-mcp (cargo build -p rcfd-cli -p
rcfd-runner)" (41) or "... the CLI checks need it next to rcfd-mcp (cargo build -p rcfd-cli)" (3), in 19 files:
`adopt_f288`, `canvas_process_f978`, `case_facts_adr0737`, `design_journal_f274`, `design_runner_f274`,
`design_runner_f287`, `feed_f273`, `mesh_setup_f272`, `project_runs_w48f`, `replace_hold_f978`, `run_records_adr0734`,
`runner_stdio_w48l`, `sites_adr0739`, `solid_nl_transient_f1144`, `solid_tools_f405`,
`start_run_default_plan_adr0741`, `structural_run_f990`, `validate_case_corrected_f1032`, `validate_case_f1032`. No
failure has another message.

**The defect.** The set-up, not the work: a fresh target folder holds no `rcfd.exe` or `rcfd-runner.exe`, which
`cargo test -p rcfd-mcp` does not build and those tests need beside `rcfd-mcp.exe` (their own message names the
command). R6's row as registered is recorded as missed on its set-up.

**The correction.** R6', made once at the same head with the same working tree: first
`cargo build --release -p rcfd-cli -p rcfd-runner` in the same scratch target, then
`cargo test -p rcfd-mcp --release --no-fail-fast`. Its limit is R6's, unchanged: every test passes, or a failing test
also fails at the base `0f060bf39` with the same message. The decision rule is unchanged; by it, an amendment to a row
of F-1009 makes F-1009 partial unless the lead decides otherwise at the merge.

## Addendum 1: results (2026-12-16)

Commits: `f779bf56f` the registration, alone; `9439300af` the code, the docs, the spec's comments, the edited tests, the
new test and the four patches; `fbbfe3c72` amendment 1; then this addendum with the two proposal files; last, alone,
D7's golden edit. Every run below was made once, at the code of `9439300af` (the later commits change only this ADR, the
proposals and the golden, whose bytes were in the working tree for R6 and R6'), in release, `CARGO_BUILD_JOBS=2`, the
scratch target.

| row | measured | limit | met |
|---|---|---|---|
| R1 | c1: 0 of 2 missing | 0 | met |
| R2 | c2: 0 of 2 missing | 0 | met |
| R3 | `show_view_section_f1007` 7 of 7 pass (s1 15 forms as `FORMS`, s2_flat 0 of 15 missing, s3, s4_flat, u1 byte for byte, n1_flat 6, n2_flat 16), its 4 ignored records still ignored | all pass | met |
| R4 | `show_view_description_f1005` 4 of 4 (d2 byte for byte), `show_view_description_f987` 3 of 3 | all pass | met |
| R5 | 81 tools at base and head, only show_view differs, only in `description`, which equals the source's; the golden's bytes outside that string equal | 0 differences | met |
| R6 | as registered: 279 passed, 44 failed, 58 ignored; all 44 "rcfd.exe missing" (set-up) | every test passes or fails at the base alike | missed on its set-up (amendment 1) |
| R6' | 322 passed, 1 failed, 58 ignored; the failure `structural_run_f990` s1_s2_s3 "rcfd-solid-run.exe missing (cargo build -p rcfd-workspace --bins)"; at the base `0f060bf39` (a detached checkout in the scratch folder, rcfd-cli and rcfd-runner built as for R6', its own target) the same test fails with the same message | as R6 | met |
| R7 | c3 passes | pass | met |
| R8 | c4 counts [3, 0, 0]; `git diff -U0` of the spec: lines 11, 43 and 381 only, each old and new line a comment | 3 comment lines | met |
| R9 | the two pinned files' diffs: `show_view_description_f1005.rs` line 13 (`OLD`); `show_view_section_f1007.rs` lines 35 and 36 (`OLD`), 4 lines added to `I`, `FORMS` 13 to 15 with its two lines, `n1_flat` 2 lines added, `n2_flat` 14 to 16; nothing else | D4's list | met |
| R10 | `docs_site`: `markdown_subset` ok, `docs_site_builds_with_no_broken_links` FAILED: 2 links of this ADR's own text do not resolve (D2's and D6's quotation of the section's link to ADR 1070 is read as a link from `docs/adr/`, so it points to `adr/adr/1070-...`); no other broken link in 1526 pages and 6662 links | pass | **missed** |
| R11 | the files changed are D1 to D7's, this ADR and `docs/roadmap/proposals/1147-F-1009.json`, `1147-F-1161.json` | no other file | met |
| R12 | `cargo fmt -p rcfd-mcp --check` clean; `cargo clippy -p rcfd-mcp --all-targets -- -D warnings` exit 0 | clean | met |
| R13 | `python scripts/roadmap_proposals.py check --start 1209` on the two files: exit 0 (F-1009 todo to partial, F-1161 todo to done as first written, now partial) | pass | met |
| R14 | `python scripts/process_report.py --check`: run after the last commit, its result in the report | | see the report |

R10's miss is this ADR's text, not `docs/mcp-tools.md`: the section's own link resolves from `docs/` (docs_site names no
other page). The ADR is append-only, so the two links cannot be corrected here; R10 was run before this addendum, which
holds no link of Markdown form, so the head's docs differ from the run's only by text with no link.

### Mutations

| id | caught by (tests failed) |
|---|---|
| M1 | c1; `show_view_description_f1005` d2; `show_view_section_f1007` s1, n1_flat, n2_flat |
| M2 | as M1 |
| M3 | c2; `show_view_section_f1007` u1, s2_flat, n2_flat |
| M4 | as M3 |
| M5 | c3; `show_view_section_f1007` u1 |
| M6 | c4 |
| committed `show_view_case_forms_f1009.mutation.patch` (M1) | applies at the head; c1 fails |
| re-made `show_view_description_f987.mutation.patch` | applies; d1 fails |
| re-made `show_view_description_f1005.mutation.patch` | applies; d1, d2 fail |
| re-made `show_view_section_f1007.mutation.patch` | applies; s2_flat, s4_flat, u1, n2_flat fail |

Each re-made patch makes the same change as before (checked by a script over the old and new patches: the same deleted
text, and for F-1007 the same changed lines) with its first line unchanged; the old patches are kept in the scratch
folder.

### D7: the golden's diff

The golden is one line; its diff is show_view's description, in which these two strings are inserted (nothing else of
the file changes, R5):

```
after  field {run, field: a stored field, snapshot?: index, default the last}
insert  or field {case, field: a field the case stores, no snapshot} (the latest snapshot of the case's newest run)
after  plot {run} (the residuals)
insert  or plot {case} (the residuals of the case's newest run)
```

### Deviations

Amendment 1 (R6's set-up). R10's miss above. Not run: `baseline_hashes` (no solver source changes), the Studio's
`npm test` and typecheck (comment lines only), a full gate (registered as not needed; nothing pushed).

Size (actual): partial; 0; 0; 1; 175000.

### Decision

F-1009: partial by the registered rule, because R6 needed amendment 1. Every text, test and mutation of the item is
met; the amendment corrected only the run's set-up. F-1161: partial by the registered rule, because R10 (docs_site, its
clause b4) missed, on this ADR's own links; b1 to b3 are met and M5 and M6 are caught.

## Open questions for the maintainer

1. R10: two links in the text of ADR 1147 (sections D2 and D6) break docs_site, which the gate runs, so the merge
   would turn the gate's docs_site red. Options: (a) allow one edit of ADR 1147 above its addenda, putting the two
   quoted spans `[ADR 1070](adr/1070-...)` in code spans, and run docs_site again as a new registered run; (b) leave
   the ADR as it is and add a file at the links' target, which would be a page only for the links; (c) hold the merge.
   Recommendation: (a), the smallest change, with no effect on any test or text of either item.

## For the lead: roadmap entries

> F-1009: status partial. Note: ADR 1147, 2026-12-16, partial: show_view's description names plot {case} and field {case, field: a field the case stores, no snapshot} and the show_view section of docs/mcp-tools.md names both with their keys (ADR 0859), the edited pinned tests of F-1005 and F-1007 (15 forms) and the new show_view_case_forms_f1009 pass, the project golden differs only in show_view's description, 6 of 6 mutations caught; partial by the registered rule because R6's set-up was corrected by amendment 1.

> F-1009 gap: Missing: R6 met as first registered. Its run lacked rcfd.exe and rcfd-runner in a fresh target (44 failures, all that set-up); amendment 1's corrected run passed 322 of 323, the one failure (structural_run_f990, rcfd-solid-run.exe missing) also failing at the base with the same message. No text or test of the item is missing.

> F-1161: status partial. Note: ADR 1147, 2026-12-16, partial: on the maintainer's allowance of 2026-12-16 the show_view section of docs/mcp-tools.md says the page export_view writes draws picture and mesh_picture (ADR 1070), the comments at lines 11, 43 and 381 of quiet-f995.spec.ts say so (comments only), show_view_section_f1007.rs changed only in the allowed pinned lines and both mutations are caught; docs_site missed on two links of ADR 1147's own text (question 1).

> F-1161 gap: Missing: docs_site passing. It fails on two links in ADR 1147's own text (D2, D6), which quote the section's link to ADR 1070 and resolve from docs/adr to adr/adr/1070-...; the ADR is append-only, so the fix waits on ADR 1147 question 1. The section, the spec's comments and the pinned test are done.

## Answers of the maintainer (2026-12-16)

Relayed by the lead: to question 1, "yes to all your recommendations on the open questions", option (a).

## Addendum 2: question 1 carried out, docs_site run again (2026-12-16)

The one edit, commit `39dad4a75`, alone, above the addenda (lines 111 and 181, sections D2 and D6), nothing else of the
registration touched:

```
-  "([ADR 1070](adr/1070-f1006-registration-adr-1040-on-the-current-base.md), F-1006)."
+  "(`[ADR 1070](adr/1070-f1006-registration-adr-1040-on-the-current-base.md)`, F-1006)."
-  ([ADR 1070](adr/1070-f1006-registration-adr-1040-on-the-current-base.md), F-1006)." and not "`export_view` refuses
+  (`[ADR 1070](adr/1070-f1006-registration-adr-1040-on-the-current-base.md)`, F-1006)." and not "`export_view` refuses
```

The tests' phrases are not in this ADR (they are in the test file and the section), so no check reads these lines.

| row | measured | limit | met |
|---|---|---|---|
| R10'' | `cargo test -p rcfd-cli --release --test docs_site` at `39dad4a75`, made once: `markdown_subset` ok, `docs_site_builds_with_no_broken_links` ok, 2 of 2 | pass | met |

This addendum holds no link of Markdown form outside code, so the head's docs differ from the run's only by text with
no link.

Decision, unchanged by the registered rule: F-1161 partial (R10 missed in its registered run, met in R10'' after the
edit the maintainer allowed); F-1009 partial (amendment 1). Nothing of either item's text, tests or checks is now missing.

> F-1161: status partial. Note: ADR 1147, 2026-12-16, partial: on the maintainer's allowance of 2026-12-16 the show_view section of docs/mcp-tools.md says the page export_view writes draws picture and mesh_picture (ADR 1070), the comments at lines 11, 43 and 381 of quiet-f995.spec.ts say so (comments only), show_view_section_f1007.rs changed only in the allowed pinned lines and both mutations are caught; docs_site missed in the registered run on two links of ADR 1147's own text and passed after the edit the maintainer allowed (question 1).

> F-1161 gap: Missing: R10 met in its registered run. docs_site failed there on two links of ADR 1147's own text, and passed (2 of 2) in a second run after the maintainer allowed the edit that put them in code spans. No text, test or check of the item is now missing.
