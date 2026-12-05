# ADR 1072: F-1156 registration: push_main runs every test that reads a docs page the merge edits

Status: **REGISTERED 2026-12-05, written before any code of F-1156 and before any run of its checks.** What was done
before this text: reading (below); a cold-cache exploration of a scan of the test sources, in the scratch folder, with a
draft of the rule (not a check, finding 4); `git grep` timings and a build of the test index (`adr_test_index.build`) of
the base, in the scratch folder, to learn its format (not a check). No code of the script is written in the worktree and
no check of this registration was run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1156-push-main-docs-tests.md` ([the brief](briefs/f1156-push-main-docs-tests.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1156-push-main-docs-tests`,
at the brief's commit 7622ebfb (`7622ebfb93e7d8cd49d8c71505f8611f7d917302`), the base of every comparison below.
Scratch folder `E:/projects/cfd/w49i-work/f1156-push-main-docs-tests-scratch`.

## The item

The acceptance of F-1156 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. When the merge under test changes a file under docs/, scripts/push_main.py also runs every test that reads that file (found by a registered rule, e.g. a scan of test sources for the page's path), and refuses the push if one fails; a merge that edits no docs page runs exactly the tests it ran before; a negative control (a merge that breaks show_view_section_f1007 by a docs edit only) is refused. Existing tests of push_main pass unedited.

Clauses: **c1** a merge that changes a file under `docs/` has every test that reads that file, found by the rule
registered here, in what push_main runs; **c2** a failure of one of them refuses the push; **c3** a merge that changes no
file under `docs/` runs exactly the tests it ran before; **c4** the negative control, a merge that breaks
`show_view_section_f1007` by a docs edit only, is refused; **c5** the existing tests of push_main pass unedited. The item
comes from the maintainer's answer of 2026-12-05 to question 15, option (a), entered by the lead on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always).

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work;
[ADR 1049](1049-f1148-registration-a-following-panel-finishes-its-picture-before-it-moves.md) in full (the reading list:
the form of a registration, its table of checks and its addenda); `scripts/push_main.py` in full (1177 lines); rule 2,
every existing test of push_main: `scripts/test_push_main.py` in full (1183 lines) and the first lines and hunk heads of
its six committed patches (`test_push_main.{items,joint,leftout,measures,resume,retries}.mutation.patch`); of
`docs/process/lead-process.md` the section "Merging and pushing"; of `scripts/adr_test_index.py` its head (lines 1 to 80)
and `adr_commands`; of [ADR 0776](0776-f860-registration-push-main-left-out-commits-and-the-budget.md) its table of
checks and mutations; of `scripts/process_report.py` `sec_r` and `checks_table` (what a registration's table must have);
`crates/rcfd-mcp/tests/show_view_section_f1007.rs` lines 1 to 80 and 280 to 330 (it reads the page with
`include_str!("../../../docs/mcp-tools.md")`; `u1_section_otherwise_as_before` requires the section, less the text `I`,
to be the text `OLD` byte for byte); of `crates/rcfd-mcp/tests/doc_counts_f1021.rs` lines 1 to 60; of
`crates/rcfd-api/tests/case_hashes_w48u.rs`, `rules_w19c.rs` and `crates/rcfd-mcp/tests/build_mesh_f1088.rs` the lines
that walk `docs/`; of `crates/rcfd-api/src/ui.rs` its head (it builds `docs/glossary.md` and `docs/case-schema.md` in
with `include_str!`); the lines of `apps/studio-web/tests` that name `docs`; the ledger lines of the merges 8de5c3647,
228753194 and ac624504b and the diff of 8de5c3647 in `docs/mcp-tools.md`. Bytes read: about 230 000.

What the reading shows, before any code:

1. **The incident.** The merge 8de5c3647 (F-1008, ADR 1031) added three lines to the show_view section of
   `docs/mcp-tools.md`. It touched no crate, so the plan of push_main had no rcfd-mcp test: the ADR's tests are found by
   the index (ADR 1031 registered Studio specs), the diff selects binaries only from touched crates, and `docs_site` is
   the one test a docs change adds. `show_view_section_f1007` reads the page by `include_str!` and its test
   `u1_section_otherwise_as_before` fails on any line added inside the section. The section was later put right; at the
   base the section is again `OLD` with `I`.
2. **How tests name a page.** In the repository a test names a docs page in one of these forms: a string literal holding
   the path (`include_str!("../../../docs/mcp-tools.md")`, `"docs/run-control.md"`, `'docs/x.md'`); a chain of literals
   joined as a path (Rust `root.join("docs").join("tutorials")`, Python `os.path.join(HERE, "..", "docs", "process",
   "lead-process.md")`, TypeScript `read(repo, 'docs', 'studio-coverage.md')`); or a folder it walks
   (`md(&repo().join("docs"), ...)` reads every `.md` under `docs/`, ADRs included, in `case_hashes_w48u`, the four
   `build_mesh` tests and others). A name of a page inside a comment, without quotes, is no read.
3. **Where tests are.** Integration tests are the files under `crates/<crate>/tests/` (a root file is a binary; a file in
   a folder is a module that a root declares with `mod <folder>;`, as `tutorials.rs` declares `mod tutorial;`); unit
   tests are in `crates/<crate>/src/` and run with `--lib` (or `--bin <target>`); script tests are `scripts/test_*.py`;
   the Studio's specs are under `apps/studio-web/tests/` and run with `npm test`, which push_main runs when its plan's
   `studio` is set.
4. **Exploration (not a check).** A first draft that read every source file from the working tree took minutes on this
   machine's cold disk and, with a mistyped literal pattern, backtracked without end on one file; `git grep -l -F -e docs
   <commit> -- crates scripts apps/studio-web/tests` read the 239 files that contain `docs` in 0.14 s from the object
   store. Every form of finding 2 contains the four letters `docs`, so that filter loses no reader. With the draft rule,
   the readers of `docs/mcp-tools.md` were about 15 Rust test binaries and sources (three naming the page, the rest
   folder walkers) and the readers of a new ADR page about 12: every merge that adds an ADR runs the folder walkers
   (question 1).

## Design

### D1. The rule: which source reads a changed file

For each file `P` under `docs/` that the merge changes (in `info["files"]`: added, modified or deleted), with folders
`F1 = docs`, `F2 = docs/<first component>`, ... up to the folder that holds `P`:

- **Literals.** In a source text, a literal is a run of characters between two `"`, two `'` or two backticks on one line,
  with `\x` taken as one escaped character. In its content an escaped backslash (`\\`) is read as `/`.
- **Chains.** Literals that follow one another separated only by white space and one of `,`, `/`, `).join(` or
  `).joinpath(` form a chain; its path is their contents joined with `/`, runs of `/` made one. A literal alone is a
  chain of one.
- **Direct read.** A chain's path contains `docs/<the rest of P>` beginning at its start or after a `/`, and not followed
  by a letter, digit, `_`, `.` or `-`.
- **Folder read.** A chain's path, with a trailing `/` removed, is one of the folders `Fk` or ends with `/` and one of
  them. (The chain is taken whole, so `"docs", "process", "x.md"` is not a read of the folder `docs`.)
- A source reads `P` if one of its chains reads it directly or as a folder.

The sources are read from the merge commit's tree: `git grep -l -F -e docs <merge commit> -- crates scripts
apps/studio-web/tests`, then the contents of the files found with one `git cat-file --batch`. When git cannot answer
(a folder that is not a repository, a commit it does not know), the same files are read from the working tree of the
root. The sources taken, and what each gives:

- a `.rs` file under `<crate dir>/tests/` of a crate of the index: a root file (directly under `tests/`) gives
  `cargo test -p <crate> --release --test <target>` for each integration-test target whose root it is in the index; a
  file under `tests/<folder>/` gives that command for each root file of the same `tests/` whose text declares
  `mod <folder>;`;
- a `.rs` file under `<crate dir>/src/`: `cargo test -p <crate> --release --lib` when the index has unit tests of the
  crate's library, and `cargo test -p <crate> --release --bin <target>` for each binary target whose unit tests the
  index places in that file;
- `scripts/test_*.py` (directly in `scripts/`): `python scripts/test_<name>.py`;
- a `.ts` or `.tsx` file under `apps/studio-web/tests/`: the plan's `studio` is set, so `npm test` runs in
  `apps/studio-web`.

The commands are ordered: those of the sources that read a page directly first, then the rest, each part in the order
of its command text.

### D2. The plan (`make_plan`)

Only when the merge changes a file under `docs/`, `make_plan` calls the rule and places its commands in the always
group, after `docs_site` and before `python scripts/process_report.py --check`; a command already in the group stays
where it is (the existing `dict.fromkeys`). They are never cut by the budget: the acceptance asks for every reader. The
plan gains the keys `docs_pages` (the changed files under `docs/`) and `docs_readers` (the commands); `print_plan`
prints one line `docs readers: N commands that read the M changed files under docs/ (ADR 1072)` when there is one.
`do_run` is not changed: it runs the always group as before, and a command that fails in each of its three runs stops
the run with nothing written to the ledger and nothing pushed (c2). A merge that changes no file under `docs/` does not
call the rule; its plan is built by the unchanged lines (c3).

## Checks (rule 14)

The new script test is `scripts/test_push_main_docs.py` (run as `python scripts/test_push_main_docs.py`), in temporary
repositories and on the script's functions, with a recorder in place of the function that runs a command, as
`test_push_main.py` does; no cargo or npm is started by it. The scratch scripts of R1, U1 and N1 are in the scratch
folder and named in addendum 1.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | c1 | `Rule`: `test_r1_a_literal_naming_the_page_reads_it`, `test_r2_a_chain_of_literals_reads_it`, `test_r3_a_folder_of_the_page_reads_it`, `test_r4_a_near_name_or_another_folder_does_not` on the forms of finding 2 and their near misses (`docs/x.mdx`, `mydocs/x.md`, `docs/xy.md`, a folder `docs/other`, a chain that goes past the folder, a name in a comment without quotes) | each passes | F-1156 acceptance ("found by a registered rule"); D1 | passes | exact | code verification |
| T2 | c1 | `Mapping.test_m1_each_kind_of_source_gives_its_command`: in a temporary repository, a root test file, a module folder declared by one of two roots, a library source, a binary's source, a script test and a Studio spec, each reading the changed page, give exactly the commands of D1 (and `studio` set), in the order of D1; a source that reads another page gives none | passes | F-1156 acceptance ("also runs every test that reads that file"); D1 | passes | exact | code verification |
| T3 | c1 | `DocsPlan.test_p1_a_docs_edit_adds_its_readers_after_docs_site` and `test_p2_the_dry_run_names_them`: `make_plan` for a merge commit that changes a page puts the readers after `docs_site` and before the process check, never in the left-out list; the print has the line of D2 | passes | F-1156 acceptance; D2 | passes | exact | code verification |
| T4 | c3 | `NoDocs.test_n1_a_merge_with_no_docs_file_reads_no_source`: `make_plan` for merges that change no file under `docs/` (crate sources, scripts, a Studio file, a mutation patch) never calls the rule, and its always group, selection, left-out list, patches and `studio` are those the plan has with the rule removed | passes | F-1156 acceptance ("runs exactly the tests it ran before") | passes | exact | unchanged default output |
| T5 | c2 | `Refusal.test_f1_a_reader_that_fails_refuses_the_push` and `test_f2_a_reader_that_passes_is_in_the_ledger_line`: `do_run` on a merge that changes a page, with the plan of `make_plan` and a recorder in which the reader fails in each run: exit 1, the FAILED line names the reader, no ledger line, no commit; with the reader passing, the merge line's `cmds=` holds it | passes | F-1156 acceptance ("refuses the push if one fails") | passes | exact | code verification |
| T6 | c1 | `Fallback.test_w1_without_git_the_working_tree_is_read`: in a folder that is not a repository the rule reads the working tree and finds the same reader | passes | D1 | passes | exact | code verification |
| R1 | c1, c4 | scratch `r1.py`: on the repository at the head, the plan of the real merge 8de5c3647 (`make_plan` with the test index of the head, no recorded times, the ledger's rows) | the head's always group holds `cargo test -p rcfd-mcp --release --test show_view_section_f1007`; the base script's plan of the same merge does not (the base's negative control) | F-1156 acceptance and its note (the incident) | holds | exact | code verification |
| U1 | c3 | scratch `u1.py`: for each of the last 40 first-parent merges at or below the fixed commit 974002582 (`974002582762ffdf0bc5909ea5e126ae418cad2c`, `origin/main` when this was written), its file list with the files under `docs/` removed, `make_plan` of the base script and of the head script with the same index, rows and no times | 40 of 40 plans equal in always group, selected commands, left-out commands, patches, `studio` and the ADRs without a patch | F-1156 acceptance ("runs exactly the tests it ran before") | 40 of 40 | exact | unchanged default output |
| N1 | c4 | the negative control, run once (below): a scratch merge that adds one line to the show_view section of `docs/mcp-tools.md` and changes nothing else, then `python scripts/push_main.py` (dry run) and `python scripts/push_main.py --run` in that scratch copy | the dry run lists the `show_view_section_f1007` command; `--run` exits 1 with `push_main: FAILED` naming that command and `u1_section_otherwise_as_before`; no ledger line, the copy's HEAD still the merge | F-1156 acceptance ("a negative control ... is refused"); the lead's instruction of the dispatch | holds | exact | code verification |
| L1 | c5 | `python scripts/test_push_main.py` at the head, and `git diff --name-only 7622ebfb93e7d8cd49d8c71505f8611f7d917302 <head>` | all pass; neither `scripts/test_push_main.py` nor any of its six patches in the diff | F-1156 acceptance ("Existing tests of push_main pass unedited"); rule 2 | all pass | exact | unchanged default output |
| L2 | c5 | `git apply --check` of each of the six existing `scripts/test_push_main.*.mutation.patch` at the head | exit 0 each (they still apply to the changed script) | rule 16; rule 2 | exit 0 | exact | unchanged default output |
| L3 | - | `git diff --name-only 7622ebfb93e7d8cd49d8c71505f8611f7d917302 <head>` | only `scripts/push_main.py`, `scripts/test_push_main_docs.py`, `scripts/test_push_main_docs.mutation.patch`, this ADR and `docs/roadmap/proposals/1072-F-1156.json` | the brief's list of owned files; rule 3 | as stated | exact | unchanged default output |
| L4 | - | `python scripts/test_push_main_docs.py`; `cargo test -p rcfd-api --release --test baseline_hashes`; `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --at 7622ebfb93e7d8cd49d8c71505f8611f7d917302 --start 1159 docs/roadmap/proposals/1072-F-1156.json`; `git apply --check` of the committed patch | exit 0 each | rules 3, 7, 9, 16 | pass | exact | code verification |
| P | - | `python scripts/process_report.py --check` | 0 failures, except a generated file that is only not current (rule 7) | rule 7 | as stated | exact | code verification |

No crate is touched, so `cargo fmt`, `cargo clippy` and `--lib` of the crates touched are the empty set (L3 shows it);
`baseline_hashes` is run because the goal of the dispatch names it. Each registered run is made once, in the order T1 to
T6 (one run of the new file, which is also the first command of L4), L1, L2, R1, U1, L4's cargo commands, N1, then L3,
the rest of L4 and P with addendum 1. Every shell has `CARGO_TARGET_DIR` the scratch target
`E:\projects\cfd\w49i-work\f1156-push-main-docs-tests-scratch\target`, `CARGO_BUILD_JOBS=8`, and `TMP` and `TEMP` the
scratch folder's `tmp`.

### The negative control N1 (registered steps, run once)

In `E:/projects/cfd/w49i-work/f1156-push-main-docs-tests-scratch/nc1`: `git clone --local --single-branch --branch
f1156-push-main-docs-tests <worktree> repo` with `GIT_LFS_SKIP_SMUDGE=1`, at the commit of the code (named in addendum
1); in the copy, branch `main` at that commit, then branch `nc-show-view`, on which the line `A sentence of the negative
control of ADR 1072 (F-1156).` is inserted after the line that ends `the project home's rows of the runs.` inside the
show_view section (a guard first requires that line once in the page and inside the section), committed alone; `git
merge --no-ff nc-show-view -m "Merge branch 'nc-show-view'"` on `main`. Then, in the copy, the dry run and `python
scripts/push_main.py --run` (never `--push`), the output kept in `nc1/dry.log` and `nc1/run.log`, the run in the
background. Nothing of it touches the worktree or the lead's checkout. If a command before the reader fails, N1 is
recorded as not met with that command named.

### Negative controls and mutations (rule 16)

Controls inside the rows: R1's base plan (the base misses the reader), T1's near misses, T2's source of another page,
T4. Mutations, each on a `git archive` copy of the code commit in the scratch folder, applied by the scratch script
`mutate.py` with a guard that the replaced text occurs exactly once, then `python scripts/test_push_main_docs.py` in the
copy, which must fail in the named test; each run once:

| Id | Mutation | Must be caught by |
|---|---|---|
| M1 | `make_plan` does not add the reader commands to the always group | T3 (`test_p1_a_docs_edit_adds_its_readers_after_docs_site`) |
| M2 | the folder read is never taken | T1 (`test_r3_a_folder_of_the_page_reads_it`) |
| M3 | chains are not formed (each literal alone) | T1 (`test_r2_a_chain_of_literals_reads_it`) |
| M4 | the direct read has no boundary after the page's name | T1 (`test_r4_a_near_name_or_another_folder_does_not`) |
| M5 | every changed file, not only those under `docs/`, is taken as a page | T4 (`test_n1_a_merge_with_no_docs_file_reads_no_source`) |
| M6 | a module folder under `tests/` gives no root | T2 (`test_m1_each_kind_of_source_gives_its_command`) |
| M7 | a Studio spec that reads the page does not set `studio` | T2 (`test_m1_each_kind_of_source_gives_its_command`) |

M1 is committed as `scripts/test_push_main_docs.mutation.patch`, made with `git diff`, first line `# expect-fail:
python scripts/test_push_main_docs.py`, the form of the six patches of `test_push_main.py`. The brief's `--target-dir
target/mutation` is for a cargo command; this command builds no Rust, so it has none (a deviation from the brief's
words, recorded here before the run, as ADR 1049 did).

## Size

Size (agent): done; 0; 2; 3; 230000

(Expected outcome done; no further registration; two heavy runs on the shared machine: the release builds of L4 in the
worktree and the push_main run of N1 in the scratch copy; three questions for the maintainer; about 230 000 bytes read.)

## Decision rule

**done** for F-1156 if T1 to T6, R1, U1 and N1 are met in their registered run with no amendment, L1 to L4 and P pass
(the defaults bit-identical: U1, T4, L1 to L3) and each of M1 to M7 is caught by its registered check; **partial**
otherwise, naming the check that missed or did not decide. A missed limit is recorded with its number (rule 2).

## Not covered

- A test that reads a page through a program or a library: a docs page built into a crate by `include_str!` in its
  `src/` (as `rcfd-api`'s `ui.rs` builds in the glossary) is read by that crate's `--lib` tests, which D1 runs, but also
  by tests of other crates through the built program or library (help goldens, schema exports); those name no page and
  are not found (question 2).
- A path built at run time from parts that are not literals (`format!("docs/{name}.md")` with a variable name), or a
  page found by a pattern other than its folder.
- Sources outside `crates/*/tests`, `crates/*/src`, `scripts/test_*.py` and `apps/studio-web/tests` (benches, examples,
  the Studio's own sources, the wiki).
- `docs/process/lead-process.md` and `docs/test-process.md` 7.4 are not changed to name the new step (not files this
  brief gives me; question 3).
- The cost: every merge that adds an ADR runs the folder walkers; the added minutes are recorded by R1 and N1's dry runs,
  with no limit (question 1).

## Open questions for the maintainer

- **Q1. Folder walkers on every ADR (scope).** A test that walks `docs/` reads every page under it, ADRs included, so
  nearly every merge gains those tests (finding 4). (a) as registered, every reader, folder walkers too; (b) leave the
  walkers out for files under `docs/adr/`, which no walker checks today beyond case blocks; (c) charge the walkers to the
  budget, where they may be left out to CI. Recommendation: (a), since `case_hashes_w48u` does check every case block in
  every page, ADRs included, and a red main costs more than the minutes.
- **Q2. Readers through a built program (scope).** (a) as registered: only tests that name the page, and a crate's
  `--lib` when its source names it; (b) also the integration tests of that crate and of its dependents when a source
  under `src/` names the page. Recommendation: (b) as a follow-up item with its own registration, since its cost and its
  negative control differ.
- **Q3. The lead's pages.** `docs/process/lead-process.md` ("Merging and pushing") and `docs/test-process.md` 7.4 list
  what push_main runs. (a) the lead adds "every test that reads a changed docs page (ADR 1072)" to both; (b) leave them.
  Recommendation: (a).

## Amendment 1: N1's set-up, and N1b (2026-12-05)

Written after the registered run of N1 and before any further run; nothing above is changed. N1 was run once as
registered, in `E:/projects/cfd/w49i-work/f1156-push-main-docs-tests-scratch/nc1/repo`, at the commit bcc7801c
(`bcc7801c65caa0344e727b4409b95000694b1333`), merge 4105d4b6 (`4105d4b6a1b7172d05ab164f3f708a34b4c03674`). Its dry run
listed `cargo test -p rcfd-mcp --release --test show_view_section_f1007`, and `--run` exited 1 with nothing written to
the ledger and HEAD still the merge, but the command that refused it was the fourth reader,
`cargo test -p rcfd-api --release --test errors_catalogue_adr0730`
(`every_rpc_code_of_any_crate_is_in_the_catalogue`, "the scan found the codes", in each of 3 runs), before the
show_view reader was reached. N1 is therefore **not met** as registered.

Diagnosis: the test's `sources` (lines 19 to 33) leaves out every file whose full path contains `tests` ("test code
asserts codes, it does not give them"), and the full path of the copy,
`...\f1156-push-main-docs-tests-scratch\nc1\repo\crates\...`, contains `tests` in the scratch folder's name, so every
source file was left out and the scan found no code. The defect is in the set-up (the place of the copy), not in the
change: the same test passes in a checkout whose path holds no `tests` (it passed in the lead's push runs of the
ledger), and it fails in any copy under this brief's scratch folder or worktree, whose names hold `tests`.

N1b, the corrected set-up, run once after this amendment is committed: the same copy and merge as N1 (no new clone, no
change of the copy's files except the regenerated pages that a stopped run leaves, which push_main allows), reached
through a drive letter made with `subst` for the folder `...\nc1\repo` (the first free letter from `R:` down, named in
the addendum, removed after the run), so that the paths the tests see hold no `tests`; then, in that drive's root,
`python scripts/push_main.py` (dry run) and `python scripts/push_main.py --run` with the shells of the registration
(`CARGO_TARGET_DIR` the scratch target, whose path the tests do not scan), the output in `nc1/dry_b.log` and
`nc1/run_b.log`. Limit, unchanged from N1: the dry run lists the show_view reader; `--run` exits 1 with `push_main:
FAILED` naming `cargo test -p rcfd-mcp --release --test show_view_section_f1007` and `u1_section_otherwise_as_before`;
no ledger line; HEAD still the merge. If `subst` is refused, N1b is not run and is reported as not run. By the
registered decision rule the item is partial whatever N1b gives (N1 missed, and a check met only after an amendment does
not count towards done); N1b says whether the change refuses the negative control.

## Addendum 1: results (2026-12-05)

Written after the runs; nothing above is changed. Commits: b12aad43 (this registration, alone), f833e253 (the change of
`scripts/push_main.py` and `scripts/test_push_main_docs.py`), bcc7801c (the committed mutation M1), 97073a8e
(amendment 1), then this addendum with the proposal. Each check was run once, in the registered order, every shell
with the scratch `CARGO_TARGET_DIR`, `CARGO_BUILD_JOBS=8` and the scratch `TMP` and `TEMP`. Scratch scripts and logs:
`r1_u1.py` and `r1_u1.log`, `l4_cargo.log`, `mutate.py` and `mutate.log`, `n1_setup.sh`, `nc1/dry.log`, `nc1/run.log`,
`nc1/dry_b.log`, `nc1/run_b.log`.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 | the four `Rule` tests pass | 4 passed (one run of `python scripts/test_push_main_docs.py` at bcc7801c: 11 tests, OK) | yes |
| T2 | `Mapping.test_m1` passes | passed | yes |
| T3 | `DocsPlan.test_p1`, `test_p2` pass | passed | yes |
| T4 | `NoDocs.test_n1` passes | passed | yes |
| T5 | `Refusal.test_f1`, `test_f2` pass | passed | yes |
| T6 | `Fallback.test_w1` passes | passed | yes |
| R1 | the head's plan of 8de5c3647 holds the show_view reader, the base's does not | head: yes (19 reader commands, among them `show_view_section_f1007`, `doc_counts_f1021`, `show_view_description_f1005`, `errors_catalogue_adr0730`); base: no (its always group was `baseline_hashes`, `docs_site`, the process check) | yes |
| U1 | 40 of 40 docs-free plans equal | 40 of 40 equal (merges 9740025827 down to 1a7c631183) | yes |
| N1 | refused by `show_view_section_f1007` | the dry run listed it (16 reader commands); `--run` exited 1, no ledger line, HEAD the merge 4105d4b6, but refused by `errors_catalogue_adr0730` (the fourth reader) before the show_view reader ran (amendment 1) | no |
| N1b | as N1, through a drive letter | `subst R:` made and removed; dry run listed the reader; `--run` resumed (the three commands that passed in N1 not repeated) and exited 1 at `errors_catalogue_adr0730` again: cargo did not rebuild the test, whose `CARGO_MANIFEST_DIR` stayed the scratch path | no |
| L1 | `test_push_main.py` passes, unedited | 91 tests, OK; the diff from the base names neither it nor its six patches | yes |
| L2 | the six existing patches apply | `git apply --check` exit 0 for each of the six | yes |
| L3 | only the owned files changed | `git diff --name-only` of the base and this addendum's commit: the ADR, `docs/roadmap/proposals/1072-F-1156.json`, `scripts/push_main.py`, `scripts/test_push_main_docs.py`, `scripts/test_push_main_docs.mutation.patch` | yes |
| L4 | each exit 0 | new script test exit 0; `baseline_hashes` 3 passed, 1 ignored (its own record); `docs_site` 2 passed (before this addendum, which adds no link); `roadmap_proposals.py check --at 7622ebfb93e7d8cd49d8c71505f8611f7d917302 --start 1159` exit 0; `git apply --check` of the committed patch exit 0 | yes |
| P | no failure but a generated file not current | see the report of the lead's dispatch (run after this commit) | see below |

### Mutations

Each run once on a `git archive` copy of f833e253's `scripts/` (`mutate.py`, a guard that the replaced text occurs once,
the copy restored after each; the restored copy passes):

| Id | Caught by |
|---|---|
| M1 (committed as `scripts/test_push_main_docs.mutation.patch`) | `test_p1_a_docs_edit_adds_its_readers_after_docs_site` (with `test_p2`, `test_f1`, `test_f2`) |
| M2 | `test_r3_a_folder_of_the_page_reads_it` (with `test_m1`, `test_w1`, `test_p1`, `test_p2`) |
| M3 | `test_r2_a_chain_of_literals_reads_it` (with `test_r4`, `test_m1`, `test_w1`, `test_p1`, `test_p2`) |
| M4 | `test_r4_a_near_name_or_another_folder_does_not` |
| M5 | `test_n1_a_merge_with_no_docs_file_reads_no_source` |
| M6 | `test_m1_each_kind_of_source_gives_its_command` (with `test_w1`, `test_p1`, `test_p2`) |
| M7 | `test_m1_each_kind_of_source_gives_its_command` (with `test_w1`, `test_p1`) |

Deviations: amendment 1 and N1b. The keys `docs_pages` and `docs_readers` are in the plan only when the merge changes a
file under `docs/` (D2 says the plan gains them; a docs-free plan keeps exactly its earlier keys). Not run: N1 in a
checkout whose path holds no `tests`; the positive control of N1 (the same copy with a harmless docs edit passing);
`npm test` (no Studio file touched). No crate touched: no `cargo fmt`, `clippy` or `--lib` of a touched crate (L3).
No golden, `baseline_hashes.rs`, existing test, ledger or `docs/roadmap.json` changed. No process of these runs is left
(`subst` removed; the push_main runs ended).

Finding: `errors_catalogue_adr0730::every_rpc_code_of_any_crate_is_in_the_catalogue` fails in any checkout whose full
path contains `tests` (its `sources` skips every file whose displayed path contains `tests`), this brief's worktree and
scratch folder included. It is a reader of `docs/mcp-tools.md` and of every page (it names `docs` as a folder), so with
this change it runs on every merge that touches `docs/`, and it passes in the lead's checkout (it passed in the push
run of dc166a7b89).

Actual size: partial; 1; 3; 4; 260000 (the amendment's corrected run counted as a further registration; three heavy
runs: L4's builds, N1, N1b).

Decision by the registered rule: **partial**: N1 missed (and N1b, after the amendment, missed for the same cause); T1
to T6, R1, U1 and L1 to L4 met in their runs; M1 to M7 caught.

### Open questions for the maintainer (added)

- **Q4. errors_catalogue_adr0730 and the checkout's path.** (a) a follow-up item (proposed below) that makes the test
  skip test sources by their path below `crates/`; it edits an existing test, which needs the maintainer's word (rule
  2); (b) leave it, and keep agents' copies on paths without `tests`. Recommendation: (a).
- **Q5. Closing F-1156.** (a) the lead re-runs N1 as registered on a copy whose path holds no `tests` (for example
  `git clone` of the branch under `w49i-work/nc1156`), as a registration of F-1156 by rule 13; (b) after Q4's item.
  Recommendation: (a), since the change is not what failed.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1072, 2026-12-05, partial: push_main now runs, never cut, every test whose source names a changed file under docs/ or a folder that holds it (a git grep of the merge commit, chains of string literals; Rust tests, --lib, script tests, npm test for Studio specs); the plan of the incident merge 8de5c3647 holds show_view_section_f1007 (the base's did not), 40 of 40 docs-free plans equal the base's, 11 new and 91 existing script tests pass, 7 of 7 mutations caught; the negative control merge was refused, but by errors_catalogue_adr0730, which fails in any checkout whose path holds 'tests'.

> Gap: Missing: the negative control refused by show_view_section_f1007 itself in a registered run. In the scratch copy (path holding 'tests') push_main refused the merge at errors_catalogue_adr0730, whose source scan leaves out every file whose full path holds 'tests', before reaching the show_view reader (ADR 1072 N1, N1b). A re-run in a checkout whose path holds no 'tests' closes it.

> Follow-up: errors_catalogue_adr0730 leaves out test sources by their path below crates/, not by the checkout's path. Deps: none. Acceptance: Every limit not stated here is registered in the ADR before the run. every_rpc_code_of_any_crate_is_in_the_catalogue passes in a copy of the repository whose path contains 'tests' and finds the same set of codes as in a copy whose path does not; a mutation that reads the full path again is caught.

The same entries are `docs/roadmap/proposals/1072-F-1156.json`.
