# ADR 1203: F-129 registration: a documented flamelet table file, its writer and its reader

Status: **REGISTERED 2026-12-16, written before any code of F-129 and before any run of its checks.** What was done before
this text: reading (below), and read-only look-ups that are not checks: `gh run view` and `gh run download` of the base
gate run 49802544622 into the scratch folder, and `grep` of its logs for failed tests. No code is written in the worktree
and no check of this registration was run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of a controller of the lead. It answers the brief
`docs/adr/briefs/f129-flamelet-table-file-reader.md` ([the brief](briefs/f129-flamelet-table-file-reader.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f129-flamelet-table-file-reader`,
at the brief's commit e00384be4 (`e00384be4e3eba70500bcde8559e0bb41be4a15f`), named B below. Scratch folder
`E:/projects/cfd/w49i-work/f129-flamelet-table-file-reader-scratch` (named S below). The scoping record is
[ADR 1200](1200-f054-f129-combustion-scoping-record.md), part 3.

Size (agent): partial; 0; 0; 0; 120000

## The item

The acceptance of F-129 (read from `docs/roadmap.json` by a script), unchanged:

> A methane jet flame temperature profile and lift-off trend compare with a public benchmark (e.g. Sandia flames); the flamelet library reader is documented

This work meets one clause, **c3** "the flamelet library reader is documented". The clauses **c1** (a methane jet flame
temperature profile compared with a public benchmark) and **c2** (a lift-off trend) are not run: ADR 1200 records them as
blocked on the solver (no variable-density RANS with species on main). ADR 1200 question 2 is taken with its
recommendation (a), a file format defined in rcfd and documented in the repository; it changes no default. Taken on the
maintainer's standing instruction of 2026-11-11 (take the recommendation), as the brief records.

## What was read

`AGENTS.md`, the rules (version 6), ADR 1200 and the brief, each in full, before any other work; the entry of F-129 in
`docs/roadmap.json` (by a script); `crates/rcfd-reactor/src/flamelet.rs` lines 460 to 622 (`FlameletTable`, `from_rows`,
`bracket`, `lookup`, `mean`, `build_table`), `crates/rcfd-reactor/src/mixfrac.rs` lines 180 to 290 (`check_grid`,
`interp`, `check_pdf`, `integrate_beta`), `crates/rcfd-reactor/src/lib.rs`, `crates/rcfd-reactor/tests/combustion.rs`
lines 1 to 72 and 548 to 712 (the Burke-Schumann toy, F3, F4, F6), `docs/audit/partials-group-9.md` lines 98 to 106,
`crates/rcfd-cli/tests/docs_site.rs` lines 282 to 330, `.github/workflows/gate.yml` (step names and inputs),
`scripts/process_report.py` lines 493 to 592 (the registration checks), ADR 1149 (the style of a registration), and the
two passages of the Rust standard library source of the toolchain in use (rustc 1.99.0) on decimal conversion of floats,
cited in D2. Bytes read: about 110 000.

What the reading shows, before any code:

1. **No species names in the table.** `FlameletTable` (flamelet.rs line 474) holds `z`, `chi_st`, `t[i_chi][i_z]`,
   `y[i_chi][k][i_z]` and `extinction_chi`, and derives `PartialEq`. Species are indices of the mechanism the table was
   built with. The file therefore carries the species names beside the table, and the reader returns both.
2. **The checks the table already makes.** `from_rows` requires `chi_st` positive and strictly increasing; `mean` calls
   `check_grid` (at least 2 points, strictly increasing). The reader makes the same checks and states them on the page.
3. **The base gate run** 49802544622 at c7260ba40 (`c7260ba40857bd60d4c9efaee331f4a3ce207dfe`, an ancestor of B; Windows,
   4 shards, each failed). Its failed set, from the four test logs and the four attribution files, is five tests:
   `rcfd-project/write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially`,
   `rcfd-fem/sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`,
   `rcfd-api/feature_registry_f1113::z3c_solid_files_accepted_and_no_violation`,
   `rcfd-api/feature_registry_f1112::z3c_solid_files_accepted_and_no_violation`,
   `rcfd-workspace/rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`.
4. **Run length.** The F4 continuation of ADR 0053 (`f4_flamelet_extinction_trend`, 22 values of `chi_st`, 401 grid
   points) took 0.70 s in the base run's `times.tsv`; it is the largest table this work builds.

## Design

**D1. The format** (a plain UTF-8 text file; the page `docs/flamelet-table-format.md` states it and is the specification).
A line is a record: its first token, separated by white space (spaces or tabs), is the record's keyword, the field named in
errors. Blank lines and lines whose first non-blank character is `#` are skipped. The records, in this order:

```text
format rcfd-flamelet-table 1
species <name_1> ... <name_K>
z <z_1> ... <z_N>
chi_st <chi_1> ... <chi_M>
extinction none | <number>
flamelet 1
T <N numbers>
Y <name_1> <N numbers>
...
Y <name_K> <N numbers>
flamelet 2
...
end
```

`format`: the name `rcfd-flamelet-table` and the version `1`, nothing else. `species`: at least one name, no two equal.
`z`: at least 2 numbers, strictly increasing. `chi_st`: at least one number, positive, strictly increasing. `extinction`:
`none` or one positive number (`FlameletTable::extinction_chi`). Then, for each `chi_st` value in order, `flamelet <i>`
(i counts from 1), one `T` record and one `Y` record per species in the order of `species`, each with exactly N numbers.
Last `end`; after it nothing but blank or comment lines. Every number is finite. A name is any token without white space.
Units are those of the library: `T` in K, `Y` mass fractions, `chi_st` in 1/s, `z` dimensionless.

**D2. Numbers that read back bit for bit.** The writer prints each `f64` with Rust's `{:e}` (`LowerExp` without a
precision), the reader parses with `str::parse::<f64>`. Source, read in the toolchain's library source (rustc 1.99.0,
`library/core/src/num/imp/flt2dec/mod.rs`, module documentation lines 5 to 25): without a precision the formatter uses the
*shortest* mode, a decimal "correctly rounded when parsed back" and the shortest such one (lines 15 to 17), which it cites to
Steele and White (Dragon) and Loitsch (Grisu) (lines 54 to 67); `library/core/src/fmt/float.rs` line 176 routes `{:e}`
without a precision to that mode; `library/core/src/num/imp/dec2flt/mod.rs` lines 1 to 13: parsing gives the float
closest to the decimal's exact value, ties to even. A shortest correctly rounded decimal therefore parses back to the same
float, including the sign of zero. A1 checks it on every number of two tables.

**D3. The module** `crates/rcfd-reactor/src/flamelet_file.rs` (new), declared by one line `pub mod flamelet_file;` in
`crates/rcfd-reactor/src/lib.rs`. Public items:

- `pub fn write(table: &FlameletTable, species: &[String]) -> Result<String, FlameletError>`: the text of D1. An error when
  the species count is not the table's, a name is empty, holds white space or repeats, a row has the wrong length, or a
  number is not finite (it would not read back).
- `pub fn read(text: &str) -> Result<(Vec<String>, FlameletTable), FlameletError>`: the species names and the table.
- `pub fn read_file(path: &std::path::Path) -> Result<(Vec<String>, FlameletTable), FlameletError>`: reads the file and
  calls `read`; an I/O error names the path.

The existing `FlameletError(String)` (flamelet.rs line 16) is the error type. Every error of `read` reads
`line <L>, field <F>: <what>`, where L counts lines from 1 and F is the record's keyword (`Y <name>` for a species row as
written, or the keyword expected when the file ends early; then L is the number of lines plus 1 and the text says "end of
file"). No existing file other than `lib.rs` changes; no existing public signature changes; nothing reads the file
unless a caller asks, so no default output changes.

**D4. The page** `docs/flamelet-table-format.md` (new): the format of D1, the error rule of D3, how to write and read a
table from Rust, an example file under the heading `## Example` in the first fenced code block below it, and, under the
heading `## Values of the example`, a table of the values that lookups and means of the example give, written as decimal
numbers that are exact in binary. No other page links to it unless `docs_site` needs it (it does not need it: the test has
no orphan rule, `docs_site.rs` lines 282 to 330); the addendum names any link added.

## Checks (rule 14)

The new test file is `crates/rcfd-reactor/tests/f129_flamelet_table_file.rs`, run as `cargo test -p rcfd-reactor --release
--test f129_flamelet_table_file`. Its leading comment names ADR 1203 and F-129 (rule 12).

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | c3 | `a_round_trip_of_a_built_table_is_exact`: two tables, (i) the F4 continuation of ADR 0053 built by `build_table` (the Burke-Schumann toy mechanism with `FU + OX => 2PR 3.0E12 0.0 29807.0`, the 401-point grid with `z_st`, 22 values `0.05 * 1.25^i`), species `FU OX PR IN`; (ii) the F6 analytic table of ADR 0053 (11 points, `chi_st` 0.1, 1, 10, `T = 300 + 100 z + 10 ln chi`, `Y = (z, 1 - z)`) with `extinction_chi = Some(20.0)`, species `A B`. Each: `write`, then the text written to a file under `CARGO_TARGET_TMPDIR` and read back by `read_file`; the read table `==` the original (`PartialEq`), the names equal, `write` of the read table equals the first text byte for byte, and `lookup` at 4 points and `mean` at 3 points (T and each Y) have equal `to_bits` for the original and the read table | all equal | the brief, task 1(a); F-129 acceptance (c3) | all equal | exact | code verification |
| B1 | c3 | `b_the_example_of_the_page_reads_to_its_stated_values`: the test reads `docs/flamelet-table-format.md`, takes the first fenced block below `## Example`, reads it with `read`, and for each row of the table below `## Values of the example` evaluates the call it names (`lookup` or `mean`, with its `z` or `zm`, `v` and `chi_st`) and compares T and each Y with the page's decimal; the species, `z`, `chi_st` and `extinction` the page states in that table's preceding sentence are checked the same way | every value `==` the page's | the brief, task 1(b) (the documentation is the specification) | all equal | exact | code verification |
| C1 | c3 | `c_errors_name_the_line_and_the_field`: the base text is `write` of the F6 table of A1 (lines: 1 `format`, 2 `species`, 3 `z`, 4 `chi_st`, 5 `extinction`, 6 `flamelet 1`, 7 `T`, 8 `Y A`, 9 `Y B`, 10 `flamelet 2`, ...); it reads `Ok` (the negative control). Then 12 edits, each read must be `Err` with the text holding `line L, field F` and the phrase: e1 name `rcfd-flamelet-tabel` (1, `format`, "format name"); e2 version `2` (1, `format`, "version"); e3 two `z` values swapped (3, `z`, "strictly increasing"); e4 two `chi_st` values swapped (4, `chi_st`, "strictly increasing"); e5 the `T` row one value short (7, `T`, "values"); e6 `NaN` in `Y A` (8, `Y A`, "non-finite"); e7 `inf` in `z` (3, `z`, "non-finite"); e8 `Y B` renamed `Y C` (9, `Y C`, "unknown species"); e9 `species A A` (2, `species`, "duplicate species"); e10 line 9 `Y B` renamed `Y A` (9, `Y A`, "duplicate species"); e11 the file cut after line 8 (9, `Y B`, "end of file"); e12 the `end` line removed (number of lines + 1, `end`, "end of file") | 12 of 12 errors as stated; the base text `Ok` | the brief, task 1(c) | 12 of 12 | exact | code verification |
| D1 | - | `git diff --name-only` B to the head: only the brief's owned files (the new module, `lib.rs`, the page, the test file and its patch, this ADR, `docs/roadmap/proposals/1203-F-129.json`); `git diff` B to the head of `lib.rs`: one added line `pub mod flamelet_file;`, nothing removed; `cargo test -p rcfd-reactor --release --lib` passes | as stated | the brief, task 1(d); rule 3 | as stated | exact | unchanged default output |
| D2 | - | `cargo test -p rcfd-cli --release --test docs_site` | passes | rule 7 (a page added under `docs/`) | passes | exact | code verification |
| F1 | - | `cargo fmt -p rcfd-reactor --check`; `cargo clippy -p rcfd-reactor --all-targets -- -D warnings` | exit 0 each | rule 7 | exit 0 | exact | code verification |
| G1 | c3 | the registered run (below): every test of `f129_flamelet_table_file` (A1, B1, C1) in its test log as `ok`; its failed set holds no test that is not in the base run's failed set (finding 3) | as stated | the brief, task 4 | as stated | exact | code verification |
| P1 | - | `python scripts/roadmap_proposals.py check` on the proposal; `python scripts/process_report.py --check` | exit 0; a generated file that is only not current is the one allowed failure (rule 7) | rules 7, 9 | as stated | exact | code verification |

No row is of kind validation: c3 claims no agreement with a measured case. No shared solver file, golden, hash table or
`baseline_hashes.rs` is touched (D1), so `baseline_hashes` is not run. Run lengths (ADR 1200): under a second per table
after the build (finding 4); no CFD case.

**Local runs**, release, one at a time, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` `S/target`, each command once, the free
commit memory checked before each build (12 GB or more): `cargo check -p rcfd-reactor --release`; the new test file (A1,
B1, C1, one run before the committed patch exists); `--lib`; `docs_site`; fmt and clippy; the mutations; then D1 and P1 at
the head.

**The registered run** is one full gate on GitHub, made once, on the final head:
`git push origin HEAD:refs/heads/gate/f129-flamelet-table-file-reader`, then
`gh workflow run gate.yml --ref gate/f129-flamelet-table-file-reader -f os=windows-latest -f shards=4`; after it is read,
`git push origin --delete gate/f129-flamelet-table-file-reader`. G1 is read from its artifacts (`test.log` of each shard,
`attribution.md`). It is met when every test this work added is in its test log as `ok` and its failed set holds no test
that is not failed in the base run 49802544622.

### Negative controls and mutations (rule 16)

Controls: C1's base text reads `Ok`; A1's second table has `extinction_chi` set, so a lost extinction value shows.
Mutations, each on a `git archive` copy of the code commit in `S/mut` (a fresh copy per mutation), applied by the scratch
script `S/mutate.py` with a guard that the replaced text occurs exactly once, then the named test run once in the copy
(release, `CARGO_TARGET_DIR` `S/target-mut`), which must fail:

| Id | Mutation | Must be caught by |
|---|---|---|
| M1 | the writer prints numbers with `{:.15e}` (16 significant digits) instead of `{:e}` | A1 |
| M2 | the reader does not check that `z` is strictly increasing | C1 |
| M3 | the reader accepts a non-finite number | C1 |
| M4 | the reader takes `Y` rows by position, without checking the name | C1 |
| M5 | the writer always writes `extinction none` | A1 |
| M6 | the reader accepts a file that ends without `end` | C1 |
| M7 | the reader stores the `Y` rows of a flamelet in reverse species order | A1 |

M1 is committed as `crates/rcfd-reactor/tests/f129_flamelet_table_file.mutation.patch`, made with `git diff`, first line
`# expect-fail: cargo test -p rcfd-reactor --release --target-dir target/mutation --test f129_flamelet_table_file a_round_trip_of_a_built_table_is_exact`.

## Decision rule

The clause c3 "the flamelet library reader is documented" is **met** if A1, B1, C1, D1, D2, F1 and G1 hold in their
registered runs with no amendment, P1 passes and each of M1 to M7 is caught by its registered check; otherwise it is not
met, naming the check that missed or was not run. F-129 stays **partial** in either case: c1 and c2 are not run (ADR 1200).
A missed limit is recorded with its number (rule 2).

## Not covered

- c1 and c2 (ADR 1200: blocked on the solver; follow-ups F-1209 to F-1212 proposed there).
- A case key that reads a table file; the file of a `MixtureTable` or of a progress-variable table; a binary format;
  a reader of another program's flamelet output (ADR 1200 question 2, option (b)).
- A table of methane with GRI-Mech 3.0 (ADR 1200, not in scope).

## Addendum 1: results (2026-12-16)

Written after the local runs; nothing above is changed. Written by Claude Opus 5.5 (`claude-opus-5-5`). Commits:
5f1c69ac6 (this registration, alone), adcc2ff30 (the code: `crates/rcfd-reactor/src/flamelet_file.rs`, the line
`pub mod flamelet_file;` in `crates/rcfd-reactor/src/lib.rs`, the page `docs/flamelet-table-format.md` and the test file),
then this addendum with the committed patch and the proposal. Logs in S: `abc.log`, `docs_site.log`, `mutate.log`,
`mutate_M7.log`, `mut_M*.log`. No link to the page was needed: `docs_site` passes without one (D2).

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| A1 | all equal | F4: 22 flamelets, 402 points, 4 species, extinction none, 939 734 bytes; F6: 3 flamelets, 11 points, 2 species, extinction 20, 1 168 bytes; each: table equal, names equal, rewrite identical, 0 of 7 lookups and means differing in bits | yes |
| B1 | every value `==` the page's | species, grids and extinction as stated; 8 of 8 rows equal | yes |
| C1 | 12 of 12; base `Ok` | base `Ok`; 12 of 12 errors with the stated line, field and phrase | yes |
| D1 | as stated | `--lib`: ok (the crate's library has 0 unit tests); the file list and `lib.rs` diff at the head: in the report | yes (`--lib`); rest in the report |
| D2 | passes | `docs_site`: 2 passed | yes |
| F1 | exit 0 each | `cargo fmt -p rcfd-reactor --check` exit 0; `cargo clippy -p rcfd-reactor --all-targets -- -D warnings` exit 0 | yes |
| G1 | as stated | the registered gate run is made on this addendum's commit; its result is in the report | in the report |
| P1 | as stated | run at this addendum's commit; in the report | in the report |

The test file ran once, at adcc2ff30: 3 passed in 1.49 s (A1's F4 table is the longest, under a second as registered).

### Mutations

| Id | Caught by |
|---|---|
| M1 (committed) | A1 |
| M2 | C1 |
| M3 | C1 |
| M4 | C1 |
| M5 | A1 |
| M6 | C1 |
| M7 | A1 |

Deviation: the session that ran `S/mutate.py` was refreshed while M7 was building; a cleanup of `S/mut` started by this
agent deleted the copy while that build was still running, so the first M7 build failed with "could not parse/generate dep
info" and its test never ran (`S/mut_M7_broken_build.log`). M7 was then run once on a fresh copy (`S/mutate_M7.log`): caught
by A1. No other deviation. Not run locally: the whole workspace suite and `baseline_hashes` (no shared solver file).

Actual size: partial; 0; 0; 0; 130000.

Decision by the registered rule: given in the report after G1 is read. The local checks A1, B1, C1, D2, F1 hold with no
amendment and M1 to M7 are caught; F-129 stays **partial** in either case (c1 and c2 not run).

### Open questions for the maintainer

None.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1203, 2026-12-16, partial: a flamelet table is now written to and read from a plain text file whose format is documented in docs/flamelet-table-format.md (rcfd_reactor::flamelet_file: write, read, read_file); the F4 continuation table and the F6 analytic table of ADR 0053 read back bit-identical with equal lookups and beta-PDF means, the page's example reads to the 8 rows of values it states, 12 of 12 malformed files give an error naming the line and the field, 7 of 7 mutations caught; the jet-flame and lift-off clauses were not run.

> Gap: No comparison of a methane jet flame temperature profile and lift-off trend with a published benchmark such as Sandia was attempted: no variable-density RANS with species exists (ADR 1200). The libraries and the flamelet table file are not wired into the case tree, and no GRI flamelet table is built. G-equation, BML, coherent-flame, spark and ignition models are not built.

No follow-up items: those of the blocked clauses are proposed in ADR 1200 (F-1209 to F-1212). The same entries are
`docs/roadmap/proposals/1203-F-129.json`.
