# ADR 1010: F-1010 registration: the elastic material of the solid case file takes formulation = "bbar"

Status: **REGISTERED 2026-12-05, written before any code of F-1010 and before any run of its checks.** Before this text no
library or test code of F-1010 was written and nothing was compiled or run: the files under "What was read" were read and
the arithmetic below was done by hand. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1010-elastic-bbar-key.md` ([the brief](briefs/f1010-elastic-bbar-key.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1010-elastic-bbar-key`, at the
brief's commit 6a36a373 (`6a36a3733444056fb643ff2239f2c3d6d6963859`), the fixed base of every comparison below. Scratch
folder `E:/projects/cfd/w49i-work/f1010-elastic-bbar-key-scratch`, with its own `CARGO_TARGET_DIR` (`target`) and
`CARGO_BUILD_JOBS=8`. Roadmap item F-1010 (deps F-621, F-973), entered on question 2 of
[ADR 0864](0864-f621-registration-case-file-key-for-hyperelastic-materials.md).

Size (agent): done; 0; 0; 2; 200000

## The item

The acceptance of F-1010 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. [materials.<name>] with kind elastic takes formulation = "bbar" (default full), refused with key and line where the block cannot take it; a file-versus-library bit test (limit 1e-12, expected identical); a case without the key bit-identical; the schema's diff additive only, re-recorded by the lead; every default unchanged.

Clauses: **(a0)** every limit registered here; **(a1)** `[materials.<name>]` with the elastic kind takes `formulation =
"bbar"`, default `full`; **(a2)** refused with the key and the line where the block cannot take it; **(a3)** a
file-versus-library bit test, limit 1e-12, expected identical; **(a4)** a case without the key bit-identical; **(a5)** the
schema's diff additive only, re-recorded by the lead; **(a6)** every default unchanged. The brief adds: the defaults' bits
(`baseline_hashes` and any golden the work could touch), negative controls and mutations with one committed as a patch.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. The entries of F-1010, F-973 and F-621 of
`docs/roadmap.json` (by a script). ADR 0864 in full (the keys of F-621, its refusal table, its checks, amendment 1 on the
modal set-up, its open question 2 and the lead's answer that made this item). ADR 0973 lines 1 to 30: it is F-570's
registration, not F-973's; F-973's records are ADR 0867 and ADR 0870, of which the roadmap note was read (by the script)
and nothing else. [ADR 0493](0493-f390-registration-hex8-b-bar-and-incompatible-modes.md) lines 85 to 130 (its sources and
arithmetic 1, the B-bar Hex8 derived) and 231 to 237 (D4, the paths that take it). `crates/rcfd-api/src/solid_case.rs`
lines 1 to 60, 180 to 345 (`schema`, the material table), 705 to 800 (`diag`, `line_of`, `parse_toml_in`), 871 to 1010
(`semantic_errors`, the material branch), 1135 to 1200 (`formulations`), 1335 to 1480 (`build`, the material loop), 2955
to 3030 (`nonlinear_errors`, the conflict of `formulation = "incompatible"` with a B-bar material, which looks at the
`formulation` key of every material whatever its kind), 3240 to 3260 and 3320 to 3345 (the tables of ADR 0866, the
property table), 3440 to 3452, 3605 to 3710 (`ext`, `properties`: a block that already has a property is refused at
`properties.<name>`), 2420 to 2445 (`split_intermediate`) and 3900 to 3925. `crates/rcfd-fem/src/hex8x.rs` lines 1 to 80
(the module comment: the linear paths take `BBar` since ADR 0525, the nonlinear driver takes it as the F-bar element),
`crates/rcfd-fem/src/mesh.rs` lines 240 to 275 (`SolidFormulation`) and 635 to 675 (`set_block_property`: a formulation
other than `Full` is refused on a block that is not Hex8), `crates/rcfd-fem/src/nonlinear_md.rs` lines 1 to 20
(`block_property()` is `BlockProperty::solid(SolidFormulation::BBar)`). Tests: `solid_case_hyperelastic_f621.rs` lines 1 to
215 (helpers, texts, the library side) and 395 to 525 (`rf_refusals`), its mutation patch's first three lines;
`solid_case_nonlinear_f973.rs` lines 600 to 700 (its refusals with `formulation = "bbar"`, all on the hyperelastic
material); `solid_case_nonlinear_default_bits_f973.rs` lines 140 to 167 (S0) and the list of its tests;
`f616_superelement_case_default_bits.rs` the list of its tests and constants; `feature_registry_f1112.rs` lines 1 to 20
and 90 to 120; `si_solid_case_dynamic.rs` lines 740 to 760 (a `[properties.all]` on a static case). The registry
`crates/rcfd-api/rules/feature_registry.json` (by a script: the two conditions that name `formulation`, `nl_bbar` and
`hy_bbar`, test only `@.formulation = "bbar"` and not the kind). `docs/solid-case-file.md` lines 20 to 45, 95 to 140, 360
to 410. `docs/process/tolerances.md` (the table). A grep of `crates`, `apps` and `docs` for the message "applies to kind =
hyperelastic" (only `solid_case.rs`).

### Finding 1: an existing test checks the refusal this item lifts

Row RF 17 of `rf_refusals` in `crates/rcfd-api/tests/solid_case_hyperelastic_f621.rs` (ADR 0864) gives the elastic
material of a Hex8 cantilever `formulation = "bbar"` and requires the refusal "applies to kind = hyperelastic" at
`materials.rubber.formulation`. Clause (a1) asks the reader to accept exactly that text. So **the code of this item makes
`rf_refusals` fail on RF 17 alone** (25 of 26 rows met, then its final assertion), whatever the design: no reading of the
acceptance keeps both. Rule 2 does not let this work edit an existing test, and the lead's note for this work says to stop
after the registration and report with options. The registration is written in full so that the work can go on unchanged
once the maintainer has answered (open question 1); until then no code of F-1010 is written.

### Finding 2: the schema need not change

The key `formulation` is already in the material table of `schema()` (ADR 0864 D1), `enum ["full", "bbar"]`, default
`full`, with no condition on the kind: the schema accepts it with the elastic kind today, and the refusal is the reader's
(`semantic_errors`). Its description reads "kind = hyperelastic: the formulation of the Hex8 blocks of the element set
(bbar: mean dilatation)". Lifting the refusal needs no schema entry. A new description would be a changed entry, outside
the additive class of rule 3, so it is not made here (open question 2). The schema's diff is then empty: additive only by
(a5), with nothing to re-record. No schema digest test moves: F-973's `s0_schemas_unchanged`, F-616's
`s1_schema_without_the_keys`, F-889's `s1_schema_without_the_new_keys`, F-593's and F-621's `g_schema_and_page` keep their
results (check G1 and the B1 rows).

### Finding 3: what a B-bar elastic block meets in the file

By the library as it is (`hex8x.rs` module comment; ADR 0493 D4 and ADR 0525): the static solve, the modal analysis, the
reduction and the host case, the cyclic, harmonic and transient paths and every recovery take a `BBar` Hex8 block with an
isotropic elastic material; the B-bar block property is the same value `nonlinear_md::block_property()` that F-621 sets.
The existing conflicts stay as they are and do not look at the kind: `[nonlinear] formulation = "incompatible"` with a
material that sets `bbar` is refused at `nonlinear.formulation` (`nonlinear_errors`, registry condition `nl_bbar`); a
`[properties.<name>]` on a block the material already set is refused at `properties.<name>` ("block N already has a
property"). The nonlinear driver with an elastic material is F-973's question, not this item's.

## Arithmetic before this registration (by hand)

1. Moduli of the near-incompressible bit model: `E = 3.0e6 Pa`, `nu = 0.4999`: `G = E / (2 (1 + nu)) = 3.0e6 / 2.9998 =
   1.00007e6`, `K = E / (3 (1 - 2 nu)) = 3.0e6 / 6.0e-4 = 5.0e9`, `K / G = 5.0e3`: a strongly locking ratio for the full Hex8.
2. Uniaxial box (the set-up of `uniaxial` in the F-621 test): `[0, 2] x [0, 1] x [0, 1]`, traction `sigma = 1e4 Pa` along
   `x` on `xmax`, `u_x = 0` on `xmin`, `u_y = u_z = 0` at `(0, 0, 0)`, `u_z = 0` at `(0, 1, 0)`. Exact field `u = eps (x,
   -nu y, -nu z)` with `eps = sigma / E`; it is a uniform strain, which the B-bar Hex8 reproduces (ADR 0493 arithmetic 1,
   the patch test: for a linear field `Bbar_q u = B_q u`). C1: `E = 2.0e11`, `nu = 0.3`: `eps = 5.0e-8`, `eps L = 1.0e-7 m`.
   C2: `E = 2.0e11`, `nu = 0.49`: `K / G = 2 (1 + nu) / (3 (1 - 2 nu)) = 2.98 / 0.06 = 49.7`.
3. NC3: the C1 field against the closed form with `nu = 0`: the `y` component at `y = 1` differs by `eps nu 1 = 0.3 eps`,
   over `eps L = 2 eps`: `0.15`.
4. NC2: full integration against B-bar on the arithmetic 1 model in bending: the full Hex8 locks at `K / G = 5e3`; ADR
   0493's Lame cylinder at `nu = 0.4999` had the full element at 0.225 of the closed form against B-bar within 1.7e-3 (its
   addendum, a different problem). No number is taken from it here; the control only requires a difference far above
   rounding.

## Design

### D1. The key

`[materials.<name>]` with `kind = "elastic"` (given or by default) takes `formulation = "full"` (the default, nothing set)
or `"bbar"`. With `bbar`, the reader sets `rcfd_fem::nonlinear_md::block_property()` (`BlockProperty::solid(
SolidFormulation::BBar)`, the B-bar Hex8 of ADR 0493 arithmetic 1 on the linear paths) on every block of the mesh that holds
an element of the material's element set, before the model is made: the same function `formulations` that F-621 uses for
the hyperelastic kind, with its guard on the kind removed. The element is the library's; no new algorithm, no `rcfd-fem`
line.

Two edits of `crates/rcfd-api/src/solid_case.rs`, nothing else in it besides comments:

- `semantic_errors`: `formulation` leaves the list of keys refused with the elastic kind ("applies to kind =
  hyperelastic"); `energy`, `mu`, `kappa`, `c10`, `c01` stay in it.
- `formulations`: the condition becomes `formulation != "bbar"` alone (any kind). A material without the key reads the
  schema's default `full` and is skipped, as every elastic material is skipped today.

Refusals, each a diagnostic with the dotted key and its line, all from code that exists and is kept: `bbar` on an element
set with an element that is not a Hex8 (Tet4, Tet10, the fan blade's Tet10, a mesh upgraded to Hex20) at
`materials.<name>.formulation`, "bbar is a Hex8 formulation: element set '...' holds ... elements (block N)"; on an element
set that holds part of a block, at the same key; a value other than `full` or `bbar`, by the schema at the same key; the
two conflicts of finding 3 at `nonlinear.formulation` and `properties.<name>`.

Readings, taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation); none changes a default
result, a golden or a hash table:

- The schema's description of `formulation` is left as it is (finding 2); the page says that the key applies to both
  kinds. A new description is open question 2.
- No new report key and no `.vtu` array: a B-bar elastic case writes the report and the `.vtu` of its analysis as before.

### D2. Files

`crates/rcfd-api/src/solid_case.rs` (the two edits of D1 and the module comment's F-621 paragraph extended by one
sentence); the new test file `crates/rcfd-api/tests/solid_case_elastic_bbar_f1010.rs` with its patch
`solid_case_elastic_bbar_f1010.mutation.patch`; the materials row and the materials section of `docs/solid-case-file.md`;
this ADR; `docs/roadmap/proposals/1010-F-1010.json`. No `rcfd-fem` file, no flow-solver file, no Studio file, no golden, no
CLI help, no MCP tool list, no file of rcfd-mcp, rcfd-workspace or rcfd-io. The edit of RF 17 of
`solid_case_hyperelastic_f621.rs` is not made on the branch (finding 1, open question 1).

### D3. The models of the checks

The texts are built in the test file and parsed in memory (`SolidCase::parse_toml_in`), as in the F-621 test; the material
table is `[materials.steel]`.

- **EB** (elastic, B-bar, near incompressible): `[mesh] element = "hex8"`, `lengths = [2.0, 0.1, 0.1]`, `divisions = [20, 2,
  2]`; `youngs_modulus = 3.0e6`, `poisson_ratio = 0.4999`, `density = 1100.0`, `formulation = "bbar"`; the support of
  `cantilever_hex8.toml` and the tip traction `[0.0, 0.0, -1.0e3]` on `xmax` (the text `SUPPORT` of the F-621 test); direct
  solver. Library: `hex_box([0; 3], [2.0, 0.1, 0.1], [20, 2, 2])`, `set_block_property(0,
  BlockProperty::solid(SolidFormulation::BBar))`, the same node sets, `Material::isotropic_elastic(3.0e6, 0.4999, 1100.0,
  0.0)` on `all`, the same constraints and load, `solve_static_report` with `StaticOptions::with_solver(Direct)`.
- **EF0** and **EF1**: EB without the key, and EB with `formulation = "full"`; library: EB's model without the block
  property.
- **EBM** (modal): `youngs_modulus = 2.0e11`, `poisson_ratio = 0.3`, `density = 7850.0`, `formulation = "bbar"` on the EB
  mesh, `[constraints.clamp]` all three components on `xmin`, `[analysis] type = "modal"`, `modes = 4`, `residual_test =
  "backward"`; library `modal_analysis` with `ModalOptions::new(4).tolerance(1e-10).residual_test(Backward)`. The
  compressible material and the backward test follow amendment 1 of ADR 0864 (a relative residual floor above 1e-10 on a
  near-incompressible slender beam).
- **NH-B**: F-621's neo-Hookean B-bar static model (ADR 0864 D4, `kappa = 1.0e9`), to show that the hyperelastic dispatch
  is unchanged by the edit of `formulations`.
- **U1**, **U2** (arithmetic 2): the uniaxial box of the F-621 test, `element = "hex8"`, `divisions = [4, 2, 2]`, with
  `youngs_modulus = 2.0e11`, `formulation = "bbar"` and `poisson_ratio = 0.3` (U1) or `0.49` (U2). Error: the largest over
  all nodes and components of `abs(u - u_exact)` over `eps L`.

## Checks

A record run R0 comes first, after this registration and before any code: at the base 6a36a373, `cargo test -p rcfd-api
--release --test solid_case_nonlinear_default_bits_f973 -- --nocapture` and `cargo test -p rcfd-api --release --test
f616_superelement_case_default_bits -- --nocapture`, their printed digests and results kept as `r0.log` in the scratch
folder. The registered run is `cargo test -p rcfd-api --release --test solid_case_elastic_bbar_f1010 -- --test-threads=1
--nocapture`, once, with its four tests `fb_file_against_library` (FB1 to FB4, NC2), `c_uniaxial` (C1, C2, NC3),
`rf_refusals` (RF, NC1) and `g_schema_and_page` (G1, DOC1). Each test prints every row with its number and fails at its end
if a row missed.

| # | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| FB1 | (a1), (a3): EB static from the file against the library, largest displacement difference over the largest magnitude; and the count of components whose bits differ | `<= 1e-12`; count recorded (expected 0) | the acceptance (limit 1e-12, expected identical); tolerance table, "Same discrete problem by two routes" | 0 | unbounded (estimate 0) | code verification |
| FB2 | (a3): EBM modal, the four eigenvalues and the modes from the file against the library, largest relative difference; bits | `<= 1e-12`; count recorded | as FB1 | 0 | unbounded | code verification |
| FB3 | (a1) the default `full`, (a4): EF0 and EF1 from the file, each against the library model without a block property | 0 components with different bits, each | the acceptance (default full; a case without the key bit-identical); tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| FB4 | (a6): NH-B from the file against the library (F-621's dispatch kept) | `<= 1e-12`; bits recorded | as FB1; ADR 0864 FB1 | 0 | unbounded | code verification |
| C1 | (a1): U1 against `u = eps (x, -nu y, -nu z)` | `<= 1e-10` of `eps L` | F-386's acceptance (the uniaxial closed form from a file within 1e-10); tolerance table, "Agreement with a closed form" (exact for the discrete problem) | 1e-14 | 1e4 | code verification |
| C2 | (a1): U2 as C1 | `<= 1e-10` | as C1 | 1e-13 | 1e3 | code verification |
| RF | (a2): the 6 refusals of the table below: each text gives `Err` from `SolidCase::parse_toml_in` or from `build`, with a diagnostic whose path is the registered key, whose line is the registered line (the first line that starts with the marker after leading spaces) and, where the table names one, whose message contains the fragment | 6 of 6 | the acceptance (refused with key and line); F-386's acceptance | 6 | 1 | code verification |
| NC1 | positive control of RF: EB, EF0, EF1, EBM, U1 and U2 parse and build with no diagnostic | 6 of 6 | tolerance table, negative controls (a refusal test is not vacuous) | 6 | 1 | code verification |
| NC2 | negative control of FB1: EB from the file against the library model without the block property reports a difference | relative difference `> 1e-6` | arithmetic 4 | of order 0.1 | large | code verification |
| NC3 | negative control of C1: the U1 field against the closed form with `nu = 0` misses | error `> 1e-2` | arithmetic 3 | 0.15 | 15 | code verification |
| G1 | (a5): FNV-1a of `serde_json::to_string(&schema().to_json_schema())` equals the first S0 digest that `s0_schemas_unchanged` printed in R0 at the base | equal | rule 3; finding 2 (an empty diff) | equal | 1 | unchanged default output |
| DOC1 | `docs/solid-case-file.md` names `ADR 1010` and its materials row lists `formulation` among the keys of the elastic kind; `cargo test -p rcfd-cli --release --test docs_site` | named; passes | the brief (the materials section of the page) | as stated | 1 | code verification |
| B0 | (a4), (a6): `d1_case_files_without_the_keys` of `f616_superelement_case_default_bits` and `b0_case_files_without_the_table` and `s0_schemas_unchanged` of `solid_case_nonlinear_default_bits_f973` at the head: the same result and the same printed digests as in R0 at the base | equal | rule 3; tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| B1 | existing tests at the head, `cargo test -p rcfd-api --release` with `--lib`, `--test baseline_hashes`, `--test sb_solid_case`, `--test si_solid_case_dynamic`, `--test solid_case_hyperelastic_f621`, `--test solid_case_nonlinear_f973`, `--test solid_case_fan_blade_f593`, `--test solid_case_reduction_keys_f889`, `--test feature_registry_f1112`, `--test feature_registry_f1113` | all pass, except `rf_refusals` of `solid_case_hyperelastic_f621`, which fails on RF 17 alone (finding 1); a test that already fails at the base is named with its result there | rule 3; rule 7 | as stated | 1 | unchanged default output |
| P1 | every committed `crates/rcfd-api/tests/*.mutation.patch` applies at the head (`git apply --check`) | all | rule 16 (the push script applies them) | all | 1 | code verification |
| FM1 | `cargo fmt -p rcfd-api --check` (or `rustfmt --check` of the files touched, if it cannot start: os error 206); `cargo clippy -p rcfd-api --all-targets -- -D warnings` | clean | rule 7 | clean | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case.

The refusals of RF. The base is EB (`[materials.steel]`) with one change each:

| # | Change | Path | Line marker | Message fragment |
|---|---|---|---|---|
| 1 | `element = "tet10"`, `divisions = [10, 2, 2]` | `materials.steel.formulation` | `formulation =` | `bbar is a Hex8 formulation` |
| 2 | `element = "tet4"`, `divisions = [10, 2, 2]` | `materials.steel.formulation` | `formulation =` | `bbar is a Hex8 formulation` |
| 3 | `formulation = "fbar"` | `materials.steel.formulation` | `formulation =` | none |
| 4 | added `[properties.all]` with `element_set = "all"`, `formulation = "incompatible"` | `properties.all` | `[properties.all]` | `already has a property` |
| 5 | added `[nonlinear]` with `steps = 1`, `formulation = "incompatible"` | `nonlinear.formulation` | `formulation = "incompatible"` | `sets formulation = bbar` |
| 6 | `formulation = 1` (not a string) | `materials.steel.formulation` | `formulation =` | none |

### Negative controls and planned mutations

Controls: NC1 (valid cases are accepted), NC2 (the bit comparison sees a change of formulation), NC3 (the closed form sees
a misread ratio). Mutations, each on a scratch copy of the tree (`git archive` of the branch head) with its own target
directory, the new test file run once for each, and for MU5 also the B0 tests. Reach and catcher, from the code above:

| Id | Mutation (in `solid_case.rs`) | Reach | Must be caught by |
|---|---|---|---|
| MU1 (committed, rule 16) | `formulations` skips the elastic kind again (the guard `kind != "hyperelastic"` restored) while the reader accepts the key. Patch `crates/rcfd-api/tests/solid_case_elastic_bbar_f1010.mutation.patch`, first line `# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test solid_case_elastic_bbar_f1010 fb_file_against_library` | every elastic `bbar` case runs full | FB1, FB2, NC2 |
| MU2 | the reader's refusal of `formulation` with the elastic kind kept | every elastic case with the key is refused | NC1; FB1, FB2 (the file run fails) |
| MU3 | the elastic dispatch sets `BlockProperty::solid(SolidFormulation::Full)` | as MU1 | FB1, FB2, NC2 |
| MU4 | the Hex8 test of `formulations` removed (the library's own refusal of `set_block_property` still reports at the key, with its own message) | RF 1, 2 | RF 1, 2 (fragment) |
| MU5 | every elastic material on a Hex8 block takes `bbar`, the key or not | every elastic Hex8 case | FB3; B0 |
| MU6 | the hyperelastic kind no longer dispatched (the guard becomes `kind == "elastic"`) | every hyperelastic `bbar` case | FB4 |

## Decision rule

- **done** for F-1010: every row of the checks table holds in its registered run with no amendment (FB1 to FB4, C1, C2,
  RF, NC1 to NC3, G1, DOC1, B0, P1, FM1, and B1 as registered), the defaults are bit-identical (B0, `baseline_hashes` in B1)
  and each of MU1 to MU6 is caught by a registered check; and the maintainer's word on open question 1 lets the lead bring
  the edit of RF 17 at the merge.
- **partial**: otherwise, each miss recorded by rule 2 as a `*_known_miss` record with its limit, or a mutation not caught.
- **todo**: the code could not be written (the state of this work if question 1 is not answered).

## What is not covered

- The edit of RF 17 of the F-621 test (finding 1): not made on the branch; open question 1.
- The schema's description of `formulation` (finding 2): open question 2.
- The refusal of `bbar` on an element set that holds part of a block: built (F-621's code) but not checked, as in ADR 0864:
  no mesh of the tests has an element set smaller than a block.
- The reduction, the host case and the dynamic paths with a B-bar elastic block: they take it by the same assembly (finding
  3) and are not run here. A temperature load: the file has no key for one.
- The nonlinear driver with an elastic material (F-973's scope).
- No CLI subcommand, no MCP tool, no Studio control.

## Open questions for the maintainer

1. **The existing test that checks the lifted refusal (finding 1).** Row RF 17 of `rf_refusals` in
   `crates/rcfd-api/tests/solid_case_hyperelastic_f621.rs` requires the refusal of `formulation = "bbar"` with the elastic
   kind, which this item's acceptance removes. Options: (a) the lead brings, at the merge, a one-row edit of that test:
   RF 17 is removed and the count `26 of 26` becomes `25 of 25`, its ADR 0864 header line kept, the edit and its reason in
   the ledger; this branch leaves the test unedited and registers its failure on RF 17 alone (B1); (b) RF 17 is turned into
   the opposite check (the elastic `bbar` accepted) in the same edit; (c) F-1010 is not done and the refusal stays.
   Recommendation: (a). The acceptance asks for exactly the behaviour RF 17 refuses; the elastic acceptance is checked by
   this item's own tests (NC1, FB1), so (b) would duplicate it inside a record of another item; and (a) is the smallest
   edit of an existing test. Rule 2 and the lead's note leave this to the maintainer; this work stops after the
   registration until the answer.
2. **The schema's description of `formulation` (finding 2).** It says "kind = hyperelastic: ...", which is no longer the
   whole truth once the elastic kind takes the key. Options: (a) leave it: the schema is unchanged and no digest moves; the
   page carries the meaning; (b) change it to "the formulation of the Hex8 blocks of the element set (bbar: mean
   dilatation)", a changed entry outside the additive class, with the five digest constants (F-973 S0, F-616 S1, F-889 S1,
   F-593 G1 and F-621 G1) re-recorded by the lead with the maintainer's word; the new values would be measured on a
   scratch copy and reported, not committed. Recommendation: (a), since the acceptance asks for an additive diff and (a)
   needs no edit of any existing test.
