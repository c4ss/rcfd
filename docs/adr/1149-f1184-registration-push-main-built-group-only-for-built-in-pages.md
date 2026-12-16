# ADR 1149: F-1184 registration: push_main's built group only for a docs page built in by include_str! or include_bytes!

Status: **REGISTERED 2026-12-16, written before any code of F-1184 and before any run of its checks.** What was done
before this text: reading (below) and two read-only listings, not checks: `git grep` of `include_str!`/`include_bytes!`
under `crates/` at B, and, for each of the 40 merges of ADR 1101's U1, `git diff --name-only <merge>^1 <merge> --
docs/glossary.md docs/case-schema.md` (finding 3). No code is written in the worktree and no check of this registration
was run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1184-push-main-built-group.md` ([the brief](briefs/f1184-push-main-built-group.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1184-push-main-built-group`, at
the brief's commit 0f060bf39 (`0f060bf39564766c0ab196215671c1075fe3beb2`), named B below; never `origin/main`. ADR 1101's
base f8e778cf3 (`f8e778cf32f4e02e5206634c5d57513c76e8d120`) is named A. Scratch folder
`E:/projects/cfd/w49i-work/f1184-push-main-built-group-scratch` (named S below).

Size (agent): done; 0; 0; 0; 120000

## The item

The acceptance of F-1184 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The built group of push_main (ADR 1101) is formed only for a changed docs page that a source under a crate's src/ builds in by include_str! or include_bytes!; a page only quoted in a src/ literal adds no command; the plan of the merge c79385d6d still holds rcfd-cli's ui_cli_adr0730; of the 40 merges of ADR 1101's U1, those that change neither docs/glossary.md nor docs/case-schema.md plan exactly as at the base.

Clauses: **c1** the built group is formed only for a changed page that a source under a crate's `src/` builds in by
`include_str!` or `include_bytes!`; **c2** a page only quoted in a `src/` literal adds no command; **c3** the plan of the
merge c79385d6d still holds `cargo test -p rcfd-cli --release --test ui_cli_adr0730`; **c4** of the 40 merges of ADR 1101's
U1, those that change neither page plan exactly as at the base. The item is question 1, option (b), of
[ADR 1101](1101-f1163-registration-push-main-runs-the-crate-and-dependents-of-a-named-page.md), its recommendation.

**The base of c4.** "The base" is read as A, the base of ADR 1101's U1, whose push_main has no built group: at B the rule
of ADR 1101 gives 12 of the 40 merges a built group, 8 of them for pages only quoted (ADR 1101 addendum 1), so "exactly as
at B" could not hold for those and contradicts c2. Between A and B `scripts/push_main.py` changed in one commit only,
e84d3dc7b (F-1163), so the plan at A is the plan at B without ADR 1101's rule. Taken on the maintainer's standing instruction
of 2026-11-11 (take the recommendation).

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work; the entry of F-1184 in
`docs/roadmap.json` (by a script); ADR 1101 in full (its D1, D2, R1, U1, amendment 1 and addendum); 
`scripts/test_push_main_src_docs.py` in full and its committed patch; of `scripts/push_main.py` the docstring (lines 1 to
40) and lines 740 to 990 (the docs readers, `src_naming_crates`, `make_plan`, `print_plan`); the hunk heads of the eight
committed patches of push_main's tests; ADR 1101's scratch scripts `r1_u1.py` and `explore.py` (read, not run); `git show
--stat` of c79385d6d. Bytes read: about 90 000. No published source is needed: the item is a rule of a script, from first
principles (what `include_str!` and `include_bytes!` do: they embed the file at the path given, relative to the file in
which the macro is written, at compile time; the Rust standard library's documentation of the two macros, read from
memory, which says so in those words; no source could be read offline here and nothing beyond that sentence is used).

What the reading shows, before any code:

1. **The pages built in.** At B, of the 89 `include_str!`/`include_bytes!` under `crates/`, two under a crate's `src/` name
   a page under `docs/`: `crates/rcfd-api/src/ui.rs` lines 41 and 43, `include_str!("../../../docs/glossary.md")` and
   `include_str!("../../../docs/case-schema.md")`.
2. **The existing tests.** `test_push_main_src_docs.py`'s fixture builds its page in with `include_str!`; its `test_s2`
   and `test_n1` require no crate for sources that only quote a page or a folder. No existing test pins a crate for a page
   only quoted, so none needs an edit (rule 2). The committed patch of that file holds lines 937 to 943 of `push_main.py`
   (in `make_plan`) as its context; this work does not change them.
3. **The 40 merges of U1** (the 40 newest first-parent merges at A, 9724761d0 the oldest): four change
   `docs/case-schema.md` (c79385d6d, 4eb1722d8, 823f03a0e, 6ca3fe3d9), none `docs/glossary.md`. So c4 covers 36 merges.

## Design

**D1. A crate builds a changed page in.** `src_naming_crates(root, sha, pages, idx, sources=None)` keeps its name, its
arguments and its callers (`make_plan`, and the tests that replace it). A crate C (the owner by `touched_crates`) is
returned when a source under `<C's dir>/src/`, read from the merge commit's tree by ADR 1072's `docs_sources`, holds, on a
line that does not begin (after white space) with `//`, `include_str!(` or `include_bytes!(` followed by one string
literal, plain (`"..."`) or raw (`r"..."`, `r#"..."#`), whose path joined to the folder of the source and normalised
(`posixpath.normpath`, `\` read as `/`) is the changed page. Any other naming of a page in a `src/` literal adds no crate.
`make_plan`, `print_plan`, `do_run` and ADR 1072's readers are not changed: the built group of ADR 1101 D2 follows from D1
as before. The docstring's paragraph of ADR 1101 says so.

## Checks (rule 14)

The new script test is `scripts/test_push_main_built_group.py` (run as `python scripts/test_push_main_built_group.py`), in
temporary repositories and on the script's functions; no cargo is started by it. It uses the fixture of
`test_push_main_src_docs.py` (crates `a`, `b` on `a`, `c`, `d` on `b`; page `docs/p.md`), imported, not edited.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | c1 | `BuiltIn.test_b1_a_page_built_in_gives_its_crate`: `src_naming_crates` gives `["a"]` for `crates/a/src/lib.rs` with `include_str!("../../../docs/p.md")`, `["b"]` for `crates/b/src/x.rs` with `include_bytes!( "../../../docs/p.md" )`, `["c"]` for `crates/c/src/m/n.rs` with `include_str!(r#"../../../../docs/p.md"#)`; `make_plan` of a merge changing `docs/p.md` in a temporary repository with the first source has `built_crates` `["a"]` and `built` the four binaries of `a`, `b`, `d` | passes | F-1184 acceptance; D1 | passes | exact | code verification |
| T2 | c2 | `BuiltIn.test_b2_a_page_only_quoted_adds_no_command`: no crate for `src/` sources holding `"docs/p.md"` in a constant, `root.join("docs").join("p.md")`, `include_str!("../../../docs/q.md")`, `// include_str!("../../../docs/p.md")`, `/// include_str!("../../../docs/p.md")`, `include_str!("../docs/p.md")` in `crates/a/src/lib.rs` (it builds in `crates/docs/p.md`), and `include_str!("../../../docs/p.md")` in `crates/d/tests/dt.rs` and `crates/d/benches/b.rs`; `make_plan` of a merge changing `docs/p.md` in a temporary repository where `crates/a/src/lib.rs` only quotes it: no key `built` or `built_crates`, and the whole plan equals the plan with D1 giving no crate | passes | F-1184 acceptance; D1 | passes | exact | code verification |
| R1 | c3 | scratch `S/r1_u1.py`: the plan of the merge c79385d6d (`c79385d6db0cc51bb9e211d67b1d6f0d777b2a6e`), its own file list, by the head script, with the index `S/idx.json` (built at B by `adr_test_index.build` from `cargo metadata --no-deps`), the ledger rows at B, no recorded times, budget 30, default 60: `built_crates` `["rcfd-api"]`, `built` holds `cargo test -p rcfd-cli --release --test ui_cli_adr0730`, and the whole plan equals the plan of B's script (`git archive` copy in `S/B`) | as stated | F-1184 acceptance | holds | exact | code verification |
| U1 | c4 | the same script: the 40 newest first-parent merges at A, each with its own file list, planned by the head script and by A's script (`git archive` copy in `S/A`) as in R1. A merge that changes neither page: the two plans are equal, every key. A merge that changes one: `built_crates` `["rcfd-api"]` and the plan equals B's plan of it, every key | 40 of 40; 36 of the first kind (finding 3); the counts recorded | F-1184 acceptance ("plan exactly as at the base") | 40 of 40 | exact | unchanged default output |
| L1 | - | `python scripts/test_push_main.py`, `python scripts/test_push_main_docs.py`, `python scripts/test_push_main_src_docs.py` at the code commit | all pass; none edited (L3) | rule 2 | all pass | exact | unchanged default output |
| L2 | - | `git apply --check` of each of the eight existing patches of push_main's tests (`test_push_main.{items,joint,leftout,measures,resume,retries}.mutation.patch`, `test_push_main_docs.mutation.patch`, `test_push_main_src_docs.mutation.patch`) at the code commit | exit 0 each | rules 2, 16 | exit 0 | exact | unchanged default output |
| L3 | - | `git diff --name-only` B to the head | only `scripts/push_main.py`, `scripts/test_push_main_built_group.py`, `scripts/test_push_main_built_group.mutation.patch`, this ADR and `docs/roadmap/proposals/1149-F-1184.json` | the brief's owned files; rule 3 | as stated | exact | unchanged default output |
| L4 | - | `git apply --check` of the committed patch; `python scripts/roadmap_proposals.py check --at 0f060bf39564766c0ab196215671c1075fe3beb2 --start 1199 docs/roadmap/proposals/1149-F-1184.json`; a scratch script `S/links.py` that resolves every relative link of this ADR to a file of the head | exit 0 each; no link unresolved | rules 7, 9, 16; the brief | pass | exact | code verification |
| P | - | `python scripts/process_report.py --check` | 0 failures, except a generated file that is only not current (rule 7) | rule 7 | as stated | exact | code verification |

No row is of kind validation: the item claims no agreement with a measured case. No Rust source, crate, golden, hash
table or `baseline_hashes.rs` is touched (L3), so `cargo fmt`, `cargo clippy`, `--lib` and `baseline_hashes` are not run.
`docs_site` is not run locally: the brief allows locally only cargo check, fmt and clippy of touched crates and the new test
files, and this work changes only this ADR under `docs/`; L4's link check stands for it.

**The registered run** is local, each command once, with `TMP` and `TEMP` `S/tmp`. A full gate run on GitHub is
registered as not needed for this work: the brief records that the hosted runners are saturated (some twenty full gates
queued that day) and that nothing is pushed; no Rust changes. Order: on the code commit, T1 and T2 (one run of the new file,
before the committed patch exists), L1, L2; the index (`cargo metadata --no-deps`, no build) and R1 and U1; the mutations;
then the results commit (addendum 1 and the proposal); then, at the head, L3, L4 and P.

### Negative controls and mutations (rule 16)

Controls inside the rows: T2's sources, U1's 36 merges, and the first source of T1 against T2's quoted page in the same
crate. Mutations, each on a `git archive` copy of the code commit's `scripts/` in `S/mut`, applied by the scratch script
`S/mutate.py` with a guard that the replaced text occurs exactly once, then `python scripts/test_push_main_built_group.py`
in the copy, which must fail in the named test; each run once:

| Id | Mutation | Must be caught by |
|---|---|---|
| M1 | `src_naming_crates` names a crate for any direct literal of the page, as at B (the include filter removed) | T2 (`test_b2_a_page_only_quoted_adds_no_command`) |
| M2 | the path is not resolved against the source's folder: a path that ends in `/<page>` counts | T2 |
| M3 | `include_bytes!` is not recognised | T1 (`test_b1_a_page_built_in_gives_its_crate`) |
| M4 | a line that begins with `//` is not skipped | T2 |
| M5 | a raw literal is not recognised | T1 |

M1 is committed as `scripts/test_push_main_built_group.mutation.patch`, made with `git diff`, first line `# expect-fail:
python scripts/test_push_main_built_group.py`, the form of the patches of push_main's tests.

## Decision rule

**done** for F-1184 if T1, T2, R1 and U1 are met in their registered run with no amendment, L1 to L4 and P pass, the
defaults are unchanged (U1, L1 to L3) and each of M1 to M5 is caught by its registered check; **partial** otherwise, naming
the check that missed or was not run. A clause whose run was not made is not met. A missed limit is recorded with its
number (rule 2).

## Not covered

- A page built in by a path that is not one literal: `concat!(env!("CARGO_MANIFEST_DIR"), ...)`, a macro of the crate's
  own, `include!`, a `build.rs`, or a macro inside a `/* */` block comment (counted).
- A page read at run time by a `src/` source: ADR 1072's readers still give that crate's `--lib`; no integration tests of
  dependents run for it (the narrowing the item asks for).
- `docs/process/lead-process.md` and `docs/test-process.md` 7.4 are not changed (not files of this brief).

## Addendum 1: results (2026-12-16)

Written after the runs; nothing above is changed. Written by Claude Opus 5.5 (`claude-opus-5-5`). Commits: 521cc6741 (this
registration, alone), dca62b459 (the code C: `scripts/push_main.py` and `scripts/test_push_main_built_group.py`), a27746a71
(the committed mutation M1), then this addendum with the proposal. Each check was run once, in the registered order, with
the scratch `TMP` and `TEMP`; no cargo build was made (`cargo metadata --no-deps` only, for the index). Scratch scripts and
logs in S: `index.py`, `meta.json`, `idx.json` (19 crates, 8744 tests), `ledger_B.tsv`, `r1_u1.py`, `r1_u1.log`,
`mutate.py`, `mutate.log`, `links.py`.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 | `test_b1` passes | passed (one run of the new file at dca62b459: 2 tests, OK) | yes |
| T2 | `test_b2` passes | passed | yes |
| R1 | `built_crates` `["rcfd-api"]`, `built` holds `ui_cli_adr0730`, plan equals B's | `["rcfd-api"]`; 444 commands in `built`, `ui_cli_adr0730` among them; the plan equals B's in every key | yes |
| U1 | 40 of 40; 36 of the first kind | 40 of 40: 36 change neither page and equal A's plan in every key (8 of them had a built group at B: 7 for `rcfd-api`, 1 for `rcfd-post`, pages only quoted); 4 change `docs/case-schema.md`, each with `built_crates` `["rcfd-api"]` (439 to 453 commands) and equal to B's plan in every key | yes |
| L1 | three files pass, unedited | `test_push_main.py` 91 tests OK; `test_push_main_docs.py` 11 OK; `test_push_main_src_docs.py` 7 OK | yes |
| L2 | eight patches apply | `git apply --check` exit 0 for each of the eight | yes |

L3, L4 and P run on this addendum's commit; their output is in the report to the lead.

### Mutations

Each run once on a fresh `git archive` copy of dca62b459's `scripts/` (`mutate.py`, the replaced text found once):

| Id | Caught by |
|---|---|
| M1 (committed) | `test_b2` |
| M2 | `test_b2` |
| M3 | `test_b1` |
| M4 | `test_b2` |
| M5 | `test_b1` |

Deviations: none. Not run: a full gate on GitHub (registered as not needed, the brief's reason); `docs_site` (L4's link
check stands for it, as registered); `cargo fmt`, `clippy`, `--lib` and `baseline_hashes` (no Rust source touched). No
golden, `baseline_hashes.rs`, existing test, existing patch, ledger or `docs/roadmap.json` changed.

Actual size: done; 0; 0; 0; 110000.

Decision by the registered rule: **done**: T1, T2, R1 and U1 met in their registered run with no amendment, L1 and L2
pass (L3, L4 and P at the head, in the report), the defaults unchanged, M1 to M5 caught.

### Open questions for the maintainer

None.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1149, 2026-12-16, done: push_main's built group (ADR 1101) is now formed only for a changed docs page that a src/ source builds in by include_str! or include_bytes! of one literal resolved against its folder; c79385d6d still plans rcfd-cli's ui_cli_adr0730 (444 built commands, plan as at the base), 36 of the 40 merges of ADR 1101's U1 that change neither built-in page plan exactly as before ADR 1101 (8 of them lose a built group), 2 new and 109 existing script tests pass, 5 of 5 mutations caught.

The same entries are `docs/roadmap/proposals/1149-F-1184.json`.
