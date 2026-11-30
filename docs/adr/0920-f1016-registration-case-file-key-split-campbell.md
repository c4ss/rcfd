# ADR 0920: F-1016 registration: the case-file key `campbell = "split"` of `[rotating]`, which on a cyclic case selects RotatingSector::split_campbell

Status: **REGISTERED 2026-11-30, written before any code of F-1016 and before any run of its checks.** Before this text
nothing of F-1016 was written, compiled or run: the files under "What was read" were read and nothing else was done.
Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1016-split-campbell-key.md` ([the brief](briefs/f1016-split-campbell-key.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1016-split-campbell-key`, at
the brief's commit 1eb376be (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1016-split-campbell-key-scratch`. Roadmap item F-1016 (deps F-555), entered by the lead on
the open question of [ADR 0901](0901-f555-registration-adr-0481-checks-run-unamended.md), option (a), which repeats the
recommendation of [ADR 0481](0481-f555-registration-split-campbell-of-a-cyclic-sector-on-the-modal-subspace.md)
(remaining question 3).

## The item

The acceptance of F-1016 (read from `docs/roadmap.json` by a script), binding:

> Every limit not stated here is registered in the ADR before the run. A cyclic case with [rotating] coriolis = true and campbell = "split" selects RotatingSector::split_campbell and writes the same table, bit for bit, as the library call of ADR 0481's S1 on the same model; an unknown campbell value is refused by its key; every default unchanged.

Its clauses, as read here:

- **a1** a cyclic case (a solid case file with `[cyclic]`) with `[rotating]` `coriolis = true` and `campbell = "split"`
  selects `RotatingSector::split_campbell` (not the `RotatingPart` path, which refuses a cyclic constraint);
- **a2** it writes the same table, bit for bit, as the library call on the same model. ADR 0481's S1 runs on the disc
  sector DS of ADR 0411 (`ds(iso())` of `crates/rcfd-fem/tests/sa_gyro_sector.rs`, lines 90 to 109); the library call of
  ADR 0481 that makes a split Campbell table is its C1, `RotatingSector::split_campbell(&[0, 1, 2, 3], {0, 0.2, 0.4, 0.6,
  0.8} omega_ref)` on DS with 4 modes per index (lines 497 to 503). "The table" is read two ways, both checked: the
  `SectorSplitCampbell` value the run holds, and the CSV file it writes;
- **a3** an unknown value of `campbell` is refused, with the diagnostic at the key `rotating.campbell`;
- **a4** every default unchanged: a case without the key runs bit for bit as before; `baseline_hashes`, the case goldens,
  the schema digests and every existing test unchanged.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); the roadmap entry of F-1016 (by a script); ADR 0481 (its
clauses, the set-up DS, the checks S1, C1, B1, X1, the decision rule, Addendum 1's C1 and B1 rows and its remaining
question 3); ADR 0901 (its form, its check table, its open question 1 and the lead's answer); in
`crates/rcfd-fem/tests/sa_gyro_sector.rs` lines 1 to 140 (the set-ups `ds_mesh`, `ds`, `options`, `omega_ref`) and 497 to
660 (C1, L1, B1); in `crates/rcfd-fem/src/gyro.rs` `SplitSpeed` (line 289), `SplitCampbell` and its `to_csv` (lines 300 to
349), `SectorSplitCampbell` (lines 754 to 778), `RotatingSector::split_campbell` (lines 1043 to 1075); in
`crates/rcfd-fem/src/rotating.rs` `RotatingOptions::new` (lines 209 to 226), `RotatingSector::new` and `frame` (lines
1243 to 1288); `ModalOptions::new` (`modal.rs` lines 48 to 63), `SubspaceOptions::default` (`rcfd-linalg/src/eigen.rs`
lines 618 to 632), `StaticOptions` and `StaticSolver` defaults (`solve.rs` lines 32 to 38, 150 to 171); in
`crates/rcfd-api/src/solid_case.rs` (5831 lines at 1eb376be): `parse_toml_in` (lines 722 to 779), `given` (810 to 819),
`analysis` (1137 to 1180), `mesh` (1182 to 1239), `build` (1245 to 1560, the constraints at 1320 to 1347, `model_data` at
1348, the setups at 1533 and 1547), `run_solid_case_any` (2014 to 2060), `intermediate_schema` (2071 to 2157),
`split_intermediate` (2160 to 2186), `intermediate_errors` (2266 to 2392), `intermediate_analysis` (2394 to 2431),
`run_intermediate` (2435 to 2480), `mapped` (3348 to 3374), `model_data` (3434 to 3530), the `[cyclic]` refusals of
`dynamic_errors` (3641 to 3657), `PART2_TABLES` and `ALL_ANALYSES` (4733 to 4755), `Part2Analysis` (4945 to 5005),
`Part2Outcome` (5007 to 5036), `coriolis` and `part2_table` (5072 to 5083), `part2_errors` (5149 to 5357), `part2_setup`
(5360 to 5389), `run_part2` (5576 to 5662), `part2_report` (5675 to 5778), `write_part2` (5806 to 5831);
`crates/rcfd-api/src/case.rs` `collect_errors` (an unknown key is refused); `crates/rcfd-core/src/settings.rs`
`Schema::enumeration`; the heads of `crates/rcfd-api/tests/solid_case_part2_f435.rs` (and its test
`bg_p3_n2_plane_oscillator_split`, lines 524 to 545, which destructures `Part2Outcome::Coriolis` without `..`),
`solid_case_nonlinear_default_bits_f973.rs` (B0, and S0, which holds the digest of `intermediate_schema()`),
`solid_case_part2_default_bits_f435.rs`, `si_solid_case_dynamic_default_bits.rs`,
`solid_case_advanced_default_bits_f435.rs` (its list includes `cyclic_ring.toml`); the case files
`crates/rcfd-api/tests/solid_cases_si/cyclic_ring.toml` and `coriolis_block.toml`; the use of `Part2Analysis` in
`crates/rcfd-mcp/src/solid.rs` (lines 185 to 214, `Coriolis { table, .. }`); the `[rotating]`, `[cyclic]` and Coriolis
paragraphs of [the solid case file page](../solid-case-file.md) (lines 35, 41, 496 to 500, 525); the classes of
[the tolerance table](../process/tolerances.md); `sec_r` of `scripts/process_report.py`; the form of the proposal file
`docs/roadmap/proposals/0901-F-555.json`.

Arithmetic beforehand: `2 pi / 6` as an IEEE double is `1.0471975511965976` (the shortest repeating form, the same
operations as `ds_mesh`: `2.0 * PI / N as f64`). With it the box of the case file (`origin = [0.25, 0.0, -0.1]`, `lengths
= [0.75, 1.0471975511965976, 0.2]`, `divisions = [2, 1, 1]`, `element = "hex8"`) and `[mesh_map] kind = "polar", hex20 =
true` make, by `mesh` (line 1237, `hex_box(origin, lengths, div)`) and `mapped` (lines 3364 to 3366, the same map `(r cos
phi, r sin phi, z)` and `upgrade_to_hex20_mapped`), the calls of `ds_mesh`; `[materials.steel]` on `all` with `2.0e11`,
`0.3`, `7850.0` and expansion 0 is `iso()`; `[constraints.clamp] set = "xmin", components = ["x", "y", "z"]` adds
`Constraint::displacement("xmin", c, 0.0)` for `c = 0, 1, 2` in that order (lines 1336 to 1345), then `model_data` adds
`Constraint::cyclic("ymin", "ymax", [0, 0, 1], [0; 3], 6)`: the calls and their order of `ds(iso())`. The options the case
gives (`intermediate_analysis`, lines 2400 to 2409, `modes = 4`, `tolerance = 1e-9`, the default `residual_test =
"relative"`, both effects on, and `static_options = StaticOptions::with_solver(Direct)`, which equals
`StaticOptions::default()`) equal `RotatingOptions::new(4).modal(ModalOptions::new(4).tolerance(1e-9)).coriolis(true)`.
They differ from ADR 0481's `options(4, true)` in one field: `max_iterations` is the default 200 here and 400 there (the case
file has no key for it). The library side of the checks therefore uses the options the case gives (design item D6).

## Design

The key is read by the case file, not by the library: no line of `rcfd-fem` changes. Every site is in
`crates/rcfd-api/src/solid_case.rs` (lines of 1eb376be):

- **D1, the key outside the schema.** `campbell` is not added to `intermediate_schema()`: its digest is held by S0 of
  `solid_case_nonlinear_default_bits_f973.rs` (an existing test, not edited), and a new field would change it (open
  question 1). In `parse_toml_in` (lines 727 to 735), when the `[rotating]` table of the tables taken out has the key
  `campbell`, the key is removed from that copy before `collect_errors` and `SettingsTree::from_json` see it; the raw
  file (`raw`) keeps it, and `given("rotating.campbell")` and its value are read from `raw`, as `mesh.fan` is read by its
  own reader (lines 802 to 808). A file without the key takes exactly the path it took before (nothing is removed).
- **D2, the values.** The one value is the string `"split"`. Any other value (another string, a number, a boolean, a
  table) is refused at the path `rotating.campbell` with the value and the one value named. With `"split"`: refused at
  `rotating.campbell` without `coriolis = true`, and without `[cyclic]`; refused at `rotating.axis` (and
  `rotating.origin`) when the given axis (origin, default the origin) is not the cyclic constraint's axis (default z) and
  origin (default the origin) as given, number for number, since the sector turns about its cyclic axis
  (`RotatingSector::new` takes the axis from the constraint). These refusals are added to `part2_errors` (before its D6,
  line 5193), which every case with a table of the intermediate schema runs.
- **D3, the cyclic constraint without `[cyclic_modal]`.** The refusal "`[cyclic]` requires `[cyclic_modal]`" of
  `dynamic_errors` (lines 3650 to 3656) is not made when `rotating.campbell` is the string `"split"`; for every other file
  it is made as before. `model_data` (line 1348) already adds the cyclic constraint to the model of every case with
  `[cyclic]`.
- **D4, the selection.** `Part2Analysis::Coriolis` (lines 4968 to 4980) gains the field `sector: bool`, set by
  `part2_setup` (lines 5378 to 5384) when `campbell = "split"`. `run_part2` (lines 5622 to 5641) with `sector` builds
  `RotatingSector::new(model, options)` (options with the Coriolis matrix) and calls
  `split_campbell(&harmonics, speeds)` with `harmonics` every index `0 ..= N/2` (`N` = `rs.sectors()`), giving the new
  outcome `Part2Outcome::SectorCoriolis { campbell: SectorSplitCampbell }` (a new variant: the existing test
  `bg_p3_n2_plane_oscillator_split` destructures `Part2Outcome::Coriolis` with all its fields, so that variant is not
  changed). Without `sector` the existing lines run unchanged. The MCP's check of `rotating.table` (`Coriolis { table, ..
  }`) covers the sector case without an edit of `rcfd-mcp`.
- **D5, the files.** The report (`part2_report`, lines 5724 to 5745): `analysis = "rotating_sector_split"`, `axis`,
  `origin`, `sectors`, `harmonics`, `multiplicities`, and per family `harmonic`, `multiplicity`, `unstable` (speed and
  growth) and per speed `speed`, `basis`, `stability`, `loss` in the forms of the existing split report. The table
  (`write_part2`, lines 5819 to 5827, when `table` is not empty): the family tables one after another, in the order of
  the indices, each the lines of the library's `SplitCampbell::to_csv` with a first column: `harmonic` on the family's
  header line and the index on its rows. The families have different numbers of tracks (4, 8, 8, 4 on DS), so one header
  for all would need padding of each group of columns; a block per family keeps each library line as it is.
- **D6, the library side of the checks.** `ds(iso())` built by the test as in `sa_gyro_sector.rs`, the options of the
  arithmetic above, `omega_ref` by ADR 0481's function (the lowest rest whirl frequency over `k = 0 .. 3`), the speeds
  `{0, 0.2, 0.4, 0.6, 0.8} omega_ref`, `split_campbell(&[0, 1, 2, 3], &speeds)`. The test writes the case file text with
  each speed in Rust's shortest repeating form (`{:?}`), which the TOML reader parses back to the same bits.

The docs: the `[rotating]` row, the `[cyclic]` row and the Coriolis paragraph of [the solid case file
page](../solid-case-file.md) name the key, and "the split modes of a cyclic sector" leaves the list of what is not in the
file.

## Checks

Tests in the new files `crates/rcfd-api/tests/solid_case_split_campbell_f1016.rs` (T-C1 `c1_n1_n2_case_selects_sector_split_campbell`,
T-X1 `x1_campbell_refusals`, T-B1 `b1_cyclic_rotating_without_the_key`) and
`crates/rcfd-api/tests/solid_case_split_campbell_default_bits_f1016.rs` (T-B2 `b2_coriolis_and_refusals_unchanged`). Every
row prints its value and "met" or "MISSED" (or "as expected" / "NOT AS EXPECTED"), and each test asserts once at its end.

T-B2 is written with the API of 1eb376be and committed before any library line, after its recording run R0 on the
unchanged library: R0 prints, and the commit then holds as constants, the FNV-1a digests of (i) the report without
`outputs` and of the CSV of `coriolis_block.toml` run by `run_solid_case_any`, (ii) the diagnostics (path, line, message)
of DS with `[cyclic]` and `[rotating]` `coriolis = true` without `campbell`, (iii) the same with `coriolis = false`. R0
is a recording, not a check; its assertion is expected to fail on the placeholder constants and is not a result.

The registered runs, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

- R0 (before code): `cargo test --release -p rcfd-api --test solid_case_split_campbell_default_bits_f1016 -- --nocapture`.
- R1: `cargo test --release -p rcfd-api --test solid_case_split_campbell_f1016 --test solid_case_split_campbell_default_bits_f1016 -- --test-threads=1 --nocapture`.
- R2: `cargo test --release -p rcfd-api --lib`; `cargo test --release -p rcfd-api --test solid_case_nonlinear_default_bits_f973 --test solid_case_part2_default_bits_f435 --test solid_case_advanced_default_bits_f435 --test si_solid_case_dynamic_default_bits --test solid_case_part2_f435`;
  `cargo test -p rcfd-api --release --test baseline_hashes`.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1a | a1 | T-C1: the DS case file with `coriolis = true`, `campbell = "split"`: `setup.time_random` is `Coriolis` with `sector`, the run is `CaseRun::Part2` with `Part2Outcome::SectorCoriolis`, report `analysis` is `rotating_sector_split` with `sectors = 6` | each | the acceptance of F-1016 (a1) | holds | 1 | code verification |
| C1b | a2 | T-C1: the run's `SectorSplitCampbell` against the library's of D6: `==` and equal `{:?}` text (every number in its shortest repeating form, so equal text is equal bits); harmonics `[0, 1, 2, 3]`, multiplicities `[1, 2, 2, 1]`, `coriolis` | identical | the acceptance of F-1016 (a2, bit for bit); tolerance table, "Bit-identity of default output" | identical | 1 | code verification |
| C1c | a2 | T-C1: the bytes of the CSV file written equal the text the test makes from the library's families (D5: `harmonic,` before each family's header line from `SplitCampbell::to_csv`, `k,` before each of its rows) | identical | the acceptance of F-1016 (a2); tolerance table, "Bit-identity of default output" | identical | 1 | code verification |
| X1 | a3 | T-X1, parse only: `campbell = "splt"`, `campbell = 1`, `campbell = true` each refused with a diagnostic at `rotating.campbell`; `"split"` without `coriolis`, and `"split"` without `[cyclic]` (and without `[cyclic_modal]`), each refused at `rotating.campbell`; `"split"` with `rotating.axis = [1.0, 0.0, 0.0]` refused at `rotating.axis`; the DS case of T-C1 parses | each refused at its key; parses | the acceptance of F-1016 (a3); D2 | holds | 1 | code verification |
| B1 | a4 | T-B1: DS with `[cyclic]`, `[rotating]` `coriolis = true`, no `campbell`: refused, with the diagnostic at `cyclic` whose message is the text of line 3654 at 1eb376be, "requires [cyclic_modal] (the cyclic constraint is the model of the modes by harmonic index)" | as stated | the acceptance of F-1016 (a4); rule 3 | holds | 1 | unchanged default output |
| B2 | a4 | T-B2: the four digests of R0, equal after the change | `==` | the acceptance of F-1016 (a4); rule 3; tolerance table, "Bit-identity of default output" | 4 of 4 | 1 | unchanged default output |
| B3 | a4 | R2: `solid_case_nonlinear_default_bits_f973` (B0: 30 digests of 15 case files; S0: the digests of both schemas), `solid_case_part2_default_bits_f435`, `solid_case_advanced_default_bits_f435`, `si_solid_case_dynamic_default_bits`, `solid_case_part2_f435` (the existing Coriolis path of a part), `rcfd-api --lib`: every test passes, none edited | pass | the acceptance of F-1016 (a4); rule 3; rule 7 | pass | 1 | unchanged default output |
| B4 | a4 | R2 `baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| B5 | a4 | `git diff 1eb376be --stat` at the end lists only the files the brief gives this work: `solid_case.rs`, `docs/solid-case-file.md`, the two new test files and the patch, this ADR and `docs/roadmap/proposals/0920-F-1016.json` | as stated | the brief; rule 3 | as stated | 1 | unchanged default output |
| N1 | a2 | T-C1, negative control: the library's `split_campbell(&[0, 1, 2], &speeds)` on the same model differs from the run's table by the comparison of C1b | differs | the acceptance of F-1016 (a2): the comparison sees a wrong index list | differs | 1 | code verification |
| N2 | a2 | T-C1, negative control: the library's table with the options without the Coriolis matrix differs from the run's by the comparison of C1b | differs | the acceptance of F-1016 (a2): the comparison sees the missing option | differs | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case. The reference of C1b and C1c is the
library call itself, so the item is code verification of the case file's path.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-api`, `cargo clippy -p rcfd-api --release --all-targets -- -D
warnings`, `cargo test -p rcfd-cli --release --test docs_site` (this ADR and the docs page are under `docs/`),
`python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py --check`. Each is
made once; an output already shown is not made again.

## Negative controls and planned mutations

The negative controls are N1 and N2 above. The mutations, of the code D1 to D5 adds (texts written against the branch
head after the code commit):

| Id | Mutation | Must be caught by |
|---|---|---|
| MU1 | `run_part2`: the `sector` branch never taken (the part path runs, which refuses the cyclic constraint) | C1a |
| MU2 | `run_part2`: the harmonics `0 .. N/2` (exclusive) instead of `0 ..= N/2` | C1b |
| MU3 (committed, rule 16) | D2: the refusal of a value other than `"split"` removed (any value of `campbell` taken as `"split"`) | X1 |
| MU4 | D5: the header line of each family written without `harmonic,` | C1c |
| MU5 | D3: the refusal "`[cyclic]` requires `[cyclic_modal]`" never made | B1 |
| MU6 | `run_part2`: the sector's options without the Coriolis matrix (`coriolis(false)`) | C1b |
| MU7 | D2: the refusal of `"split"` without `coriolis = true` removed | X1 |

MU3 is committed as `crates/rcfd-api/tests/solid_case_split_campbell_f1016.mutation.patch` (made with `git diff`),
first line `# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test solid_case_split_campbell_f1016 x1_campbell_refusals`.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository, by exact text replacement (each old text checked to occur once),
the source restored before the next, all built in the copy's `target/mutation`. Before each run `git diff --stat` in the
copy shows the changed source; a mutant that does not compile is not a run and is reported. Each mutant runs once
`cargo test --release -p rcfd-api --target-dir target/mutation --test solid_case_split_campbell_f1016 --no-fail-fast -- --test-threads=1 --nocapture`
(every catching check is in that file). MU3 is applied by `git apply` of the committed patch and its first line's command
is run in the copy as well. A mutation is caught by a check if its row prints a negation, or if the computation of the
row panics (the row's test fails there). MU0, the copy without a mutation, is run first in the same way and must pass.
The mutant binaries are deleted before any unpatched run in that target. Every committed `crates/*/tests/*.mutation.patch`
is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 2; 160000

(Expected done: the code is a reading of a key and one library call that exists and passed its checks in ADR 0901, and
the comparison is with the same call on the same model by construction. No further registration, no heavy run (the
mutation builds rebuild `rcfd-api` eight times in one copy). Two questions for the maintainer, both left open because
they would change a schema digest or the scope: the key in the schema, the choice of indices. Bytes read: about 160000.)

## Decision rule

- **done** for F-1016: every row of the table (C1a to N2) holds in its single registered run, with no amendment of this
  registration; the defaults are bit-identical (B1 to B5); and each of MU1 to MU7 is caught by the check it must be
  caught by.
- **partial**: otherwise, with the new tests built and the defaults bit-identical: a check missed (recorded as a miss with
  its number and cause, held by rule 2 as a `*_known_miss` record after an amendment), a check met only after an
  amendment, a check not run or not decided, or a mutation not caught.
- **todo**: the code does not build, or a default (B1 to B5) changes.

## What is not covered

- The key in the schema (`intermediate_schema()`), so the Studio's and the MCP's schema listings do not show it (open
  question 1).
- A choice of indices: the table is over every index `0 ..= N/2` (open question 2).
- The split modes per speed of each index in the report (`RotatingSector::split_modes`): the report has the table's
  stability, basis and loss per speed; the frequencies are in the CSV.
- The options the case file has no key for (`max_iterations`, the correction basis of F-569, the Schur and corrected
  frequency options): their defaults.
- The rest of `rcfd-api`'s integration tests, the CLI and the MCP (rule 7; the lead's run).

## Open questions for the maintainer

1. **The key in the schema.** Options: (a) read outside the schema, as registered here (the schema and S0 of F-973
   unchanged); (b) add `campbell` to `intermediate_schema()` as an enumeration, which changes the digest S0 of
   `solid_case_nonlinear_default_bits_f973.rs` (an existing test's constant, not a golden of the additive class) and needs
   the maintainer's word to re-record it. Recommendation: (a) now, (b) when the schema is next re-recorded with the
   maintainer's word. Left open (rule 6: it would change a recorded digest).
2. **The indices.** Options: (a) every index `0 ..= N/2`, as registered; (b) a key `rotating.harmonics` (increasing, each
   at most `N/2`, default every index). Recommendation: (a), with (b) as a follow-up item if a case needs fewer indices.
   Left open (rule 6: a new key is scope).

## Addendum 1: results (2026-11-30)

Commits: 2c6201a4 (this registration, alone), e2d99fb9 (T-B2 with the four digests of R0, before any library line),
b1f814af (the code of D1 to D5 in `solid_case.rs`, the tests, the docs page), 41b8c313 (the committed mutation MU3).
No amendment. Each registered run was made once, with `CARGO_TARGET_DIR` in the scratch folder and `CARGO_BUILD_JOBS=8`;
logs `r0.log`, `r1.log`, `r2.log`, `mutants.log` in `f1016-split-campbell-key-scratch`.

R0 (unchanged library, 1eb376be plus T-B2 with placeholders): the four digests `0x8ff46f22d229f826`,
`0x9494f3c4034ca032`, `0x499147e03ce142ee`, `0x499147e03ce142ee` (the last two equal: both refusals are the one
diagnostic at `cyclic`, line 22); the assertion failed on the placeholders as expected.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1a | each | sector selected, `Part2Outcome::SectorCoriolis`, report `rotating_sector_split`, `sectors = 6` | yes |
| C1b | identical | the run's `SectorSplitCampbell` `==` and equal `{:?}` text to the library's; harmonics `[0, 1, 2, 3]`, multiplicities `[1, 2, 2, 1]`, `coriolis` true (`omega_ref = 1655.322603943686` rad/s) | yes |
| C1c | identical | the CSV written, 4700 bytes, equal to the library's families | yes |
| X1 | each refused at its key; parses | `"splt"`, `1`, `true` at `rotating.campbell` (with `cyclic`); without `coriolis`, without `[cyclic]` at `rotating.campbell`; another axis at `rotating.axis`; the C1 case parses | yes |
| B1 | as stated | refused at `cyclic` with the message of 1eb376be | yes |
| B2 | `==` | 4 of 4 digests equal | yes |
| B3 | pass | `rcfd-api --lib` 160 passed (4 ignored, existing); `si_solid_case_dynamic_default_bits` 1, `solid_case_advanced_default_bits_f435` 1, `solid_case_nonlinear_default_bits_f973` 2 (B0 and S0), `solid_case_part2_default_bits_f435` 1, `solid_case_part2_f435` 6 passed (1 ignored, existing) | yes |
| B4 | pass | `baseline_hashes` 3 passed, 1 ignored (existing) | yes |
| B5 | as stated | `git diff 1eb376be --stat` before the last commit: `solid_case.rs`, `docs/solid-case-file.md`, the two test files, the patch, this ADR, the proposal file | yes |
| N1 | differs | the table over `[0, 1, 2]` differs | yes |
| N2 | differs | the table without the Coriolis matrix differs | yes |

Mutations (one `git archive` copy of 41b8c313, `target/mutation`; MU0 passed; each mutant changed one line of
`solid_case.rs` by `git diff --stat`, each compiled, each restored):

| Id | Caught by |
|---|---|
| MU1 | C1a (the run refused: the part path refuses the cyclic constraint; the test panics at the run, line 176) |
| MU2 | C1b (harmonics `[0, 1, 2]`), C1c (3830 bytes); N1 then not as expected |
| MU3 (committed) | X1 (the three unknown values refused only at `cyclic`); the patch's own command failed as expected |
| MU4 | C1c (4664 bytes) |
| MU5 | B1 |
| MU6 | C1b (`coriolis` false), C1c (2882 bytes); N2 then not as expected |
| MU7 | X1 (`"split"` without `coriolis` parses) |

All 133 committed `crates/*/tests/*.mutation.patch` apply to 41b8c313 (`git apply --check`). Rule 7: `python
scripts/fmt_check.py rcfd-api` passed (312 files); `cargo clippy -p rcfd-api --release --all-targets -- -D warnings`
passed.

Deviations: none from the registered checks. During R2's compile of the `rcfd-api` unit tests the source of
`solid_case.rs` was changed for a moment to make the patch of MU3 (by `sed`, then `git checkout`, within a second); the
compiler had read the crate before, and every later build of R2 read the restored file (equal to b1f814af). Not run:
the rest of `rcfd-api`'s integration tests, the CLI and the MCP tests (rule 7, the lead's run).

Size (actual): done; 0; 0; 2; 165000.

Decision by the registered rule: **done**. Every row from C1a to N2 held in its single run with no amendment, the
defaults are bit-identical (B1 to B5), and each of MU1 to MU7 was caught by the check it must be caught by.

### Open questions for the maintainer

The two of the registration stand: 1, the key in the schema (recommendation (a) now, (b) at the next re-recording of
the schema digests with the maintainer's word); 2, a key for the indices (recommendation (a), every index, with (b) as a
follow-up item when a case needs it).

### For the lead: roadmap entries

> Status: done.

> ADR 0920, 2026-11-30, done: the case-file key campbell = "split" of [rotating] (read outside the schema) on a case with [cyclic] and coriolis = true selects RotatingSector::split_campbell over every index 0 to N/2; on the disc sector of ADR 0411 the run's table equals the library call of ADR 0481 C1 on the same model by bits and its CSV byte for byte (4700 bytes); other values, split without coriolis or [cyclic] and another axis refused at their keys; four default digests recorded before the code, the default-bit files and baseline_hashes unchanged; seven of seven mutations caught (MU3 by X1, committed as a patch).

> Follow-ups: none proposed (the two open questions are the maintainer's).

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1: option (a), the key stays outside the schema; moving it in waits for the maintainer's word on re-recording F-973's S0 digest. Question 2: option (a), every index from 0 to N/2.

Merged at 6a8f592d.
