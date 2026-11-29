# ADR 0867: F-973 registration: a nonlinear static analysis in the solid case file (load steps, the tolerances of NewtonOptions, the factor, the incompatible-mode Hex8 with its stabilisation rule, the hyperelastic material of ADR 0864, and the list of increments in the report)

Status: **REGISTERED 2026-11-29, written before any code of F-973 and before any run of its checks.** Before this text no
library or test code of F-973 was written and nothing of it was compiled or run: the files under "What was read" were read
and the arithmetic below was done by hand. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f973-solid-case-nonlinear-static.md` ([the brief](briefs/f973-solid-case-nonlinear-static.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f973-solid-case-nonlinear-static`,
at the brief's commit 15c8e938. Scratch folder `E:/projects/cfd/w49i-work/f973-solid-case-nonlinear-static-scratch`.
Roadmap item F-973 (deps F-621, F-780), entered on the maintainer's answer of 2026-11-25 to
[ADR 0780](0780-f842-registration-inertia-and-retry-in-the-solid-case-output.md) question 1, option (c).

## The item

The acceptance of F-973 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The solid case file gains an opt-in nonlinear static analysis: load steps and the tolerances of NewtonOptions, a hyperelastic (neo-Hookean) material, the incompatible-mode formulation with its stabilisation rule, the factor, and a list of increments in the report. A file run gives the bits of the same library calls (the 16^3 block of ADR 0694 among the cases); an unknown or inconsistent key is refused with the key and its line; a case without the new keys gives every result bit-identical; the schema golden changes only by added keys (the additive class).

Clauses: **(a0)** every limit registered here; **(a1)** an opt-in nonlinear static analysis with (a1a) load steps and the
tolerances of `NewtonOptions`, (a1b) a hyperelastic (neo-Hookean) material, (a1c) the incompatible-mode formulation with its
stabilisation rule, (a1d) the factor, (a1e) a list of increments in the report; **(a2)** a file run gives the bits of the same
library calls, the `16^3` block of ADR 0694 among the cases; **(a3)** an unknown or inconsistent key is refused with the key
and its line; **(a4)** a case without the new keys gives every result bit-identical; **(a5)** the schema golden changes only by
added keys. The brief adds: (b1) each key with its default and refusals; (b2) the bit test, limit 1e-12, expected identical,
on registered cases; (b3) (a4) shown on every existing solid case file's report and `.vtu` bytes; (b4) the schema's diff and
the digest constants shown here, left for the lead; (b5) negative controls and mutations, one committed as a patch; (b6) the
heavy `16^3` run registered with its expected time and run once in the background.

## What was read

AGENTS.md; the rules (version 6); the brief; the acceptance of F-973 (by a script);
[ADR 0864](0864-f621-registration-case-file-key-for-hyperelastic-materials.md) in full (the material keys, its finding 1 on
the three schema digests, its checks, mutations, addendum and answers); ADR 0780 in full (findings 1 to 5, the output design
D1 to D4 for F-842, which attaches `indefinite_retry`, `inertia` and `retried` to the list of increments this item adds);
`docs/solid-case-file.md` in full; `crates/rcfd-api/src/solid_case.rs` lines 1 to 2470 (all of it: `schema`, the types,
`parse_toml_in`, `semantic_errors`, `formulations`, `analysis`, `mesh`, `build`, `other_entry`, `run`, `report_json`,
`point_arrays_vtu`, `run_solid_case_file`, `run_solid_case_any`, and the section of ADR 0863 with `intermediate_schema`,
`split_intermediate`, `intermediate_errors`); `crates/rcfd-fem/src/nonlinear.rs` lines 874 to 905 (`check_driver_model`), 1186
to 1490 (`NewtonOptions`, its defaults and `check`, `LoadStep`, `NonlinearResult`) and 2855 to 2900 (`solve`, `solve_with`);
`crates/rcfd-fem/src/solve.rs` lines 66 to 75 (`DirectFactor`); `crates/rcfd-fem/src/nl_incompatible.rs` lines 85 to 130
(`IncompatibleStabilisation`: `Off` default, `RestStress`, `Deviatoric`, `LinearStress`); `crates/rcfd-fem/src/model.rs`
lines 1040 to 1075 (`set_incompatible_stabilisation`) and 1398 to 1430 (the element checks of the driver);
`crates/rcfd-fem/src/mesh.rs` lines 241 to 272 (`SolidFormulation`); `crates/rcfd-fem/tests/si_eas_hg18.rs` lines 1 to 200
(how the `16^3` block is built: `MU`, `NU = 0.49`, `kappa_of`, the neo-Hookean material with density 1000, rule L, the punch
and corner sets, the die constraints, the options of ADR 0682); [ADR 0694](0694-f774-registration-the-corner-element-of-rule-l-at-the-punch-corner-and-the-equilibrium-past-the-predictor.md)
lines 1 to 80, 185 to 215 and 395 to 470 (D3, the paths; IN-F solves the block to full load with the indefinite tangent, `R/mu`
0.33937627, `w_c` 0.06245308); [ADR 0719](0719-f780-registration-driver-retry-with-the-indefinite-tangent-after-a-refused-factor.md)
(grep of its `16^3` lines: RT16's limits `R/mu <= 3e-8` and `w_c <= 1.6e-7` relative to ADR 0694, IN16 in 23 s, OB16 35 s);
`crates/rcfd-api/tests/solid_case_hyperelastic_default_bits_f621.rs` and the head of `si_solid_case_default_bits.rs` (the
digest procedure); the lists of `crates/rcfd-api/tests/solid_cases/` (nine files) and `tests/solid_cases_si/` (six files);
`docs/process/tolerances.md` (the table); `docs/roadmap/proposals/0864-F-621.json` and `0863-F-403.json` (the form).

### Finding 1: an optional table with its own schema leaves `schema()` unchanged

ADR 0863 added three analyses as optional top-level tables checked against `intermediate_schema()`, so `schema()` and the three
digest tests of ADR 0864 finding 1 did not change. The same is done here: one top-level table `[nonlinear]` checked against a
new `nonlinear_schema()`. The incompatible-mode formulation is a key of that table, not a new value of
`materials.<name>.formulation` (whose enumeration `full`, `bbar` would change, which is not an addition). So **`schema()` and
`intermediate_schema()` are unchanged and no digest constant needs re-recording**; check G1 shows it. The class registered is
"an optional table with its own schema" (the brief allows it).

### Finding 2: what the driver takes

`rcfd_fem::nonlinear::solve(model, &[], &[], &options)` applies the model's dead loads and its prescribed displacements times
the load factor `lambda`, from 0 to 1 in `options.steps` equal steps. It refuses temperature loads, the transformation path
(linear constraints and the like, which the file has none of) and history-free viscoelastic materials. The linear elastic
material is taken as St. Venant-Kirchhoff (`nonlinear.rs` line 7); the hyperelastic material of ADR 0864 and its B-bar block
(the mean-dilatation element of ADR 0541) are taken as they are. `NonlinearResult::steps` is the list of converged increments
(`LoadStep`: `step`, `load_factor`, `residuals`, `energies`, `halvings`, and the opt-in records). The incompatible-mode Hex8 is a
block property (`BlockProperty::solid(SolidFormulation::Incompatible)`, set on the mesh before the model is made) and its
stabilisation a model setting (`SolidModel::set_incompatible_stabilisation`).

## Arithmetic before this registration (by hand)

1. **The bulk modulus of the block** (`si_eas_hg18.rs`, `kappa_of(0.49)` with `MU = 1e6`): `2 MU (1 + nu) / (3 (1 - 2 nu))`
   evaluated left to right in binary64 (Python, the same operations) is `49666666.66666662`, whose shortest round-trip text
   gives the same bits. The case file writes `kappa = 49666666.66666662`.
2. **The closed form of uniaxial stress** (first principles, for the energy the page and ADR 0541 state, `W = (mu/2)(Ibar1 - 3)
   + (kappa/2)(J - 1)^2`, `Ibar1 = J^(-2/3) tr C`). From `dIbar1/dC = J^(-2/3) (I - (tr C / 3) C^-1)` and `dJ/dC = (J/2) C^-1`,
   the Kirchhoff stress `tau = 2 F (dW/dC) F^T = mu J^(-2/3) dev(b) + kappa J (J - 1) I`. For the stretch `diag(l1, l2, l2)`:
   `J = l1 l2^2`, `dev(b)_11 = (2/3)(l1^2 - l2^2)`, `dev(b)_22 = -(1/3)(l1^2 - l2^2)`. Free lateral faces: `tau_22 = 0`, i.e.
   `g(l2) = kappa J (J - 1) - (mu/3) J^(-2/3) (l1^2 - l2^2) = 0`, a scalar root for `l2` in `(0, l1)`. Then `tau_11 = mu J^(-2/3)
   (l1^2 - l2^2)` and the first Piola-Kirchhoff stress `P_11 = tau_11 / l1`. A box with symmetry supports (`u_x = 0` on `xmin`,
   `u_y = 0` on `ymin`, `u_z = 0` on `zmin`) and `u_x = (l1 - 1) L` on `xmax` deforms homogeneously; the full Hex8 represents the
   field exactly, so the sum of the `x` reactions on `xmax` is `P_11 A` up to the Newton tolerance. With `mu = 1e6`, `kappa =
   3e6`, `l1 = 1.2`: the small-strain estimate `E = 2.7e6`, `nu = 0.35` gives `l2 ~ 1 - 0.35 * 0.2 = 0.93` and `P_11` of order
   `5e5 Pa`; the test solves `g = 0` by bisection on `(0.5, 1.2)` to `1e-15` relative and compares. Swapping `mu` and `kappa` in
   the closed form gives a small-strain `E = 4.5e6`, about 67 per cent off (control NC3).
3. **The column past its buckling load** (control FB5). A neo-Hookean bar `[0, 1] x [0, 0.05] x [0, 0.05]` (`mu = 1e6`, `kappa
   = 3e6`), 20 x 1 x 1 incompatible-mode Hex8, `u_x = 0` on `xmin` and `u_x = -0.05` on `xmax` (each face held flat in `x`, so
   the ends do not rotate), two pins at `xmin` against the rigid motions in `y`, `z` and about `x`, the `xmax` end free to sway.
   This is the clamped-guided column, `P_cr = pi^2 E I / L^2` (the same as pinned-pinned; Euler, first principles), so the
   critical strain is `pi^2 I / (A L^2) = pi^2 h^2 / (12 L^2) = 9.87 * 0.0025 / 12 = 2.1e-3`. The incompatible-mode Hex8 does not
   lock in bending (it is exact for pure bending of a rectangular element, ADR 0493), so the discrete value is near it. The
   prescribed strain 0.05 is 24 times that, and the first step's target (0.005) already 2.4 times. The straight homogeneous
   state is an equilibrium at every load (symmetry); past `P_cr` its tangent has a negative eigenvalue. So the default factor
   (positive pivots) refuses at step 1 and the driver, halving five times, fails with a cause that contains `"singular
   tangent"`; with `indefinite_tangent = true` (ADR 0694 D2) Newton iterates on the regular indefinite tangent and reaches load
   factor 1.
4. **The run times** (ADR 0694 and 0719): the `16^3` block with the indefinite tangent took 23 s (IN16) to 74 s (the observed
   solve of ADR 0688); the file run and the library run together, on the shared machine: **expected 1 to 5 minutes**. The `8^3`
   block is 1/8 of the elements: a few seconds per run. The other bit models have at most 1,500 unknowns.

## Design

### D1. The table `[nonlinear]` and its keys

An optional top-level table; its presence selects the nonlinear static analysis. It is taken out of the parsed file before
`schema()` checks the rest and checked against `nonlinear_schema()` (finding 1), as the tables of ADR 0863 are.

| Key | Values | Default | Maps to |
|---|---|---|---|
| `steps` | integer `>= 1` | none: required | `NewtonOptions::new(steps)` |
| `max_iterations` | integer `>= 1` | 20 | `NewtonOptions::max_iterations` |
| `residual_tolerance` | number, positive and finite | 1e-10 | `NewtonOptions::residual_tolerance` |
| `energy_tolerance` | number, positive and finite | 1e-10 | `NewtonOptions::energy_tolerance` |
| `max_halvings` | integer `>= 0` | 5 | `NewtonOptions::max_halvings` |
| `factor` | `envelope`, `supernodal` | `envelope` | `DirectFactor::Envelope`, `DirectFactor::SupernodalNestedDissection` |
| `indefinite_tangent` | boolean | `false` | `NewtonOptions::indefinite_tangent` (ADR 0694 D2) |
| `formulation` | `full`, `incompatible` | `full` | `incompatible`: `BlockProperty::solid(SolidFormulation::Incompatible)` on every block of the mesh |
| `stabilisation` | `off`, `rest_stress`, `deviatoric`, `linear_stress` | `off` | `SolidModel::set_incompatible_stabilisation` (`Off`, `RestStress`, `Deviatoric`, `LinearStress`; rule L is `linear_stress`) |

The defaults are the library's (`NewtonOptions::new`, `IncompatibleStabilisation::default()`); nothing is set that the
library would not set by default. Every other field of `NewtonOptions` keeps its default (`threads` `None`: the result does
not depend on it). The hyperelastic material (a1b) is the material of ADR 0864, unchanged; with `[nonlinear]` it is taken at
finite strain by the driver.

Refusals, each a diagnostic with the dotted key and its line (the key's own line, else the line of its table's header):

- schema: an unknown key of `[nonlinear]`; a value of the wrong type; `factor`, `formulation`, `stabilisation` not one of
  their values; `steps` or `max_iterations` below 1, `max_halvings` below 0 (the range of the schema).
- reader (parse): `steps` missing; `residual_tolerance` or `energy_tolerance` not positive and finite; `stabilisation` given
  with `formulation = "full"` (given or by default: "applies to formulation = incompatible"); `formulation = "incompatible"`
  with a material whose `formulation = "bbar"` (at `nonlinear.formulation`: a block has one formulation); and, the table
  given, `[analysis]` (at `analysis`), `[solver]` (at `solver`: the driver factors by `factor`), `[reduction]` (at
  `reduction`), `[superelements.<name>]` (at `superelements`, the line of the first) and any table of ADR 0863 (at that
  table).
- build: `formulation = "incompatible"` on a mesh with a block that is not Hex8 (at `nonlinear.formulation`, naming the
  block and its kind).
- run: a refusal or failure of the driver (`FemError`) at `nonlinear`, with the library's text; a refusal that names one of
  the keys of D1 (`steps`, `max_iterations`, `residual_tolerance`, `energy_tolerance`, `indefinite_tangent`, or `solver` for the
  factor) at `nonlinear.<that key>`.

Readings, taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation); none changes a default
result, a golden or a hash table:

- The formulation goes on every block of the mesh: the box generator gives one block, and a formulation per element set is
  the open question of ADR 0864 (F-1010 for the elastic kind). The keys of the other opt-ins of `NewtonOptions` (`line_search`,
  `stagnation`, `predictor_damping`, `predictor_backtracking`, `unsymmetric`) and of the mode update of the incompatible Hex8
  are not offered: open question 1. `indefinite_retry` is F-842's key (ADR 0780 D1), added to this table by F-842.
- `run_solid_case_file` refuses a case with `[nonlinear]` and names `run_solid_case_any`, as for the tables of ADR 0863
  (`SolidOutcome` is an exhaustive enum that existing tests match; it gains no variant). `run_solid_case_any` runs it and
  returns `CaseRun::Nonlinear`.

### D2. The run, the report and the `.vtu`

`run_nonlinear(setup)` calls `rcfd_fem::nonlinear::solve(&setup.model, &[], &[], &options)`. The report
(`rcfd-solid-report/1`): `format`, `title`, `mesh`, `analysis` = `nonlinear_static`, `unknowns` (the equations of the dof map),
`displacement` (as the static report: largest magnitude and its node, componentwise minimum and maximum), `reactions` (per
constraint the sum of the reaction vectors of `NonlinearResult::result` over its set's nodes, and `total`), `solver` (`name` =
`newton`, `factor`, `steps`, `max_iterations`, `residual_tolerance`, `energy_tolerance`, `max_halvings`, `indefinite_tangent`,
`formulation`, `stabilisation`), **`increments`** (a1e): one object per converged increment in order, `{step, load_factor,
halvings, iterations, residuals, energies}`, `iterations` the number of energies (the corrections), the rest the fields of
`LoadStep`; and `outputs`. No stress: the recovery of the file's linear analyses is the small-strain stress, which is not the
stress at finite strain (open question 2). The `.vtu` (`output.vtu`): the mesh with one point array `displacement`.

### D3. Files

`crates/rcfd-api/src/solid_case.rs`: a new section at the end of the file with `nonlinear_schema`, the split of the table,
`NonlinearSetup`, `NonlinearRun`, `nonlinear_errors`, `nonlinear_setup`, the formulation helper, `run_nonlinear`, its report
and `.vtu`; one call each in `parse_toml_in` (split and check), `build` (the formulation on the mesh before `SolidModel::new`,
the stabilisation after it, the setup field), `other_entry` and `run_solid_case_any` (the dispatch); one field in `SolidCase`
and `SolidSetup`, one variant of `CaseRun` (non-exhaustive). Nothing else of the file changes (F-403's agent works in it).
`docs/solid-case-file.md`: a row of the table and a section. New tests: `crates/rcfd-api/tests/solid_case_nonlinear_default_bits_f973.rs`
(record B0, S0), `crates/rcfd-api/tests/solid_case_nonlinear_f973.rs` with its patch `solid_case_nonlinear_f973.mutation.patch`;
case files under `crates/rcfd-api/tests/solid_cases_si/` (`nonlinear_block16.toml`, `nonlinear_block8.toml`); this ADR;
`docs/roadmap/proposals/0867-F-973.json`. No `rcfd-fem` file, no flow-solver file, no Studio file, no golden or digest constant.

### D4. The models of the checks

Library side of every bit test: the same mesh call (`hex_box`, or `tet_box` then `upgrade_to_tet10`), the same node sets by the
same box selection in node order, `set_block_property(b, BlockProperty::solid(SolidFormulation::Incompatible))` on each block for
`incompatible` (or `nonlinear_md::block_property()` for a material with `bbar`), `SolidModel::new`, then
`set_incompatible_stabilisation(rule)`, the material, the constraints and the loads in ascending order of their names, and
`nonlinear::solve(&model, &[], &[], &options)` with the options of D1. Common material NH: `kind = "hyperelastic"`, `mu = 1e6`,
`kappa = 3e6`, `density = 1100`.

- **FB1** (NH-C): NH cantilever, Hex8 full, `lengths = [2.0, 0.1, 0.1]`, `divisions = [20, 2, 2]`, the support of
  `cantilever_hex8.toml` (`root_x` on `xmin`, the pins `root_n0`, `root_n1`), traction `[0, 0, -100]` on `xmax` (tip deflection
  about 6 per cent of the length by beam theory: `F L^3 / (3 E I) = 1 * 8 / (3 * 2.7e6 * 8.33e-6) = 0.12`); `[nonlinear] steps =
  4`, `residual_tolerance = 1e-9`, `energy_tolerance = 1e-12`, `factor = "envelope"`.
- **FB2** (MR-B): Mooney-Rivlin (`c10 = 3e5`, `c01 = 2e5`, `kappa = 5e7`, density 1100) with `formulation = "bbar"`, box `[1, 1,
  1]` of `4 x 4 x 4` Hex8, symmetry supports on `xmin`, `ymin`, `zmin` and `u_z = -0.2` on `zmax` (a prescribed value scaled by
  the load factor); `steps = 5`, `factor = "supernodal"`.
- **FB3** (NH-IL): NH cantilever `lengths = [2.0, 0.1, 0.1]`, `divisions = [10, 1, 1]`, support and load as FB1; `formulation =
  "incompatible"`, `stabilisation = "linear_stress"`, `steps = 3`, `factor = "supernodal"`.
- **FB4** (SVK-T10): the elastic material (`youngs_modulus = 2e11`, `poisson_ratio = 0.3`, `density = 7850`), Tet10 cantilever
  `lengths = [2.0, 0.1, 0.1]`, `divisions = [10, 2, 2]`, support as FB1, traction `[0, 0, -2e6]` on `xmax` and gravity `[0, 0,
  -9.81]`; `steps = 2`.
- **FB5** (COL): the column of arithmetic 3, `formulation = "incompatible"`, `steps = 10`; two files: FB5-D without
  `indefinite_tangent`, FB5-I with `indefinite_tangent = true`.
- **FB6** (B8): the punch block of ADR 0694 on `8^3` (file `nonlinear_block8.toml`): `[0, 1]^3`, Hex8, the node set `punch` (the
  `zmax` nodes with `x, y <= 0.5`: box `[-1e-9, -1e-9, 1 - 1e-9]` to `[0.5 + 1e-9, 0.5 + 1e-9, 1 + 1e-9]`) and `corner` (`(1, 1,
  1)`), the die constraints in the order of `si_eas_hg18.rs` (`a_xmin` x, `b_xmax` x, `c_ymin` y, `d_ymax` y, `e_zmin` z, `f_punch`
  z = -0.1), NH with `mu = 1e6`, `kappa = 49666666.66666662` (arithmetic 1), `density = 1000`; `[nonlinear] steps = 10`, `factor
  = "supernodal"`, `formulation = "incompatible"`, `stabilisation = "linear_stress"`, `indefinite_tangent = true` (IN-F of ADR
  0694).
- **H1** (B16, heavy): the same on `16^3` (file `nonlinear_block16.toml`), the block of ADR 0694.
- **C1** (U): NH box `[1, 1, 1]`, `2 x 2 x 2` Hex8 full, symmetry supports, `u_x = 0.2` on `xmax` (`l1 = 1.2`), `steps = 4`.

## Checks

The registered run is `cargo test -p rcfd-api --release --test solid_case_nonlinear_f973 -- --test-threads=1 --nocapture`,
once, with its tests `fb_file_against_library` (FB1 to FB6, NC2), `c_closed_form` (C1, C2, NC3), `rf_refusals` (RF, NC1) and
`g_schema_and_report` (G1, DOC1, R1); then the heavy test `h_block16_heavy` (`#[ignore]`d) once in the background with
`-- --ignored h_block16_heavy`. Each test prints every row with its number and fails at its end if a row missed. A record run
R0 precedes the library code: `solid_case_nonlinear_default_bits_f973.rs` is written with its digests printed by a first run on
the unchanged library (commit after this registration), its constants then filled in from that output and committed before any
library line; after the code it is run once more as rows B0 and S0.

Bit comparison of a model (FB, H1): the largest `|u_file - u_lib|` over the largest `|u_lib|` and the count of displacement
components whose bits differ; the same for the reactions; the increments: equal count, and per increment equal `step`,
`halvings` and bit-equal `load_factor`, `residuals`, `energies`; and the report's `increments` equal to the library's
`LoadStep` fields (the numbers read back from the JSON value, bit for bit).

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| FB1 | a1a, a1b, a2 | NH-C from the file against the library: displacements, reactions, increments, report | `<= 1e-12`; counts recorded (expected 0); increments equal | the brief (limit 1e-12, expected identical); acceptance (a2); tolerance table, "same discrete problem by two routes" (`<= 1e-12` where only rounding separates them) | 0 | unbounded | code verification |
| FB2 | a1b, a1d, a2 | MR-B (B-bar block, prescribed value, supernodal) | as FB1 | as FB1 | 0 | unbounded | code verification |
| FB3 | a1c, a1d, a2 | NH-IL (incompatible, rule L, supernodal) | as FB1 | as FB1 | 0 | unbounded | code verification |
| FB4 | a1a, a2 | SVK-T10 (elastic, Tet10, two loads) | as FB1 | as FB1 | 0 | unbounded | code verification |
| FB5 | a1a, a2 | COL: FB5-D from the file and from the library both fail, the file's diagnostic at `nonlinear` with the library's text, which contains `singular tangent`; FB5-I reaches load factor 1 and compares as FB1 | as stated; FB5-I as FB1 | arithmetic 3; as FB1 | as stated | 1 | code verification (and negative control of `indefinite_tangent`) |
| FB6 | a1c, a2 | B8 (the `8^3` block, every key of the `16^3` file) | as FB1; reaches load factor 1 | as FB1; ADR 0719 (the `8^3` block solves without refusal) | 0 | unbounded | code verification |
| H1 | a2 | B16, the `16^3` block of ADR 0694 (heavy, run once) | as FB1; reaches load factor 1; the run time reported | as FB1; brief (b6) | 0; 1 to 5 min | unbounded | code verification |
| H2 | a2 | B16 from the file: `R/mu = -sum_punch r_z / mu` (from the report's `reactions.f_punch[2]`) and `w_c` (the `z` displacement of the node of `corner`) against ADR 0694 IN-F, 0.33937627 and 0.06245308 | `<= 3e-8` and `<= 1.6e-7` relative | ADR 0719 RT16 (the same limits against the same values) | 1.2e-8, 1.8e-8 (RT16) | 2.5, 9 | solution verification |
| C1 | a1a, a1b | U: the sum of the `x` reactions on `xmax` against `P_11 A` of arithmetic 2 | `<= 1e-8` relative | tolerance table, "agreement with a closed form" (`1e-6` to `1e-9` where exact for the discrete problem) | 1e-11 | 1e3 | code verification |
| C2 | a1a, a1e | U: the report's `increments` has 4 entries with `load_factor` 0.25, 0.5, 0.75, 1 exactly, `halvings` 0, `iterations` equal to the length of `energies` and the length of `residuals` less 1 | as stated | D2; arithmetic (quarters are exact in binary) | as stated | 1 | code verification |
| RF | a3 | the 22 refusals below: each text gives `Err` from `SolidCase::parse_toml_in` or `build` with a diagnostic whose path is the registered key and whose line is the registered line | 22 of 22 | acceptance (a3); brief (b1) | 22 | 1 | code verification |
| NC1 | a3 | positive control of RF: the files of FB1 to FB6, H1 and C1 parse and build with no diagnostic | 9 of 9 | tolerance table, negative controls | 9 | 1 | code verification (negative control) |
| NC2 | a2 | FB1 from the file against the library model with `steps = 2`: the comparison sees it | count of differing displacement bits `> 0` | the bit comparison is not vacuous | most | large | code verification (negative control) |
| NC3 | a1b | C1's reaction against the closed form with `mu` and `kappa` swapped | relative error `> 1e-2` | arithmetic 2 | 0.5 | 50 | code verification (negative control) |
| R1 | a1e | the report of FB1 has `analysis` = `nonlinear_static`, the keys of D2 and no `stress`; the `.vtu` has the point array `displacement`; `run_solid_case_file` refuses FB1's file at `nonlinear` naming `run_solid_case_any` | as stated | D1, D2 | as stated | 1 | code verification |
| G1 | a5 | the digests of `schema().to_json_schema()` and `intermediate_schema().to_json_schema()` (S0) equal R0's; the existing schema digest tests (`s1_schema_without_the_keys`, `s1_schema_without_the_new_keys`, `g_schema_and_page`) pass unedited | equal; pass | rule 3; finding 1 | equal | 1 | unchanged default output |
| B0 | a4 | record: the 15 case files of `tests/solid_cases/` and `tests/solid_cases_si/` run by `run_solid_case_any`; per file the digest of the report without `outputs` (a refused file: of its diagnostics) and of the bytes of the other files written, in order; against R0 | 30 of 30 equal | acceptance (a4); rule 3; tolerance table, "bit-identity of default output" | equal | 1 | unchanged default output |
| DOC1 | a1 | `docs/solid-case-file.md` names `[nonlinear]` and each key of D1 and `increments` (in backticks); `cargo test -p rcfd-cli --release --test docs_site` | all named; passes | brief (the page's section) | as stated | 1 | code verification |
| B1 | a4 | existing tests: `cargo test -p rcfd-api --release` `--lib`, `--test baseline_hashes`, `--test sb_solid_case`, `--test sb_solid_case_iterative`, `--test sb_solid_case_tet10_floor_adr0849`, `--test si_solid_case`, `--test si_solid_case_default_bits`, `--test f616_superelement_case`, `--test f616_superelement_case_default_bits`, `--test solid_case_reduction_keys_f889`, `--test solid_case_fan_blade_f593`, `--test solid_case_hyperelastic_f621`, `--test solid_case_hyperelastic_default_bits_f621` | all pass | rule 3; tolerance table, "bit-identity of default output" | pass | 1 | unchanged default output |
| FM1 | | `cargo fmt -p rcfd-api --check` (or `rustfmt --check` of the files touched on os error 206); `cargo clippy -p rcfd-api --all-targets -- -D warnings` | clean | rule 7 | clean | 1 | code verification |
| MP | | every committed `*.mutation.patch` of the repository applies (`git apply --check`) | all | the lead's note in the brief's launch | all | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case.

The refusals of RF. The base is the file of FB1; each row makes one change. The path; the line is that of the path's key in
the text, or of the table header named where the key is absent:

| # | Change | Path (line) |
|---|---|---|
| 1 | `[nonlinear]` without `steps` | `nonlinear.steps` (`[nonlinear]`) |
| 2 | `steps = 0` | `nonlinear.steps` |
| 3 | `steps = 2.5` | `nonlinear.steps` |
| 4 | an unknown key `line_search = true` | `nonlinear.line_search` |
| 5 | `factor = "lu"` | `nonlinear.factor` |
| 6 | `formulation = "bbar"` | `nonlinear.formulation` |
| 7 | `stabilisation = "rule_l"` | `nonlinear.stabilisation` |
| 8 | `stabilisation = "linear_stress"` without `formulation` | `nonlinear.stabilisation` |
| 9 | `stabilisation = "off"` with `formulation = "full"` | `nonlinear.stabilisation` |
| 10 | `residual_tolerance = 0.0` | `nonlinear.residual_tolerance` |
| 11 | `energy_tolerance = -1e-10` | `nonlinear.energy_tolerance` |
| 12 | `residual_tolerance = inf` | `nonlinear.residual_tolerance` |
| 13 | `max_iterations = 0` | `nonlinear.max_iterations` |
| 14 | `max_halvings = -1` | `nonlinear.max_halvings` |
| 15 | `indefinite_tangent = 1` | `nonlinear.indefinite_tangent` |
| 16 | `[analysis] type = "static"` added | `analysis` |
| 17 | `[solver] method = "direct"` added | `solver` |
| 18 | `[buckling]` added | `buckling` |
| 19 | `[reduction] interface = "xmax"` added | `reduction` |
| 20 | `[superelements.p] file = "p.cms"`, `set = "xmax"` added | `superelements` (`[superelements.p]`) |
| 21 | `formulation = "incompatible"` with `[materials.rubber] formulation = "bbar"` | `nonlinear.formulation` |
| 22 | `formulation = "incompatible"` on `element = "tet10"` | `nonlinear.formulation` (build) |

### Negative controls and planned mutations

Controls: NC1 (valid files are accepted), NC2 (the bit comparison sees a change of the step count), NC3 (the closed form sees a
misread material), FB5-D (the default factor refuses where the indefinite tangent passes). Mutations, each on a scratch copy of
the tree (`git archive` of the branch head) with its own target directory, the new test file run once for each (B0's file for
MU8):

| Id | Mutation (in `solid_case.rs`) | Must be caught by |
|---|---|---|
| MU1 (committed, rule 16) | the stabilisation rule not set on the model (it stays `Off`). Patch `crates/rcfd-api/tests/solid_case_nonlinear_f973.mutation.patch`, first line `# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test solid_case_nonlinear_f973 fb_file_against_library` | FB3, FB6 |
| MU2 | `residual_tolerance` and `energy_tolerance` swapped | FB1 |
| MU3 | `factor` ignored (always `envelope`) | FB2, FB3, FB6 |
| MU4 | `steps` read as 1 | FB1 to FB6, C2 |
| MU5 | `formulation = "incompatible"` read but not set on the blocks | FB3, FB5, FB6 |
| MU6 | `indefinite_tangent` ignored | FB5-I, FB6 |
| MU7 | the refusal of `[analysis]` with `[nonlinear]` removed | RF 16 |
| MU8 | without `[nonlinear]`, every Hex8 block given the incompatible formulation | B0 |

## Size

Size (agent): done; 0; 1; 2; 250000

(Expected done: the driver and the material exist; the schema does not change. No further registration expected. One heavy
run: H1. Two questions for the maintainer, both of scope: the other opt-ins of the driver and the stress at finite strain.)

## Decision rule

- **done** for F-973: the analysis reads, runs and refuses as registered (C1, C2, R1, RF and NC1 met), each bit test holds (FB1
  to FB6, H1, H2), a case without the keys is bit-identical (B0, B1), the schema's diff is additive only (G1: here empty), the
  page names the keys (DOC1), FM1 clean and each mutation is caught.
- **partial**: otherwise, with each miss recorded by rule 2 as a `*_known_miss` record with its limit, or a mutation not
  caught.
- **todo**: the analysis could not be built.

## What is not covered

- The keys of the other opt-ins of `NewtonOptions` and of the incompatible Hex8's mode update (open question 1);
  `indefinite_retry`, `inertia` and `retried` (F-842, ADR 0780 D1 to D4).
- Stress and strain at finite strain in the report and the `.vtu` (open question 2).
- A formulation per element set or per block (the formulation is set on every block of the mesh).
- Follower loads, the arc-length control, contact and history materials through the file.
- No CLI subcommand, no MCP tool (F-405), no Studio control.

## Open questions for the maintainer

1. **The other opt-ins of the driver.** `[nonlinear]` offers the steps, the four tolerances and counts, the factor and the
   indefinite tangent. Not offered: `line_search`, `stagnation`, `predictor_damping`, `predictor_backtracking`, `unsymmetric`
   and the model's incompatible-mode update and backtracking. Options: (a) a follow-up item that adds them to `[nonlinear]`,
   each with its refusals and a bit test; (b) add them on demand, as F-842 adds `indefinite_retry`; (c) never. Recommendation:
   (b): none is needed by a case in the roadmap today, and each is a small addition to the same table.
2. **Stress at finite strain.** The report and the `.vtu` of `[nonlinear]` have the displacement and the reactions only.
   Options: (a) a follow-up item that writes the Cauchy stress (and von Mises) at the integration points and the nodes from the
   driver's `element_second_piola_kirchhoff`, with a closed-form check on the uniaxial box of C1; (b) leave it. Recommendation:
   (a), before F-405 shows a nonlinear result in the CLI summary.

## Amendment 1 (2026-11-29): the supports of FB3 and FB5 and the names of the constraints, written before any test code and any run

Found while writing the test, before any of it was compiled or run. FB3 is registered with `divisions = [10, 1, 1]` and "support
as FB1", but FB1's pins `root_n0`, `root_n1` sit at `z = 0.05`, where a mesh with one cell through the height has no node: the
file would be refused at `node_sets.root_n0.box_min` and FB3 would not measure anything. FB5 says "two pins at `xmin`" without
naming them. Corrected set-ups (no limit changes; the models are otherwise as registered):

- **FB3**: the pins at the bottom edge of the root, `root_n0` the node `(0, 0, 0)` with `["y", "z"]` and `root_n1` the node
  `(0, 0.1, 0)` with `["z"]`, `root_x` on `xmin` with `["x"]` as before. The rigid motions are held as in FB1.
- **FB5**: `a_root` on `xmin` with `["x"]`, `b_pin0` the node `(0, 0, 0)` with `["y", "z"]`, `c_pin1` the node `(0, 0.05, 0)` with
  `["z"]`, `d_end` on `xmax` with `["x"]` and `value = -0.05`.
- **FB2** and **C1**: `a_xmin` on `xmin` `["x"]`, `b_ymin` on `ymin` `["y"]`, `c_zmin` on `zmin` `["z"]`, and the prescribed
  face `d_zmax` on `zmax` `["z"]` `value = -0.2` (FB2) or `d_xmax` on `xmax` `["x"]` `value = 0.2` (C1). C1's reaction is
  `reactions.d_xmax[0]` of the report.
- Node sets are boxes of half-width `1e-9` about the node, as in `cantilever_hex8.toml`.

## Addendum 1: results (2026-11-29)

Commits: the registration 06c9515a; the record B0 and S0 9e50baf2, whose constants come from the record run R0 on the
unchanged library (log `r0.log`); amendment 1 b478f03e; the code, the tests, the two case files and the page 9a36d8b0; the
committed mutation patch, this addendum and the proposal after them. Registered run: the four tests once at 9a36d8b0
(`run.log`); the heavy test once in the background (`heavy.log`); B0 and B1 `b1.log`; clippy `clippy.log`; mutations
`mutations.log`, `MU1.log` to `MU8.log` (script `mutate.py`, scratch copy `tree`, target `mut-target`). Logs in the scratch
folder. Run in release, Claude Opus 5.5.

### Measured

| # | Limit | Measured | Met |
|---|---|---|---|
| FB1 | `<= 1e-12`; bits recorded; increments equal | 0 and 0 (displacement, reactions); 0 of 567 components differ; 4 increments equal, report equal | met |
| FB2 | as FB1 | 0, 0; 0 of 375; 5 increments | met |
| FB3 | as FB1 | 0, 0; 0 of 132; 3 increments | met |
| FB4 | as FB1 | 0, 0; 0 of 1575; 2 increments | met |
| FB5-D | both fail, the file at `nonlinear` with the library's text, `singular tangent` | both fail with "solver newton: load step 1 of 10 (load factor 4.0625e-2 to 4.375e-2) after 5 halvings: singular tangent: pivot -4.0209e4 at node 22 component 0", the file at `nonlinear`, line 38 | met |
| FB5-I | as FB1; full load | 0, 0; 0 of 252; 10 increments, load factor 1 | met |
| FB6 | as FB1; full load | 0, 0; 0 of 2187; 10 increments, load factor 1 | met |
| H1 | as FB1; full load; time reported | 0, 0; 0 of 14739 displacement and 0 reaction components differ; 10 increments, load factor 1; file run 28.9 s, library run 22.3 s, 51.2 s in all | met |
| H2 | `<= 3e-8`, `<= 1.6e-7` | `R/mu` 0.3393762740, 1.17e-8 relative; `w_c` 0.0624530812, 1.85e-8 relative | met |
| C1 | `<= 1e-8` | 5.56e-13 (reaction 4.493526855118e5 against `P_11 A` 4.493526855116e5) | met |
| C2 | as stated | 4 increments at 0.25, 0.5, 0.75, 1, no halvings, the counts consistent | met |
| RF | 22 of 22 | 22 of 22, each at its registered key and line | met |
| NC1 | 9 of 9 | 9 of 9 | met |
| NC2 | `> 0` | 551 of 567 components differ | met |
| NC3 | `> 1e-2` | 0.458 | met |
| R1 | as stated | the keys of D2, no `stress`, `name` newton, `factor` envelope; the `.vtu` has `displacement`; `run_solid_case_file` refuses at `nonlinear` naming `run_solid_case_any` | met |
| G1 | equal; pass | S0 equal to R0 (`0xa82e677d48228c0a`, `0xe1b90d687607e8d0`); `f616_superelement_case_default_bits` 2 passed, `solid_case_reduction_keys_f889` 12 passed, `solid_case_fan_blade_f593` 4 passed (1 ignored), unedited | met |
| B0 | 30 of 30 | 30 of 30 | met |
| DOC1 | all named; passes | none missing; docs_site passed after this addendum (see the report) | met |
| B1 | all pass | `--lib` 160 passed (4 ignored); baseline_hashes 3 (1 ignored); sb_solid_case 8 (4 ignored); sb_solid_case_iterative 3 (1 ignored); sb_solid_case_tet10_floor_adr0849 2; si_solid_case 5; si_solid_case_default_bits 1; f616_superelement_case 6; f616_superelement_case_default_bits 2; solid_case_reduction_keys_f889 12; solid_case_fan_blade_f593 4 (1 ignored); solid_case_hyperelastic_f621 4 (1 ignored); solid_case_hyperelastic_default_bits_f621 1; no failure | met |
| FM1 | clean | `cargo fmt -p rcfd-api --check` cannot start (os error 206); `rustfmt --check` of the three Rust files touched: clean; clippy `-D warnings`: clean | met |
| MP | all apply | the 117 committed patches and the new one apply (`git apply --check`) | met |

The 16^3 run reproduces the IN-F values of ADR 0694 to their eight digits, and the file gives the bits of the library. Examples
of the refusals (`run.log`): `nonlinear.steps` at line 39, "0 outside [Some(1), Some(1000000)]"; `nonlinear.stabilisation` at
line 40, "applies to formulation = incompatible"; `nonlinear.formulation` at line 40, "incompatible is a Hex8 formulation:
block 0 holds Tet10 elements"; `solver` at line 44, "does not apply with [nonlinear] (the driver factors by
nonlinear.factor)".

### Mutations

| Id | Caught by |
|---|---|
| MU1 stabilisation not set (committed) | FB3 (9.99e-8), FB6 (the file run inverts element 475) |
| MU2 the two tolerances swapped | **not caught**: every row met |
| MU3 factor always envelope | FB2, FB3, FB6 (the residuals of the increments differ; the displacement bits agree) |
| MU4 steps read as 1 | FB1 to FB4 and FB5-I (the increment counts), FB3 (4.6e-12), C2 |
| MU5 incompatible not set | FB3 (0.629), FB5-D (another text), FB5-I, FB6 (0.198) |
| MU6 indefinite tangent ignored | FB5-I (the file fails at load step 1); FB6 did not see it (the `8^3` block needs no indefinite factor, as ADR 0719 found) |
| MU7 the refusal of `[analysis]` removed | RF 16 |
| MU8 incompatible on every Hex8 block without `[nonlinear]` | B0 (1 of 30 equal) |

Seven of eight caught. **MU2 was not caught.** Diagnosis: FB1 sets `residual_tolerance = 1e-9` and `energy_tolerance =
1e-12` so that a swap would matter, but Newton's method with the consistent tangent converges quadratically, so the iterate at
which the residual first falls below 1e-9 is also the first at which the energy falls below 1e-12, and the swapped options stop
at the same iterate. The test cannot see the swap on this model; a model with a slow final convergence, or tolerances many
orders apart, would. No registered row is changed and no test is added after the run.

### Deviations

- Amendment 1 corrected the supports of FB3 and FB5 before any test code (FB3's pins at mid-height do not exist on a mesh with
  one cell through the height).
- MU6 was registered as caught by FB5-I and FB6; FB5-I caught it, FB6 did not.
- The first clippy run overlapped by a few seconds the edit of the worktree that made the committed patch (the edit was undone
  at once); clippy is run again on the final tree.
- The first start of the mutation script stopped at its `tar` call before any mutation was applied or run; it was started again
  with the call fixed.

### Not run, not done

The whole workspace suite and whole-crate integration runs (rule 7: the lead's). MU2 was not caught. No digest constant or
golden needs re-recording: `schema()` and `intermediate_schema()` are unchanged (G1), so the additive class is not used.

### Size

Size (agent): partial; 0; 1; 3; about 240000

### Decision

**partial** by the registered rule: every check of the table met (the analysis reads, runs and refuses as registered; each bit
test holds, the 16^3 block of ADR 0694 among them; a case without the keys is bit-identical; the schema's diff is empty), but
one of the eight mutations (MU2, the swap of the two tolerances) was not caught, and the rule asks that each mutation be caught.

## Open questions for the maintainer (from the results)

3. **MU2.** Options: (a) accept the result as done, since the miss of MU2 is a property of the test model (quadratic
   convergence) and every registered check met; (b) a follow-up registration under F-973 (rule 13) with a model on which the
   two tolerances stop Newton at different iterates, the item partial until it is caught; (c) keep partial with no further
   work. Recommendation: (b), small and fast; F-405 does not wait on it.

## For the lead: roadmap entries

> F-973 status partial.

> ADR 0867, 2026-11-29, partial: the solid case file gains the opt-in table [nonlinear] (its own schema, nonlinear_schema(); schema() and intermediate_schema() unchanged; run by run_solid_case_any): steps, max_iterations, residual_tolerance, energy_tolerance, max_halvings, factor (envelope or supernodal), indefinite_tangent, formulation = incompatible with its stabilisation rule, on the hyperelastic material of ADR 0864, and a list of increments in the report; file runs equal library runs in bits on six models and the 16^3 punch block of ADR 0694 (R/mu 0.3393762740, w_c 0.0624530812, 1.2e-8 and 1.8e-8 from IN-F), the uniaxial closed form within 5.6e-13, 22 refusals at key and line, the 15 existing case files bit-identical; 7 of 8 mutations caught (the swap of the two tolerances was not).

> F-973 gap: Every registered check met: the table reads, runs and refuses as registered, file runs equal library runs in bits (the 16^3 block among them), cases without it are bit-identical, the schema is unchanged. Missing: one mutation, the swap of residual_tolerance and energy_tolerance, was not caught, because Newton converges quadratically on the test model and both tolerances stop it at the same iterate (ADR 0867 question 3).

> Follow-up proposed: Solid case file: the stress at finite strain in the report and the .vtu of [nonlinear]. Deps F-973. Acceptance: Every limit not stated here is registered in the ADR before the run. The report and the .vtu of the nonlinear static analysis carry the Cauchy stress and its von Mises value at the nodes and the elements, from the second Piola-Kirchhoff stress of the driver; on the uniaxial neo-Hookean box of ADR 0867 C1 the Cauchy stress is within 1e-8 of the closed form tau_11/J; a case without [nonlinear] gives every result bit-identical.

The same entries are in `docs/roadmap/proposals/0867-F-973.json`.

## Answers of the maintainer (2026-11-29), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

1. Q1: option (b). The other NewtonOptions opt-ins are added on demand.
2. Q2: option (a). F-1011, the stress at finite strain in the report and the `.vtu`.
3. Q3: option (b). A further registration under F-973, ADR 0870, with a model where the two tolerances stop Newton at
   different iterates.

Merged at 52336c4e and pushed at 9a7b3da4. F-973 is written partial, as proposed.
