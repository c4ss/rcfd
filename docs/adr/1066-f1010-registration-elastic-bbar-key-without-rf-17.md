# ADR 1066: F-1010 registration: the elastic material takes formulation = "bbar", without RF 17

Status: **REGISTERED 2026-12-05, written before any code of F-1010 and before any run of its checks.** No library or test
code of F-1010 exists when this text is committed, and nothing of F-1010 was compiled or run: the files under "What was
read" were read and the arithmetic of [ADR 1010](1010-f1010-registration-elastic-material-takes-the-bbar-formulation.md)
holds unchanged. The only things built before this commit are the release binaries of `rcfd-cli`, `rcfd-runner` and
`rcfd-mcp`, the format check and clippy of `rcfd-api` at the merge commit (step 0, no F-1010 code in them). Results go in
the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1010-elastic-bbar-key.md` ([the brief](briefs/f1010-elastic-bbar-key.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. It takes over the registration of
F-1010 from [ADR 1010](1010-f1010-registration-elastic-material-takes-the-bbar-formulation.md), which is append-only and
stopped on its open question 1 (the existing row RF 17 of the F-621 test). Branch `f1010-elastic-bbar-key`; worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1010-elastic-bbar-key`; scratch folder
`E:/projects/cfd/w49i-work/f1010-elastic-bbar-key-scratch` with its own `CARGO_TARGET_DIR` (`target`),
`CARGO_BUILD_JOBS=8` and `TMP` (`tmp`).

**The fixed base** of every comparison below is the merge commit `a270ea543b49c35ebf540502ab1f8eb23c37e3bd` (a270ea54),
made by `git merge origin/main` (not a rebase) of `origin/main` at `53edc37ed18da26c19975ddc4ec7da365bc39e5c` into the
branch at ADR 1010's commit 0e6d9dc5. **The code head** is the commit of this work that holds the code and the tests (the
next commit after this one); the D rows compare the two.

Size (agent): done; 0; 6; 0; 150000

## The answer this registration rests on

The maintainer's answer of 2026-12-05 to ADR 1010's open question 1, given through the lead: **option (a), remove the RF 17
row.** Option (a) as ADR 1010 wrote it: the lead brings, at the merge, a one-row edit of `rf_refusals` in
`crates/rcfd-api/tests/solid_case_hyperelastic_f621.rs` (RF 17 removed; the count, which is `cases.len()`, becomes 25 of
25; its ADR 0864 header line kept; the edit and its reason in the ledger); this branch leaves that test unedited (rule 2)
and registers its failure on RF 17 alone. So **RF 17 is not a check of this work**: it is the one row the maintainer's
answer removes, and its expected failure at the code head is registered as such in B1, with B2 showing on a scratch copy
that the test passes once the row is removed. Every other existing test and every golden stays unedited; if any other
would fail at the code head, this work stops after its run and reports (rule 2), and the item is not done.

ADR 1010's open question 2 (the schema's description of `formulation`) was not answered; its recommendation (a), leave the
schema as it is, is taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): it changes no
default result, golden or hash table, and the acceptance asks for an additive diff.

## The item

The acceptance of F-1010, read from `docs/roadmap.json` by a script, as ADR 1010 quotes it:

> Every limit not stated here is registered in the ADR before the run. [materials.<name>] with kind elastic takes formulation = "bbar" (default full), refused with key and line where the block cannot take it; a file-versus-library bit test (limit 1e-12, expected identical); a case without the key bit-identical; the schema's diff additive only, re-recorded by the lead; every default unchanged.

Clauses (a0) to (a6) as ADR 1010 numbers them: (a0) every limit registered here; (a1) the elastic kind takes `formulation
= "bbar"`, default `full`; (a2) refused with the key and the line where the block cannot take it; (a3) a file-versus-library
bit test, limit 1e-12, expected identical; (a4) a case without the key bit-identical; (a5) the schema's diff additive only;
(a6) every default unchanged.

## What was read

In this conversation, before this text: AGENTS.md, the rules (version 6), the brief and ADR 1010, in full. After the merge,
to see that what ADR 1010 registered still holds as written on the merged code:

- `git diff 6a36a373 a270ea54` of `crates/rcfd-api/src/solid_case.rs` (F-1142's `[nonlinear]` transient study and F-1068's
  `[mass_properties]`: neither touches the material table, `semantic_errors`' material branch, `formulations`,
  `nonlinear_errors`' B-bar conflict or `properties`), and of `docs/solid-case-file.md` (new sections only). No other
  file ADR 1010 names changed between its base and the merge: `crates/rcfd-fem/src/hex8x.rs`, `mesh.rs`,
  `nonlinear_md.rs`, the F-621, F-973 and F-616 tests and the feature registry are as ADR 1010 read them.
- `crates/rcfd-api/src/solid_case.rs` at a270ea54: lines 287 to 345 (the material table: `kind` an enumeration of
  `elastic` and `hyperelastic`; `formulation` `enum ["full", "bbar"]`, default `full`, no condition on the kind), 960 to
  1015 (`semantic_errors`: line 1009 `for k in ["energy", "mu", "kappa", "c10", "c01", "formulation"]` with "applies to
  kind = hyperelastic"), 1160 to 1208 (`formulations`: line 1168 `if str_at(v, "kind") != "hyperelastic" ||
  str_at(v, "formulation") != "bbar"`, the Hex8 and whole-block tests and their messages, `set_block_property(b,
  rcfd_fem::nonlinear_md::block_property())`), 1395 to 1445 (`build`: `formulations`, `nonlinear_formulation`, then
  `properties`; the elastic branch `Material::isotropic_elastic(E, nu, density, expansion)`), 3031 to 3050 (the conflict
  "a block has one formulation: material '...' sets formulation = bbar" at `nonlinear.formulation`, any kind), 3700 to
  3725 ("block N already has a property").
- `crates/rcfd-fem/src/mesh.rs` lines 635 to 665 (`set_block_property`: a formulation other than `Full` off Hex8 is
  refused as "a Hex8 formulation", a message without the fragment "bbar is a Hex8 formulation").
- `crates/rcfd-api/tests/solid_case_hyperelastic_f621.rs` lines 1 to 640 (helpers, the library side, the FB, C, RF rows,
  RF 17 at its lines 464 to 469, `g_schema_and_page` with its page words), and its mutation patch's first lines.
- `crates/rcfd-api/tests/solid_case_nonlinear_default_bits_f973.rs` lines 140 to 170 (`b0_case_files_without_the_table`,
  `s0_schemas_unchanged` with `S0`); `f616_superelement_case_default_bits.rs` lines 85 to 130
  (`d1_case_files_without_the_keys`, `s1_schema_without_the_keys`); `solid_case_hyperelastic_default_bits_f621.rs`' test
  `b0_case_files_without_the_key` (by its name, line 99).
- The tests that read `docs/solid-case-file.md`, found by a grep of `crates`: `solid_case_fan_blade_f593.rs` (line 689,
  `include_str!`, words of F-593), `solid_case_hyperelastic_f621.rs` (line 605, words of F-621),
  `solid_case_nonlinear_f973.rs` (line 803, words of F-973). The other hits are link texts in sources, not readings of the
  page.
- `docs/solid-case-file.md` lines 20 to 45 (the key table, line 25 the materials row) and 100 to 140 (the hyperelastic
  section: line 117 lists `formulation` among the keys refused with the elastic kind).
- `docs/process/tolerances.md`, the table (rows "Bit-identity of default output", "Same discrete problem by two routes",
  "Agreement with a closed form").
- `python scripts/process_report.py --check` at a270ea54: one failure, `docs/adr/index.md` not current (the lead's file).

Sources of the element: the B-bar Hex8 of [ADR 0493](0493-f390-registration-hex8-b-bar-and-incompatible-modes.md)
(arithmetic 1, the derivation; D4, the paths) and [ADR 0525](0525-f588-registration-hex8-formulations-on-the-remaining-linear-paths.md)
(the remaining linear paths), as ADR 1010 read them. No new algorithm: the file selects the library's element.

## Design

ADR 1010's design (D1 the key, D2 the files, D3 the models) and its arithmetic 1 to 4 hold unchanged and are this
registration's, with one change in D2: the edit of RF 17 is the lead's at the merge (the maintainer's answer), not this
branch's. In short:

- `semantic_errors`: `formulation` leaves the list of keys refused with the elastic kind; `energy`, `mu`, `kappa`, `c10`,
  `c01` stay.
- `formulations`: the condition becomes `str_at(v, "formulation") != "bbar"` alone, any kind; a material without the key
  reads the default `full` and is skipped, as every elastic material is skipped at the base.
- The module comment's F-621 paragraph gains one sentence; the comments of the two edits name ADR 1066.
- The materials row (line 25) and the hyperelastic section's `formulation` and refusal lines of `docs/solid-case-file.md`
  say that `formulation` applies to both kinds; a short paragraph names ADR 1066 and gives an elastic B-bar example.
- No schema entry changes (ADR 1010 finding 2, its question 2 taken as (a)). No `rcfd-fem` line, no golden, no CLI help,
  no MCP tool list, no file of another agent.

Files: `crates/rcfd-api/src/solid_case.rs`; new `crates/rcfd-api/tests/solid_case_elastic_bbar_f1010.rs` and
`crates/rcfd-api/tests/solid_case_elastic_bbar_f1010.mutation.patch`; `docs/solid-case-file.md`; this ADR;
`docs/roadmap/proposals/1066-F-1010.json`.

The models (ADR 1010 D3): **EB** (elastic B-bar Hex8 cantilever `[2.0, 0.1, 0.1]`, `[20, 2, 2]`, `E = 3.0e6`, `nu =
0.4999`, `density = 1100.0`, the support and tip traction of the F-621 test's `SUPPORT`, direct solver); **EF0** (EB
without the key), **EF1** (EB with `formulation = "full"`); **EBM** (EB's mesh, `E = 2.0e11`, `nu = 0.3`, `density =
7850.0`, `bbar`, clamped at `xmin`, modal, 4 modes, `residual_test = "backward"`; library `ModalOptions::new(4)
.tolerance(1e-10).residual_test(Backward)`); **NH-B** (F-621's neo-Hookean B-bar static model, `mu = 1.0e6`, `kappa =
1.0e9`); **U1**, **U2** (the uniaxial box `[2, 1, 1]`, `[4, 2, 2]`, Hex8, `E = 2.0e11`, `bbar`, `nu = 0.3` and `0.49`,
traction `1e4 Pa` on `xmax`). The material table is `[materials.steel]`.

## Checks

A record run R0 comes first, after this commit and before any code: at a270ea54 (this commit adds only this file),
`cargo test -p rcfd-api --release` with `--test solid_case_nonlinear_default_bits_f973`, `--test
f616_superelement_case_default_bits` and `--test solid_case_hyperelastic_default_bits_f621`, each `-- --nocapture`, the
output kept as `r0.log` in the scratch folder. The registered run is `cargo test -p rcfd-api --release --test
solid_case_elastic_bbar_f1010 -- --test-threads=1 --nocapture`, once, with its four tests `fb_file_against_library` (FB1
to FB4, NC2), `c_uniaxial` (C1, C2, NC3), `rf_refusals` (RF, NC1) and `g_schema_and_page` (G1, DOC1). Each test prints
every row with its number and fails at its end if a row missed.

| # | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| FB1 | (a1), (a3): EB static from the file against the library; largest displacement difference over the largest magnitude; components whose bits differ | `<= 1e-12`; count recorded (expected 0) | the acceptance (limit 1e-12, expected identical); tolerance table, "Same discrete problem by two routes" | 0 | unbounded (estimate 0) | code verification |
| FB2 | (a3): EBM modal from the file against the library; the four eigenvalues and the modes, largest relative difference; bits | `<= 1e-12`; count recorded | as FB1 | 0 | unbounded | code verification |
| FB3 | (a1) default `full`, (a4): EF0 and EF1 from the file, each against the library model without a block property | 0 components with different bits, each | the acceptance (default full; a case without the key bit-identical); tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| FB4 | (a6): NH-B from the file against the library (F-621's dispatch kept) | `<= 1e-12`; bits recorded | as FB1; ADR 0864 FB1 | 0 | unbounded | code verification |
| C1 | (a1): U1 against `u = eps (x, -nu y, -nu z)`, largest error over `eps L` | `<= 1e-10` | F-386's acceptance (the uniaxial closed form from a file within 1e-10); tolerance table, "Agreement with a closed form" | 1e-14 | 1e4 | code verification |
| C2 | (a1): U2 as C1 | `<= 1e-10` | as C1 | 1e-13 | 1e3 | code verification |
| RF | (a2): the 6 refusals of the table below, each `Err` from `SolidCase::parse_toml_in` or `build` with a diagnostic at the registered path and line (the first line that starts with the marker after leading spaces) and, where named, a message with the fragment | 6 of 6 | the acceptance (refused with key and line) | 6 | 1 | code verification |
| NC1 | positive control of RF: EB, EF0, EF1, EBM, U1 and U2 parse and build with no diagnostic | 6 of 6 | the acceptance (the elastic kind takes the key); ADR 0864 NC1 | 6 | 1 | code verification |
| NC2 | negative control of FB1: EB from the file against the library model without the block property | relative difference `> 1e-6` | ADR 1010 arithmetic 4 | of order 0.1 | large | code verification |
| NC3 | negative control of C1: the U1 field against the closed form with `nu = 0` | error `> 1e-2` | ADR 1010 arithmetic 3 | 0.15 | 15 | code verification |
| G1 | (a5): FNV-1a of `serde_json::to_string(&schema().to_json_schema())` equals the first S0 digest that `s0_schemas_unchanged` printed in R0 at a270ea54 | equal | rule 3; ADR 1010 finding 2 (an empty diff) | equal | 1 | unchanged default output |
| DOC1 | `docs/solid-case-file.md` names `ADR 1066` and its materials row lists `formulation` for the elastic kind; `cargo test -p rcfd-cli --release --test docs_site` passes | named; passes | the brief (the materials section of the page); rule 7 | as stated | 1 | code verification |
| B0 | (a4), (a6): at the code head, `d1_case_files_without_the_keys` of `f616_superelement_case_default_bits`, `b0_case_files_without_the_table` and `s0_schemas_unchanged` of `solid_case_nonlinear_default_bits_f973` and `b0_case_files_without_the_key` of `solid_case_hyperelastic_default_bits_f621`: the same result and the same printed digests as in R0 | equal | rule 3; tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| B1 | existing tests at the code head, `cargo test -p rcfd-api --release` with `--lib`, `--test baseline_hashes`, `--test sb_solid_case`, `--test si_solid_case_dynamic`, `--test solid_case_hyperelastic_f621`, `--test solid_case_nonlinear_f973`, `--test solid_case_fan_blade_f593`, `--test solid_case_reduction_keys_f889`, `--test feature_registry_f1112`, `--test feature_registry_f1113` | all pass, except `rf_refusals` of `solid_case_hyperelastic_f621`, which fails on RF 17 alone (the row the maintainer's answer removes); a test that fails at the code head for another reason is run at a270ea54 on a `git archive` copy and named with both results | rule 2; rule 3; rule 7; the maintainer's answer of 2026-12-05 | as stated | 1 | unchanged default output |
| B2 | on a `git archive` copy of the code head with the RF 17 row (its tuple, lines 464 to 469 at a270ea54) removed from `rf_refusals`, and nothing else: `cargo test -p rcfd-api --release --test solid_case_hyperelastic_f621 rf_refusals` | passes, 25 of 25 | the maintainer's answer of 2026-12-05, option (a) | passes | 1 | code verification |
| D1 | `git diff --name-only a270ea54 <code head>` | exactly `crates/rcfd-api/src/solid_case.rs`, `crates/rcfd-api/tests/solid_case_elastic_bbar_f1010.rs`, `crates/rcfd-api/tests/solid_case_elastic_bbar_f1010.mutation.patch`, `docs/solid-case-file.md` | the brief (files owned); rule 2; rule 3 | as stated | 1 | unchanged default output |
| D2 | `git diff a270ea54 <code head> -- crates/rcfd-api/src/solid_case.rs`: the changed lines that are not comments are the two edits of the design | at most 4 lines changed outside comments, all in the elastic key list of `semantic_errors` and the condition of `formulations` | the brief (keep the edits to the materials schema and the elastic dispatch) | 2 | 2 | code verification |
| D3 | `git diff --name-only a270ea54 <code head> -- crates/*/tests apps docs/roadmap.json docs/adr/index.md docs/process/ledger.tsv`: no existing test, golden, roadmap, index or ledger file | only the two new test files | rule 2; rule 3; rule 9 | as stated | 1 | unchanged default output |
| P1 | every `crates/rcfd-api/tests/*.mutation.patch` that applies at a270ea54 (`git apply --check` on a `git archive` copy) applies at the code head, and the new patch applies at the code head | all | rule 16 (the push script applies them) | all | 1 | code verification |
| P2 | `python scripts/roadmap_proposals.py check --start 1154 docs/roadmap/proposals/1066-F-1010.json` | passes | rule 9; the lead's brief for this work | passes | 1 | code verification |
| PR | `python scripts/process_report.py --check` at the end | no failure but a generated file that is not current | rule 7 | as stated | 1 | code verification |
| FM1 | `python scripts/fmt_check.py rcfd-api` (cargo fmt fails on Windows with os error 206) and `cargo clippy -p rcfd-api --all-targets -- -D warnings` before each commit | clean | rule 7 | clean | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case.

The refusals of RF. The base is EB with one change each:

| # | Change | Path | Line marker | Message fragment |
|---|---|---|---|---|
| 1 | `element = "tet10"`, `divisions = [10, 2, 2]` | `materials.steel.formulation` | `formulation =` | `bbar is a Hex8 formulation` |
| 2 | `element = "tet4"`, `divisions = [10, 2, 2]` | `materials.steel.formulation` | `formulation =` | `bbar is a Hex8 formulation` |
| 3 | `formulation = "fbar"` | `materials.steel.formulation` | `formulation =` | none |
| 4 | added `[properties.all]` with `element_set = "all"`, `formulation = "incompatible"` | `properties.all` | `[properties.all]` | `already has a property` |
| 5 | added `[nonlinear]` with `steps = 1`, `formulation = "incompatible"` | `nonlinear.formulation` | `formulation = "incompatible"` | `sets formulation = bbar` |
| 6 | `formulation = 1` (not a string) | `materials.steel.formulation` | `formulation =` | none |

### Mutations

Each mutation is made on its own `git archive` copy of the code head under the scratch folder (`mu/<id>/src`), by a
scripted text replacement in `crates/rcfd-api/src/solid_case.rs`; a guard then requires the mutated text to be present in
the copy (and the original text absent) or the script stops without running. It is compiled first (`cargo test --release
-p rcfd-api --test solid_case_elastic_bbar_f1010 --no-run`, which must succeed; a mutant that does not compile is recorded
as not run), then its named catcher is run once, from its own fresh target folder (`mu/<id>/target`, empty before the
build, deleted after the run). Caught means the named catcher fails and prints the named row as missed.

| Id | Mutation (in `solid_case.rs`) | Named catcher (test, row) |
|---|---|---|
| MU1 (committed, rule 16) | `formulations` skips the elastic kind again (its guard on the hyperelastic kind restored) while the reader accepts the key | `fb_file_against_library`, FB1 |
| MU2 | the reader's refusal of `formulation` with the elastic kind kept (`"formulation"` back in the list) | `rf_refusals`, NC1 |
| MU3 | the dispatch sets `BlockProperty::solid(SolidFormulation::Full)` for the elastic kind | `fb_file_against_library`, FB1 |
| MU4 | the Hex8 test of `formulations` removed (the library's own refusal still reports at the key, with its own message) | `rf_refusals`, RF 1 |
| MU5 | every elastic material on a Hex8 block takes `bbar`, the key or not | `fb_file_against_library`, FB3 |
| MU6 | the hyperelastic kind no longer dispatched (the condition takes the elastic kind only) | `fb_file_against_library`, FB4 |

The committed patch is `crates/rcfd-api/tests/solid_case_elastic_bbar_f1010.mutation.patch`, made with `git diff` from
MU1, first line `# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test
solid_case_elastic_bbar_f1010 fb_file_against_library`.

## Decision rule

- **done** for F-1010: every row of the checks table is met in its registered run (B1 with its one registered exception,
  RF 17), and each of MU1 to MU6 is caught by its named catcher, with no amendment of ADR 1066.
- **partial**: otherwise; each miss recorded by rule 2 as a `*_known_miss` record with its limit intact, a mutation not
  caught recorded as not caught, an amendment named.
- **todo**: the code could not be written.

If an existing test other than `rf_refusals` (on RF 17) fails at the code head and passes at a270ea54, the work stops after
its run, records it and reports (rule 2); no existing test is edited on the branch.

## What is not covered

- The edit of RF 17 itself: the lead's, at the merge (the maintainer's answer); B2 measures it on a scratch copy only.
- The schema's description of `formulation` (ADR 1010 question 2, taken as (a)): unchanged.
- The refusal of `bbar` on an element set that holds part of a block: F-621's code, kept, not checked (no mesh of the
  tests has an element set smaller than a block).
- The reduction, the host case and the dynamic paths with a B-bar elastic block: the same assembly, not run here.
- The nonlinear driver with an elastic material (F-973's scope). No CLI subcommand, MCP tool or Studio control.

## Addendum 1: results (2026-12-05)

Commits: the registration 58c9ddfd (this file alone), the code head 43c06f6f (`solid_case.rs`, the new test file and its
patch, `docs/solid-case-file.md`), then this addendum with the proposal file. R0 at a270ea54 (the tree of 58c9ddfd holds no
code change from it): all three default-bits files passed, S0 `[0x979a761322874b6d, 0xa2522fa6b9efe42a]`, S1 of F-616
`0x6815dd29bda83d62`, B0 digests 27 of 27 and 30 of 30 equal. The registered run was made once, at 43c06f6f; all four
tests passed.

| # | Limit | Measured | Met |
|---|---|---|---|
| FB1 | `<= 1e-12`; bits recorded | 0.000; 0 of 567 components differ | met |
| FB2 | `<= 1e-12`; bits recorded | eigenvalues 0.000, modes 0.000; 0 of 4 and 0 of 2268 differ; frequencies 23.300, 23.300, 145.03, 145.03 Hz | met |
| FB3 | 0 components with different bits, each | EF0 0 of 567; EF1 0 of 567 | met |
| FB4 | `<= 1e-12`; bits recorded | 0.000; 0 of 567 differ | met |
| C1 | `<= 1e-10` | 4.384e-15 | met |
| C2 | `<= 1e-10` | 2.084e-14 | met |
| RF | 6 of 6 | 6 of 6 (each at its path and line, with its fragment) | met |
| NC1 | 6 of 6 | 6 of 6 | met |
| NC2 | `> 1e-6` | 6.378e-1 (555 of 567 components differ) | met |
| NC3 | `> 1e-2` | 1.500e-1 | met |
| G1 | equal to R0's S0 | `0x979a761322874b6d`, equal | met |
| DOC1 | named; docs_site passes | `ADR 1066` named, `formulation` in the materials row before `kind`; docs_site 2 of 2 passed at 43c06f6f | met |
| B0 | same results and digests as R0 | all passed; every printed S0, S1 and B0 line identical to R0 (a `diff` of the sorted lines is empty) | met |
| B1 | all pass but `rf_refusals` on RF 17 alone | `--lib` 160 passed (4 ignored); `baseline_hashes` 3 passed; `sb_solid_case` 8; `si_solid_case_dynamic` 9; `solid_case_nonlinear_f973` 4; `solid_case_fan_blade_f593` 4; `solid_case_reduction_keys_f889` 12; `feature_registry_f1112` 6; `feature_registry_f1113` 7; `solid_case_hyperelastic_f621` 3 passed, `rf_refusals` failed with RF 17 its only missed row (25 of 26; its NC1 6 of 6) | met |
| B2 | passes, 25 of 25 | passed, 25 of 25 (NC1 6 of 6) on the copy of 43c06f6f with lines 464 to 469 removed (6 deletions, nothing else) | met |
| D1 | exactly the four files | the four files and `docs/adr/1066-f1010-registration-elastic-bbar-key-without-rf-17.md` | missed as worded |
| D2 | at most 4 lines outside comments, in the two places | 2 (the key list and the condition of `formulations`) | met |
| D3 | only the two new test files | the two new test files (added); see the deviation | met |
| P1 | all | 60 patches apply at a270ea54, the same 60 and the new one (61) at 43c06f6f | met |
| P2 | passes | `roadmap_proposals.py check --start 1154` on the proposal: "F-1010: todo -> partial; gap set; note + 403 characters", exit 0 | met |
| PR | only a generated file not current | one failure: `docs/adr/index.md` not current (the lead's file, rule 9); docs_site 2 of 2 passed with this addendum | met |
| FM1 | clean | `fmt_check.py rcfd-api` clean and clippy `-D warnings` clean before each commit (step 0, the registration, the code head, this addendum) | met |

**D1, the one miss.** The registered base a270ea54 lies before the registration commit, so `git diff --name-only a270ea54
43c06f6f` also lists ADR 1066 itself; the limit, as written, names only the four files of the code. No other file is in the
diff (no code, test, golden or roadmap file beyond the four). It is recorded as missed as worded, by rule 2, with this
cause: a defect of the check's wording, not of the work. It is not re-run or re-worded here.

Mutations (each on its own `git archive` copy of 43c06f6f, the guard met, compiled first, its named catcher run once from
its own fresh target folder, which was deleted after the run):

| Id | Named catcher | Result | Rows it missed |
|---|---|---|---|
| MU1 (committed) | `fb_file_against_library`, FB1 | caught | FB1 3.895e-1, NC2, FB2 (eigenvalues 9.611e-2, modes 1.413) |
| MU2 | `rf_refusals`, NC1 | caught | NC1 1 of 6; RF 1, 2, 4 (3 of 6) |
| MU3 | `fb_file_against_library`, FB1 | caught | FB1 3.895e-1, NC2, FB2 |
| MU4 | `rf_refusals`, RF 1 | caught | RF 1, RF 2 (4 of 6) |
| MU5 | `fb_file_against_library`, FB3 | caught | FB3 EF0 and EF1 (555 of 567 differ) |
| MU6 | `fb_file_against_library`, FB4 | caught | FB4 3.189e-1 |

Deviations: clippy was run as `cargo clippy --release -p rcfd-api --all-targets -- -D warnings` (the release profile, to
share the target folder). D3's command as written, with the pathspec `crates/*/tests`, printed nothing (git matches such a
pathspec against whole paths, not as a folder prefix); it was then run with `':(glob)crates/*/tests/**'`, which lists the
two added files and nothing else. B1's only failure is the registered one, so no test was run at a270ea54 for it. The
module comment line and the doc comment of `formulations` were rewritten by one clause each, as the design says.

Not run: the reduction, host-case and dynamic paths with a B-bar elastic block, and the partial-block refusal (as
registered, "What is not covered"). No golden changed: the schema digest is the merge commit's (G1), so there is no
additive golden edit to bring.

Size (actual): partial; 0; 7 (six mutation builds and B2, each from an empty target folder); 0; about 200000.

**Decision by the registered rule: partial.** Every check but D1 is met and every mutation is caught by its named
catcher, with no amendment; D1 missed as worded (its extra file is this registration). The rule says done only if every
check is met, so the proposal is partial. Whether D1 is met in substance is the lead's or the maintainer's call; the code
needs no change for it.

### Open questions for the maintainer

1. **D1's wording.** Options: (a) rule D1 met in substance (the extra file is the registration ADR, which the design lists
   among its files) and record F-1010 done at the merge, with the RF 17 row removed as answered on 2026-12-05; (b) keep
   F-1010 partial and register a follow-up under F-1010 (rule 13) whose only check is D1 with the base at 58c9ddfd;
   (c) keep partial with no follow-up. Recommendation: (a): the check's purpose (no file outside the owned list) holds,
   and (b) would re-run a file list that cannot change.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1066, 2026-12-05, partial: the elastic material takes formulation = "bbar" (file against library bit-identical, static and modal; defaults bit-identical; 6 refusals with key and line; 6 of 6 mutations caught), with every check met but D1, missed only as worded (its file list left out the registration ADR itself); RF 17 of the F-621 test fails as registered until the lead removes it at the merge.

> Gap: Missing: a ruling that check D1 of ADR 1066 is met in substance (git diff a270ea54..43c06f6f lists the four owned files and ADR 1066 itself, which the limit did not name), or a registration of D1 with the base after the registration commit; and the removal of row RF 17 of rf_refusals in solid_case_hyperelastic_f621.rs at the merge, as the maintainer answered on 2026-12-05.

No follow-up items are proposed.
