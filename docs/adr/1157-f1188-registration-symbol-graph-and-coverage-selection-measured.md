# ADR 1157: F-1188 registration: a symbol graph and a per-test coverage record, measured as test selectors beside the crate-level selector

Status: **REGISTERED 2026-12-16, written before any code of F-1188 and before any run of its checks.** What was done
before this text: reading (below) and an exploration in the scratch folder, not a check: the artifacts of the base gate
run 49646095945 downloaded with `gh run download` (read only); the list of merges below; rust-analyzer's standalone
release of 2026-12-14 (`rust-analyzer 0.3.3154-standalone (ff273878e4 2026-12-13)`) unpacked into the scratch folder, not
into the toolchain; and a toy crate of five files in the scratch folder, indexed once with `rust-analyzer scip` and
once built with `-C instrument-coverage`, its profile read with `llvm-profdata` and `llvm-cov export`, to learn the form
of both outputs. Nothing of the workspace was built, indexed or run. Results go in addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1188-symbol-graph-or-coverage-selection.md` ([the brief](briefs/f1188-symbol-graph-or-coverage-selection.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1188-symbol-graph-or-coverage-selection`, at the brief's commit 4ef80ad17 (`4ef80ad17f400512e1d328424e651d674cb5ec5e`),
the base B of every measurement below. Scratch folder `E:/projects/cfd/w49i-work/f1188-symbol-graph-or-coverage-selection-scratch`
(named S below).

Size (agent): done; 0; 4; 1; 160000

## The item

The acceptance of F-1188 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. One shard of the gate is run once with coverage instrumentation and one profile per test: its slowdown against the same shard uninstrumented, the disk used and the time to index the profiles are reported, with the tests that wrote no profile. A symbol index of the workspace is exported once (rust-analyzer's SCIP output or another registered tool) and from it the files each test binary can reach are computed: the time and disk it takes and what it cannot resolve (trait dispatch, macro-made tests, generics) are reported. Over a registered set of at least 30 past merges the test seconds selected from the symbol graph and from the coverage record (each with a registered fallback for what it cannot see) are compared with F-1186's, and whether each method selects the tests of F-1186's replay. The report ends with build or do not build by a rule registered before the run; no selection by either is switched on.

Clauses: **c1** the instrumented shard (slowdown, disk, time to index, tests with no profile); **c2** the symbol index
(time, disk, the files each binary reaches, what it cannot resolve); **c3** the comparison over the merges and over
F-1186's replay tests; **c4** build or do not build by the rule below, nothing switched on. This registration is the
whole item.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work. The entries of F-1186, F-1187
and F-1188 in `docs/roadmap.json` (by a script). [ADR 1132](1132-running-only-the-tests-a-change-affects-scoping-record.md)
in full; [ADR 1133](1133-f1186-registration-the-selector-script-and-its-replay-over-mains-history.md) in full (the
replay's fourteen tests and their commits, R2); `.github/workflows/gate.yml` in full; `scripts/gate_test.py` lines 1 to
120 and 300 to 534 (the shard split, the one process per test, the `run` function every test goes through);
`scripts/select_tests.py` lines 1 to 370; `scripts/process_report.py` lines 820 to 940 and 486 to 572 (the lints of a
registration); the memory note on running the gate on a `git archive` copy.

Sources of the two tools' formats, read in this conversation:

- The SCIP schema, `scip.proto` of the repository `sourcegraph/scip` (fetched with `gh api`, kept as `S/tools/scip.proto`):
  `message Index` field 2 `documents` (line 30); `message Document` fields 1 `relative_path`, 2 `occurrences`, 3
  `symbols` (lines 76 to 99); the symbol grammar, with `local` symbols, the namespace descriptor `<name>/`, the type
  `<name>#`, the method `<name>(...).` and the macro `<name>!` (lines 147 to 189); `message SymbolInformation` fields 1
  `symbol`, 4 `relationships`, 5 `kind` (lines 253 to 269); `enum SymbolRole`, `Definition = 0x1` (lines 524 to 546);
  `message Occurrence` fields 2 `symbol`, 3 `symbol_roles` (lines 692 to 728).
- The rustc book, chapter "Instrumentation-based Code Coverage" (`share/doc/rust/html/rustc/instrument-coverage.html`
  of the installed toolchain 1.99.0), section "Running the instrumented binary to generate raw coverage profiling
  data": `LLVM_PROFILE_FILE` names the raw profile, a missing folder is created, `%p` is the process id and `%m` the
  binary's signature; section "Installing LLVM coverage tools": `llvm-profdata` and `llvm-cov` of the compiler's LLVM
  version (the toolchain's `llvm-tools` component, already installed).

What the exploration showed, before any code:

1. **The toy's SCIP index** (5 files): rust-analyzer emits no `relationships`; it sets `kind` (module 29, function 17,
   method 26, struct 49, constant 8, macro 25, trait 53, trait method 70). An impl's method is named with the self type
   and the trait, `lib/circle/impl#[Circle][Shape]area().`; an inherent one `impl#[Circle]r().`. A file's `mod x;` and
   `use crate::x` are references to the namespace `lib/x/`, defined in `x.rs`; the crate root `lib/` is referenced by
   every `use toy::...`. A call through `&dyn Shape` or `T: Shape` is a reference to the trait method `Shape#area().` in
   the trait's file, never to the impl. A test made by a `macro_rules!` macro has a definition (`test/t/m1().`) at the
   call site; what the macro's body calls is not indexed.
2. **The toy's coverage**: `llvm-cov export -summary-only` lists every file of the binary's coverage map with
   `summary.regions.count` and `.covered`; absolute Windows paths. A constant (`PI`) has no region: a test that reads
   it does not cover its file. Regions of a macro's expansion count in the macro's file.
3. **The base gate run 49646095945** (at c7260ba40): four shards of 1712 to 1714 tests over 1372 test binaries; shard 1
   ran 1712 tests in a wall of 2504.8 s after a build of 0:23:46; the four `times.tsv` sum 38 135 s.
4. **F-1186's replay tests** (ADR 1133, R1, fourteen tests at four commits K: 075d8fc8f, 33fbf2c9d, 9af50ef23,
   65c78c476): at the base run, nine of them are `ignored` (their records became ignored tests), so no coverage of them
   can be recorded; the others are in shards 1, 3 and 4 of the base split.
5. **The merges**: the 40 newest first-parent merges of main before B whose diff to their first parent changes a `.rs`
   file under `crates/` (listed under D6) run from f906c8083 (2026-12-05) to 0a93e3d12 (2026-12-16); one of them is
   9af50ef23, a K of item 4.

## Design

From first principles; the formats are those of the two sources above. A test can only be changed by a change to a
file it compiles from or reads; F-1186 answers this per crate and per literal path. A finer answer needs, per test
binary or per test, the set of source files that can matter to it. The symbol graph gives it from the source without
running anything (an over-approximation in reach, blind to what the index does not resolve); the coverage record gives
it from one run (exact for the run, blind to code that has no region: constants, types, `cfg` not taken, new code).

**D1. The base and the copy.** Every measurement is of B's tree, extracted by `git archive B` into `S/src`; the crates
at the head of this work are those of B (check L1). Toolchain rustc 1.99.0, the gate's. Local runs one at a time,
`CARGO_BUILD_JOBS=2`, each with its own `CARGO_TARGET_DIR` under S, `TMP` and `TEMP` under S, after the free commit
memory is checked at 12 GB or more.

**D2. The two shard runs (c1).** Shard 1 of 4 of `scripts/gate_test.py` with the gate's arguments, from `S/src`:
`--limits scripts/gate_limits.tsv --shard 1/4 --timeout-min 3600 --order S/order.tsv --no-doc --heartbeat 300`,
`RUST_TEST_THREADS=3`. `S/order.tsv` is the four `times.tsv` of run 49646095945 concatenated, as gate.yml builds its
order file. Shard 1 is chosen because in the base split it holds the most replay tests that run (finding 4), and it is
the shortest. **E2**, the plain run: `CARGO_TARGET_DIR=S/t-plain`. **E3**, the instrumented run:
`RUSTFLAGS=-Cinstrument-coverage`, `CARGO_TARGET_DIR=S/t-cov`, started by `python scripts/finer_selection.py covrun
--prof S/prof -- <the same arguments>`, which imports `gate_test` and wraps its `run` so that a test process gets
`LLVM_PROFILE_FILE=S/prof/<binary>/<test>/%p-%m.profraw` (the test's name with every character outside `[A-Za-z0-9_.-]`
as `_`) and writes the executable's path beside it, a listing process `S/prof/_listing/%p-%m.profraw`, and the build
`S/prof/_build/%p-%m.profraw`; everything else is `gate_test.main` unchanged. E2 runs first, E3 after it. Reported:
the build time and the run's wall (the `gate_test:` lines) of each; the slowdown, as the ratio E3 over E2 of (i) the
wall, (ii) the summed seconds of the tests `ok` in both, (iii) the median of the per-test ratios of those tests over
0.5 s in E2; the bytes of `S/prof` (tests only) and of the two target folders; the tests of E3 with no `.profraw`.

**D3. The index of the profiles (c1).** `python scripts/finer_selection.py index`, 3 workers: for each test folder
with profiles, `llvm-profdata merge -sparse` of its profiles, then `llvm-cov export -summary-only` with the test's
executable as object, and in addition each `.exe` directly under `S/t-cov/release` when the folder holds profiles of
more than one binary signature (a child process). A file is **covered** by the test when its `regions.covered` is
above 0, and is **mapped** when its `regions.count` is above 0 in any test's export; paths are taken relative to
`S/src`, others dropped. Reported: the wall of the index, the bytes it writes, the tests whose export failed.

**D4. The symbol graph (c2).** **E1**: `S/tools/rust-analyzer.exe scip S/src --output S/ra/index.scip --num-threads 2`,
`CARGO_TARGET_DIR=S/t-ra`. Reported: its wall, the bytes of the index and of `S/t-ra`. `python scripts/finer_selection.py
graph` reads it (a protobuf reader of the fields named above, standard library only) and builds a graph on the
documents (files):

1. **reference edge** `A -> B`: an occurrence in A whose roles lack `Definition`, whose symbol is not `local` and does
   not end with `/` (a namespace: a module or crate root, which would join every file of a crate), and whose symbol has
   its `Definition` occurrence in B;
2. **impl edges**, the registered fallback for trait dispatch and generics: a file that defines a type `X#` or a trait
   `X#` has an edge to every file that defines a symbol with the descriptor `impl#[X]` or one of the form
   `impl#[...][X]` in the same package (the simple name, so an over-approximation across modules of one package).

The **seeds** of a binary: its root file; for a `lib` or `bin` target every `.rs` file under its crate's `src/` (all of
it is compiled in, and its unit tests can be anywhere); for an integration test every `.rs` file under
`<crate>/tests/<m>/` for each `mod <m>;` its root declares (`select_tests.MOD`). **reach(b)** is the closure of b's seeds
over the edges, restricted to files of the index. Reported as what it cannot resolve: (i) the tests of E3's shard whose
name has no `Definition` symbol ending in `/<the test's path with :: as />().` in the index (tests made by a macro whose
name the index cannot see, and others); (ii) the number of references to a trait method (kind 70) and of files that
define an `impl#[..][..]`; (iii) for each test with a coverage record, the covered files outside reach(its binary):
the number of (test, file) pairs and of files, each file classed as "trait impl" (it defines a symbol with
`impl#[..][..]`), "macro" (it defines a macro and no function or method) or "other". Generics are not separable from
these classes by the index (a generic call is a reference to the generic item's definition); they are reported in
"other" with this statement.

**D5. The three selections of a commit C (c3)**, on B's model (`select_tests.model_from_metadata` of `cargo metadata
--no-deps` of `S/src`) and B's sources (`select_tests.sources(repo, B)`), for the files of `git diff --name-only
--no-renames C^1 C`:

- **F-1186**: `select_tests.select(files, model, srcs)`, unchanged.
- **Symbol** (per binary): `ALL` when F-1186 gives `ALL`. Otherwise, for each file F: when F is a `.rs` file under a
  crate and a document of the index, the binaries b with F in reach(b), and the binaries whose sources read F by
  F-1186's D3 (the reader part, the same scan); else (the fallback for what the index cannot see: a file that is no
  `.rs`, a `.rs` file the index does not hold, as one deleted or added after B) F-1186's selection of `[F]` alone. The
  union over the files.
- **Coverage** (per test, over the tests of E3's shard): `ALL` when F-1186 gives `ALL`. Otherwise a test t is
  selected when, for some file F: F is a `.rs` file that is mapped (D3) and t has a record that covers F; or F's reader
  part holds t's binary; or (the fallback for what coverage cannot see) F is not a mapped `.rs` file and F-1186's
  selection of `[F]` alone holds t's binary; or t has no record (no profile, an export failed) and F-1186's selection
  of the commit holds t's binary.

**Seconds**: of each test, its `seconds` in the four `times.tsv` of run 49646095945 by (binary, test), the measure of
ADR 1133's R2 (0 without a row). The **shard** Σ is the set of tests E3 ran. Shares of a commit: for coverage, F-1186
and the symbol graph restricted to Σ, the seconds of the selected tests of Σ over the seconds of Σ (`ALL` is 1); for
the symbol graph and F-1186 over the workspace, the seconds of the tests of the selected binaries over all the seconds
of the four tables, as R2 (`ALL` is 1).

**D6. The registered merges (c3)**, the 40 of finding 5, newest first: 0a93e3d12 afe66f628 2883a5919 738896bc2
ce056fe89 47881da18 42d035d60 5bea2d3ad 65cc40718 7b591c8d0 33a1872a3 bf45dc269 3d5770122 5931365a7 fa6103d5d
208b46878 63c64b3ce 847f26612 9af50ef23 e665562a8 d3461983c dffc9b826 caece8909 0d1fc52fe 441e3377d 38c407e2a
1601d0217 c79385d6d 4eb1722d8 823f03a0e 7fc1b03f1 c558c722b b010fab93 6ca3fe3d9 47a904b77 30c900c41 9724761d0
5c6f825ba e4b5a136d f906c8083. Reported per merge and in sum: the three shares in Σ and the two over the workspace;
the medians and totals.

**D7. F-1186's replay tests (c3)**: the fourteen tests of ADR 1133's R1, each at its K, with the files of `K^1..K`
on B's model. A test is selected by the symbol graph when its binary is in the selection (or `ALL`); by coverage when
the test is in the selection (or `ALL`), where a test outside Σ, or ignored, counts by the fallback (F-1186's
selection holds its binary) and is reported as decided by the fallback, not by a record.

**D8. Nothing is switched on.** `finer_selection.py` is a measurement script; no caller of `select_tests.py`,
`push_main.py`, `gate_test.py` or `gate.yml` is changed (L1).

## Checks (rule 14)

The new script test is `scripts/test_finer_selection.py` (run as `python scripts/test_finer_selection.py`), on
synthetic inputs: a SCIP index encoded by the test itself, an `llvm-cov export` text, a small model; no cargo and no
tool is started by it.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | c2 | `Graph.test_g1_reference_and_impl_edges`: a reference edge to the file of a definition; none for a namespace symbol, a `local` symbol or a definition; the impl edges from a type's file and from a trait's file to the file of `impl#[X][T]`; no edge to a file outside the index | passes | F-1188 acceptance; D4 1 and 2 | passes | exact | code verification |
| T2 | c2 | `Graph.test_g2_reach_from_the_seeds`: a test root reaches through two edges; the files of a declared `mod m;` folder are seeds and an undeclared folder's are not; a `lib` target's seeds are its `src/` | passes | D4 (seeds, reach) | passes | exact | code verification |
| T3 | c1 | `Coverage.test_v1_covered_and_mapped_files`: of an export text, a file with covered regions is covered, one with regions none covered is mapped only, a file outside the root is dropped, backslashes become `/` | passes | D3 | passes | exact | code verification |
| T4 | c3 | `Select.test_x1_the_symbol_selection_and_its_fallback`: a `.rs` change selects the binaries whose reach holds it and not the others of its crate; a data file and a `.rs` file not in the index give F-1186's answer for that file; a reader of a `.rs` file is selected; `ALL` stays `ALL` | passes | D5 | passes | exact | code verification |
| T5 | c3 | `Select.test_x2_the_coverage_selection_and_its_fallback`: a mapped `.rs` change selects the tests that cover it only; an unmapped `.rs` file and a data file give the tests of F-1186's binaries; a test with no record falls back to F-1186's binary | passes | D5 | passes | exact | code verification |
| T6 | c4 | `Decide.test_d1_the_registered_rule`: build only when (a), (b) and (c) of the decision rule all hold; each alone failing gives do not build; no merge above 10.1 % gives do not build | passes | the decision rule below | passes | exact | code verification |
| T7 | c1 | `Run.test_w1_one_profile_folder_per_test`: the wrapped `run` gives each (binary, test) its own `LLVM_PROFILE_FILE` folder with `%p-%m`, two tests never the same folder, a listing call the listing folder, and passes everything else through | passes | F-1188 acceptance ("one profile per test"); D2 | passes | exact | code verification |
| E0 | c1 | the line `gate_test: shard 1/4 runs m of M tests, split DIGEST` of E2 and of E3 | equal (the same shard) | D2 | equal | exact | solution verification |
| E1 | c2 | the SCIP export of the workspace, once, and the graph of D4 | wall, bytes and the three counts of D4 reported; the wall also enters (c) of the decision rule | F-1188 acceptance | 15 min | n/a (reported) | solution verification |
| E2 | c1 | the plain shard run, once | build time, wall and summed seconds reported | F-1188 acceptance | 1.5 h build, 50 min run | n/a (reported) | solution verification |
| E3 | c1 | the instrumented shard run, once | the three slowdowns, the bytes and the tests with no profile reported | F-1188 acceptance | slowdown 2 | n/a (reported) | solution verification |
| E4 | c1 | the index of E3's profiles, once | its wall and bytes reported | F-1188 acceptance | 1 h | n/a (reported) | solution verification |
| E5 | c3 | the 40 merges of D6 | the shares of D5 per merge, their medians and totals reported | F-1188 acceptance | coverage below F-1186 in Σ | n/a (reported) | solution verification |
| E6 | c3 | the fourteen tests of D7 | per method, selected or not, and by a record or by the fallback | F-1188 acceptance | 14 of 14 each | n/a (reported) | solution verification |
| D | c4 | the decision rule below, per method, on E1 to E6 | build or do not build, as the rule gives | F-1188 acceptance | see below | n/a | solution verification |
| G | - | the registered gate run (below) | every test this work added in its test log as `ok`; its set of failed tests within the base run's | the brief, task 4 | met | exact | unchanged default output |
| L1 | - | `git diff --name-only` from B to the head | only this ADR, `scripts/finer_selection.py`, `scripts/test_finer_selection.py`, `scripts/test_finer_selection.mutation.patch` and `docs/roadmap/proposals/1157-F-1188.json` | the brief's owned files; rule 3 | as stated | exact | unchanged default output |
| L2 | - | `git apply --check` of the committed patch; `python scripts/roadmap_proposals.py check --start 1204 docs/roadmap/proposals/1157-F-1188.json`; the links of this ADR by a scratch script | exit 0 each | rules 9, 16; the brief | pass | exact | code verification |
| P | - | `python scripts/process_report.py --check` | 0 failures, except a generated file that is only not current (rule 7) | rule 7 | as stated | exact | code verification |

No row is of kind validation: the item claims no agreement with a measured case. No row needs an ignored test; the
timings of E1 to E4 are reported figures, and only E1's wall and E3's slowdown enter the decision, by limits sourced
below.

**The registered gate run (G).** One full gate on GitHub on the final head, made once: `git push origin
HEAD:refs/heads/gate/f1188-symbol-graph-or-coverage-selection`, then `gh workflow run gate.yml --ref
gate/f1188-symbol-graph-or-coverage-selection -f os=windows-latest -f shards=4`, waited for in the background; its
jobs, `gate-*` artifacts and logs are read, then the branch is deleted from origin. The base is run 49646095945 at
c7260ba40 (three of four shards failed in the step tests). G is met when every test this work added is in its test log
as `ok` and its set of failed tests holds no test that is not failed in the base run; a failed test outside the base's
is this work's miss until shown otherwise, with the evidence. This work adds no Rust test (its test is a script test,
which gate.yml does not run), so the first part names no test; the second is the whole of G. Nothing of this work is
compiled into a test binary (L1).

**The order of the runs**, each once: the code commit; T1 to T7 (one run of the new file); E1; E2; E3; E4; E5, E6 and
D (one run of `finer_selection.py compare`); the mutations; the results commit (addendum 1 and the proposal); then at
the head L1, L2, P and G.

No crate is touched (L1), so `cargo fmt`, `cargo clippy`, `--lib` and `baseline_hashes` of a crate are not run, and
nothing of the defaults can change: no golden, hash table or `baseline_hashes.rs` is touched. `docs_site` (rule 7, a
change under `docs/`) runs in G; the links of this ADR are also checked locally by a scratch script (L2).

### Negative controls and mutations (rule 16)

Controls inside the rows: T1's namespace, `local` and definition occurrences that give no edge; T2's undeclared
folder; T3's mapped-only file and the file outside the root; T4's binary of the same crate that does not reach the
file; T5's tests that do not cover the file; T6's three failing cases. Mutations, each on a `git archive` copy of the
code commit's `scripts/` in `S/mut`, applied by a scratch script with a guard that the replaced text occurs exactly
once, then `python scripts/test_finer_selection.py` in the copy, which must fail in the named test; each run once:

| Id | Mutation | Must be caught by |
|---|---|---|
| M1 | a namespace symbol gives a reference edge | T1 (`test_g1_reference_and_impl_edges`) |
| M2 | no impl edges | T1 (`test_g1_reference_and_impl_edges`) |
| M3 | the seeds of an integration test are its root file only | T2 (`test_g2_reach_from_the_seeds`) |
| M4 | a file with regions none covered counts as covered | T3 (`test_v1_covered_and_mapped_files`) |
| M5 | the symbol selection gives nothing for a file the index does not hold | T4 (`test_x1_the_symbol_selection_and_its_fallback`) |
| M6 | a test with no record is never selected | T5 (`test_x2_the_coverage_selection_and_its_fallback`) |
| M7 | the decision ignores a miss of a replay test | T6 (`test_d1_the_registered_rule`) |

M2 is committed as `scripts/test_finer_selection.mutation.patch`, made with `git diff`, first line `# expect-fail:
python scripts/test_finer_selection.py`.

## Decision rule

**Build or do not build, per method** (c4), registered before any run. A method is **build** when all three hold, else
**do not build**:

- (a) **no miss**: it selects every one of the fourteen tests of D7 (by a record or by its fallback). Source: F-1186's
  acceptance ("selects every test ... with no miss"), which a finer selector cannot be allowed to lose.
- (b) **it reaches what F-1186 leaves**: among the registered merges at which F-1186 selects more than 10.1 % of the
  seconds of the method's scope (Σ for coverage, the workspace for the symbol graph), the median share the method
  selects is at most 10.1 %; with no such merge, (b) does not hold (nothing to gain). Source: the limit of ADR 1133's
  R2 (ADR 1132's 10.1 %) and F-1186's gap, which hands the commits above 10.1 % to F-1188.
- (c) **its cost fits where it would run**: the symbol graph's export (E1's wall) at most 30 minutes, push_main's
  budget per merge (ADR 1132, "cut to a budget of 30 minutes"); for coverage, the base run's shard-1 wall (2504.8 s)
  times E3's wall slowdown at most 290 minutes, the limit of the gate's test step (`gate.yml`, step "tests",
  `timeout-minutes: 290`).

**done** for F-1188 if T1 to T7 pass in their registered run, E0 holds, E1 to E6 are run once and reported, D is given
by the rule, L1, L2 and P pass, G is met, and M1 to M7 are each caught by their registered test, with no amendment;
**partial** otherwise, naming what missed or was not run. A build verdict switches nothing on: it is a proposal of a
follow-up item.

## Not covered

- The instrumented shard runs on this machine, not on a hosted runner: gate.yml has no input that instruments a run
  and is no file of this work (question 1). Its slowdown is a ratio of two runs on one shared machine, with the load of
  other agents in both.
- One shard of four: coverage is recorded for about a quarter of the tests; the rest counts by the fallback, and the
  coverage shares are within Σ only.
- Coverage cannot see a change to a constant, a type, a `cfg` branch not taken or code no test runs in a file that has
  other covered regions; a changed `.rs` file that is mapped selects only the tests that ran code in it. The replay
  tests (D7) and the merges show what this costs; no line-level reading of the diff is made.
- The symbol graph resolves names, not calls: trait dispatch, generics and macro bodies are covered by the impl edges
  and the seeds only, measured against coverage (D4 (iii)) in Σ only. Build scripts, `include!`, `#[path]` modules and
  proc macros are not followed.
- All three selections use B's model and sources for every merge, so a merge's files are judged on B's tree; a file
  deleted since falls back (D5).
- A file read at run time is the same reader scan as F-1186 in all three; neither method adds a reader.

## Open questions for the maintainer

- **Q1. Where the instrumented shard runs (scope).** The brief allows one hosted run, and task 4 makes it the full,
  uninstrumented gate; gate.yml cannot instrument a run without an edit that is not this work's. (a) the instrumented
  shard and its plain twin run locally, as registered (recommended: it meets the acceptance, which names no runner);
  (b) a follow-up adds an instrumentation input to gate.yml and repeats E3 on a hosted runner. Taken as (a) in this
  registration because the acceptance is met either way; the slowdown on a hosted runner stays unmeasured.

## Addendum 1: results (2026-12-17)

Written after the runs; nothing above is changed. Written by Claude Opus 5.5 (`claude-opus-5-5`). Commits: 8ee3d42ab
(this registration, alone), 3617100c0 (the code: `scripts/finer_selection.py`, `scripts/test_finer_selection.py`),
076985ab3 (the committed mutation M2), then this addendum with the proposal. Each run was made once, in the registered
order, on B's tree in `S/src`. Scratch records in S: `e1.log`, `graph.json`, `e2/`, `e3/`, `prof/`, `e4.log`,
`cov.json`, `compare.log`, `result.json`, `mutate.log`.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 to T7 | each passes | one run of the new file at 3617100c0: 7 tests, OK | yes |
| E0 | the two split lines equal | E2 and E3 both `shard 1/4 runs 1731 of 6927 tests, split 099104e771f2...` | yes |
| E1 | reported | `rust-analyzer scip`: wall 159 s (its own count 156.0 s); index 287 426 943 bytes; its target folder 55 100 250 bytes; the graph read in 21 s: 1909 documents, 72 292 edges, `graph.json` 26 102 921 bytes | reported |
| E2 | reported | build 1:08:06 (1389 test binaries); 1731 tests ok, 0 failed; wall 2009.5 s; summed test seconds 5896.6 s; target folder 12 989 966 068 bytes | reported |
| E3 | reported | build 0:52:39; 1730 ok and 1 `TIMEOUT` (`immersed_unsteady_force_f346::a2t_c1_two_d_two_on_t`, at its 10 800 s limit); wall 14 306.7 s. Slowdown: wall 7.12; summed seconds of the 1730 tests ok in both 31 334.2 s over 4431.8 s, 7.07; median per-test ratio of the 458 tests over 0.5 s in E2, 5.72 (10 % quantile 1.41, 90 % 10.75). Bytes: test profiles 16 997 551 856, listing profiles 16 786 183 968, build profiles 1 440 255 584, target folder 31 559 815 003. Tests with no profile: 1, the test that timed out | reported |
| E4 | reported | wall 257 s with 3 workers; 1730 records, no export failed; bytes written 170 284 794; 1360 files mapped; a test covers a median of 20 files | reported |
| E5 | reported | over the 40 merges (none `ALL`), median and mean share: workspace, F-1186 37.1 % and 44.7 %, symbol graph 36.4 % and 41.0 %; shard Σ, F-1186 39.5 % and 46.8 %, symbol graph 38.8 % and 43.1 %, coverage 39.0 % and 44.4 % | reported |
| E6 | reported | 14 of 14 selected by F-1186, by the symbol graph and by coverage; none of the fourteen is in Σ (the split at B differs from the base run's), so every coverage answer is by the fallback | reported |
| D | by the rule | symbol graph: **do not build** ((a) 0 missed; (b) 36 merges above 10.1 %, median 36.5 %, above 10.1 %: not met; (c) 159 s, met). Coverage: **do not build** ((a) 0 missed, by the fallback; (b) 36 merges, median 40.9 %: not met; (c) 2504.8 s times 7.12 is 297.2 min, above 290: not met) | given |

What the symbol index cannot resolve (D4): (i) 0 of the 1731 tests of Σ lack a definition symbol; (ii) 626 references
to a trait method and 272 files that define a trait impl; (iii) 1374 (test, file) pairs where coverage ran a file
outside the reach of the test's binary, over 124 files: 30 "trait impl", 91 "other" (generics, macro bodies and
dispatch the index names only by the trait), 3 not in the index (two reached by `#[path]` from another crate's folder,
one module file). The export log names 1461 definitions in 157 files that "should have been in an SCIP document but
was not": test modules shared by several roots (`tests/common/mod.rs` and the like), so their own references give no
edge; the seeds still hold them. 44 duplicate symbols are reported by the exporter.

**Why neither method gains (diagnosis, reported).** Neither method answers for a file that is no `.rs` source, and every
one of the 40 merges changes such files under a crate: the committed `*.mutation.patch` of rule 16 (in 39 of 40),
case and data files under `tests/`, and pages under `docs/` that `src/` files name. By the registered fallback each
takes F-1186's answer for that file, which is the crate rule (the crate and its dependents), so the share is set by the
fallback, not by the method. Where a merge changes only `.rs` files and files with narrow readers, the gain is large:
fa6103d5d 49.9 % to 3.3 % and 9af50ef23 36.4 % to 3.3 % by the symbol graph, 823f03a0e 100 % to 36.6 % (symbol) and
66.9 % (coverage), 6ca3fe3d9 88.0 % to 67.5 % (coverage). Rerun with the `*.mutation.patch` files left out of each
merge (reported, no limit; `S/nopatch.py`): medians unchanged (36.4 % symbol, 38.8 % coverage), means 30.9 % and
36.5 %; the data files and docs pages under the crate rule still set the median.

Mutations, each run once on a copy (`S/mutate.py`; its first attempt stopped at extracting the copy, a path fault of
the scratch script, before any mutation ran; corrected and run): M1 caught by `test_g1` (and `test_g2`), M2 by
`test_g1` (and `test_g2`), M3 by `test_g2`, M4 by `test_v1`, M5 by `test_x1`, M6 by `test_x2`, M7 by `test_d1`. 7 of
7. M2 is committed as `scripts/test_finer_selection.mutation.patch`; `git apply` of it makes the test file fail
(2 failures), checked before the commit.

L1, L2, P and G run on this addendum's commit; their output is in the report to the lead.

### Deviations and things to know

- The new test file was run once before the code commit, in development, and passed; the registered run is the one
  at 3617100c0.
- One test of Σ timed out in E3 (a limit of gate_test, not of this registration) and wrote no profile; its seconds count
  by the fallback.
- E5's seconds are those of the base run; Σ's own seconds are E2's. The base run's split (shard 1) held three runnable
  replay tests; the split at B holds none, so E6 says nothing of coverage's own answer for them.
- The machine was shared: E2 and E3 ran with the load of other agents; the slowdown is a ratio on one machine.

Actual size: done (subject to G); 0; 4; 1; 175000.

Decision by the registered rule: **done**, subject to L1, L2, P and G at this addendum's commit: T1 to T7 pass, E0
holds, E1 to E6 are run once and reported, D is given by the rule (do not build, for both methods), M1 to M7 are caught,
with no amendment. **Partial** if G or any of L1, L2, P misses.

### Open questions for the maintainer

- **Q1** stands as registered: recommendation (a), the local instrumented shard.
- **Q2. What follows the measurement (scope).** (a) Build neither, as the rule gives; narrow F-1186's own fallback
  instead, so that a file under a crate that is no source is judged by its readers (the follow-up below), and measure
  again; (b) build the symbol graph anyway for `.rs`-only merges. Recommendation: (a): the symbol graph is cheap (159 s)
  and misses nothing here, but its gain is hidden behind the crate rule's answer for data files; that answer is the
  thing to change first.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1157, 2026-12-17, done: one shard of the gate run locally with coverage (1731 tests, wall slowdown 7.12, 17.0 GB of test profiles, indexed in 257 s, 1 test without a profile) and a rust-analyzer SCIP index of the workspace (159 s, 287 MB) were measured as selectors over 40 merges: median share of test seconds F-1186 37.1 %, symbol graph 36.4 %, and in the shard F-1186 39.5 %, coverage 39.0 %; all 14 replay tests selected; decision by the registered rule: do not build either, the fallback for non-source files under a crate sets the share.

> Follow-up: A changed file under a crate that is no Rust source selects the binaries that read it, not the whole crate. Deps: F-1186, F-1188. Acceptance: Every limit not stated here is registered in the ADR before the run. scripts/select_tests.py gives a file under a crate's folder that is not a .rs file, a Cargo.toml, a build script input or a file of the select-everything list the binaries its readers name (ADR 1072's scan as extended by ADR 1133) and, when no reader is found, the crate rule as now; a replay over every first-parent commit since 2026-11-12 still selects ADR 1133's fourteen tests with no miss, and over ADR 1157's 40 merges the median share of recorded test seconds is reported beside ADR 1157's 37.1 %, with the symbol graph of ADR 1157 rerun on the narrowed fallback.

The same entries are `docs/roadmap/proposals/1157-F-1188.json`.
