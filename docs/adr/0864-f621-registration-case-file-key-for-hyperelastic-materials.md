# ADR 0864: F-621 registration: the case-file key for hyperelastic materials and the block formulation

Status: **REGISTERED 2026-11-29, written before any code of F-621 and before any run of its checks.** Before this text no
library or test code of F-621 was written and nothing was compiled or run: the files under "What was read" were read and the
arithmetic below was done by hand. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f621-hyperelastic-material-key.md` ([the brief](briefs/f621-hyperelastic-material-key.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 5. Branch `f621-hyperelastic-material-key`,
at the brief's commit 719fe334. Scratch folder `E:/projects/cfd/w49i-work/f621-hyperelastic-material-key-scratch`. Roadmap
item F-621 (deps F-425), a follow-up of [ADR 0541](0541-f425-registration-hyperelastic-materials-with-the-mean-dilatation-hex8.md)
(its open question 3) and of [ADR 0506](0506-f587-registration-b-bar-and-f-bar-hex8-in-the-nonlinear-driver.md) (its open
question 3, the formulation key). The maintainer approved the schema change of this item on 2026-11-18 under the class rule
of additive golden edits (rule 3; ADR 0541, answers of the maintainer).

## The item

The acceptance of F-621 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A case-file key [material] kind = "hyperelastic" (energy, mu, kappa, c10, c01) with the block formulation = "bbar"; the schema golden re-recorded with the maintainer's approval; a case without the key gives every result bit-identical.

Clauses: **(a0)** every limit registered here; **(a1)** the key `kind = "hyperelastic"` with `energy`, `mu`, `kappa`, `c10`,
`c01` reads, and refuses what it must with the key and the line; **(a2)** the block formulation `formulation = "bbar"` reads
and refuses likewise; **(a3)** the schema golden changes by additions only and is re-recorded by the lead (not by this
work); **(a4)** a case without the key gives every result bit-identical. The brief adds: (b1) which analyses of the case file
take the material today and which refuse it; (b2) a file-versus-library bit test of a hyperelastic model, limit 1e-12,
expected identical; (b3) the bit identity of (a4) shown on the existing solid case files' reports and `.vtu` bytes; (b4)
negative controls and mutations, one committed as a patch.

## What was read

AGENTS.md; the rules (version 5); the brief; the acceptance of F-621, F-425, F-386, F-403 and F-973 (by a script); ADR 0541
lines 1 to 60, 195 to 240 (D1 to D5), 372 to 405 (limits, open questions) and 520 to 545 (the remaining question 3 and the
maintainer's answer); ADR 0506 line 516 (its follow-up, open question 3); [ADR 0438](0438-f386-registration-solid-case-file.md)
(grep of its schema and golden lines; D1; check S2); [ADR 0852](0852-f593-registration-fan-blade-and-centrifugal-load-in-the-solid-case-file.md)
in full (finding 1, the form of its checks, refusals and mutations, amendment 1, the addendum, the lead's answers: the status
was recorded partial because two refusal rows missed by the test's own set-up in the registered run); `docs/solid-case-file.md`
in full; `crates/rcfd-api/src/solid_case.rs` lines 1 to 50, 140 to 240, 380 to 420, 550 to 1300, 1476 to 1520 (`schema`, the
material table, `diag`, `line_of`, `parse_toml_in`, `given`, `semantic_errors`, `analysis`, `mesh`, `build`, `run`);
`crates/rcfd-api/src/case.rs` lines 39 to 130 (`collect_errors`, `locate_line`); `crates/rcfd-fem/src/mat_hyper.rs` lines 1
to 70 (`small_strain_moduli`, `small_strain_young_poisson`, `linearised_elasticity`); `crates/rcfd-fem/src/material.rs` lines
255 to 530 (`HyperelasticEnergy::neo_hookean`, `mooney_rivlin` and their refusals with the keys `mu`, `kappa`, `c10`, `c01`;
`linear_elasticity_matrix`, `linear_stress`); `crates/rcfd-fem/src/model.rs` lines 1440 to 1525 (the paths' material checks:
the linear paths take the hyperelastic material as its linearised material, refusing it only with a temperature load, ADR 0555
D3) and the signature of `Material::hyperelastic(energy, density)` (line 422); `crates/rcfd-fem/src/mesh.rs` lines 241 to 270
(`SolidFormulation`), 600 to 660 (`set_block_property`: a formulation other than `Full` is a Hex8 choice) and the list of
public functions (`blocks`, `block_of`, `element_set`); `crates/rcfd-fem/src/nonlinear_md.rs` lines 1 to 20
(`block_property()`); `crates/rcfd-fem/src/recover.rs` lines 130 to 152 (the recovery takes `linear_stress`);
`crates/rcfd-api/tests/solid_case_fan_blade_f593.rs` lines 1 to 165, 355 to 420 and 600 to 710 (helpers, the refusal
procedure, `g_schema_and_page`); `crates/rcfd-api/tests/f616_superelement_case_default_bits.rs` in full (D1: digests of the
`.vtu`, the report without `outputs` and the result bits of six case files; S1 = `0x15aa_3ec0_02d7_66ce`);
`crates/rcfd-api/tests/solid_case_reduction_keys_f889.rs` line 191 (S1 = `0x6bf0beceaa9e45f6`); the case files
`crates/rcfd-api/tests/solid_cases/gmsh_uniaxial.toml` and `cantilever_hex8.toml`; `docs/process/tolerances.md` (the table).

### Finding 1: the schema golden is three digests in existing tests

No golden file holds the solid case's schema (ADR 0852 finding 1, searched again: `to_json_schema` of the solid schema is
taken only by tests of `rcfd-api`). Three existing tests hold it: `s1_schema_without_the_keys`
(`f616_superelement_case_default_bits.rs`, constant `0x15aa_3ec0_02d7_66ce`), `s1_schema_without_the_new_keys`
(`solid_case_reduction_keys_f889.rs`, `0x6bf0beceaa9e45f6`), and the G1 row of `g_schema_and_page`
(`solid_case_fan_blade_f593.rs`, which removes F-593's additions and compares with the older constants `0xc611_735a_b888_57f7`
and `0x3659_4e64_f4f9_fb2d`). Any key added to the material table changes all three, so **these three tests fail on this
branch by the additive change alone**. That is the "golden's test failing on that diff alone" the brief expects; it is recorded
as such, check G1 shows that it is that diff alone, and the constants are left to the lead (open question 1). The tests are
not edited.

### Finding 2: which analyses take the material today

The case file's analyses are all linear: `[analysis] type = "static"` (direct or CG), `type = "modal"`, the reduction of
`[reduction]` and the host case of `[superelements]`. Each assembles through `linear_elasticity_matrix` (or its point form)
and recovers stress through `linear_stress`, which for `Material::Hyperelastic` are the linearised material of ADR 0555 D1:
the isotropic elasticity of the small-strain moduli `G`, `K` (`mat_hyper::small_strain_moduli`). The paths' material check
refuses the hyperelastic material only with a temperature load (ADR 0555 D3), which the case file has no key for. The B-bar
Hex8 block is taken by the linear assembly (ADR 0493). So, by the library as it is, every analysis of the file takes the
material as its small-strain tangent; no analysis refuses it. The finite-strain response (the nonlinear driver with Newton
steps) has no analysis in the file; it is F-973's.

## Arithmetic before this registration (by hand)

1. Small-strain moduli (`mat_hyper::small_strain_young_poisson`, ADR 0584 D2; the isotropic relations `E = 9KG/(3K + G)`,
   `nu = (3K - 2G)/(2(3K + G))`, first principles of isotropic linear elasticity). Neo-Hookean `mu = 1e6 Pa`, `kappa = 3e6
   Pa`: `G = 1e6`, `K = 3e6`, `3K + G = 1e7`, `E = 2.7e13 / 1e7 = 2.7e6 Pa`, `nu = 7e6 / 2e7 = 0.35`. Mooney-Rivlin `c10 =
   3e5`, `c01 = 2e5`, `kappa = 3e6`: `G = 2 (c10 + c01) = 1e6`, the same `E` and `nu`.
2. Uniaxial box (the set-up of `gmsh_uniaxial.toml` on a generated box): `[0, 2] x [0, 1] x [0, 1]`, traction `sigma = 1e4 Pa`
   along `x` on `xmax`, `u_x = 0` on `xmin`, `u_y = u_z = 0` at `(0, 0, 0)`, `u_z = 0` at `(0, 1, 0)`. The exact field is
   `u = eps (x, -nu y, -nu z)` with `eps = sigma / E = 1e4 / 2.7e6 = 3.7037e-3`; it is linear, so every Hex8 (full and B-bar,
   both pass the patch test of a uniform strain, ADR 0493) and Tet10 mesh reproduces it to rounding. Scale `eps L = 7.4074e-3 m`.
3. A reader that took `mu` for `E` (or the incompressible `E = 3 mu`) would give `eps = 1e4 / 3e6`, `2.7/3 - 1 = -10 %` off;
   one that swapped `mu` and `kappa` would give `E = 9 * 3e6 * 1e6 / (3e6 + 3e6) = 4.5e6`, `-40 %` off. Both far outside the
   limits below.
4. B-bar against full integration on the bit models (kappa/mu = 1e3, a bending Hex8 cantilever): the full Hex8 locks
   volumetrically, so their displacements differ by far more than 1e-12 (ADR 0541 measured 14.95 against 3.9e-3 on the sphere
   with kappa/mu = 1e4, a different problem; no number is taken from it here, the control only requires a difference).

## Design

### D1. The keys of `[materials.<name>]`

The acceptance's `[material]` is the file's `[materials.<name>]` table (the file names its materials since ADR 0438). Seven
new keys, each with its default:

| Key | Values | Default | Applies to |
|---|---|---|---|
| `kind` | `elastic`, `hyperelastic` | `elastic` (the material of ADR 0438) | every material |
| `energy` | `neo_hookean`, `mooney_rivlin` | `neo_hookean` | `kind = "hyperelastic"` |
| `mu` | a pressure | none: required | `energy = "neo_hookean"` |
| `kappa` | a pressure | none: required | `kind = "hyperelastic"` (both energies) |
| `c10` | a pressure | none: required | `energy = "mooney_rivlin"` |
| `c01` | a pressure | none: required | `energy = "mooney_rivlin"` |
| `formulation` | `full`, `bbar` | `full` (the block's default, nothing set) | `kind = "hyperelastic"` |

`kind = "hyperelastic"` builds `Material::hyperelastic(HyperelasticEnergy::neo_hookean(mu, kappa), density)` or
`HyperelasticEnergy::mooney_rivlin(c10, c01, kappa)`; `density` keeps its meaning and default. `formulation = "bbar"` sets
`nonlinear_md::block_property()` (`BlockProperty::solid(SolidFormulation::BBar)`, the B-bar Hex8 of ADR 0493 on the linear
paths, the mean-dilatation element of ADR 0541 on the nonlinear driver) on every block of the mesh that holds an element of
the material's element set, before the model is made; `full` sets nothing, so the block keeps its default `Full`.

Refusals, each a diagnostic with the dotted key and its line (the key's own line, else the line of `[materials.<name>]`):

- schema: an unknown key; `kind`, `energy` or `formulation` not one of their values; `mu`, `kappa`, `c10`, `c01` not a number
  or of another dimension (a unit string other than a pressure); a non-finite value (TOML `inf`, read as null);
- reader (`semantic_errors`): with `kind = "hyperelastic"`: `youngs_modulus`, `poisson_ratio` and `expansion` given ("applies
  to kind = elastic"); a missing `kappa`; for `neo_hookean` a missing `mu` and a given `c10` or `c01`; for `mooney_rivlin` a
  missing `c10` or `c01` and a given `mu`. With `kind = "elastic"` (given or by default): `energy`, `mu`, `kappa`, `c10`,
  `c01` and `formulation` given ("applies to kind = hyperelastic"); `youngs_modulus` and `poisson_ratio` stay required as
  before;
- build: the library's refusals of the energy (`mu` or `kappa` not positive, `c10 + c01 <= 0`), at `materials.<name>.<key>`
  with the key the library names (`mu`, `kappa`, `c10`, `c01`); `formulation = "bbar"` on an element set with an element that
  is not a Hex8, or that holds part of a block only (a formulation is a property of a whole block), at
  `materials.<name>.formulation`.

Readings, taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation); none changes a default
result, a golden beyond the approved additive class, or a hash table:

- `formulation` is a key of the material table: the file has no table of blocks, and the material's element set names the
  blocks it covers. It is accepted with the hyperelastic kind only, as the acceptance pairs them; opening it to the elastic
  kind (the linear B-bar of ADR 0493 takes it) would widen the item's scope and is open question 2 (rule 6).
- `c01` has no default of 0 for `mooney_rivlin`: a Mooney-Rivlin material without `c01` is a neo-Hookean one, and the
  file should say which it means.
- The existing elastic keys keep their schema entries and doc strings unchanged (a changed doc string would be a changed
  schema entry, outside the additive class).
- No report key and no `.vtu` array is added: the run of a hyperelastic case writes the report and the `.vtu` of its analysis
  as for an elastic material.

### D2. The analyses (finding 2)

Every analysis of the file takes the hyperelastic material as its small-strain tangent, as the library's linear paths do (ADR
0555 D1); none refuses it. This is registered and written in `docs/solid-case-file.md`: a static or modal analysis of a
hyperelastic material is the linear analysis of its small-strain moduli, and the finite-strain analysis comes with F-973's
nonlinear static analysis. Checked here: static (direct) and modal, by the bit tests FB1 to FB3 and the closed forms C1 to C3.
The reduction and the host case take it by the same assembly and are not checked separately (not covered).

### D3. Files

`crates/rcfd-api/src/solid_case.rs`: the material table's schema fields, the material branch of `semantic_errors`, the
material loop of `build` and one helper for the formulation called before `SolidModel::new` (nothing else; F-403's agent adds
analyses and model tables in the same file at the same time). `docs/solid-case-file.md`: the materials row of the table and a
section on the hyperelastic material. New test files `crates/rcfd-api/tests/solid_case_hyperelastic_default_bits_f621.rs`
(record B0) and `crates/rcfd-api/tests/solid_case_hyperelastic_f621.rs` with its patch
`solid_case_hyperelastic_f621.mutation.patch`; this ADR; `docs/roadmap/proposals/0864-F-621.json`. No flow-solver file, no
Studio file, no `rcfd-fem` file, no golden, CLI help or MCP tool list.

### D4. The models of the checks

- **NH-B** (neo-Hookean, B-bar, near incompressible): `[mesh] element = "hex8"`, `lengths = [2.0, 0.1, 0.1]`, `divisions =
  [20, 2, 2]`; `[materials.rubber]` `kind = "hyperelastic"`, `mu = 1.0e6`, `kappa = 1.0e9`, `density = 1100.0`, `formulation
  = "bbar"`; the support of `cantilever_hex8.toml` (`root_x` on `xmin`, the node sets `root_n0` and `root_n1` at `(0, 0,
  0.05)` and `(0, 0.1, 0.05)`); `[loads.tip]` traction `[0.0, 0.0, -1.0e3]` on `xmax`; direct solver. Library side:
  `hex_box([0; 3], [2.0, 0.1, 0.1], [20, 2, 2])`, `set_block_property(0, nonlinear_md::block_property())`, the same node sets,
  `Material::hyperelastic(HyperelasticEnergy::neo_hookean(1.0e6, 1.0e9), 1100.0)` on `all`, the same constraints and load,
  `solve_static_report` with `StaticOptions::with_solver(Direct)`.
- **MR-F** (Mooney-Rivlin, full, Tet10): `element = "tet10"`, `lengths = [2.0, 0.1, 0.1]`, `divisions = [10, 2, 2]`;
  `energy = "mooney_rivlin"`, `c10 = 3.0e5`, `c01 = 2.0e5`, `kappa = 3.0e6`, `density = 1100.0`; support and load as NH-B;
  library side `tet_box` then `upgrade_to_tet10`, `mooney_rivlin(3.0e5, 2.0e5, 3.0e6)`.
- **NH-B modal**: NH-B with `[constraints.clamp]` all three components on `xmin` instead of the support, no load,
  `[analysis] type = "modal"`, `modes = 4`; library `modal_analysis` with `ModalOptions::new(4).tolerance(1e-10)
  .residual_test(Relative)` (the file's defaults).
- **U** (uniaxial, arithmetic 2): `element = "hex8"`, `lengths = [2.0, 1.0, 1.0]`, `divisions = [4, 2, 2]`, node sets
  `corner_a` and `corner_b` as in `gmsh_uniaxial.toml`; U-NH: `mu = "1 MPa"`, `kappa = "3 MPa"` (unit strings); U-NHB: the
  same with `formulation = "bbar"`; U-MR: `energy = "mooney_rivlin"`, `c10 = 3.0e5`, `c01 = 2.0e5`, `kappa = 3.0e6`, on
  `element = "tet10"`. Error: the largest over all nodes of `|u - u_exact|` (each component) over `eps L`.

## Checks

The registered run is `cargo test -p rcfd-api --release --test solid_case_hyperelastic_f621 -- --test-threads=1
--nocapture`, once, with its four tests `fb_file_against_library` (FB1 to FB3, NC2), `c_uniaxial` (C1 to C3, NC3),
`rf_refusals` (RF, NC1) and `g_schema_and_page` (G1, DOC1). Each test prints every row with its number and fails at its end
if a row missed. A record run R0 precedes the library code: the record test B0 of `solid_case_hyperelastic_default_bits_f621.rs`
is written with its digests printed by a first run on the unchanged library (commit after this registration), its constants
then filled in from that output and committed before any library line; after the code it is run once more as row B0. The
schema diff for the addendum: the existing test `s1_schema_without_the_keys` run with `F616_SCHEMA_OUT` set, once on the
unchanged library (R0) and once on the branch, the two files compared with `git diff --no-index`.

| # | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| FB1 | NH-B static from the file against the library: largest displacement difference over the largest magnitude; and the count of components whose bits differ | `<= 1e-12`; count recorded (expected 0) | the brief (limit 1e-12, expected identical); F-386's acceptance (a file run against library calls) | 0 | unbounded (estimate 0) | code verification |
| FB2 | MR-F static: as FB1 | `<= 1e-12`; count recorded | as FB1 | 0 | unbounded | code verification |
| FB3 | NH-B modal: the four eigenvalues and the modes from the file against the library, largest relative difference; bits | `<= 1e-12`; count recorded | as FB1 | 0 | unbounded | code verification |
| C1 | U-NH: the field against `u = eps (x, -nu y, -nu z)` with `E`, `nu` of arithmetic 1 | `<= 1e-10` of `eps L` | F-386's acceptance (the uniaxial closed form from a file within 1e-10); tolerance table, closed form exact for the discrete problem | 1e-13 | 1e3 | code verification |
| C2 | U-NHB (B-bar): as C1 | `<= 1e-10` | as C1 | 1e-13 | 1e3 | code verification |
| C3 | U-MR (Tet10): as C1 | `<= 1e-10` | as C1 | 1e-13 | 1e3 | code verification |
| RF | the 26 refusals of the table below: each text gives `Err` from `SolidCase::parse_toml_in` or from `build`, with a diagnostic whose path is the registered key and whose line is the registered line (the first line that starts with the marker after leading spaces, else the line of `[materials.rubber]`) | 26 of 26 | the brief (each refusal with the key and the line); F-386's acceptance | 26 | 1 | code verification |
| NC1 | positive control of RF: NH-B, MR-F, NH-B modal, U-NH, U-NHB and U-MR parse and build with no diagnostic | 6 of 6 | tolerance table, negative controls (a refusal test is not vacuous) | 6 | 1 | code verification (negative control) |
| NC2 | NH-B from the file (B-bar) against the library model of NH-B without the block property (full): the comparison of FB1 reports a difference | relative difference `> 1e-6` | arithmetic 4 | of order 1 | large | code verification (negative control) |
| NC3 | the C1 field against the closed form with `E = 3 mu` (arithmetic 3) misses | error `> 1e-2` | arithmetic 3 | 0.1 | 10 | code verification (negative control) |
| G1 | the branch's `schema().to_json_schema()` with the seven keys of D1 removed from the material table (`properties` and `required`): the F-616 procedure gives `0x15aa_3ec0_02d7_66ce`, the F-889 procedure `0x6bf0beceaa9e45f6`, and with F-593's additions also removed the F-593 procedure gives `0xc611_735a_b888_57f7` and `0x3659_4e64_f4f9_fb2d` | all four equal | rule 3 (additive golden edit: only adds entries) | equal | 1 | unchanged default output |
| B0 | record: the nine case files of `tests/solid_cases/` run by `run_solid_case_file`; per file the digests of the `.vtu` bytes, the report without `outputs`, and the bits of the displacements or the eigenvalues and modes (a refused file: the digest of its diagnostics), against the digests of the unchanged library (R0) | 27 of 27 equal | the acceptance (a case without the key gives every result bit-identical); rule 3; tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| DOC1 | `docs/solid-case-file.md` names `hyperelastic`, `neo_hookean`, `mooney_rivlin`, `mu`, `kappa`, `c10`, `c01`, `formulation` and `bbar` (each key in backticks); `cargo test -p rcfd-cli --release --test docs_site` | all named; passes | the brief (the page's materials section) | as stated | 1 | code verification |
| B1 | existing tests: `cargo test -p rcfd-api --release` `--lib`, `--test baseline_hashes`, `--test sb_solid_case`, `--test sb_solid_case_iterative`, `--test f616_superelement_case`, `--test f616_superelement_case_default_bits`, `--test solid_case_reduction_keys_f889`, `--test sb_solid_case_tet10_floor_adr0849`, `--test solid_case_fan_blade_f593`; `cargo test -p rcfd-workspace --release --test solid_run_f990` | all pass, except the three schema digests of finding 1 (`s1_schema_without_the_keys`, `s1_schema_without_the_new_keys`, `g_schema_and_page`), which fail and are explained by G1 | rule 3; tolerance table, "Bit-identity of default output" | as stated | 1 | unchanged default output |
| FM1 | `cargo fmt -p rcfd-api --check` (or `rustfmt --check` of the files touched, if it cannot start: os error 206); `cargo clippy -p rcfd-api --all-targets -- -D warnings` | clean | rule 7 | clean | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case.

The refusals of RF. The base is NH-B (`[materials.rubber]`) with one change each; MR rows start from NH-B with `energy =
"mooney_rivlin"`, `c10 = 3.0e5`, `c01 = 2.0e5` in place of `mu`; elastic rows from NH-B's material replaced by `youngs_modulus
= 2.0e11`, `poisson_ratio = 0.3`. The path; the line is that of the path's key in the text, or of `[materials.rubber]` where
the key is absent:

| # | Change | Path |
|---|---|---|
| 1 | `kind = "plastic"` | `materials.rubber.kind` |
| 2 | `energy = "ogden"` | `materials.rubber.energy` |
| 3 | `formulation = "fbar"` | `materials.rubber.formulation` |
| 4 | an unknown key `lambda = 1.0` | `materials.rubber.lambda` |
| 5 | neo-Hookean without `mu` | `materials.rubber.mu` |
| 6 | without `kappa` | `materials.rubber.kappa` |
| 7 | neo-Hookean with `c10 = 1.0e5` | `materials.rubber.c10` |
| 8 | neo-Hookean with `c01 = 1.0e5` | `materials.rubber.c01` |
| 9 | Mooney-Rivlin with `mu = 1.0e6` | `materials.rubber.mu` |
| 10 | Mooney-Rivlin without `c10` | `materials.rubber.c10` |
| 11 | Mooney-Rivlin without `c01` | `materials.rubber.c01` |
| 12 | hyperelastic with `youngs_modulus = 2.0e11` | `materials.rubber.youngs_modulus` |
| 13 | hyperelastic with `poisson_ratio = 0.3` | `materials.rubber.poisson_ratio` |
| 14 | hyperelastic with `expansion = 1.0e-5` | `materials.rubber.expansion` |
| 15 | elastic with `energy = "neo_hookean"` | `materials.rubber.energy` |
| 16 | elastic with `mu = 1.0e6` | `materials.rubber.mu` |
| 17 | elastic with `formulation = "bbar"` | `materials.rubber.formulation` |
| 18 | `mu = 0.0` | `materials.rubber.mu` |
| 19 | `mu = -1.0e6` | `materials.rubber.mu` |
| 20 | `kappa = 0.0` | `materials.rubber.kappa` |
| 21 | Mooney-Rivlin with `c01 = -3.0e5` (`c10 + c01 < 0`) | `materials.rubber.c10` |
| 22 | `mu = "1 m"` | `materials.rubber.mu` |
| 23 | `mu = true` | `materials.rubber.mu` |
| 24 | `mu = inf` | `materials.rubber.mu` |
| 25 | `formulation = "bbar"` on `element = "tet10"` | `materials.rubber.formulation` |
| 26 | `formulation = "bbar"` on `element = "tet4"` | `materials.rubber.formulation` |

### Negative controls and planned mutations

Controls: NC1 (valid cases are accepted), NC2 (the bit comparison sees a change of formulation), NC3 (the closed form sees a
misread modulus). Mutations, each on a scratch copy of the tree (`git archive` of the branch head) with its own target
directory, the new test file run once for each (and B0's file for MU8):

| Id | Mutation (in `solid_case.rs`) | Must be caught by |
|---|---|---|
| MU1 (committed, rule 16) | the neo-Hookean energy built with `mu` and `kappa` swapped. Patch `crates/rcfd-api/tests/solid_case_hyperelastic_f621.mutation.patch`, first line `# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test solid_case_hyperelastic_f621 c_uniaxial` | C1, C2; FB1 |
| MU2 | `formulation = "bbar"` read but no block property set | FB1, FB3 |
| MU3 | `energy` ignored (always neo-Hookean, `mu = 2 c10`) | C3, FB2 |
| MU4 | `c01` ignored (read as 0) | C3, FB2 |
| MU5 | the refusal of `youngs_modulus` with the hyperelastic kind removed | RF 12 |
| MU6 | a library refusal of the energy reported at `materials.<name>` instead of `materials.<name>.<key>` | RF 18 to 21 |
| MU7 | the refusal of `formulation` with the elastic kind removed | RF 17 |
| MU8 | the default of `formulation` taken as `bbar` for every material (the elastic kind included) | B0 |

## Size

Size (agent): done; 0; 0; 2; 250000

(Expected done: the library exists and the schema change is approved. No further registration expected. No heavy run: the
models are small and solved directly. Two questions for the maintainer: the three digests of finding 1, and the formulation
for the elastic kind.)

## Decision rule

- **done** for F-621: the key reads and refuses as registered (C1 to C3, RF and NC1 met), the bit test holds (FB1 to FB3), a
  case without the key is bit-identical (B0, and B1 as registered), the schema's diff is additive only (G1), the page names
  the keys (DOC1), FM1 clean, and each mutation is caught.
- **partial**: otherwise, with each miss recorded by rule 2 as a `*_known_miss` record with its limit, or a mutation not
  caught.
- **todo**: the keys could not be built.

## What is not covered

- The three digests of finding 1 are not re-recorded here (existing tests; the lead's step, open question 1).
- The refusal of `formulation = "bbar"` on an element set that holds part of a block is built but not checked: no mesh of the
  tests has an element set smaller than a block (the box generator and the fan blade give one block and the set `all`).
- The reduction and the host case with a hyperelastic material (same assembly as the static solve, not run here).
- The finite-strain analysis (Newton steps, load steps): F-973. The formulation key for the elastic kind: open question 2.
- No CLI subcommand, no MCP tool (F-405), no Studio control.

## Open questions for the maintainer

1. **The three schema digests (finding 1).** `s1_schema_without_the_keys` (F-616), `s1_schema_without_the_new_keys` (F-889)
   and `g_schema_and_page` (F-593) fail on this branch by the additive diff alone. Options: (a) the lead re-records the two
   constants of F-616 and F-889 as an additive golden edit, with the diff in the ledger, and the F-593 test, whose G1 compares
   with the older constants after removing only F-593's keys, is re-recorded in the same way (its two constants become the
   current ones); (b) leave them failing until a further item; (c) replace the digests by one test that strips every later
   addition. Recommendation: (a), under the class rule of rule 3 that the maintainer approved for this item on 2026-11-18.
2. **The formulation for the elastic kind.** `formulation = "bbar"` is accepted with `kind = "hyperelastic"` only (D1). The
   linear B-bar Hex8 of ADR 0493 also takes an elastic material, and a nearly incompressible elastic block (`poisson_ratio`
   near 0.5) would gain from it. Options: (a) open it to the elastic kind in a follow-up, with its own bit test; (b) keep it
   with the hyperelastic kind; (c) fold it into F-973. Recommendation: (a), a small follow-up after F-973, since the key and
   the block code exist and only the refusal would be lifted.

## Amendment 1 (2026-11-29): the defective set-up of FB3, written before the corrected run

The registered run (commit b69d5f94, the four tests once, log `run.log` in the scratch folder) met every row of
`c_uniaxial`, `rf_refusals` and `g_schema_and_page`, and in `fb_file_against_library` met FB1, FB2 and NC2. FB3 was not
measured. The file run of the NH-B modal model returned the eigensolver's error, which the reader reported correctly at
`analysis` with its line: "subspace iteration did not converge in 200 iterations (tolerance 1e-10); residuals of the wanted
pairs: 4.286e-8 7.037e-8 1.149e-9 1.662e-9". The test then panicked before the library side ran. The reader is not at fault.
The model was a poor choice: it pairs kappa/mu = 1e3 with the default relative residual test at 1e-10. The volumetric
stiffness is 1e3 times the shear stiffness, which raises the rounding floor of the relative residual `|K x - lambda M x| /
(lambda |M x|)` by about that factor over a compressible model. On a slender beam (`(L/h)^2 = 400`) that floor reaches the
measured `1e-9` to `1e-7`. The relative test cannot reach 1e-10 on this model. The backward test of ADR 0354 measures the
residual against `|K| |x|` and is meant for this case.

Correction, from that derivation and not from a search: the NH-B modal model with `kappa = 3.0e6` (kappa/mu = 3, the bulk
modulus of MR-F and U), `formulation = "bbar"` kept, and `residual_test = "backward"` in the file. On the library side
`ModalOptions::new(4).tolerance(1e-10).residual_test(Backward)`. The test is `fb3_modal_corrected` and runs FB3 alone. Limit
unchanged: `<= 1e-12` relative for the eigenvalues and the modes, bits recorded. `fb_file_against_library` stays as the
ignored record of the registered run (rule 2); its FB1, FB2 and NC2 results stand as measured there. NC1's modal case was
the old model and stays as it was measured (it parses and builds; the failure was in the solve). The corrected test is run
once, with the registered command restricted to it.

A slip of the registration is also recorded here. It has no effect on any check: RF 21 is described as "`c10 + c01 < 0`",
but with `c10 = 3.0e5` and `c01 = -3.0e5` the sum is 0. The library refuses `c10 + c01 <= 0`, and the run refused it at the
registered key and line.

## Addendum 1: results (2026-11-29)

Commits: the registration f55d2210; the record B0 390d6686, whose constants come from the record run R0 on the unchanged
library (log `r0.log`); the code, the tests and the page b69d5f94; amendment 1 debe6030 and its test change a587d590; the
committed mutation patch 76149cb3; this addendum and the proposal after them. Registered run: the four tests once, at
b69d5f94 (`run.log`). FB3 was corrected by amendment 1 and its test run once (`run-corrected.log`). B1 and B0: `b1.log`,
`b1-workspace.log`. Logs in the scratch folder. Run in release, Claude Opus 5.5.

### Measured

| # | Limit | Measured | Met |
|---|---|---|---|
| FB1 | `<= 1e-12`; bits recorded | 0; 0 of 567 components differ | met |
| FB2 | `<= 1e-12`; bits recorded | 0; 0 of 1575 differ | met |
| FB3 (registered run) | `<= 1e-12` | not measured: the file run returned the eigensolver's error (residuals 4.3e-8 to 1.7e-9 against 1e-10), a defect of the set-up (amendment 1) | missed (not measured) |
| FB3 (corrected, amendment 1) | `<= 1e-12`; bits recorded | eigenvalues 0, modes 0; 0 of 4 and 0 of 2268 differ; 0.22818, 0.22818, 1.41988, 1.41988 Hz | met |
| C1 | `<= 1e-10` | 4.918e-15 | met |
| C2 | `<= 1e-10` | 2.986e-15 | met |
| C3 | `<= 1e-10` | 2.229e-14 | met |
| RF | 26 of 26 | 26 of 26 | met |
| NC1 | 6 of 6 | 6 of 6 | met |
| NC2 | `> 1e-6` | 0.4681 (555 of 567 components differ) | met |
| NC3 | `> 1e-2` | 0.1111 | met |
| G1 | all four equal | `0x15aa3ec002d766ce`, `0x6bf0beceaa9e45f6`; less F-593's additions `0xc611735ab88857f7`, `0x36594e64f4f9fb2d` | met |
| B0 | 27 of 27 | 27 of 27 | met |
| DOC1 | all named; docs_site passes | none missing; docs_site passed (2 tests) | met |
| B1 | pass except the three digests | rcfd-api `--lib` 160 passed, 4 ignored; baseline_hashes 3 passed, 1 ignored; sb_solid_case 8 passed, 4 ignored; sb_solid_case_iterative 3 passed, 1 ignored; f616_superelement_case 6 passed; f616_superelement_case_default_bits 1 passed, `s1_schema_without_the_keys` failed (new digest `0x59a159cc8e64601f`, 14723 bytes); solid_case_reduction_keys_f889 11 passed, `s1_schema_without_the_new_keys` failed (new digest `0x827229243bf4e705`, 16032 bytes); sb_solid_case_tet10_floor_adr0849 2 passed; solid_case_fan_blade_f593 3 passed, 1 ignored, `g_schema_and_page` failed on its G1 row (F-616 procedure `0x5cf897b9378cb73e`, F-889 procedure `0x3438264b24364046`; its DOC1 row met); rcfd-workspace solid_run_f990 2 passed | met (as registered) |
| FM1 | clean | `cargo fmt -p rcfd-api --check` cannot start (os error 206); `rustfmt --check` of the three Rust files touched: clean; `cargo clippy -p rcfd-api --all-targets -- -D warnings`: clean | met |

Each refusal's message is printed in `run.log` with its key and its line. Examples: `materials.rubber.mu` at line 8,
"material key 'mu' = 0: must be positive and finite"; `materials.rubber.c10` at line 9, "c10 + c01 must be positive";
`materials.rubber.mu` at line 8, "dimension mismatch: expected m^-1 kg s^-2, found m" for `"1 m"`;
`materials.rubber.formulation` at line 11, "bbar is a Hex8 formulation: element set 'all' holds Tet10 elements (block 0)".

### Mutations (scratch copy `tree`, `git archive` of a587d590, target `mut-target`, script `mutate.py`, logs `MU1.log` to `MU8.log`)

Each run included the ignored record `fb_file_against_library`, so that FB1 and FB2 were also measured. Under every mutation
that record still fails at its FB3 set-up, so a mutation counts as caught only through the rows it made miss.

| Id | Caught by |
|---|---|
| MU1 mu and kappa swapped (committed) | C1, C2 (0.400 each), FB1 (0.997), FB3 corrected (1.08), RF 18 to 20 |
| MU2 no block property for bbar | FB1 (0.319), FB3 corrected (0.114), NC2 (0, no difference left) |
| MU3 energy ignored | C3 (0.600), FB2 (0.600), RF 21 |
| MU4 c01 read as 0 | C3 (0.600), FB2 (0.600), RF 21 |
| MU5 youngs_modulus allowed with the hyperelastic kind | RF 12 |
| MU6 library refusal at `materials.<name>` | RF 18 to 21 |
| MU7 formulation allowed with the elastic kind | RF 17 |
| MU8 formulation bbar by default | B0 (2 of 27 equal: the two zero entries of the refused file) |

Eight of eight caught. The committed patch `crates/rcfd-api/tests/solid_case_hyperelastic_f621.mutation.patch` applies
(`git apply --check`), and so do all 84 committed `*.mutation.patch` files of the repository.

### The schema diff (additive golden edit)

No golden file holds the solid schema (finding 1). `schema-main.json` is the pretty JSON of `schema().to_json_schema()` on
the unchanged library (R0, through F-616's `F616_SCHEMA_OUT`). `schema-branch.json` is the same on the branch (through
`F621_SCHEMA_OUT` of the new test). Their diff `schema.diff` (scratch folder) has 95 added lines and 1 removed. The removed
line is `"expansion"`, the last entry of the material table's `required`, which comes back with a trailing comma. Added: the
properties `c01`, `c10`, `energy`, `formulation`, `kappa`, `kind` and `mu` of `[materials.<name>]` (pressures with their
dimension, enumerations with their defaults `neo_hookean`, `full`, `elastic`), and the same seven names at the end of its
`required`. Nothing is removed or changed: G1 shows that removing exactly these gives main's schema under all three existing
procedures. The diff, with the added objects condensed (`schema.diff` has them one key per line, as the pretty JSON writes
them):

```text
@@ -244,6 +244,36 @@  (in materials > additionalProperties > properties, before "density")
+          "c01": { "default": 0.0, "description": "energy = mooney_rivlin: the constant c01 (required)",
+                   "type": "number", "x-rcfd-dimension-exponents": [-1, 1, -2, 0, 0, 0, 0],
+                   "x-rcfd-si-dimension": "m^-1 kg s^-2" },
+          "c10": { as c01, "description": "energy = mooney_rivlin: the constant c10 (required)" },
@@ -264,12 +294,69 @@  (before "expansion" and after it)
+          "energy": { "default": "neo_hookean", "description": "kind = hyperelastic: the strain energy",
+                      "enum": ["neo_hookean", "mooney_rivlin"], "type": "string" },
+          "formulation": { "default": "full", "description": "kind = hyperelastic: the formulation of the Hex8 blocks
+                           of the element set (bbar: mean dilatation)", "enum": ["full", "bbar"], "type": "string" },
+          "kappa": { as c01, "description": "kind = hyperelastic: the bulk modulus (required)" },
+          "kind": { "default": "elastic", "description": "The material: elastic (isotropic linear elastic) or
+                    hyperelastic (ADR 0864)", "enum": ["elastic", "hyperelastic"], "type": "string" },
+          "mu": { as c01, "description": "energy = neo_hookean: the shear modulus (required)" },
@@ -296,7 +383,14 @@  (the material table's required)
-          "expansion"
+          "expansion",
+          "kind",
+          "energy",
+          "mu",
+          "kappa",
+          "c10",
+          "c01",
+          "formulation"
```

For the lead to re-record: `S1` of `crates/rcfd-api/tests/f616_superelement_case_default_bits.rs` becomes
`0x59a159cc8e64601f`, `S1` of `crates/rcfd-api/tests/solid_case_reduction_keys_f889.rs` becomes `0x827229243bf4e705`, and in
`crates/rcfd-api/tests/solid_case_fan_blade_f593.rs` the constants `S1_F616` and `S1_F889` (which its G1 compares after
removing F-593's additions) become `0x5cf897b9378cb73e` and `0x3438264b24364046`. Each is the value its test printed on
this branch.

### Deviations

- FB3's set-up was defective: a relative residual floor above the default tolerance on a model with kappa/mu = 1e3. It was
  corrected by amendment 1 before the corrected run, and the registered test stays as the ignored record
  `fb_file_against_library`.
- RF 21's note in the registration ("`c10 + c01 < 0`") was a slip for `= 0` (amendment 1); the row's key and line are as
  registered.
- `cargo fmt -p rcfd-api --check` cannot start on this machine (os error 206); `rustfmt --check` was run on the files touched.

### Not run, not done

The whole workspace suite and whole-crate integration runs (rule 7: the lead's). The four digest constants are not
re-recorded (open question 1). The partial-block refusal of `formulation`, the reduction and the host case with a
hyperelastic material are not checked (what is not covered).

### Size

Size (agent): partial; 0; 0; 3; about 260000

### Decision

**partial** by rule 8. Every clause of the decision rule now holds: the key reads and refuses as registered (C1 to C3, RF,
NC1), the bit test holds (FB1, FB2, FB3 as corrected), a case without the key is bit-identical (B0 27 of 27, B1 as
registered), the schema's diff is additive only (G1), the page names the keys (DOC1), FM1 is clean, and eight of eight
mutations are caught. But FB3 was not measured in the registered run, because of a defect of its set-up whose cause is
diagnosed (amendment 1), and rule 8 asks for partial in that case. The lead treated the same situation this way in ADR 0852.
Done needs the lead's acceptance of the corrected FB3 row (question 3 below).

## Open questions for the maintainer (from the results)

3. **The corrected FB3.** FB3 of the registered run was not measured (amendment 1). The corrected row is bit-identical
   (0 of 4 eigenvalues and 0 of 2268 mode values differ). Options: (a) accept the corrected row and record F-621 done;
   (b) keep it partial until a further registration measures a near-incompressible modal model with a set-up that converges;
   (c) keep it partial with no further work. Recommendation: (a). The defect was in the test's choice of model, not in the
   reader, and the static B-bar bit test FB1 on the near-incompressible model holds in the registered run.

## For the lead: roadmap entries

> F-621 status partial.

> ADR 0864, 2026-11-29, partial: the solid case file's [materials.<name>] takes kind = "hyperelastic" (energy neo_hookean or mooney_rivlin, mu, kappa, c10, c01, pressures with no default) and formulation = "bbar" (the B-bar Hex8 block property of ADR 0493 and ADR 0541, on Hex8 blocks held whole by the set); every analysis of the file takes the material as its small-strain tangent (ADR 0555 D1); file runs equal library runs in bits (B-bar neo-Hookean and Tet10 Mooney-Rivlin static, B-bar modal), the uniaxial box is within 2.3e-14 of E = 9KG/(3K+G), 26 refusals name key and line, the nine existing case files give the same .vtu, report and result bits, the schema diff is additive only (three digest tests of F-616, F-889 and F-593 fail on that diff alone and are to be re-recorded), eight of eight mutations caught; FB3 was not measured in the registered run (set-up defect, amendment 1) and met after it.

> F-621 gap: Every clause holds after amendment 1: the key reads and refuses with key and line, file runs equal library runs in bits, cases without the key are bit-identical, the schema diff is additive. Missing: FB3 (the modal bit test) was not measured in the registered run because its model's relative residual floor was above the tolerance (amendment 1); done needs the lead's acceptance of the corrected row (ADR 0864 question 3). The four schema digest constants are to be re-recorded.

The same entries are in `docs/roadmap/proposals/0864-F-621.json`.

## Answers of the maintainer (2026-11-29), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

1. Q1: the four digest constants are re-recorded by the lead in the merge (the additive class).
2. Q2: `formulation` for the elastic kind is F-1010, after F-973.
3. Q3: F-621 is written done, not the proposed partial, as F-979 was: FB3's miss was the registered run's test set-up,
   the corrected FB3 held, the push ran it and every other row held.

Merged at ea8f9f74 (with F-997) and pushed at 45336896.
