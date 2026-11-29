# ADR 0866: F-403 registration, part 2: cyclic modes, harmonic response, linear transient, constraints, supports and properties in the solid case file

Status: **REGISTERED 2026-11-29, written before any code of F-403 part 2 and before any run of its checks.** Before this
text no library or test code of this part was written and nothing of it was compiled or run: the files under "What was
read" were read and the arithmetic below was taken from closed forms and from numbers recorded in earlier ADRs. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f403-solid-case-cyclic-harmonic-transient.md` ([the brief](briefs/f403-solid-case-cyclic-harmonic-transient.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f403-solid-case-cyclic-harmonic-transient`, at the brief's commit 15c8e938. Scratch folder
`E:/projects/cfd/w49i-work/f403-solid-case-cyclic-harmonic-transient-scratch`. It is the second registration under F-403
(rule 13), as the lead's answer to question 1 of [ADR 0863](0863-f403-registration-solid-case-buckling-prestress-rotating.md)
took it; stub [ADR 0306](0306-solid-case-file-intermediate-analyses.md); the file it extends:
[docs/solid-case-file.md](../solid-case-file.md).

## The item

The acceptance of F-403 (read from `docs/roadmap.json` by a script), unchanged, and its clauses as ADR 0863 numbered them:
(c1) each new analysis from a file has the bits of the library run, limit 1e-12, expected identical; (c2) closed forms
from files: (c2a) the Euler column, (c2b) the rotating radial bar, (c2c) a Campbell table, (c2d) the ring at harmonic
index 2 (ADR 0297), (c2e) the resonance peak (ADR 0302), (c2f) the free vibration of the bar (ADR 0301), (c2g) the skew
roller (ADR 0296); (c3) refusals with the key and the line: (c3a) an unknown key, (c3b) an analysis lacking a required
table, (c3c) a harmonic index above N/2, (c3d) a speed list that is not increasing, (c3e) a property naming a missing set;
(c4) every solid case file of the tests gives the same report and `.vtu` bytes; (c5) no flow case key, CLI help, MCP tool
list, hash table or golden changes.

ADR 0863 met c1, c2a to c2c, c3a, c3b, c3d, c4 and c5 for buckling, pre-stressed modes and rotating modes. **This
registration covers the rest: c1 for the new analyses and model data, c2d to c2g, c3a and c3b for the new tables, c3c,
c3e, c4 and c5.**

## What was read

AGENTS.md, the rules (version 6) and the brief in full; ADR 0863 in full; ADR 0306 in full; `docs/solid-case-file.md` in
full; the roadmap entries of F-393, F-394, F-398, F-399 (by a script). The registered rows and results of the library:
[ADR 0386](0386-f394-registration-cyclic-symmetry-sector-statics-and-harmonic-modes.md) C1 (thin ring, k = 2, limit 0.02,
measured 4.40e-4), [ADR 0389](0389-f398-registration-linear-transient-newmark-generalised-alpha.md) A1 to A4 (limits 1e-9,
1e-10, 0.05, 1.9; measured 9.1e-15, 2.5e-14, 2.57e-3 / 6.64e-4, 1.997),
[ADR 0391](0391-f399-registration-harmonic-response-by-mode-superposition.md) A1, A2, A4 (limits 1e-8, 1e-6 rad, 0.005;
measured 0, 5.8e-15, 1.25e-5 / 9.15e-4), [ADR 0296](0296-linear-multi-point-constraints-rigid-sets-elastic-supports.md) S1
and K1 (limits 1e-10; measured 7.2e-16, 1.5e-14). Code: `crates/rcfd-api/src/solid_case.rs` (`parse_toml_in`,
`split_intermediate`, `intermediate_schema`, `intermediate_errors`, `mesh`, `build`, `formulations`, `other_entry`,
`run_solid_case_any`, `CaseRun`, `point_arrays_vtu`, `write_report_any`); `rcfd-fem`: `model.rs` (`Constraint::linear`,
`rigid_set`, `cyclic`, `LinearTerm`, `ElasticSupport`), `mesh.rs` (`SolidFormulation`, `set_block_property`), `hex20.rs`
(`upgrade_to_hex20_mapped`), `cyclic.rs` (`modal_analysis_harmonic`, `HarmonicModes`, `SectorMode`), `harmonic.rs`
(`ModalBasis`, `ModalDamping`, `HarmonicLoad`, `HarmonicOptions`, `HarmonicSolver`, `HarmonicResponse`), `transient.rs`
(`Method`, `TransientOptions`, `LoadHistory`, `LoadTable`, `Integrator`); the library tests `si_cyclic.rs`
(`polar_sector`, `c1_to_c3_thin_ring_in_plane_bending`, `r3_harmonic_above_half_refused`), `si_mpc.rs` (`skew_model`,
`skew_exact`, `s1_skew_roller`, `k1_bar_on_an_end_spring`, `rigid_model`), `si_transient.rs` (`bar_model`, `free_run`,
`period_error`, `amplitude`, `a1_to_a4_newmark_free_vibration`), `si_harmonic.rs` (`bar_model`, `b40`, `closed_tip`,
`a1_a2_a3_resonance_of_the_first_mode`, A4); `crates/rcfd-api/tests/si_solid_case.rs` and `si_solid_case_default_bits.rs`.

Findings that shape the design (both from ADR 0863, still true):

1. `schema()` and its digests are goldens; so every new table is a top-level table taken out before `schema()` checks the
   file and checked by `intermediate_schema()` (ADR 0863 D1, kept by the lead's answer to its question 2). A key inside
   `[mesh]` would change `schema()`; so the mesh map is a table of its own (D1), not a key of `[mesh]`.
2. `SolidOutcome`, `SolidAnalysis` and `IntermediateAnalysis`'s users stay as they are: the new analyses get their own
   enum and a new variant of the `#[non_exhaustive]` `CaseRun`, and ADR 0863's functions are not changed beyond one call
   each where the new tables join them (the split, the schema, the refusals, the run entry). Another agent (F-973, ADR
   0867) adds to the same file at the same time; the new code is in functions and tables of its own.

## Arithmetic before this registration

1. **Ring** (ADR 0386 C1, reused): `R = 1`, `T = 0.05`, `W = 0.1`, `N = 12`, `E = 2e11`, `nu = 0`, `rho = 7850`; the sector
   is the box `(r, phi, z)` from `(R - T/2, 0, -W/2)`, lengths `(T, 2 pi/N, W)`, divisions `[1, 6, 1]`, mapped to `(r cos
   phi, r sin phi, z)` with Hex20 mid-edge nodes placed by the map; cyclic low `ymin`, high `ymax`, axis z; no other
   constraint. `omega_2^2 = E T^2 n^2 (n^2 - 1)^2/(12 rho R^4 (n^2 + 1))` with `n = 2`: `2e11 x 2.5e-3 x 4 x 9/(12 x 7850 x
   5) = 1.8e10/4.71e5 = 3.8217e4 (rad/s)^2`. The file builds the same mesh (D1), so the estimate is the library's 4.40e-4.
   In the file the box origin is `[0.975, 0.0, -0.05]` and `lengths = [0.05, 0.5235987755982988, 0.1]` (`pi/6` written to
   the last digit).
2. **Resonance bar B40** (ADR 0391, reused): `hex_box([0, 0, 0], [1, 0.04, 0.04], [40, 1, 1])`, `nu = 0`, `all` held in y,
   z, `xmin` in x; 10 modes, `tolerance = 1e-12`, `backward`; `Ratio(0.01)`; static correction on. H1: the load `M phi_1`
   at `omega_1 = sqrt(lambda_1)` gives at the tip `abs(X)/(abs(x_s)/(2 zeta)) = 1` (only mode 1 is excited, and the
   correction of a load in the span of the basis is 0); H2: phase lag `pi/2`. H3: the tip force `F = 1 N` (0.25 N on each
   node of `xmax`), `Ratio(0)`, at `s = 0.5, 1.5` of `omega_1`: `F tan(k L)/(E A k)`, `k = omega/c`, `c = sqrt(E/rho) =
   5047.5 m/s`; library 1.25e-5 and 9.15e-4.
3. **Free bar** (ADR 0389, reused): `hex_box([0, 0, 0], [1, 0.1, 0.1], [20, 1, 1])`, `nu = 0`, `all` in y, z, `xmin` in x;
   `u_0 = phi_1` (the discrete eigenvector), `v_0 = 0`, average acceleration, `omega_1 dt = 0.2` and `0.1`, `ceil(100 x 2
   pi/(omega_1 dt))` = 3142 and 6284 steps. Here `omega_1 = sqrt(lambda_1)` of the modal result (the library test took
   the Rayleigh quotient of `phi_1`; they differ by the square of the eigen residual, about 1e-20).
4. **Skew roller** (ADR 0296 S1, reused): `hex_box([0, 0, 0], [1, 0.5, 0.4], [4, 2, 2])` turned by 30 degrees about z,
   `E = 2e11`, `nu = 0.3`; `u.n = 0` on `xmin` with `n = (cos 30, sin 30, 0)` and on `ymin` with `n = (-sin 30, cos 30,
   0)`; `u_z = 0` on `zmin`; traction `1e6 (cos 30, sin 30, 0)` on `xmax`: the rotated uniaxial field is exact for Hex8.
5. **Spring bar** (ADR 0296 K1, reused): `hex_box([0, 0, 0], [1, 0.1, 0.1], [10, 1, 1])`, `nu = 0`; a spring of `k/4 =
   1.25e8 N/m` in x at each node of `xmin`, `u_y = 0` on `ymin`, `u_z = 0` on `zmin`, `2500 N` in x at each node of
   `xmax`: tip `F (1/k + L/(E A)) = 1e4 (2e-9 + 5e-10) = 2.5e-5 m`.

## Design

### D1. Model data: five tables of their own

Checked by `intermediate_schema()` (new fields), taken out before `schema()` as ADR 0863's tables are; a file without them
takes the path it took before. Named tables in ascending order of their names.

- `[mesh_map]`: `kind` = `polar` or `rotate_z` (required); `angle` (degrees, `rotate_z` only, required there); `hex20`
  (default `false`): the Hex8 box upgraded to Hex20 with every node (corners and mid-edge nodes) placed by the map
  (`rcfd_fem::hex20::upgrade_to_hex20_mapped`). `polar` reads the box point `(r, phi, z)` (phi in radians) as `(r cos phi,
  r sin phi, z)`; `rotate_z` turns the point by `angle` about z: `(c x - s y, s x + c y, z)` with `c, s` of
  `angle.to_radians()`. Without `hex20` the nodes of the box are moved by the map and the blocks and sets kept. Node sets
  by box (`[node_sets.<name>]`) select on the mapped nodes. Refused: with `source = "file"` or `generator = "fan_blade"`
  (path `mesh_map`); `hex20` with an element other than `hex8` (path `mesh_map.hex20`); `polar` with an inner radius
  `origin[0] <= 0` (path `mesh_map.kind`); `angle` with `polar` or missing with `rotate_z` (path `mesh_map.angle`).
- `[linear_constraints.<name>]`: `set` (a node set, required), `direction` (3 numbers, required, finite, not zero),
  `value` (length, default 0): at every node `a` of the set, `n_x u_x + n_y u_y + n_z u_z = value`, the components with
  `n_i = 0` left out of the terms (`Constraint::linear`), `n` as written (not normalised). A skew roller is one of them.
- `[rigid_sets.<name>]`: `set` (a node set, required), `reference` (3 lengths, required): `Constraint::rigid_set`.
- `[supports.<name>]`: `kind` = `spring` (default: `set` a node set, `component` = `x`/`y`/`z` required, `stiffness` in
  N/m per node) or `foundation` (`set` a surface set, `stiffness` in Pa/m); `stiffness` a plain positive number, required.
- `[cyclic]`: `low`, `high` (surface sets, default `ymin`, `ymax`, the faces `phi = 0` and `phi = alpha` of a polar map),
  `axis` (default `[0, 0, 1]`), `origin` (default 0), `sectors` (integer >= 2, required): `Constraint::cyclic`. It is the
  model data of `[cyclic_modal]` and is refused without it (path `cyclic`, `requires [cyclic_modal]`).
- `[properties.<name>]`: `element_set` (required), `formulation` = `full` (default) / `bbar` / `incompatible`: the block
  property `BlockProperty::Solid { formulation }` on every block that holds an element of the set; the set must hold each
  such block whole, and the block must not already have a property (the `bbar` of a hyperelastic material, ADR 0864).
- Refusals of the model data, each with its key and line: a set that does not exist (`<table>.<name>.set`, or
  `properties.<name>.element_set`: c3e); a zero or non-finite direction (`linear_constraints.<name>.direction`); a
  stiffness that is not positive (`supports.<name>.stiffness`); a spring without `component` or a foundation with one; the
  library's refusal of a constraint or support at the table's path.

The constraints are added after the `[constraints.<name>]` of the case, in this order: linear constraints, rigid sets,
the cyclic constraint; the supports after them; the properties right after the hyperelastic formulations, before the
model is made.

### D2. Three analyses, at most one per case together with ADR 0863's three

- `[cyclic_modal]`: `harmonics` (list of integers >= 0, required, strictly increasing), `modes` (per harmonic, default 2),
  `tolerance` (1e-10), `residual_test` (`relative` default / `backward`). Run: `modal_analysis_harmonic(model, &[], k,
  &options)` for each `k`. Requires `[cyclic]` (c3b: path `cyclic`, line of `[cyclic_modal]`). An index `k > N/2` is
  refused at `cyclic_modal.harmonics`, its line, naming the index, `N` and `N/2` (c3c). Report: `analysis` =
  `cyclic_modal`, `sectors`, and per harmonic `harmonic`, `multiplicity`, `eigenvalues`, `values`, `frequencies`,
  `pair_splits`, `residuals`, `iterations`, `shift`. No `.vtu` (an explicit `output.vtu` is refused: the sector modes are
  complex pairs; not covered).
- `[harmonic]`: the modal basis of the lowest `modes` (default 10) with `tolerance` and `residual_test`
  (`ModalBasis::from_result(modal_analysis(..))`), `damping_ratio` (zeta, plain number >= 0, default 0:
  `ModalDamping::Ratio`), `static_correction` (default `true`), `load` = `model` (default: the case's loads,
  `HarmonicLoad::from_model`; at least one `[loads.<name>]` required, c3b) or `mode` (the real load `M phi_m` of mode
  `mode` of the basis, default 1, with the consistent mass), `frequencies` (angular, required, positive, strictly
  increasing), `relative_to_mode` (default 0: `frequencies` in rad/s; `m >= 1`: in multiples of `omega_m = sqrt(lambda_m)`
  of the basis). Run: `HarmonicSolver::new(..).sweep(load, omegas)`. Report: `analysis` = `harmonic`, `omegas`, the basis
  `eigenvalues` and `frequencies`, per omega the `peak` (largest amplitude over the equations, its node, component and
  phase). `.vtu`: point arrays `re_<j>` and `im_<j>` per omega (3 per node).
- `[transient]`: `time_step` (required, positive), `relative_to_mode` (default 0: seconds; `m >= 1`: `dt = time_step /
  omega_m`), `steps` (integer >= 1, required), `method` = `newmark` (default, `beta` 0.25, `gamma` 0.5) or
  `generalised_alpha` (`rho_inf`, default 1); `initial` = `rest` (default) or `mode` (`u_0 = amplitude phi_mode`, `v_0 =
  0`; `mode` default 1, `amplitude` default 1); the modal analysis that gives `phi` and `omega` has `modes` (default the
  larger of `mode` and `relative_to_mode`), `tolerance`, `residual_test`. The case's loads, if any, act with the factor 1
  over the whole run (`LoadHistory::model_loads` with `LoadTable::constant(1, 0, t_end)`). Run: `Integrator::new`,
  `start(0, u_0, v_0)`, then `step()` `steps` times. Outcome and report: per step (step 0 included) `time`, `kinetic`,
  `strain` and, with `initial = "mode"`, the modal coordinate `q = phi^T M u` and `p = phi^T M v`; the last displacement
  and velocity. `.vtu`: `displacement` and `velocity` of the last step.
- Refusals of the analyses: two of the six analysis tables (path of the second in name order); `[analysis]` with one
  (path `analysis`); `[reduction]` or `[superelements.<name>]` with one; frequencies or harmonics not increasing (the key,
  naming the index); a non-positive time step; `rho_inf` outside `[0, 1]`; `mode` or `relative_to_mode` above `modes`;
  `beta`/`gamma` with `generalised_alpha` and `rho_inf` with `newmark`; `run_solid_case_file` and `run` with one (path of
  the table, naming `run_solid_case_any`).

### D3. The run

`SolidSetup` gains `pub dynamic: Option<DynamicAnalysis>` (`None` for every file without the tables). `run_dynamic(setup)
-> Result<DynamicRun, Vec<Diagnostic>>` and the new variant `CaseRun::Dynamic` of `run_solid_case_any`; the static and
modal runs of a case with only the model data of D1 are the runs they were (`run_solid_case_file`), on the
transformation path of the library where a linear constraint, rigid set or support is present. `format` stays
`rcfd-solid-report/1`.

## Checks

New tests in `crates/rcfd-api/tests/si_solid_case_dynamic.rs`, the case files in `crates/rcfd-api/tests/solid_cases_si/`
(ADR 0863 amendment 1), refusal texts parsed in memory. Release profile, each registered run once:
`cargo test -p rcfd-api --release --test si_solid_case_dynamic --test si_solid_case_dynamic_default_bits -- --nocapture
--test-threads=1`. The bit measure is ADR 0438's: largest `|a - b| / max |b|` over every value compared, the bits compared
as well. "The library" below is the same model built by `rcfd-fem` calls in the test, with the numbers of the file.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| B1 | c1 | `cyclic_ring.toml` (arithmetic 1, harmonics `[0, 2, 3]`, 2 modes, backward, 1e-12) against the library: per harmonic eigenvalues, values and both parts of every mode | 1e-12, identical | acceptance of F-403 | 0 | inf | code verification |
| B2 | c1 | `harmonic_bar_mode.toml` (H1 set-up) and `harmonic_bar_tip.toml` (H3 set-up) against `HarmonicSolver::sweep` by library calls: `re`, `im` of every response | 1e-12, identical | acceptance | 0 | inf | code verification |
| B3 | c1 | `transient_bar.toml` (`omega dt = 0.2`, 3142 steps) against `Integrator` by library calls: the energies and `q`, `p` of every step, the last displacement and velocity | 1e-12, identical | acceptance | 0 | inf | code verification |
| B4 | c1 | `skew_roller.toml`, `spring_bar.toml`, `rigid_end.toml` (hex8 `[20, 2, 2]` box `[2, 0.1, 0.1]` clamped at `xmin`, rigid set `xmax` about `[2, 0.05, 0.05]`, tip traction) and `incompatible_cantilever.toml` (hex8 `[10, 2, 2]` cantilever, `[properties.all] formulation = "incompatible"`) against `solve_static` of the library model: displacement | 1e-12, identical | acceptance | 0 | inf | code verification |
| C1 | c2d | `cyclic_ring.toml`, k = 2: `abs(values[0]/omega_2^2 - 1)` | <= 0.02 | ADR 0386 C1 (F-394) | 4.4e-4 | 45 | solution verification |
| H1 | c2e | `harmonic_bar_mode.toml` (load `M phi_1`, `frequencies = [1.0]`, `relative_to_mode = 1`, zeta 0.01): at the tip `abs(abs(X)/(abs(x_s)/(2 zeta)) - 1)`, `x_s` the static response of the same load by `solve_static_with` | <= 1e-8 | ADR 0391 A1 (F-399) | ~1e-11 | 1e3 | code verification |
| H2 | c2e | the same: `abs(arg(x_s) - arg(X) - pi/2)` at the tip (wrapped) | <= 1e-6 rad | ADR 0391 A2 | ~1e-14 | 1e8 | code verification |
| H3 | c2e | `harmonic_bar_tip.toml` (tip force 1 N, zeta 0, `frequencies = [0.5, 1.5]`, `relative_to_mode = 1`): `abs(abs(X_tip)/(F tan(kL)/(EAk)) - 1)` at each | each <= 0.005 | ADR 0391 A4 | 1.25e-5, 9.15e-4 | 5.5 to 400 | solution verification |
| T1 | c2f | `transient_bar.toml` and `transient_bar_fine.toml` (`omega dt = 0.2`, 3142 steps; `0.1`, 6284 steps): `abs(A_N/A_0 - 1)`, `A = sqrt(q^2 + (p/omega_1)^2)` | each <= 1e-9 | ADR 0389 A1 (F-398) | ~1e-14 | 1e5 | code verification |
| T2 | c2f | the same runs: `max_n abs(E_n/E_0 - 1)` | each <= 1e-10 | ADR 0389 A2 | ~3e-14 | 3e3 | code verification |
| T3 | c2f | the same runs: the period error from the zero crossings of `q` (ADR 0389 A3) against `(omega dt)^2/12`: `abs(e/(Omega^2/12) - 1)` | each <= 0.05 | ADR 0389 A3 | 2.6e-3, 6.6e-4 | 19, 75 | code verification |
| T4 | c2f | `log2(e(0.2)/e(0.1))` | >= 1.9 | ADR 0389 A4 | 1.997 | | code verification |
| S1 | c2g | `skew_roller.toml`: `abs(u - u_exact)_inf / abs(u_exact)_inf` (arithmetic 4) | <= 1e-10 | ADR 0296 S1 (F-393) | 1e-15 | 1e5 | code verification |
| K1 | c2g | `spring_bar.toml`: at every `xmax` node `abs(u_x - F (1/k + L/(E A)))/(F (1/k + L/(E A)))` | <= 1e-10 | ADR 0296 K1 | 1.5e-14 | 6e3 | code verification |
| R1 | c3a | `[harmonic]` with `frequency = [..]`, `[mesh_map]` with `angel = 30.0`, `[supports.s]` with `stifness`: path and line of the key, `unknown setting` | as stated | acceptance | D1, D2 | | code verification |
| R2 | c3b | `[cyclic_modal]` without `[cyclic]`: path `cyclic`, line of `[cyclic_modal]`; `[harmonic]` (load `model`) without a load: path `loads`, line of `[harmonic]`; `[cyclic]` without `[cyclic_modal]`: path `cyclic` | as stated | acceptance | D1, D2 | | code verification |
| R3 | c3c | `cyclic_ring.toml` with `harmonics = [0, 7]` (N = 12): path `cyclic_modal.harmonics`, line of `harmonics`, message naming 7 and 12; with `harmonics = [6]` accepted by the reader | as stated | acceptance | D2 | | code verification |
| R4 | c3e | `[properties.p] element_set = "blade"`: path `properties.p.element_set`, its line, naming `blade`; also `[linear_constraints.l] set = "nowhere"` at `linear_constraints.l.set` | as stated | acceptance | D1 | | code verification |
| R5 | D1, D2 | one text each: `[harmonic]` and `[transient]` together; `[analysis]` with `[transient]`; `[buckling]` with `[harmonic]`; `[mesh_map]` with `source = "file"`; `hex20` with `tet10`; `frequencies` not increasing; `time_step = 0`; `direction = [0, 0, 0]`; a spring without `component`; `output.vtu` with `[cyclic_modal]`; `run_solid_case_file` of `transient_bar.toml` naming `run_solid_case_any` | as stated | D1, D2 | D1, D2 | | code verification |
| D1 | c4 | every file of `tests/solid_cases/` (nine) and of `tests/solid_cases_si/` of the base (six, ADR 0863) run into a temporary folder: FNV-1a 64 of the report without `outputs`, of the `.vtu` bytes and of the Campbell CSV, against the digests of the same test on a `git archive` copy of 15c8e938, recorded in amendment 1 before any library line (`crates/rcfd-api/tests/si_solid_case_dynamic_default_bits.rs`, the API of 15c8e938 only) | equal | acceptance of F-403 | equal | | unchanged default output |
| D2 | c5 | unedited existing tests pass: `rcfd-api` `si_solid_case`, `si_solid_case_default_bits`, `sb_solid_case`, `sb_solid_case_iterative`, `f616_superelement_case`, `f616_superelement_case_default_bits`, `solid_case_fan_blade_f593`, `solid_case_reduction_keys_f889`, `physics_schema`, `case_hashes_w48u`, `w48v_case_hashes`, `rules_w19c`, `baseline_hashes`; `rcfd-cli` `cli`; `rcfd-mcp` `tool_list_f275`; `rcfd-runner` `--lib r1_f990` | all pass, none edited | acceptance; rule 3 | pass | | unchanged default output |
| D3 | c5 | `git diff 15c8e938 --stat` lists only `solid_case.rs`, `docs/solid-case-file.md`, the new tests, case files and patch, this ADR and the proposal file | as stated | brief, files owned | as stated | | unchanged default output |

### Negative controls

| Id | Control | Expected |
| --- | --- | --- |
| N1 | B4's measure for `skew_roller.toml` against the library model with the normals at 31 degrees (ADR 0296 N6) | above 1e-6 |
| N2 | H3 with `static_correction = false` at `s = 0.5`, in memory (ADR 0391 A5) | above 0.01 |
| N3 | `cyclic_ring.toml` without `hex20` (Hex8, in memory): C1's measure | above 0.02 (Hex8 locks in bending) |

### Mutations (rule 16)

Run on a scratch copy (`git archive` of the branch in the scratch folder), each once; MU1 also committed as
`crates/rcfd-api/tests/si_solid_case_dynamic.mutation.patch` with
`# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test si_solid_case_dynamic r3`.

| Id | Mutation (in `solid_case.rs`) | Expected to be caught by |
| --- | --- | --- |
| MU1 | the bound of the harmonic index `k > N/2` read as `k > N` | R3 |
| MU2 | the direction of a linear constraint read as `(n_y, n_x, n_z)` | S1, B4 |
| MU3 | `beta` and `gamma` exchanged | B3, T1 to T3 |
| MU4 | `relative_to_mode` ignored in `[harmonic]` | H1, H3 |
| MU5 | `static_correction` ignored (always false) | H3, B2 |
| MU6 | `incompatible` read as `full` | B4 |
| MU7 | a property naming a missing set skipped silently | R4 |
| MU8 | the `hex20` of the mesh map ignored | C1, B1 |
| MU9 | the spring stiffness doubled | K1, B4 |

## Size

Size (agent): done; 0; 0; 1; 200000

## Decision rule

- **done for F-403**: with ADR 0863's part (done for its part), B1 to B4, C1, H1 to H3, T1 to T4, S1, K1, R1 to R5 and D1
  to D3 met on the single run, N1 to N3 as expected, every mutation caught, no amendment after a run except amendment 1
  (the base digests of D1, before the code).
- **partial**: any of them missed (kept as a `*_known_miss` record with the limit intact), a mutation not caught, a check
  met only after an amendment made after its run, or a clause left out.

## What is not covered

The `.vtu` of the cyclic sector modes and their expansion to the full rotor; cyclic statics and rotating sector modes;
reference loads and motions of a rigid set's reference point; linear constraints between different nodes (the file's
form is one node at a time along a direction); time-dependent load tables of the transient (the loads act with the
factor 1 from `t = 0`, a step load), Rayleigh damping of the transient, a restart from a saved state, output of every
step's field; force harmonics of a record; beam and shell sections and thicknesses (the file has no beam or shell
elements; the solid properties are the formulations). The CLI subcommand and MCP tools are F-405's.

## Open questions for the maintainer

1. **What the file leaves out (above).** Options: (a) leave them to F-405 or to items it names when a user of the CLI asks
   for them; (b) add them under F-403 now. Recommendation: (a): the acceptance of F-403 is covered without them. Not
   taken here (rule 6: scope).

## Amendment 1 (2026-11-29): the base digests of D1, before any library line

Written after the base run that D1 names and before any library line of this part; no other check of this registration
has run. `crates/rcfd-api/tests/si_solid_case_dynamic_default_bits.rs` (the API of 15c8e938 only) was run once on a `git
archive` copy of 15c8e938 in the scratch folder (`cargo test -p rcfd-api --release --test
si_solid_case_dynamic_default_bits -- --nocapture`, log `base_d1.log`; it failed, as it had to, against the zero
constants it then held). Its fifteen rows of digests (FNV-1a 64 of the report without `outputs`, of the `.vtu` and of the
`.csv`) are now the constants of that file; the nine of `tests/solid_cases/` equal those of ADR 0863 amendment 1. D1 on
the branch compares with these, equal.

## Addendum 1: results (2026-11-29)

The registered run was made once, at 29e73d26 (`cargo test -p rcfd-api --release --test si_solid_case_dynamic --test
si_solid_case_dynamic_default_bits -- --nocapture --test-threads=1`, log `run1.log` in the scratch folder): 10 tests, all
passed. No amendment after a run.

| Id | Measured | Limit | Met |
| --- | --- | --- | --- |
| B1 | k = 0, 2, 3: eigenvalues, values, cos and sin parts of every mode 0 (bit-identical) | 1e-12 | yes |
| B2 | mode load and tip force: load, omegas, `re`, `im` 0 (bit-identical) | 1e-12 | yes |
| B3 | time step, energies, `q`, `p` of all 3143 steps, last `u` and `v` 0 (bit-identical) | 1e-12 | yes |
| B4 | skew roller, spring bar, rigid end, incompatible cantilever: displacement 0 (bit-identical) | 1e-12 | yes |
| C1 | 4.402e-4 (+) | 0.02 | yes |
| H1 | 0 | 1e-8 | yes |
| H2 | 5.77e-15 rad | 1e-6 | yes |
| H3 | s = 0.5: 1.247e-5; s = 1.5: 9.154e-4 | 0.005 | yes |
| T1 | Omega 0.2: 6.7e-16; 0.1: 2.9e-15 | 1e-9 | yes |
| T2 | 1.58e-14; 1.62e-14 | 1e-10 | yes |
| T3 | 2.570e-3; 6.639e-4 | 0.05 | yes |
| T4 | 1.997246 | >= 1.9 | yes |
| S1 | 7.20e-16 | 1e-10 | yes |
| K1 | 1.48e-14 | 1e-10 | yes |
| R1 | `harmonic.frequency` line 30, `mesh_map.angel` line 10, `supports.end.stifness` line 24, `unknown setting` | as stated | yes |
| R2 | `cyclic` at the line of `[cyclic_modal]`; `loads` at the line of `[harmonic]`; `cyclic` at `[cyclic]` without `[cyclic_modal]` | as stated | yes |
| R3 | `cyclic_modal.harmonics` line 25, `harmonic index 7 is above N/2 = 6 for N = 12 sectors`; `[6]` accepted | as stated | yes |
| R4 | `properties.all.element_set` line 13 naming `blade`; `linear_constraints.a_xmin.set` line 21 naming `nowhere` | as stated | yes |
| R5 | all eleven refusals with their path and line | as stated | yes |
| D1 | the fifteen files: report, `.vtu` and CSV digests equal to amendment 1's | equal | yes |
| D2 | `rcfd-api` `si_solid_case`, `si_solid_case_default_bits`, `sb_solid_case`, `sb_solid_case_iterative`, `sb_solid_case_tet10_floor_adr0849` (added, as in ADR 0863), `f616_superelement_case`, `f616_superelement_case_default_bits`, `solid_case_fan_blade_f593`, `solid_case_reduction_keys_f889`, `physics_schema`, `case_hashes_w48u`, `w48v_case_hashes`, `rules_w19c`, `baseline_hashes` in one run, exit 0; `rcfd-cli` `cli` 8 passed; `rcfd-mcp` `tool_list_f275` 8 passed; `rcfd-runner` `r1_f990` 1 passed; none edited | all pass | yes |
| D3 | `git diff 15c8e938 --stat`: `solid_case.rs`, `docs/solid-case-file.md`, the two new tests, the nine new case files, the patch, this ADR (and, after this addendum, the proposal file) | as stated | yes |

Negative controls: N1 2.04e-2 (above 1e-6); N2 1.509e-2 (above 0.01); N3 1.537 (above 0.02); each as expected.

Mutations, each run once on a `git archive` copy of 29e73d26 (logs `MU1.log` to `MU9.log`), all caught:

| Id | Caught by |
| --- | --- |
| MU1 bound `k > N` | R3 |
| MU2 direction `(n_y, n_x, n_z)` | B4, S1 |
| MU3 `beta` and `gamma` exchanged | B3, T1 to T3 |
| MU4 `relative_to_mode` ignored | B2, H1 (registered also H3: it reads the run's own omegas, so it does not see this mutation; a deviation of the expectation, not of a limit) |
| MU5 static correction off | B2, H3 |
| MU6 `incompatible` read as `full` | B4 |
| MU7 missing property set skipped | R4 |
| MU8 `hex20` ignored | B1, C1 |
| MU9 spring stiffness doubled | B4, K1 |

The first mutation script stopped at MU7 on an anchor that occurs twice in the file (the scratch script, not a check);
MU7 to MU9 were run by a corrected script with a unique anchor, each once. MU1 is committed as
`crates/rcfd-api/tests/si_solid_case_dynamic.mutation.patch`; all 118 mutation patches apply (`git apply --check`).

Also run: `cargo test -p rcfd-api --release --lib` 160 passed, 4 ignored; `cargo clippy -p rcfd-api --all-targets -- -D
warnings` clean; `cargo fmt -p rcfd-api --check` stops on os error 206, so `rustfmt --edition 2021 --check` was run on
the three changed Rust files: clean; `cargo test -p rcfd-cli --release --test docs_site` 2 passed. Not run: the whole
workspace and the whole crates' integration suites (rule 7); nothing heavy.

Deviations: D2 has one more test than registered (`sb_solid_case_tet10_floor_adr0849`); MU4's catcher as above;
`si_solid_case_dynamic_default_bits.rs` was reformatted by rustfmt after amendment 1 (line width only, constants
unchanged).

Size (agent): done; 0; 0; 1; about 190000

Decision by the registered rule: **done for F-403** (with ADR 0863's part: every check met on the single run, every
control as expected, every mutation caught, the one amendment before the code).

## For the lead: roadmap entries

> F-403 status done.

> ADR 0866, 2026-11-29, done: the solid case file gains [cyclic_modal], [harmonic] and [transient] with the model data [mesh_map], [linear_constraints], [rigid_sets], [supports], [cyclic] and [properties] (in intermediate_schema(); schema() and its digests unchanged), each bit-identical to the library run; from files the ring at index 2 is 4.4e-4 from the thin-ring formula (0.02), the resonance peak 0 (1e-8), the bar tip 9.2e-4 (0.005), the free bar 2.9e-15 in amplitude (1e-9), the skew roller 7.2e-16 (1e-10); 9 of 9 mutations caught.

The same entries, with a longer note, are in `docs/roadmap/proposals/0866-F-403.json`.

## Addendum 2 (2026-11-29): the merge of origin/main

At the lead's request, origin/main (9a7b3da4, with F-973's `[nonlinear]` of ADR 0867 merged at 52336c4e) was merged into
this branch as a merge commit (0f741348). Nothing of this ADR above is changed.

**What was resolved.** `crates/rcfd-api/src/solid_case.rs` was taken as origin/main has it, and this work's hooks were
put back beside F-973's:
- the imports;
- the `dynamic` field of `SolidSetup`, beside `nonlinear`;
- `CaseRun::Dynamic`, beside `CaseRun::Nonlinear`;
- the `dynamic_errors()` call, beside `nonlinear_errors()`;
- the table split and the `dynamic_fields` call of `intermediate_schema()`;
- the mesh map in `build`;
- `properties()` after F-973's `nonlinear_formulation()`, so that a property on a block that `[nonlinear]` has already
  made incompatible is refused ("already has a property");
- `model_data()`;
- the `dynamic` check first in `other_entry`;
- the `run_dynamic` branch in `run_solid_case_any`.

This work's end-of-file section follows F-973's. One line was added as part of the resolution, so that both works stand:
an analysis of this ADR given together with `[nonlinear]` is refused at the table's path ("does not apply with
[nonlinear]: one analysis per case"). F-973 refuses only ADR 0863's tables beside `[nonlinear]`, and without this line
such a case would run the dynamic analysis and ignore `[nonlinear]`. `docs/solid-case-file.md` keeps both table rows and
both sections, F-973's first.

**Results after the merge** (each run once; logs `checks2.log` and `run2.log`):
- This work's tests: `si_solid_case_dynamic` 9 passed and `si_solid_case_dynamic_default_bits` 1 passed (B1 to B4, C1,
  H1 to H3, T1 to T4, S1, K1, R1 to R5, D1).
- D2: every named test passed. `rcfd-api` named tests including `baseline_hashes` exit 0; `cli` 8 passed;
  `tool_list_f275` 8 passed; `r1_f990` 1 passed.
- `--lib`: 160 passed, 4 ignored.
- clippy `-D warnings`: clean. `rustfmt --check` on the three changed files: clean.
- Mutation patches: all 119 apply.
- F-973's tests:
  - `solid_case_nonlinear_f973`: 4 passed, with the heavy 16^3 test left ignored as it is.
  - `solid_case_nonlinear_default_bits_f973`: B0 passed (30 of 30 digests equal).
  - **`s0_schemas_unchanged` failed.** The digest of `schema()` is equal (0xa82e677d48228c0a). The digest of
    `intermediate_schema()` is now 0x4dcf25b788118302 against the 0xe1b90d687607e8d0 it records. The cause is the new
    fields this ADR adds to `intermediate_schema()` (D1, as the lead's answer to ADR 0863 question 2 placed them). The
    change only adds keys: no key of ADR 0863 is removed or changed. F-973's S0 was recorded at the same time on the base,
    so it pins the schema that this work extends. That test was not edited (rule 2).

## Open questions for the maintainer (after the merge)

2. **F-973's S0 against the tables of this ADR.** Options:
   - (a) The lead re-records the second digest of `s0_schemas_unchanged` as 0x4dcf25b788118302, an additive schema edit
     in the sense of rule 3: keys added, none changed.
   - (b) Move the tables of this ADR to a third schema of their own, beside `intermediate_schema()`. That changes D1
     after the run and needs an amendment and a rerun.

   Recommendation: (a). The change only adds keys, and it is the placement the lead chose in ADR 0863's answer 2. Not
   taken here (rule 6: it changes a recorded digest).

## Answers of the maintainer (2026-11-29), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

1. Q1: option (a). The cyclic sector `.vtu`, loads on a rigid set, time-dependent load tables, Rayleigh damping and
   beam or shell sections are left to F-405 or later items.
2. Q2: option (a). The lead re-records F-973's S0 digest of `intermediate_schema()` as `0x4dcf25b788118302` in the merge
   (keys added only; `schema()`'s digest unchanged).

Merged at c6982c19 and pushed at a6f36dfb. F-403 is done, with ADR 0863's part.
