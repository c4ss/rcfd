# ADR 1236: F-1219 registration: a file under a crate that is no Rust source selects the binaries that read it, and a workflow change that only moves an action's pin selects no Rust test

Status: **REGISTERED 2026-12-18, written before any code of F-1219 and before any run of its checks.** What was done
before this text: the reading below, and counts over the tracked files with `git ls-files` and `grep` (the kinds of
files under `crates/` that are no `.rs` file, the `include` macros, the literals beside `CARGO_MANIFEST_DIR`). No
selection, replay or comparison was run, at the base or with any candidate rule. Results go in addenda at the end;
nothing above them is changed after a run.

Written by Fable 5.2 (`claude-fable-5-2`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1219-select-tests-non-rust-files.md` ([the brief](briefs/f1219-select-tests-non-rust-files.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch
`f1219-select-tests-non-rust-files`, at 393d8e045 (`393d8e045bbac4292c9426bdb1827a65c472da9b`), the commit of the
brief, called B0 below. Scratch folder `E:/projects/cfd/w49i-work/f1219-select-tests-non-rust-files-scratch` (S below).

Size (agent): done; 0; 0; 1; 230000

## The item

F-1219 in `docs/roadmap.json`, acceptance, in clauses:

> Every limit not stated here is registered in the ADR before the run. (c1) scripts/select_tests.py gives a file under a crate's folder that is not a .rs file, a Cargo.toml, a build script input or a file of the select-everything list the binaries its readers name (ADR 1072's scan as extended by ADR 1133) and, when no reader is found, the crate rule as now; (c2) a replay over every first-parent commit since 2026-11-12 still selects ADR 1133's fourteen tests with no miss, (c3) and over ADR 1157's 40 merges the median share of recorded test seconds is reported beside ADR 1157's 37.1 %, with the symbol graph of ADR 1157 rerun on the narrowed fallback.

And from the brief (the lead, from the Dependabot runs of 2026-12-17), called c4 here: the pull-request check selects
"tests, all" for a pull request whose only change is an action version pin in `.github/workflows`; a rule for that case
is registered and shown by a test.

## What was read

AGENTS.md, the rules and the brief, in full. `scripts/select_tests.py`, `scripts/select_tests_replay.py`,
`scripts/finer_selection.py`, `scripts/pr_check.py`, `scripts/test_select_tests.py` and
`.github/workflows/pr-check.yml`, whole; `gate_test.resolve_selection`; push_main's `LITERAL`, `CHAIN_SEP`,
`touched_crates`, `dependents` and the call of `plan_group`; the fixtures of `scripts/test_pr_check.py` and
`scripts/test_finer_selection.py`; the three committed mutation patches of the selector's tests.
[ADR 1133](1133-f1186-registration-the-selector-script-and-its-replay-over-mains-history.md): the design (D1 to D7), the
replay's two lists, the results. [ADR 1157](1157-f1188-registration-symbol-graph-and-coverage-selection-measured.md):
D5 to D7, the checks, addendum 1. The file lists of the scratch folders of F-1186 and F-1188 (read only; the inputs of
R and E below are there).

Findings, all at B0:

1. Under `crates/`, 597 tracked files are no `.rs` file: 285 `*.mutation.patch`, 19 `Cargo.toml`, the rest data (164
   `.toml`, 52 `.msh`, 22 `.inp`, 18 `.json`, ...). 569 lie under a `tests/` folder, 6 under a `src/`, 3 under
   `crates/rcfd-api/rules/`.
2. No crate has a build script: no `build.rs` beside a manifest (`crates/rcfd-runner/src/build.rs` and
   `crates/rcfd-workspace/src/build.rs` are modules) and no manifest has a `build =` key.
3. The scan of ADR 1133 D3 sees a read only when a literal path holds the file's whole path from the repository's root
   (`"crates/rcfd-api/tests/solid_cases"`, `"../../cases/k/x.toml"`). A crate's tests name their own files from the
   crate's folder: `Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("solid_cases")` (the chain is
   `tests/solid_cases`), `"tests/data"`, and from another crate `"../rcfd-io/tests/data"` (15 times) or, joined to a
   function that returns `crates/`, `"rcfd-api/tests/{folder}/{name}.toml"`. The scan finds none of these: today the
   crate rule covers them (the own crate, and a dependent).
4. 91 `include_str!`, `include_bytes!` and `include!` with one literal argument, relative to the including file
   (`"golden/x.json"`, `"../rules/setup_rules.json"`); two with `concat!` in `crates/rcfd-workspace/src/examples.rs`
   (files under `cases/`, outside the crates).
5. Format strings name data folders in 13 places (`"tests/validate_case_f1032/{n}.toml"`,
   `"{}/tests/{file}"`): the part before the first `{` is the folder.
6. Sweeps: `crates/rcfd-api/tests/feature_registry_f1112.rs` and others list `crates` and each crate's `tests`; ADR
   1133's R3 selected 84 binaries for a planted file by such folder reads. A sweep is a reader of every file under
   `crates/`, so "a reader is found" for every such file if a sweep counts.
7. push_main's plan takes its first two groups from its own crate rule (`touched_crates`, `dependents`); the selector
   only adds a third group. `gate.yml` and `pr-check.yml` take the selector's answer as the whole selection.
8. `select_tests.py` and `finer_selection.py` are unchanged since ADR 1157's measurement (`git log`: 6454659e8 and
   3617100c0).
9. The workflows pin every action as `uses: owner/repo@<40 hex> # vX.Y.Z` (`.github/workflows/pr-check.yml`, 11
   lines of that form). `.github/` is on the select-everything list by the file's name alone; the selector never
   reads a diff's text.

## Sources

First principles, as ADR 1133: a file reaches a test binary by being compiled into it or by being read when the test
runs. The scan and its two kinds of read are ADR 1072 D1 and ADR 1133 D3, read in the repository. The numbers beside
which results are reported are ADR 1157's addendum 1 (row E5: 37.1 % and 36.4 %) and ADR 1133's addendum 1 (R1, R2).
The form of a pinned action is read from the repository's own workflow files (finding 9); no vendor page is a source.

## Design

**D1. Which files (c1).** A changed file F is *narrowable* when all hold: a crate C of the model owns it (the longest
prefix, as now); its name does not end in `.rs`; it is not on the select-everything list (a `Cargo.toml` is on it);
it does not lie under `<C>/src/`; and C has no `<C>/build.rs` among the sources. The last two are the registered reading
of "a build script input" and of what is compiled in: a file under `src/` is taken as compiled into the crate, and a
build script may read any file of its crate, so both keep the crate rule. A build script named by a manifest's `build`
key is not seen by the selector (it does not read manifests); check T7 fails when a manifest of the workspace gets one.

**D2. Crate-relative reads (the scan, extended a second time).** For a source S (a `.rs` file under a crate C_S with
folder D_S), each chain path of ADR 1072 is cleaned: split at `/`; leading components that are empty, `.` or hold a
`{` are dropped; the path is cut before the first component that holds `{` or `*` (what precedes a format argument is
a folder); a path with nothing left is dropped. The *bases* of S are D_S and every folder above it, the repository's
root included (`CARGO_MANIFEST_DIR` and the working directory of a test are D_S; helpers return `crates/` or the root).
A cleaned path p names the target t from a base b when p equals the relative path from b to t (with `..` where t is not
under b). S reads the narrowable file F of crate C:

- **direct**, when an uncut p names F from a base of S;
- **include**, when the one literal argument of `include_str!`, `include_bytes!` or `include!` in S, taken relative to
  S's own folder, is F;
- **folder**, when a p (cut or not) names, from a base of S, a folder that holds F and lies below C's folder. The
  crate's folder itself and anything above it is not a target here: that is a sweep, which ADR 1133's scan already
  selects where a literal holds the whole path, and it is no evidence of how the crate uses F.

What a reading source selects is ADR 1133 D3's mapping (a root file under `tests/`: its binary; a file under
`tests/<folder>/`: the roots that declare `mod <folder>;`), except that a source under `src/` gives every binary of its
crate and of the crates that depend on it, for any kind of read: the code that reads is compiled into all of them, and
the crate rule that covered this is the thing being dropped. A source that is neither (an example, a bench) selects
nothing.

**D3. The rule (c1).** For a narrowable F, the binaries of D2's readers are always selected, from every crate. F has
*an own reader* when a source of C itself selects at least one binary by a direct read, an include, or a folder read
whose folder lies at least two levels below C's folder (`tests/data`, not `tests`: a crate's test that lists its whole
`tests/` folder is a sweep too). With an own reader, rule 2 of ADR 1133 D4 (the crate and its dependents) is not
applied for F. Without one, rule 2 applies as now. Rules 1, 3, 4, 5 and 6 are unchanged for every file; a `.rs` file
is treated exactly as before.

This is narrower than the acceptance's words in one respect, registered here and taken on the maintainer's standing
instruction of 2026-11-11 (take the recommendation): a reader in *another* crate, and a sweep, do not switch the crate
rule off. Reason: a crate's own tests are the likeliest readers of a file in its folder; where the scan sees none of
them, the likeliest cause is a path it cannot see (built from parts that are no literals), and then the crate rule is
the only thing that selects them. By finding 6 the literal reading ("any reader") would drop the crate rule for every
file under `crates/`. The selection is never smaller than the acceptance's wording gives.

**D4. A change that only moves pins (c4).** A file under `.github/workflows/` whose name ends in `.yml` or `.yaml` is
*pin-only* in `base..head` when `git diff -U0 --no-renames base head -- <file>` shows a file present on both sides,
at least one removed line, as many added lines as removed ones, and each removed line with the added line of the same
rank both of the form

    <indent>[- ]uses: <owner>/<repo>[/<path>]@<ref>[ # comment]

with the same text before the `@` (indent, dash, quote, action). Only the ref and the comment differ. A pin-only file
is placed without a Rust binary, before rule 1: no test binary is built from a workflow file, and the version of an
action is no input of a test binary (the toolchain is named by `with: toolchain`, which is another line). Any other
change under `.github/` stays on the select-everything list. A fault while reading the diff leaves the file there (a
fault selects everything). The diff is read by the command line (`run`), by `plan_group` for push_main (between the
merge's first parent and the merge) and by the replay; `select` takes the pin-only files as a parameter, empty by
default. With no other change the selector prints no line, `gate_test.resolve_selection` gives an empty list and
`pr_check.plan` gives mode `none`, which builds no test binary (ADR 1168).

**D5. What does not change.** No caller is edited except the one argument in `plan_group` and in the replay. push_main's
own two groups (finding 7) keep the crate rule; this item narrows the selector's answer, which is the whole selection
for `gate.yml`'s input and for the pull-request check. `finer_selection.py` is not edited: its fallback calls
`select`, so the rerun of c3 measures it on the narrowed rule. No existing test file is edited: the assertions of
`test_select_tests.py` that a file under crate m named only by crate z's test selects m's binaries too hold under D3.

## Checks (rule 14)

New tests in `scripts/test_select_tests_f1219.py`, run once after the code commit with
`python scripts/test_select_tests_f1219.py`.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | c1 | `Narrow.test_n1_an_own_reader_gives_its_binaries_and_not_the_crate`: a file under crate m's `tests/data/` that one test of m names from the crate's folder selects that binary only, not m's other binaries nor a dependent's | passes | F-1219 acceptance; D3 | passes | exact | code verification |
| T2 | c1 | `Narrow.test_n2_without_an_own_reader_the_crate_rule_stays`: no reader; a reader in another crate only; a test of the crate that lists only `tests`: each gives the crate and its dependents, with the readers added | passes | F-1219 acceptance ("when no reader is found, the crate rule as now"); D3 | passes | exact | code verification |
| T3 | c1 | `Narrow.test_n3_the_forms_of_a_read`: direct; include relative to the source; a module file under `tests/<folder>/` gives the roots that declare it; a format string gives its folder; `../m/tests/data` and `m/tests/{f}` from another crate add that crate's binary; a reader under `src/` gives its crate and the dependents | passes | D2 | passes | exact | code verification |
| T4 | c1 | `Narrow.test_n4_what_is_never_narrowed`: a `.rs` file, a file under `src/`, a file of a crate with a `build.rs`, each with an own reader, keep the crate rule; a `Cargo.toml` stays `ALL` | passes | F-1219 acceptance (the excluded files); D1 | passes | exact | code verification |
| T5 | c4 | `Pins.test_p1_a_diff_that_only_moves_pins`: a moved ref with its comment is pin-only; another action, a changed `with:` line, an added line, a new file, a deleted file are not | passes | the brief; D4 | passes | exact | code verification |
| T6 | c4 | `Pins.test_p2_the_command_line_the_plan_and_the_pull_request_check`: in a repository made for the test a commit that only moves a pin gives no line, `pr_check.plan` mode `none` with no name, and `plan_group` no unit; the same with a crate's file gives that crate only; another line of the workflow gives `ALL` and mode `all` | passes | the brief ("select no Rust tests ... show it by a test"); D4 | passes | exact | code verification |
| T7 | c1 | `Guard.test_g1_no_manifest_names_a_build_script`: no tracked `Cargo.toml` of the repository has a `build` key naming a file | passes | D1 | passes | exact | code verification |
| L1 | - | `python -m unittest discover -s scripts -p "test_*.py"` (CI's scripts job) at B0 and at the code commit, every existing test file unedited | no test fails or errors at the code commit that passes at B0 | rule 3; the brief | none new | exact | unchanged default output |
| R1 | c2 | `scripts/select_tests_replay.py --head <code commit>` with `cargo metadata --no-deps` of the checkout and the seconds of run 49646095945 (F-1186's `gates/r49646095945`), once: its R1 | 14 of 14 tests selected (0 misses) | F-1219 acceptance ("with no miss") | 14 of 14 | exact | code verification |
| R2 | c2 | the same run: its V1, R3 and R2 | V1 equal; R3 met; median share at most 10.1 % | ADR 1133 (V1, R3, R2), unchanged | met; about 0.6 % | 16 | code verification |
| E0 | c3 | `finer_selection.py compare` with B0's `scripts/` (a `git archive` copy in S) and F-1188's inputs (its `meta.json`, `graph.json`, `cov.json`, `e3/times.tsv`, `base/*/times.tsv`, `merges40.txt`, base 4ef80ad17, export 159 s, slowdown 7.12), once: the control | the medians reported; expected ADR 1157's 37.1 % (0.3706) and 36.4 % (0.3641) | ADR 1157 addendum 1, E5 | equal to four decimals | n/a (reported) | solution verification |
| E1 | c3 | the same command with the code commit's `scripts/`, once | median and mean share over the 40 merges of F-1186's selector and of the symbol graph, reported beside E0's; the fourteen tests selected by both (0 misses) | F-1219 acceptance | F-1186 between 30 % and 37.1 %, the symbol graph below 36.4 %; 14 of 14 | n/a (reported); exact for the fourteen | solution verification |
| E2 | c3 | E1 once more with the `*.mutation.patch` files left out of each merge's files (ADR 1157's `nopatch.py`, copied to S) | reported, no limit; it is the number question 1 asks for | ADR 1157 addendum 1 (the same rerun) | below E1 | n/a (reported) | solution verification |
| E3 | c1 | a count on the code commit's tree by a scratch script: of the tracked files under `crates/` that are no `.rs` file and no `Cargo.toml`, how many have an own reader, by kind of file | reported, no limit | D3 | the patches none; most data files one | n/a (reported) | solution verification |
| L2 | - | `git apply --check` of every tracked `*.mutation.patch`; `python scripts/roadmap_proposals.py check docs/roadmap/proposals/1236-F-1219.json` | exit 0 each, except the two patches the brief names as stale (`canvas-f1150.spec`, `overset_fingerprints_adr0748`) | rules 9, 16; the brief | pass | exact | code verification |
| P | - | `python scripts/process_report.py --check` | 0 failures, except a generated file that is only not current (rule 7) | rule 7 | as stated | exact | code verification |

No row is of kind validation: the item claims no agreement with a measured case. No test takes two minutes; none is
ignored. No Rust source or test is changed, so no crate's `--lib`, `rustfmt`, `clippy` or `baseline_hashes` is run and
no hosted gate is started (the brief asks for one only if Rust changed); no golden, hash table or existing test is
touched. This ADR is under `docs/`; `docs_site` is not built on the shared machine for it and is left to the lead's
push checks, said here and in the report.

**The order of the runs**, each once: L1 at B0; the code commit; T1 to T7; L1 at the code commit; R1 and R2 (one run);
E0; E1; E2; E3; the mutations; the results commit; L2 and P at the head.

### Negative controls and mutations (rule 16)

Each on a copy of the code commit's `scripts/` in S, one run of the new test file per mutation:

| Id | Mutation of `select_tests.py` | Must be caught by |
|---|---|---|
| M1 | a reader of another crate counts as an own reader | T2 |
| M2 | a folder read one level below the crate's folder (`tests`) counts as an own reader | T2 |
| M3 | the cut at `{` is removed | T3 |
| M4 | a file under `src/` is narrowable | T4 |
| M5 | the pin check does not compare the text before the `@` | T5 |

M1 is committed as `scripts/test_select_tests_f1219.mutation.patch`, made with `git diff`, first line `# expect-fail:
python scripts/test_select_tests_f1219.py`. T2's first case (no reader, the crate rule) and T4 are the negative
controls of T1; T6's last case (another line of the workflow gives `ALL`) is that of the pin rule.

## Decision rule

**done** if T1 to T7 pass in their registered run, L1 shows no new failure, R1 is 14 of 14, R2 is met, E0 to E3 are run
once and reported with the fourteen tests selected in E1 by both selectors, L2 and P pass, and M1 to M5 are each caught
by their registered test, with no amendment. **partial** if any of these misses or is not run, naming it. **todo** if
T1 or R1 misses. A difference between E0 and ADR 1157's medians is reported and explained; it is no miss of the item,
and E1 is then read beside E0.

## Not covered

- Reads the scan cannot see: a path built from parts that are no literals. With an own reader found, a second reader of
  that kind in the same crate is no longer covered by the crate rule. No trace of the files each test opens exists to
  measure this; the scheduled full gate stays the backstop, as ADR 1133 says of the scan.
- push_main's plan: its own crate rule is not narrowed (D5).
- `*.mutation.patch` files: no test binary reads them, so they have no own reader and keep the crate rule, as the
  acceptance words it (question 1).
- A pin of an action used only by jobs that mode `none` skips (`setup-python`, `upload-artifact` in the job `tests`) is
  not run by the pull-request check of the change that moves it; the next run of that job on main or in the daily gate
  is the first to use it.
- A pin-only change of a composite action under `.github/actions/`, of `.github/dependabot.yml`, or of a `docker://`
  or local `./` action: these stay `ALL`.
- A build script named by a manifest's `build` key (T7 guards the tree; the selector does not read manifests).

## Open questions for the maintainer

- **Q1. Committed mutation patches (scope).** 285 of the 578 files under `crates/` that are no `.rs` file and no manifest are `*.mutation.patch`; 39 of ADR
  1157's 40 merges change one. No test binary reads a patch: the push script and the pull-request check's job
  `mutations` apply it and run its command, and `pr_check.select_patches` selects it when it is in the diff. (a) Keep
  the crate rule for them, as the acceptance says ("when no reader is found, the crate rule as now"); (b) place a
  `*.mutation.patch` without a Rust binary, like a script. Not taken here: it changes the item's acceptance. E2
  reports the share (b) would give. Recommendation: (b), as a follow-up item, if E2 is clearly below E1.

## Addendum 1: results (2026-12-18)

Written after the runs; nothing above is changed. Written by Fable 5.2 (`claude-fable-5-2`). Commits: a4710991c (this
registration, alone), b209023a4 (the code: `scripts/select_tests.py`, the one argument in
`scripts/select_tests_replay.py`, the new `scripts/test_select_tests_f1219.py`), 0c5360c49 (the committed mutation M1),
then this addendum with the proposal. Scratch records in S: `l1_b0.log`, `l1_head.log`, `replay.log`, `replay/`,
`e0.json`, `e1.json`, `e2.json`, `census.log`, `mutate.log`, and of the reported extras `diag.log`, `replay_b0/`.

**In short: the rule is built and safe by its checks, and it moves nothing that was measured.** Over ADR 1157's 40
merges no share changes, and over the 1941 first-parent commits since 2026-11-12 one selection changes, a pin commit.
The cause is below: the share of a merge is set by its changed `.rs` files and its mutation patches, not by data files.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 to T7 | each passes | 7 tests, OK, one run at b209023a4 | yes |
| L1 | no test fails at the code commit that passes at B0 | B0: 518 tests, OK, 11 skipped. b209023a4: 525 tests (the 7 new), OK, 11 skipped. No existing test file edited | yes |
| R1 | 14 of 14 tests selected | 14 of 14 (13 binaries): 075d8fc8f selects 1071 binaries, 33fbf2c9d 894, 9af50ef23 485, 65c78c476 `ALL`, as in ADR 1133 | yes |
| R2 | V1 equal; R3 met; median at most 10.1 % | V1 equal (19 crates, 1446 targets). R3 met: leaf 89, root 1436 and the planted data file 16 of 1444 binaries (84 of 1370 in ADR 1133: its own reader and the sweeps, no longer the crate). Median 0.64 % over 1941 commits (margin 15.9); mean 22.04 %; 752 commits above 10.1 %; 86 `ALL` | yes |
| E0 | reported; expected 37.1 % and 36.4 % | F-1186 median 37.06 %, mean 44.72 %; symbol graph 36.41 % and 41.04 %: ADR 1157's numbers | reported, equal |
| E1 | reported; the fourteen selected by both | F-1186 median 37.06 %, mean 44.72 %; symbol graph 36.41 % and 41.04 %. Not one of the 40 merges differs from E0. 14 of 14 by F-1186's selector and 14 of 14 by the symbol graph | reported; yes for the fourteen. The estimate (30 % to 37.1 %, the symbol graph below 36.4 %) was wrong |
| E2 | reported | without the patches: F-1186 37.06 % and 44.72 % (unchanged); symbol graph median 36.41 %, mean 28.26 % (ADR 1157's own rerun without patches, on the selector before this work: 30.85 %). Six merges are below that rerun: 738896bc2 36.4 % to 1.9 %, 5bea2d3ad 36.4 % to 3.8 %, e665562a8 36.4 % to 3.3 %, 208b46878 39.0 % to 36.2 %, 441e3377d 49.2 % to 48.4 %, 9af50ef23 3.3 % to 3.2 % | reported |
| E3 | reported | 578 files: of the 291 data files 288 have an own reader and 3 keep the crate rule (`rcfd-api/tests/f894_reference.py`, which no test reads, and the two `sa_shells_linear_dynamics_bits_f630*.tsv` of `rcfd-fem`, read as `"{}/tests/{file}"`); the 285 patches and the 2 files under a `src/` keep it. A file with an own reader selects 15 to 537 of the 1444 binaries, median 31 | reported |
| M1 to M5 | each caught by its registered test | M1 and M2 by `test_n2`, M3 by `test_n3`, M4 by `test_n4`, M5 by `test_p1`: 5 of 5. In a copy every run also fails `test_g1` (the copy is no repository); the unmutated copy fails that one only | yes |
| L2 | every patch applies but the two named; the proposal checks | 342 tracked patches: 340 apply, the two the brief names do not. The proposal: in the report to the lead | yes for the patches |
| P | 0 failures | in the report to the lead (run at this addendum's commit) | see the report |

### Why nothing moves (diagnosis, reported; `S/diag.py`, `S/hist.py`, a replay with B0's scripts)

- Each changed file of the 40 merges was selected alone. Of the 36 merges above 10.1 %, every one holds a file that
  alone selects more than 10.1 % and is no data file: a `.rs` file under a crate (33 merges; a changed test root
  `tests/x.rs` selects its crate and the dependents by rule 2, like a file of `src/`), or a page under `docs/` that a
  `src/` file names
  (3 merges with nothing else: `docs/mcp-tools.md`, `docs/solid-case-file.md`). In 28 merges a mutation patch
  is among them too, which selects the same crate. One merge holds a data file above 10.1 % (847f26612,
  `crates/rcfd-api/rules/rotor_rules.json`, included by `src/`, so its crate and dependents either way).
- In main's history 52 first-parent commits since 2026-11-12 change a data file under a crate; in all 52 a `.rs` file of
  the same crate changes too. The replay with B0's `scripts/` over the same 1941 commits differs in one commit:
  1882df0c9 (the merge of pull request 52, a `dtolnay/rust-toolchain` pin in four workflows) selects nothing where it
  selected `ALL`; mean 22.09 % to 22.04 %, `ALL` 87 to 86.
- So ADR 1157's diagnosis holds for the patches and not for the data files: a data file arrives with the test that
  reads it. The narrowed rule shows only with the symbol graph and without the patches (E2's six merges).
- The pin rule on five Dependabot commits that are on other branches (b3af950f8, 25f056f51, 63d0a596e, 0dee9b2b2,
  fee751b49): each `ALL` before, no line now.

### Deviations and things to know

- **Development run.** The new test file was run once in a scratch copy before the code commit (6 of 7 passed; `test_g1`
  cannot pass outside the repository). The registered run is the one at b209023a4.
- **Order.** L1 at the code commit, the replay and E0 ran at the same time, not one after the other; all only read.
- **A detail of D2 added in the code:** the argument of an include is not also read as a path from the crate's folder
  (`include_str!("golden/g.json")` in `tests/a.rs` is `tests/golden/g.json`, not `golden/g.json`). It removes a false
  own reader; `test_n3` holds it.
- **Reasons.** D2's readers are added after rule 3's, so `--explain` shows rule 3's reason where both name a binary.
  The line `src_owner, ordered = {}, sorted(srcs)` was kept where it stood, so that the committed patch
  `test_select_tests.mutation.patch` still applies.
- The replay's head is b209023a4 (1941 commits; ADR 1133's ran to 1807); its metadata is `cargo metadata --no-deps`
  of this checkout. No cargo build was started.
- Reported extras that the registration does not name: the diagnosis above, the replay with B0's scripts, the five
  Dependabot commits.

Not run: a hosted gate, `rustfmt`, `clippy`, `--lib`, `baseline_hashes` (no Rust source or test changed, as
registered); `docs_site` for this ADR (left to the lead's push checks). No golden, hash table, existing test, existing
patch, ledger or `docs/roadmap.json` changed.

Actual size: done; 0; 0; 1; 270000 (heavy runs: none; two replays of about ten minutes and two runs of the script
tests of about five).

Decision by the registered rule: **done**, subject to P and the proposal check at this addendum's commit: T1 to T7 pass,
L1 shows no new failure, R1 is 14 of 14, R2 is met, E0 to E3 are run once and reported with the fourteen selected by
both, M1 to M5 are caught, with no amendment. The acceptance asks for the share to be reported, not lowered; it is not
lowered.

### Open questions for the maintainer

- **Q1 stands, with its number.** With the patches left out the symbol graph's mean falls from 41.0 % to 28.3 % and
  F-1186's own selection does not move (E2). (a) Keep the crate rule for a `*.mutation.patch`; (b) place it without a
  Rust binary. Recommendation: (b), as the first follow-up below; alone it helps only a selector that also narrows
  `.rs` files.
- **Q2. A changed test file (scope).** The larger part of every share is rule 2 for a `.rs` file under `tests/`: a
  test root is compiled into its own binary only. (a) Leave it; (b) a changed root file selects its own binary and a
  file under `tests/<folder>/` the roots that declare it, the second follow-up below. Recommendation: (b): in 9 of the
  36 merges above 10.1 % no `src/` file is among the files that select more than 10.1 %; test files and their
  patches set the share (in one of the 9 a docs page too).

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1236, 2026-12-18, done: scripts/select_tests.py gives a file under a crate that is no .rs file, lies outside src/ and has a reader in its own crate (a path from the crate's folder, an include, a format string's folder) the binaries of such readers and not the crate, and places a workflow change that only moves action pins without a Rust binary (pull-request check mode none); 288 of 291 data files have an own reader, the fourteen replay tests are selected, but the measured shares do not move: 37.1 % and 36.4 % (symbol graph) over ADR 1157's 40 merges as before, and 1 of 1941 commits changes (a pin commit), because every data file arrives with a changed .rs file or patch of its crate.

> Follow-up: A committed mutation patch selects no Rust test binary. Deps: F-1219. Acceptance: Every limit not stated here is registered in the ADR before the run. scripts/select_tests.py places a changed *.mutation.patch under a crate without a Rust binary, beside the binaries of the sources its scan finds reading it (its check is push_main.verify_patch and the pull-request check's job mutations, selected by pr_check.select_patches); a replay over every first-parent commit since 2026-11-12 still selects ADR 1133's fourteen tests with no miss; over ADR 1157's 40 merges the median and mean share are reported beside ADR 1236's 37.1 % and 44.7 % and, for the symbol graph, 36.4 % and 41.0 %.

> Follow-up: A changed integration-test file selects the binaries it is compiled into, not its crate. Deps: F-1219. Acceptance: Every limit not stated here is registered in the ADR before the run. scripts/select_tests.py gives a changed .rs file directly under a crate's tests/ its own test binary and a .rs file under tests/<folder>/ the binaries of the roots that declare that module, beside the readers its scan finds, in place of the crate rule; a file under src/, benches/ or examples/ and a root named by a manifest's [[test]] path keep the crate rule; a replay over every first-parent commit since 2026-11-12 still selects ADR 1133's fourteen tests with no miss; over ADR 1157's 40 merges the median and mean share are reported beside ADR 1236's 37.1 % and 44.7 %.

The same entries are `docs/roadmap/proposals/1236-F-1219.json`.
