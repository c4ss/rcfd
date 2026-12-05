# ADR 1004: F-1143 registration: ADR 0998's checks of the tool-list tests run again unamended, on main

Status: **REGISTERED 2026-12-05, written before any code of F-1143 under this registration and before any run of its
checks.** Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1143-tool-list-tests-unamended.md` ([the brief](briefs/f1143-tool-list-tests-unamended.md)), and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1143-tool-list-tests-unamended`, made by the lead at 4633a0350 (main, with F-1143's code merged at b8b28a672). Scratch
folder `E:/projects/cfd/w49i-work/f1143-tool-list-tests-unamended-scratch`, cargo target folder `target` in it for the
worktree and `target-copy` for the copy, used by this work alone, `CARGO_BUILD_JOBS=8`. A further registration of
roadmap item F-1143 under rule 13; its parent is
[ADR 0998](0998-f1143-registration-tool-list-tests-read-the-golden.md), whose checks it runs again.

Size (agent): done; 0; 0; 0; 60000

## The item and the lead's decision

The acceptance of F-1143, read from `docs/roadmap.json` at 4633a0350 with a script (the item's record only), is the text
ADR 0998 quotes; its clauses are ADR 0998's: **a1** the four tests and the committed `doc_counts_f1021.mutation.patch`
read the list and counts from the golden, a new tool needing only its golden entry; **a2** each test checks the same
properties as today, derived from the golden; **a3** a tool added to the golden alone passes all four (a control on a
copy); **a4** a tool missing from the golden or from the live list fails them (mutation); **a5** defaults keep their
bits, `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

The lead's decision (the brief): F-1143 is partial by ADR 0998 only because its check S1 was amended (a `git grep`
switch, `-x`, that does not exist); the work is merged; this registration runs ADR 0998's checks again on main, in their
corrected form from the start (S1a in place of S1; K1 and K2 on a `git archive` copy; R1; M1 to M5; MD; DE; N1 against
fixed commits), limits unchanged, each check once, the mutations as registered, the release build of `rcfd-cli` and
`rcfd-runner` first, with no code or test change and no amendment.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. ADR 0998 in full, with its amendment 1
and addendum 1. ADR 0997 (the form of an unamended run on main). The record of F-1143 in `docs/roadmap.json` (by a
script). In `crates/rcfd-mcp/tests`: the names and line numbers of every test of `tool_list_f275.rs`,
`project_list_f270.rs`, `project_w48f.rs`, `project_runs_w48f.rs` and `doc_counts_f1021.rs`; the lines of each that read
`project_golden` or the golden (below); `project_golden/mod.rs`'s function names; the first lines of
`tool_list_f275.mutation.patch` and `doc_counts_f1021.mutation.patch`. `scripts/process_report.py` lines 480 to 580 (the
registration lint). ADR 0998's scripts `mut.sh` and `golden_edit.py` in its scratch folder, copied to this work's
`scripts` folder; the copy of `mut.sh` differs only in the scratch folder's path, the path of `golden_edit.py` and its
first comment. No outside source is needed: the checks read the repository's own golden and tool list; no algorithm and
no reference value is involved. No vendor document is used.

Seen beforehand, to fix the reach of the checks and mutations (no test was run): `git diff --stat 8a976cf1d 4633a0350`
over `crates/rcfd-mcp`, `crates/rcfd-api` and `docs/mcp-tools.md` is empty, and `git diff --stat aa4afb998 4633a0350`
over `crates/rcfd-api`, `crates/rcfd-mcp/src` and `crates/rcfd-mcp/tests/golden` is empty: the code and tests ADR 0998
ran are the code and tests on main. The strings the mutations replace stand on main once each:
`t.extend(project::tools());` in `crates/rcfd-mcp/src/lib.rs`, the comment line of ADR 0989 D6 before `list_features`'s
descriptor in `crates/rcfd-mcp/src/project.rs`, `adds 43 tools` and `so it lists 64.` in `docs/mcp-tools.md`. The
spelling of S1a's two commands was tried once at aa4afb998 (the code before ADR 0998, not the code checked here): the
first, `git grep -n -F` with four `-e` patterns, found `project_list_f270.rs:107`, `project_runs_w48f.rs:108`,
`project_w48f.rs:143` and `tool_list_f275.rs:53` (exit 0); the second, `git grep -n -E "^        64$"`, found
`project_runs_w48f.rs:364` (exit 0). Both commands run as spelled.

## What this work changes

Nothing but this ADR and, after the run, its addendum and `docs/roadmap/proposals/1004-F-1143.json`. No library, test,
golden, patch or hash table is changed; no test is added (every clause has a test on main); no mutation patch is
committed (`crates/rcfd-mcp/tests/tool_list_f275.mutation.patch`, ADR 0998 D6, is committed on main, and its
`# expect-fail:` line names `tool_list_f275 c5l_project_list_has_no_session_only_tool`, a test that exists and runs).
The run is made at the commit of this registration (R), whose code equals 4633a0350's.

## Checks

Where each clause is checked on main (file lines of 4633a0350, under `crates/rcfd-mcp/tests`): `tool_list_f275.rs`
`c5l_project_list_has_no_session_only_tool` (line 134) reads `project_golden::project_names()` (line 150) and asserts
the count (line 151), no name twice (line 177), the set (line 179), the frozen order `ORDER_0989` (line 182) and the new
tools in the golden's order (line 189); `project_list_f270.rs` `a2_tools_list_with_project_is_the_golden_with_the_f271_changes`
(line 142) asserts the live names against the golden's less the 16 hidden ones in number (line 192) and as a set (line
197), `ADDED_0989` in the golden's tail (line 207), the live order (line 221) and each entry byte for byte (line 223);
`project_w48f.rs` `f2_tool_names_are_valid_plugin_tool_names` (line 54) asserts the read class against
`project_golden::read_names()` (line 99) and `f3_access_classes_read_only_and_schema` (line 110) the count against
`listed_count()` (line 115); `project_runs_w48f.rs` `f3_f11_project_tools_on_runner_made_runs` (line 90, assertion line
105) and `f13_server_start` (line 338, assertion line 357) the count against `listed_count()`; `doc_counts_f1021.rs`
`c1_stated_added_count_equals_golden` (line 61) is the test the committed patch must fail. Every limit is ADR 0998's,
unchanged; every estimate is ADR 0998's measured result. N1's commits are fixed: 4633a0350 and H, never `origin/main`.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1a | a1 | at R, over the four test files: `git grep -n -F -e "PROJECT_TOOLS: [&str; 43]" -e "const ADDED: [" -e "21 + 43" -e "len(), 64)" R --` and `git grep -n -E "^        64$" R --` (eight spaces then 64), each once | 0 lines from each | acceptance a1; ADR 0998 amendment 1 | 0 lines | 1 | code verification |
| R1 | a2 | at R, after `cargo build --release -p rcfd-cli -p rcfd-runner`: `cargo test -p rcfd-mcp --release --no-fail-fast --test tool_list_f275 --test project_list_f270 --test project_w48f --test project_runs_w48f --test doc_counts_f1021` | 0 failed, 0 newly ignored (ignored as at aa4afb998) | acceptance a2; rule 2 | 26 passed, 0 failed | 1 | code verification |
| K1 | a3 | on the copy: a read tool `control_probe` right after `build_mesh` in `project.rs` and its live entry inserted in the golden right after `build_mesh`'s, nothing else changed; the four tests (R1's command without `doc_counts_f1021`) | 0 failed | acceptance a3 | 0 failed | 1 | code verification |
| K2 | a1 | on K1's copy with the counts of `docs/mcp-tools.md` moved to 44 and 65: `doc_counts_f1021` passes; `git apply --check` of `doc_counts_f1021.mutation.patch` less its first line passes; applied, `doc_counts_f1021 c1_stated_added_count_equals_golden` fails; removed with `git apply -R` | passes; applies; fails; removed | acceptance a1 | as stated | 1 | code verification |
| M1 | a4 | mutation on the copy: the golden's `list_features` entry removed; the four tests | each of the four files has a failing test | acceptance a4 | each fails | 1 | code verification |
| M2 | a4 | mutation on the copy: the committed `tool_list_f275.mutation.patch` (`list_features` missing from the live list); the four tests | each of the four files has a failing test | acceptance a4; rule 16 | each fails | 1 | code verification |
| M3 | a4 | mutation on the copy: a golden entry `golden_only_probe` (a copy of `list_features`'s with that name) right after `list_features`'s, not live; the four tests | each of the four files has a failing test | acceptance a4 | each fails | 1 | code verification |
| M4 | a2 | mutation on the copy: `list_features`'s `Access::Read` made `Access::WriteFiles` in `project.rs`; the four tests | `project_w48f` `f2_tool_names_are_valid_plugin_tool_names` fails, and `project_list_f270` fails | acceptance a2 (the read class) | both fail | 1 | code verification |
| M5 | a2 | mutation on the copy: in `all_tools`, after the project tools are added, `case_facts` and `refine_case_mesh` swapped; the four tests | `tool_list_f275` `c5l_project_list_has_no_session_only_tool` fails, and `project_list_f270` fails | acceptance a2 (the order) | both fail | 1 | code verification |
| MD | a1 | on the copy: `doc_counts_f1021.mutation.patch` applied; `doc_counts_f1021 c1_stated_added_count_equals_golden`; removed | applies; fails | rule 16; ADR 0934's patch | fails | 1 | code verification |
| DE | a5 | at R: `cargo test -p rcfd-api --release --test baseline_hashes --test case_hashes_w48u --test w48v_case_hashes`; `cargo test -p rcfd-mcp --release --lib` | 0 failed; ignored as at aa4afb998 | acceptance a5; rule 3 | 0 failed (4 passed, 2 ignored; 18 passed, 1 ignored) | 1 | unchanged default output |
| N1 | a5 | `git diff --stat 4633a0350 H`, H the head after the results commit, names only this ADR and `docs/roadmap/proposals/1004-F-1143.json`; `git diff 4633a0350 H -- crates/rcfd-mcp/tests/golden crates/rcfd-api/tests docs/roadmap.json docs/process/ledger.tsv crates/rcfd-mcp/src crates/rcfd-mcp/tests` is empty | the two files only; empty | rule 3; rule 9; the brief's owned files | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

**The copy.** `git archive` of R extracted to `<scratch>/copy` (outside the worktree; not a git repository; `git apply`
works on it as on a tree), the golden, `project.rs`, `lib.rs` and `docs/mcp-tools.md` copied as extracted to
`<scratch>/orig`, its own target folder `<scratch>/target-copy`, first `cargo build --release -p rcfd-cli -p rcfd-runner`
there. Each of MD, M1 to M5 and K1 with K2 is made once by `bash <scratch>/scripts/mut.sh <id>`, which checks that the
four files equal `orig` before, makes the change, runs `cargo test -p rcfd-mcp --release --no-fail-fast --test
tool_list_f275 --test project_list_f270 --test project_w48f --test project_runs_w48f` (MD and K2: the `doc_counts_f1021`
commands of their rows), logs to the scratch folder and restores the four files. The committed patches' commands name
`--target-dir target/mutation`; on the copy the same commands run with the copy's target folder (the only difference).
The golden entries of K1 and M3 are spliced into the golden's text by `<scratch>/scripts/golden_edit.py`, every other
entry kept byte for byte; K1's entry is the live entry of `control_probe` from the copy's `rcfd-mcp --project`
`tools/list`.

**The registered run**, each command once, every output logged in the scratch folder: at R in the worktree,
`cargo build --release -p rcfd-cli -p rcfd-runner`; R1; DE; `cargo fmt -p rcfd-mcp --check`; `cargo clippy -p rcfd-mcp
--all-targets -- -D warnings` (by rule 7, for the crate whose tests are checked; no crate is changed); S1a. Then on the
copy: MD, M1, M2, M3, M4, M5, K1 with K2. Then the results commit (addendum 1 and the proposal file), and after it N1,
`cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check --start 1144
docs/roadmap/proposals/1004-F-1143.json` and `python scripts/process_report.py --check` (only a generated file that is
not current may fail). A command that stops on a file refused by the operating system under the machine's load is
reported as such and not run again to pass.

**Defaults (rule 3).** No `src` file, golden, hash table or `baseline_hashes.rs` is touched; DE and N1 hold that.

## Negative controls and mutations (rule 16)

K1 is the positive control; MD, M1 to M5 and K2's patched run are the negative ones. Reach and catchers, named before
any run (ADR 0998's): **M1** the golden is read by `project_golden`, so `project_names()` and `listed_count()` lose
`list_features` while the live list keeps it: `tool_list_f275` C5-L (count and set), `project_list_f270` A2 (`ADDED_0989`
no longer in the golden's tail, and the set check), `project_w48f` F2 (the read set) and F3 (count), `project_runs_w48f`
F3/F11 and F13 (count). **M2** the live list loses `list_features` under `--project` (in-process and binary): the same
tests by count and set; in A2 the golden tail's `list_features` "is not listed". **M3** a golden entry no server lists:
the same tests by count and set; A2 by "is not listed"; F2 by the read set. **M4** the class of one live tool: F2's read
set, and A2's byte comparison with the golden; C5-L does not read project classes. **M5** two of today's tools out of
their order: C5-L's `ORDER_0989`, and A2's live-order check of the golden's tail and its block of ADR 0737. **MD** C1 by
the second statement of the added count the patch inserts. **K1** places the new tool between two tools that A2's
blocks hold as neighbours (`list_features` right after `build_mesh`), so it also shows A2's taking-off of a new tool.
A mutation that does not compile, or a run not made, is not a catch.

## Decision rule

Done for F-1143 if every clause holds in its registered run with no amendment (S1a, R1, K1, K2, M1 to M5, MD, DE and N1
each meet their limit in their one run), the defaults are bit-identical (DE, N1) and each mutation M1 to M5 and MD is
caught by its registered catchers; partial otherwise.

## Not covered

What ADR 0998 lists under "Not covered": a new session tool, the other tests that read the project golden or hold a
tool's neighbours, and the page counts of `docs/mcp-tools.md`, which move with a new tool by design.

## Open questions for the maintainer

None at registration.

## Addendum 1: results (2026-12-05)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Nothing above this addendum is changed. Commits, in order: f7f217c8b the
registration, alone (R); then this addendum with `docs/roadmap/proposals/1004-F-1143.json`. No amendment. Every check
below ran once, at R in the worktree or on the `git archive` copy of R, after `cargo build --release -p rcfd-cli -p
rcfd-runner` (worktree and copy, both exit 0). Logs are in the scratch folder.

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| S1a | 0 lines from each | first command: no line (exit 1); second command: no line (exit 1) | met | code verification |
| R1 | 0 failed, 0 newly ignored | `doc_counts_f1021` 4, `project_list_f270` 1, `project_runs_w48f` 3, `project_w48f` 10, `tool_list_f275` 8 passed; 0 failed, 0 ignored | met | code verification |
| K1 | 0 failed | `control_probe` after `build_mesh`, its live entry (347 bytes) spliced in the golden (80167 to 80514 bytes, 81 entries): `project_list_f270` 1, `project_runs_w48f` 3, `project_w48f` 10, `tool_list_f275` 8 passed, 0 failed | met | code verification |
| K2 | passes; applies; fails; removed | page counts 44 and 65: `doc_counts_f1021` 4 passed; the patch applies (`--check`); applied, c1 fails at `doc_counts_f1021.rs:39`; removed | met | code verification |
| M1 | each of the four files has a failing test | golden without `list_features` (79 entries): A2 (line 192, live 64), F3/F11 (line 105) and F13 (line 357), F2 (line 99, read set) and F3 (line 115), C5-L (line 151) | met (caught by all four) | code verification |
| M2 | each of the four files has a failing test | the committed patch: A2 (line 192, live 63), F3/F11 and F13, F2 and F3, C5-L (line 151) | met (caught by all four) | code verification |
| M3 | each of the four files has a failing test | `golden_only_probe` in the golden (81 entries): A2 (line 192), F3/F11 and F13, F2 and F3, C5-L (line 151) | met (caught by all four) | code verification |
| M4 | F2 fails, A2 fails | F2 (line 99, the read set without `list_features`); A2 (line 223, "list_features differs from the golden"); C5-L and `project_runs_w48f` pass | met | code verification |
| M5 | C5-L fails, A2 fails | C5-L (line 182, `ORDER_0989`); A2 (line 221, "refine_case_mesh out of the live order"); F2, F3 and `project_runs_w48f` pass | met | code verification |
| MD | applies; fails | applied; c1 fails at `doc_counts_f1021.rs:39` ("occurs once"); removed | met | code verification |
| DE | 0 failed; ignored as at aa4afb998 | `baseline_hashes` 3 passed, 1 ignored; `case_hashes_w48u` 1 passed; `w48v_case_hashes` 0 passed, 1 ignored; `rcfd-mcp --lib` 18 passed, 1 ignored | met | unchanged default output |

`cargo fmt -p rcfd-mcp --check`: clean (exit 0). `cargo clippy -p rcfd-mcp --all-targets -- -D warnings`: no warning
(exit 0). Each mutation run restored the copy's four files and checked them against `orig`. N1, `docs_site`, the
proposal check and `process_report.py --check` run after this commit and are in the report to the lead.

Deviations: none. Before the registration's commit, `cargo test -p rcfd-cli --release --test docs_site` was run once to
check its links (2 passed), as the brief asks; it is not the registered run after this commit. Not run: nothing
registered was left out.

Size (agent), actual: done; 0; 0; 0; 70000

### Decision

By the registered rule: **done**, subject to N1 after this commit. Every clause held in its one run with no amendment (a1
by S1a, K2 and MD; a2 by R1, M4 and M5; a3 by K1; a4 by M1 to M3, each caught by all four test files; a5 by DE), and 6 of
6 mutations were caught by their registered catchers.

### For the lead: roadmap entries

> Status of F-1143: done.

> ADR 1004, 2026-12-05, done: ADR 0998's checks run again unamended on main with S1a's grep from the start; S1a, R1 (26 passed), K1 (a golden-only new tool passed all four), K2, MD and DE met in one run, and 6 of 6 mutations were caught by their registered catchers.
