# ADR 1101: F-1163 registration: push_main runs the integration tests of a crate whose src/ names a changed docs page, and of its dependents

Status: **REGISTERED 2026-12-16, written before any code of F-1163 and before any run of its checks.** What was done
before this text: reading (below); an exploration in the scratch folder, not a check: `cargo metadata --no-deps` saved as
`meta.json`, the test index of the base built from it (`idx.json`) and a listing, with the base script's own functions,
of the sources under a crate's `src/` whose literals name a page under `docs/` (`explore.py`; finding 2). No code of the
script is written in the worktree and no check of this registration was run. Results go in addenda at the end; nothing
above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1163-push-main-src-docs-tests.md` ([the brief](briefs/f1163-push-main-src-docs-tests.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1163-push-main-src-docs-tests`,
at the brief's commit f8e778cf3 (`f8e778cf32f4e02e5206634c5d57513c76e8d120`), the base B of every comparison below; never
`origin/main`. Scratch folder `E:/projects/cfd/w49i-work/f1163-push-main-src-docs-tests-scratch` (named S below).

Size (agent): done; 0; 2; 1; 140000

## The item

The acceptance of F-1163 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. When a merge changes a file under docs/ that a source under a crate's src/ names (as include_str! in rcfd-api's ui.rs), push_main also runs the integration tests of that crate and of the crates that depend on it; a merge that changes no such page plans as before; a negative control (a docs edit that breaks a help or schema golden of a dependent crate) is refused.

Clauses: **c1** a merge that changes a file under `docs/` named by a source under a crate's `src/` has, in what push_main
runs, the integration tests of that crate and of every crate that depends on it; **c2** a merge that changes no such page
plans as before; **c3** the negative control, a docs edit that breaks a help or schema check of a dependent crate, is
refused. The item is question 2, option (b), of [ADR 1072](1072-f1156-registration-push-main-runs-the-tests-that-read-an-edited-docs-page.md)
(F-1156), issued by the lead on the maintainer's instruction of 2026-12-16.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work; ADR 1079 in full (the reading
list: the form of a registration); ADR 1072 in full (F-1156: the rule this item extends, its checks, mutations and
addendum); `scripts/test_push_main_docs.py` in full and its committed patch; of `scripts/push_main.py` the docstring
(lines 1 to 100), `adrs_in_files` to `binary_units` (lines 179 to 273), the docs readers and `make_plan` (lines 744 to 977)
and `do_run` (lines 1010 to 1145); of `scripts/test_push_main.py` `Runner`, `TempRepo`, `IDX`, `TIMES`, `printed` and the
lines that call `make_plan`; the hunk heads of the seven committed patches of push_main's tests; of
`scripts/adr_test_index.py` its head (lines 1 to 60); of `crates/rcfd-api/src/ui.rs` lines 1 to 45, 130 to 210 and 430 to
520; of `crates/rcfd-api/tests/ui_metadata_adr0730.rs` lines 215 to 247; of `crates/rcfd-cli/tests/ui_cli_adr0730.rs`
lines 1 to 80; `git grep` of `include_str!`/`include_bytes!` and of the uses of `GLOSSARY_MD`, `CASE_SCHEMA_MD`,
`glossary_json`, `case_schema_ui` and `doc_section` at B. Bytes read: about 140 000. No published source is needed: the
item is a rule of a script, from first principles.

What the reading shows, before any code:

1. **How a page reaches a dependent crate.** `rcfd-api`'s `ui.rs` builds `docs/glossary.md` and `docs/case-schema.md`
   in with `include_str!` (lines 41 and 43); `glossary_json` and `case_schema_ui` read them, and `rcfd-cli`'s `main.rs`
   prints them as `rcfd help glossary` and `rcfd schema --ui`. `ui_cli_adr0730` (rcfd-cli) checks those outputs; its
   `help_glossary_and_errors_print_json` requires at least 20 terms. No test of the dependents names the pages, so the
   rule of ADR 1072 does not find it. `rcfd-api`'s own `ui_metadata_adr0730` reads `docs/glossary.md` by a chain of
   literals and is already a reader by ADR 1072. The glossary table has 31 rows at B.
2. **Exploration (not a check).** At B, 31 sources under a crate's `src/` name a page under `docs/` in a chain of
   literals (ADR 1072's chains, a pattern `docs/<name>.<ext>` on their paths), in 9 crates; only `ui.rs` builds one in, the rest name a page in a message or a comment
   string. A literal `"docs"` alone (a folder) occurs in `ui.rs` line 291 as a kind of heading, not a read. The
   integration-test binaries of `rcfd-api` and its three dependents (`rcfd-cli`, `rcfd-mcp`, `rcfd-workspace`) are 467;
   those of `rcfd-core` and its 17 dependents 1304 (`rcfd-core`'s `fluids.rs` names `docs/reference-data.md`).
3. **The constraint of ADR 1072's tests.** `test_p1_a_docs_edit_adds_its_readers_after_docs_site` requires the always
   group after `docs_site` to be exactly the readers and the process check, and its fixture has sources under `src/`
   that name the page. Commands added to the always group would fail it; existing tests are not edited (rule 2). The
   committed patch `test_push_main_docs.mutation.patch` holds lines 913 to 919 of `push_main.py` as its context.
4. **A real merge.** c79385d6d (`c79385d6db0cc51bb9e211d67b1d6f0d777b2a6e`, F-1145) changed `docs/case-schema.md`.

## Design

**D1. The crates that name a changed page.** For the changed files under `docs/` (as ADR 1072: `pages`), a crate C of
the index *names a changed page* when a source under `<C's dir>/src/` (C the owner by the longest directory prefix, as
`touched_crates`), read from the merge commit's tree by ADR 1072's `docs_sources`, has a chain of literals that reads a
page **directly** by ADR 1072's `page_read`. A folder read does not name a page (finding 2). A source under `tests/` or
outside a crate names none for this rule (it stays a reader by ADR 1072). New function
`src_naming_crates(root, sha, pages, idx, sources=None)`: the sorted names of those crates.

**D2. The plan.** Only when `pages` is not empty, `make_plan` calls D1. When it gives crates N: the group `built` is the
commands of `binary_units` of N (each crate's integration-test binaries with a test not ignored, in the order of
`binary_units`), then those of `dependents(crates, N)`, each command once and none that is already in the always group.
The plan gains the keys `built_crates` (N) and `built` (the commands) only when N is not empty; otherwise the plan is
built by the unchanged lines and has exactly its earlier keys. The commands of `built` are never cut by the budget (the
acceptance asks for them all) and are left out of the diff selection (the skip set of `cut` is the always group and
`built`), so none runs twice. The always group is not changed (finding 3). `do_run` runs the always group, then `built`,
then the selected binaries; a command of `built` that fails in each of its three runs stops the run with nothing written
to the ledger and nothing pushed, as any command does; the merge line's `cmds=` holds them. `print_plan` prints
`built-in pages: K integration-test binaries of <N> and of the crates that depend on them (<dependents>) (ADR 1101)` and
the commands, indented.

## Checks (rule 14)

The new script test is `scripts/test_push_main_src_docs.py` (run as `python scripts/test_push_main_src_docs.py`), in
temporary repositories and on the script's functions with `test_push_main.Runner` in place of the function that runs a
command; no cargo is started by it. Its fixture: crates `a`, `b` (depends on `a`), `c` (none), `d` (depends on `b`), each
with integration-test binaries; `crates/a/src/lib.rs` holds `include_str!("../../../docs/p.md")`.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | c1 | `Naming.test_s1_a_src_source_naming_the_page_gives_its_crate_and_dependents`: `src_naming_crates` gives `["a"]`; `make_plan` of the merge of a change of `docs/p.md` has `built_crates` `["a"]` and `built` the binaries of `a`, then of `b` and `d`, none of `c` | passes | F-1163 acceptance; D1, D2 | passes | exact | code verification |
| T2 | c1 | `Naming.test_s2_what_does_not_name_the_page_gives_no_crate`: a `src/` folder literal (`"docs"`, `root.join("docs")`), a `src/` source naming `docs/q.md` or `docs/p.mdx`, a name in a comment without quotes, a `tests/` file naming `docs/p.md`, a file outside every crate: no crate | passes | D1 | passes | exact | code verification |
| T3 | c1 | `Plan.test_p1_the_built_group_is_never_cut_and_never_twice` and `Plan.test_p2_the_dry_run_names_it`: with a budget of 0 no command of `built` is in `left`; with a merge that also touches crate `a` and a budget of 60 minutes no command of `built` is in `selected`; the always group equals the always group of the same plan with D1 giving no crate; the print has the line of D2 and each command | passes | F-1163 acceptance ("also runs"); D2 | passes | exact | code verification |
| T4 | c2 | `AsBefore.test_n1_a_merge_that_names_no_page_plans_as_before`: merges that change no file under `docs/` (D1 not called), a page read only by a test, a page named by no source, a page under a folder a `src/` source walks: the whole plan equals the plan with D1 giving no crate, and has no key `built` or `built_crates` | passes | F-1163 acceptance ("plans as before") | passes | exact | unchanged default output |
| T5 | c3 | `Refusal.test_f1_a_built_in_test_that_fails_refuses_the_push` and `Refusal.test_f2_a_built_in_test_that_passes_is_in_the_ledger_line`: `do_run` with the plan of `make_plan` and a recorder in which one command of `built` fails in each run: exit 1, `push_main: FAILED` naming it, run 3 times, no ledger line, HEAD unchanged; with it passing, `cmds=` holds the always group, then `built` | passes | F-1163 acceptance ("is refused"); D2 | passes | exact | code verification |
| R1 | c1 | scratch `r1_u1.py`: the plan of the real merge c79385d6d, by the head script and by the base script (push_main.py of B from a `git archive` copy), with the index `S/idx.json` (built at B), the ledger rows at B, no recorded times, budget 30, default 60. (a) its own file list: the head's `built_crates` is `["rcfd-api"]`, its `built` is, as a set, every integration-test binary of `rcfd-api`, `rcfd-cli`, `rcfd-mcp` and `rcfd-workspace` with a test not ignored, less the always group; the set the head runs (always, built, selected) holds every command the base runs (always, selected). (b) its file list less every file not under `docs/`: the base runs no binary of `rcfd-cli`, the head's `built` holds `cargo test -p rcfd-cli --release --test ui_cli_adr0730` | (a) and (b) as stated; the counts recorded | F-1163 acceptance | holds | exact | code verification |
| U1 | c2 | the same script: the 40 newest first-parent merges at B (from 9724761d0, `9724761d005527e2bd022bba2ecb89c5c8f8eecd`, to the newest), each with its own file list, planned by the base and the head script as in R1. A merge whose head plan has no `built_crates`: the two plans are equal, every key. A merge with one: the always groups are equal and the head runs every command the base runs | 40 of 40; the number of each kind recorded | F-1163 acceptance ("plans as before") | 40 of 40 | exact | unchanged default output |
| N1 | c3 | the negative control below, run once | the dry run lists `cargo test -p rcfd-cli --release --test ui_cli_adr0730` under the line of D2 and the base's plan of the same merge does not hold it; `do_run` exits 1 with `push_main: FAILED (exit 101): cargo test -p rcfd-cli --release --test ui_cli_adr0730` naming `help_glossary_and_errors_print_json`, no ledger line, HEAD the merge | F-1163 acceptance ("a negative control ... is refused") | holds | exact | code verification |
| L1 | - | `python scripts/test_push_main.py` and `python scripts/test_push_main_docs.py` at the code commit | all pass; `git diff --name-only` B to the head names neither nor any existing patch | rule 2 | all pass | exact | unchanged default output |
| L2 | - | `git apply --check` of each of the seven existing patches of push_main's tests (`test_push_main.{items,joint,leftout,measures,resume,retries}.mutation.patch`, `test_push_main_docs.mutation.patch`) at the code commit | exit 0 each | rules 2, 16 | exit 0 | exact | unchanged default output |
| L3 | - | `git diff --name-only` B to the head | only `scripts/push_main.py`, `scripts/test_push_main_src_docs.py`, `scripts/test_push_main_src_docs.mutation.patch`, this ADR and `docs/roadmap/proposals/1101-F-1163.json` | the brief's owned files; rule 3 | as stated | exact | unchanged default output |
| L4 | - | `python scripts/test_push_main_src_docs.py` (the run of T1 to T5); `git apply --check` of the committed patch; `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --at f8e778cf32f4e02e5206634c5d57513c76e8d120 --start 1184 docs/roadmap/proposals/1101-F-1163.json` | exit 0 each | rules 7, 9, 16; the brief | pass | exact | code verification |
| P | - | `python scripts/process_report.py --check` | 0 failures, except a generated file that is only not current (rule 7) | rule 7 | as stated | exact | code verification |

No row is of kind validation: the item claims no agreement with a measured case. No crate is touched (L3), so `cargo
fmt`, `cargo clippy`, `--lib` of a touched crate and `baseline_hashes` (no shared solver file) are not run; no golden,
hash table or `baseline_hashes.rs` is touched.

**The registered run**, each command once, every shell with `CARGO_TARGET_DIR` `S/target`, `CARGO_BUILD_JOBS=2` and
`TMP` and `TEMP` `S/tmp`; before each build the free commit memory is read (at least 12 GB, else wait). Order: on the
code commit, T1 to T5 (one run of the new file, the first command of L4), L1, L2; R1 and U1; the mutations; N1; then the
results commit (addendum 1 and the proposal); then, at the head, L3, the rest of L4 and P, their output in the report to
the lead. `docs_site` runs in N1's copy, checked out at the head (detached) after N1, so that the copy's build serves it.

### The negative control N1 (registered steps, run once)

In `S/nc1`: `git clone --local --branch f1163-push-main-src-docs-tests <worktree> repo` with `GIT_LFS_SKIP_SMUDGE=1`,
at the code commit (named in addendum 1); in the copy, branch `main` at that commit, then branch `nc-glossary`, on which
`docs/glossary.md` keeps the first 19 of the rows of its table (a guard first requires the header of `ui.rs`, its
separator and at least 20 rows) and drops the rest, committed alone; `git merge --no-ff nc-glossary -m "Merge branch
'nc-glossary'"` on `main`. In the copy: `python scripts/push_main.py` (dry run), output in `nc1/dry.log`; the base's plan
of the same merge (base script, as R1) in `nc1/base.log`; then the scratch script `nc1/run.py` calls the head script's
`do_run` on the copy with the plan of `make_plan` (as `main` builds it) and a runner that runs the one command `cargo test
-p rcfd-cli --release --test ui_cli_adr0730` with push_main's own `sh` and answers every other command (the regeneration,
the engine build, the always group and the rest of `built`) with exit 0 without running it, each recorded; output in
`nc1/run.log`, in the background.

The stub is a choice made here, before the run: a full `--run` would run the 467 binaries of `built` and the always group
on a machine shared with other builds, which the brief asks to avoid. It means N1 shows that the dependent's check is in
the plan and that its failure refuses the push, not that it is the first command to fail: `rcfd-api`'s
`ui_metadata_adr0730` (a reader by ADR 1072) also requires 20 rows and would, in a full run, refuse the same merge first
(finding 1). No edit was found that breaks a dependent's check and none of `rcfd-api`'s (not covered).

### Negative controls and mutations (rule 16)

Controls inside the rows: T2's sources that name no page, T4, U1's merges without a named page, R1(b)'s base plan,
N1's base plan. Mutations, each on a `git archive` copy of the code commit's `scripts/` in `S/mut`, applied by the
scratch script `mutate.py` with a guard that the replaced text occurs exactly once, then `python
scripts/test_push_main_src_docs.py` in the copy, which must fail in the named test; the copy restored after each; each
run once:

| Id | Mutation | Must be caught by |
|---|---|---|
| M1 | `make_plan` adds no command to `built` | T3 (`test_p1_the_built_group_is_never_cut_and_never_twice`) |
| M2 | the dependents of the naming crates are not added | T1 (`test_s1_a_src_source_naming_the_page_gives_its_crate_and_dependents`) |
| M3 | a folder read names a page | T2 (`test_s2_what_does_not_name_the_page_gives_no_crate`) |
| M4 | any `.rs` file of a crate names a page, not only those under `src/` | T2 (`test_s2_what_does_not_name_the_page_gives_no_crate`) |
| M5 | `do_run` does not run `built` | T5 (`test_f1_a_built_in_test_that_fails_refuses_the_push`) |
| M6 | the skip set of `cut` is the always group only | T3 (`test_p1_the_built_group_is_never_cut_and_never_twice`) |
| M7 | the keys `built` and `built_crates` are added when no crate names a page | T4 (`test_n1_a_merge_that_names_no_page_plans_as_before`) |

M1 is committed as `scripts/test_push_main_src_docs.mutation.patch`, made with `git diff`, first line `# expect-fail:
python scripts/test_push_main_src_docs.py`, the form of the patches of push_main's tests.

## Decision rule

**done** for F-1163 if T1 to T5, R1, U1 and N1 are met in their registered run with no amendment, L1 to L4 and P pass,
the defaults are bit-identical (T4, U1, L1 to L3) and each of M1 to M7 is caught by its registered check; **partial**
otherwise, naming the check that missed or was not run. A clause whose run was not made is not met. A missed limit is
recorded with its number (rule 2).

## Not covered

- A page a `src/` source reads at run time by a path built from parts that are not literals, or that it names only by a
  folder.
- An edit that breaks a dependent's check and no check of the naming crate itself (finding 1; N1's stub).
- The cost: every merge that changes a page named by a `src/` source, built in or only quoted in a message, runs the
  whole integration suite of the naming crate and its dependents, never cut (467 binaries for a page named in
  `rcfd-api`, 1304 for one named in `rcfd-core`); R1 and U1 record how often and how many (question 1).
- `docs/process/lead-process.md` and `docs/test-process.md` 7.4 are not changed to name the new group (not files this
  brief gives me).

## Open questions for the maintainer

- **Q1. Which naming counts, and the cost (scope).** (a) as registered: any direct name of the page in a literal of a
  `src/` source, the tests never cut; (b) only a page built in by `include_str!` or `include_bytes!` (today the two pages
  of `ui.rs`), never cut; (c) as (a), but the tests charged to the budget like those of a touched crate, the rest left
  out to CI. Recommendation: (b), since only a page built in changes what a dependent's tests see at build time, and a
  page quoted in a message would run up to 1304 binaries for no reader; it is a narrowing of the acceptance, so it is not
  taken here (rule 6).

## Amendment 1: R1(b)'s limit counts docs_site (2026-12-16)

Written after the run of T1 to T5, L1 and L2 and before any run of R1, U1 or N1; nothing above is changed. R1(b) as
registered requires that "the base runs no binary of `rcfd-cli`" for a merge whose files are all under `docs/`. Every such
merge has `cargo test -p rcfd-cli --release --test docs_site` in the always group of the base and of the head (D2 does not
change the always group), and `docs_site` is a binary of `rcfd-cli`; so the limit cannot hold for any docs merge. The
defect is in the wording of the limit, found by reading `make_plan` again before the run, not by a result.

R1 is run once, as registered, and its limit (b) is recorded as written. In the same run of `r1_u1.py` the corrected row
**R1(b')** is evaluated: for the file list of c79385d6d less every file not under `docs/`, the base's always group and
selection hold no `cargo test -p rcfd-cli --release --test ui_cli_adr0730`, and the head's `built` holds it. The source of
the limit is the F-1163 acceptance, kind code verification. By the registered decision rule the item is partial if R1 as
registered misses, whatever R1(b') gives: a check met only after an amendment does not count towards done.

## Addendum 1: results (2026-12-16)

Written after the runs; nothing above is changed. Written by Claude Opus 5.5 (`claude-opus-5-5`). Commits: 9dfec8b3b (this
registration, alone), e84d3dc7b (the code C: `scripts/push_main.py` and `scripts/test_push_main_src_docs.py`), 53281bf1d
(the committed mutation M1), b5104c02d (amendment 1), then this addendum with the proposal. Each check was run once, in
the registered order, with the scratch `TMP`, `TEMP`, `CARGO_TARGET_DIR` and `CARGO_BUILD_JOBS=2` (free commit memory 43 GB
before the build). Scratch scripts and logs in S: `r1_u1.py`, `r1_u1.log`, `mutate.py`, `mutate.log`, `nc1/dry.log`,
`nc1/base.py`, `nc1/base.log`, `nc1/run.py`, `nc1/run.log`.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 | `test_s1` passes | passed (one run of the new file at 53281bf1d: 7 tests, OK) | yes |
| T2 | `test_s2` passes | passed | yes |
| T3 | `test_p1`, `test_p2` pass | passed | yes |
| T4 | `test_n1` passes | passed | yes |
| T5 | `test_f1`, `test_f2` pass | passed | yes |
| R1 | (a) and (b) as registered | (a) held: `built_crates` `["rcfd-api"]`, 440 commands equal to the 440 wanted, the head runs 508 commands and every one of the base's 68; (b) missed: the base runs `cargo test -p rcfd-cli --release --test docs_site` (amendment 1) | **no** |
| R1(b') | base without `ui_cli_adr0730`, head's `built` with it (amendment 1) | base without it; head's `built` holds it | yes (after an amendment) |
| U1 | 40 of 40 | 40 of 40 (28 with no named page, plans equal in every key; 12 naming a page, 11 by `rcfd-api` and 1 by `rcfd-post`, always groups equal and 427 to 497 commands more) | yes |
| N1 | listed, base without it, refused at it | dry run: `built-in pages: 454 integration-test binaries of rcfd-api and of the crates that depend on them (rcfd-cli,rcfd-mcp,rcfd-workspace)`, `ui_cli_adr0730` among them; base plan without it; `do_run` exit 1, `push_main: FAILED (exit 101): cargo test -p rcfd-cli --release --test ui_cli_adr0730 (in each of 3 runs: ui_cli_adr0730::help_glossary_and_errors_print_json)`, ledger unchanged, HEAD the merge 9df23c96e; 375 commands answered 0 unrun, as registered | yes |
| L1 | both pass, unedited | `test_push_main.py` 91 tests OK; `test_push_main_docs.py` 11 tests OK | yes |
| L2 | seven patches apply | `git apply --check` exit 0 for each of the seven | yes |

L3, the rest of L4 and P run on this addendum's commit; their output is in the report to the lead.

### Mutations

Each run once on a fresh `git archive` copy of e84d3dc7b's `scripts/` (`mutate.py`, the replaced text found once):

| Id | Caught by |
|---|---|
| M1 (committed) | `test_p1` (with `test_p2`, `test_s1`, `test_f1`, `test_f2`) |
| M2 | `test_s1` (with `test_p1`, `test_p2`, `test_f1`, `test_f2`) |
| M3 | `test_s2` (with `test_n1`) |
| M4 | `test_s2` (with `test_n1`) |
| M5 | `test_f1` (with `test_f2`) |
| M6 | `test_p1` |
| M7 | `test_n1` |

Deviations: amendment 1. Not run: a full `--run` of N1 (stubbed as registered); `npm test`, `cargo fmt`, `clippy` and
`baseline_hashes` (no crate, Studio file or solver file touched). No golden, `baseline_hashes.rs`, existing test, ledger
or `docs/roadmap.json` changed.

Actual size: partial; 1; 2; 1; 150000 (amendment 1 counted as a further registration; heavy runs: N1's build, `docs_site`).

Decision by the registered rule: **partial**: R1 missed as registered (limit (b) counted `docs_site`); T1 to T5, U1, N1,
L1 and L2 met, R1(b') met after amendment 1, M1 to M7 caught.

### Open questions for the maintainer

Question 1 stands. U1 measures it: 12 of the last 40 merges changed a page named in a `src/` literal and would each have
run 427 to 497 more binaries, never cut; only `ui.rs` builds a page in. Recommendation (b), as the follow-up below.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1101, 2026-12-16, partial: push_main now runs, never cut and never twice, the integration tests of every crate whose src/ names a changed docs page in a literal, and of its dependents (the plan's built group, after the always group); 7 new and 102 existing script tests pass, 40 of 40 recent merges plan as before or as a superset, the negative control (glossary cut to 19 rows) planned and refused at rcfd-cli's ui_cli_adr0730, 7 of 7 mutations caught; R1 missed as registered (its limit counted docs_site) and was corrected by amendment 1.

> Gap: Missing: R1 met as registered (its limit (b) counted docs_site, an rcfd-cli binary every docs merge runs; the corrected R1(b') of amendment 1 was met). Open: which naming counts. Any page named in a src/ literal runs the naming crate's whole integration suite and its dependents', never cut: 12 of the last 40 merges would have run about 440 more binaries each (ADR 1101 Q1).

> Follow-up: push_main's built group only for a docs page built in by include_str! or include_bytes!. Deps: F-1163. Acceptance: Every limit not stated here is registered in the ADR before the run. The built group of push_main (ADR 1101) is formed only for a changed docs page that a source under a crate's src/ builds in by include_str! or include_bytes!; a page only quoted in a src/ literal adds no command; the plan of the merge c79385d6d still holds rcfd-cli's ui_cli_adr0730; of the 40 merges of ADR 1101's U1, those that change neither docs/glossary.md nor docs/case-schema.md plan exactly as at the base.

The same entries are `docs/roadmap/proposals/1101-F-1163.json`.
