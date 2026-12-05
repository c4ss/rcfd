# ADR 1002: F-1142 registration: the nonlinear transient study of the solid case file and its energy-momentum step

Status: **REGISTERED 2026-12-05, written before any code of F-1142 and before any run of its checks.** Before this text
nothing of F-1142 was written, compiled or run. Results go in the addenda at the end; nothing above them is changed after a
run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1142-nonlinear-transient-case-key.md` ([the brief](briefs/f1142-nonlinear-transient-case-key.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1142-nonlinear-transient-case-key`, at the brief's commit 068a0a28 (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f1142-nonlinear-transient-case-key-scratch`.

## The item

The acceptance of F-1142 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A case with the key reproduces the bits of the API run of the spinning bar of ADR 0514 over 50 steps; a case without the key keeps its output hashes. The schema change needs the maintainer's word on its golden at merge.

Its clauses: **c1** a solid case file with the key `step = "energy_momentum"` under a nonlinear transient study gives,
over 50 steps of the spinning bar of ADR 0514, the bits of the API run of the same bar (the run `sa_dg_default_bits.rs`
records as ADR 0523 B1, 50 steps); **c2** a case file without the key keeps its output hashes; **c3** the schema change is
named here with the golden rows it touches, and a golden is not edited on the branch.

The lead's decision of 2026-12-04 (in the brief): F-1142 is todo; the step runs only through the API; the spinning bar of
ADR 0514 is the reference run, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option
always). ADR 0514's open question 1 recommended the key `step = "energy_momentum"` (default `"method"`) under a nonlinear
transient study; ADR 0973's answer 3 made that the follow-up F-1142.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0973 in full; ADR 0514 at its "Limits (not covered)",
its open questions and its remaining questions (lines 285 to 300 and 380 to 400); ADR 0479 D5 (the models, lines 257 to
268, the steady spin of the free bar); the F-1142 and F-570 entries of `docs/roadmap.json` (by a script).

Code, on 068a0a28: `crates/rcfd-fem/tests/sa_dg_default_bits.rs` in full (the API run of the spinning bar and its digest
`0x754aa415a2c1ce63`); `crates/rcfd-fem/src/nl_transient.rs` lines 70 to 215 (`StepKind`, `NlTransientOptions` and its
builders), 345 to 365 (`StepReport`, `Integrator`) and 601 to 700 (`Integrator::new` and its refusals), and the list of
its public functions (`start`, `state`, `run`, `kinetic_energy`, `strain_energy`, `momentum`, `displacement`, `velocity`);
`nonlinear.rs` at `NewtonOptions::new` (lines 1256 to 1274), `DriverExtensions` (1636 to 1641) and `solve_with` (2875 to
2881); `transient.rs` at `LoadTable::constant` and `LoadHistory::model_loads`; `follower.rs` lines 380 to 520
(`CentrifugalFollower`) and `rotating.rs` lines 113 to 150 (`spin_softening_mass`), read to see that neither gives the bits
of the bar's contribution (below, D4). `crates/rcfd-api/src/solid_case.rs`: the module comment (lines 1 to 93), `schema()`
(lines 186 to 515), `SolidCase`, `SolidSetup`, `CaseRun` and the outcome types (500 to 705), `parse_toml_in`, `load`,
`given` (755 to 870), `build` (1339 to 1470 and 1630 to 1680), `mesh` at the box generator, `match_tolerance` (1823 to
1836), `run_solid_case_any` (2278 to 2340), the whole section of `[nonlinear]` (`nonlinear_schema` to `write_nonlinear`,
2860 to 3242) and the schema of the tables of ADR 0866 (3246 to 3530). The tests that pin the solid schemas or scan the
solid case files: `solid_case_nonlinear_default_bits_f973.rs` in full (B0 of 15 files, S0 of `schema()` and
`intermediate_schema()`), `solid_node_set_selectors_f1028.rs` at A1, `solid_case_nonlinear_f973.rs` at `rf_refusals` and
`g_schema_and_report` (DOC1, the names the page must hold), the headers and limits of `si_solid_case_default_bits.rs`,
`si_solid_case_dynamic_default_bits.rs`, `solid_case_newton_tolerances_f973.rs`, `feature_registry_f1108.rs` (A1, A2),
`feature_registry_f1112.rs` (the file inventory, lines 600 to 700: every `.toml` under `crates/*/tests` that opens a
material table) and `case_hashes_w48u.rs` (its header: every fenced TOML block of `docs/` is recorded);
`crates/rcfd-api/src/features.rs` at `roots`, `schema_tables` and `coverage_problems`; `crates/rcfd-mcp/tests/list_features_f1026.rs`
lines 30 to 90; the `report_of` and `analysis_name` of `crates/rcfd-cli/src/cmd_solid.rs` and `crates/rcfd-mcp/src/solid.rs`;
`docs/solid-case-file.md` at its `[nonlinear]` rows; the lint of `scripts/process_report.py` (`sec_c`, `sec_e`,
`checks_table`, `sec_r`, `sec_s`).

No published source is used: the design dispatches to the library path of ADR 0514 and ADR 0479 and adds no algorithm. The
one formula below (the centrifugal force of the rotating frame) is derived here from first principles, as ADR 0479 D5 states
it.

## What the schema digests pin (c3)

Three tests pin the solid schemas: `solid_case_nonlinear_default_bits_f973.rs` S0 pins the digests of `schema()` and
`intermediate_schema()`; `solid_node_set_selectors_f1028.rs` A1 pins `schema()` less its eight selector keys and
`intermediate_schema()`; `list_features_f1026.rs` and `features.rs` resolve the paths of the feature catalogue in the three
schemas but pin no digest. No test or golden file pins `nonlinear_schema()`. `features::schema_tables` lists the tables of
each schema (an object or named field, and one level below); `feature_registry_f1108.rs` A2 requires each table to be in the
catalogue. So the keys go into `nonlinear_schema()` as plain fields of `[nonlinear]` (no new table, no sub-table):

- **Expected golden rows changed: none.** S0 of F-973 (two rows) and A1 of F-1028 (two rows) are digests of `schema()` and
  `intermediate_schema()`, which this work does not change; A2 of F-1108 sees no new table.
- **Expected digest changed, pinned nowhere:** the digest of `nonlinear_schema().to_json_schema()` (seven fields added in
  `properties.nonlinear.properties`, none changed or removed). Check S1 measures it with the seven keys taken out against
  the record R0 of the base, and prints the whole digest for the lead. If the lead or the maintainer wants it pinned, that
  is a new row, which is an additive golden edit for the merge, not made on the branch.

## Design

### D1. The keys

Seven optional fields of the table `[nonlinear]` of ADR 0867, appended after `stabilisation` in `nonlinear_schema()`:

| Key | Type and default | Meaning |
|---|---|---|
| `study` | `static` (default) or `transient` | `transient`: the nonlinear transient study, `rcfd_fem::nl_transient::Integrator` (ADR 0479) in place of the load-stepping driver |
| `step` | `method` (default) or `energy_momentum` | the step of the study: `StepKind::Method` or `StepKind::EnergyMomentum` (ADR 0514 D3) |
| `time_step` | float, s | the step `dt`; required with `study = transient`, finite and above 0 |
| `initial` | `undeformed` (default) or `steady_spin` | the start: below, D4 |
| `spin_speed` | float, rad/s, default 0 | the spin `omega` of the start about `+z` |
| `spin_origin` | three lengths, default empty (the origin) | the point `c` of the spin axis |
| `initial_velocity` | three numbers, m/s, default empty (zero) | the translation `V` of the start |

With `study = transient` the existing key `steps` (required) is the number of time steps, and `max_iterations`,
`residual_tolerance`, `energy_tolerance`, `max_halvings`, `factor` and `indefinite_tangent` are the Newton options of each
step (`max_halvings`: the halvings of the time step, ADR 0479 D4), read as `nonlinear_setup` reads them, into
`NewtonOptions::new(1)` (the integrator does not read `steps` of its Newton options). `formulation` and `stabilisation`
keep their meaning; the library refuses what its step does not take (the energy-momentum step: isotropic elastic solids of
the Full formulation only, ADR 0514).

### D2. The refusals at parse time

Each a `Diagnostic` with its dotted key and line, all of a file together (ADR 0867 D1), in `nonlinear_errors`, reached only
for a case with `[nonlinear]`:

1. `study` absent or `static` and any of `step`, `time_step`, `initial`, `spin_speed`, `spin_origin`,
   `initial_velocity` given: at `nonlinear.<key>`, "applies to study = transient".
2. `study = transient` without `time_step`: at `nonlinear.time_step`, required; with a `time_step` that is not finite and
   above 0: at `nonlinear.time_step`.
3. `spin_origin` or `initial_velocity` given with a length other than 3: at that key.
4. `initial = steady_spin` with `spin_speed` zero or not finite: at `nonlinear.spin_speed`.
5. `initial = steady_spin` in a case with `[constraints.<name>]` or `[loads.<name>]`: at `nonlinear.initial` (the steady
   spin of ADR 0479 D5 is that of a free, unloaded body; D4).

A refusal of the library (`Integrator::new`, `start`, a step that does not converge after its halvings) is reported at
`nonlinear.step` when its key is `nl_transient` and the step is `energy_momentum`, at `nonlinear.time_step` for the key
`time step`, else at `nonlinear`, with the library's text.

### D3. The run

`SolidSetup` gains `nl_transient: Option<NlTransientSetup>` (`None` without `study = transient`): the options
`NlTransientOptions::new(time_step).newton(N).step_kind(S)`, `N` of D1, `S` of `step`; `steps`; the start of D4.
`run_solid_case_any` runs it before its `[nonlinear]` branch (`run_nl_transient`, then the files): a case without the key
reaches every branch it reached before, in the same order. `run_nonlinear` refuses a setup with `study = transient` (at
`nonlinear.study`, naming `run_nl_transient`). `CaseRun` (non-exhaustive) gains `NlTransient(Box<NlTransientRun>)`.

`run_nl_transient`: the load histories are none when the model has no load, else one, `LoadHistory::model_loads(model,
LoadTable::constant(1, 0, steps dt))` (the loads of the case held constant); `Integrator::new(model, histories, options)`;
`start(0, u0, v0)`; `run(steps)`. The run keeps the integrator, the step reports and the steady solve's iterations.

The report (`analysis = "nonlinear_transient"`): `format`, `title`, `mesh`, `unknowns`; `study` (`step`, `time_step`,
`steps`, `initial`, `spin_speed`, `spin_origin`, `initial_velocity`, `steady_iterations`); `solver` (as ADR 0867's, with
`name = "newton"`); `start` and `end` (`time`, `kinetic_energy`, `strain_energy`, `momentum`, `angular_momentum`, from the
integrator's functions); `increments` (per step: `step`, `halvings`, `iterations`, `residual`). The `.vtu` of
`output.vtu`: the mesh with the point arrays `displacement` and `velocity` at the end.

### D4. The start

- `undeformed`: `u0 = 0`; `v0 = omega e_z x (X - c) + V` at every node.
- `steady_spin` (ADR 0479 D5): the steady spin of the free body in the frame turning at `omega e_z` about `c`. In that frame
  a point at `x = X + u` carries the inertial body force `rho omega^2 P (x - c)`, `P = diag(1, 1, 0)` the projection on the
  plane normal to the axis (first principles: the centripetal acceleration of a point turning at the constant `omega` about
  the axis is `-omega^2 P (x - c)`). With the consistent mass `M` the nodal force is `omega^2 M P (X + u - c)`, a force
  that depends on `u` with the derivative `omega^2 M P`. It enters `nonlinear::solve_with` as a `Contribution` with the
  force `-omega^2 M r`, `r_j = X_j + u_j - c_j` on the `x` and `y` equations and `0` on `z`, the tangent `-omega^2 M_ij`
  for every column `j` of an `x` or `y` equation, `in_residual_reference` true, the driver defaults `NewtonOptions::new(1)`
  (ADR 0479 D5, one load step), no forces. The free body's rigid motions are held by the three planes of symmetry through
  `c`: per node in node order, `u_x = 0` where `abs(X_x - c_x) <= tol`, then `u_y = 0` where `abs(X_y - c_y) <= tol`, then
  `u_z = 0` where `abs(X_z - c_z) <= tol`, `tol` the `match_tolerance` of the mesh (`1e-9` of its largest extent), as
  `Prescribed` values of 0. A plane that holds no node is refused at `nonlinear.spin_origin`. The body must be symmetric
  about the three planes (the page says so; the code does not test it). `u0` is the steady displacement, `v0 = omega e_z x
  (X + u0 - c) + V`, componentwise `(-omega r_y + V_x, omega r_x + V_y, V_z)`, `r = X + u0 - c`.

Why not the library's `CentrifugalFollower` (ADR 0480 D2): it needs a `Load::Centrifugal` in the model and assembles
`M_perp` by `rotating::spin_softening_mass` element by element (`m_ab P` per node pair), whose sums run in another order
than the product of the consistent mass with the `x` and `y` columns; its bits are not those of the API run of c1. The
contribution above is written with the same operations, in the same order, as the API run's (`sa_dg_default_bits.rs`,
`Centrifugal::add` and `spinning_bar`).

### D5. Why the bits of c1 are expected exact

The case of K1 is the bar of ADR 0479 D5 written as a file: `mesh.origin = [0.0, -0.01, -0.01]`, `lengths = [1.0, 0.02,
0.02]`, `divisions = [10, 2, 2]` (the API run's `hex_box([0, -B/2, -B/2], [L, B, B], [10, 2, 2])` with `B = 0.02`: halving
is exact in binary and rounding commutes with it, so the double of `0.02/2` is the double of `0.01`); one material on
`all`, `youngs_modulus = 2.0e9`, `poisson_ratio = 0.3`, `density = 7850.0` (expansion 0); `[nonlinear]` with `study =
"transient"`, `step = "energy_momentum"`, `steps = 50`, `time_step = 0.01`, `residual_tolerance = 1e-7`, `initial =
"steady_spin"`, `spin_speed = 6.283185307179586` (the shortest decimal of the double `2 pi`, read back to the same
double), `spin_origin = [0.5, 0.0, 0.0]`, `initial_velocity = [0.5, 0.25, 0.1]`. The case builds the same mesh and
material by the same calls; D4 makes the same prescribed list in the same order (with `tol = 1e-9`, the API run's `near`),
the same contribution, the same steady solve and the same `v0` expression; D1 gives `NewtonOptions` equal field by field to
the API run's `NewtonOptions::new(1)` with `residual_tolerance = 1e-7`; the integrator is made with no load history, as the
API run's. Every floating-point operation is then the same, so the state bytes are equal. K1 and K2 decide it.

### D6. Defaults

A case without the new keys: the parse checks the same schemas (the seven fields are optional and absent, so
`collect_errors` finds what it found), `nonlinear_errors` adds no diagnostic (every new refusal needs a new key),
`nonlinear_setup` reads what it read, `nl_transient` is `None`, and `run_solid_case_any` takes the branch it took. No
`rcfd-fem` file changes. The page `docs/solid-case-file.md` gains the keys and a section in prose and a table, with no
fenced TOML block (`case_hashes_w48u.rs` records every fenced TOML block of `docs/`). The new test's case texts are written
in the test and saved to `CARGO_TARGET_TMPDIR`, not as `.toml` files under `crates/*/tests` (the inventories of
`feature_registry_f1112.rs` and `feature_registry_f1113.rs`).

## Checks

The new test file is `crates/rcfd-api/tests/solid_case_nl_transient_f1142.rs` (ADR 1002, F-1142). Its API run is the
spinning bar of `sa_dg_default_bits.rs` (`spinning_bar`, `Centrifugal`, `tail`, `digest_bytes`), copied unchanged into the
new file with the options `NlTransientOptions::new(0.01).newton(N).energy_momentum()`, `N` = `NewtonOptions::new(1)`
with `residual_tolerance = 1e-7`.

**Record R0 (not a check), before any library line:** the test `b1_case_files_keep_their_bits` and `s1_schemas_gain_only_the_new_keys`
(below), written with only the API of 068a0a28 and with `EXPECTED` empty, are run once on a `git archive` copy of 068a0a28
in the scratch folder; the digests they print are written into the new test file as `R0` before any library line. S1's
key list is empty in R0 (the keys do not exist yet).

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, after the commit of the code, the test and the mutation patch:

1. `cargo test -p rcfd-api --release --test solid_case_nl_transient_f1142 -- --test-threads=1 --nocapture`
2. `cargo test -p rcfd-api --release --test solid_case_nonlinear_default_bits_f973 --test solid_case_nonlinear_f973 --test
   solid_case_newton_tolerances_f973 --test si_solid_case_default_bits --test si_solid_case_dynamic_default_bits --test
   solid_node_set_selectors_f1028 --test feature_registry_f1108 --test feature_registry_f1112 --test
   feature_registry_f1113` (B3)
3. `cargo test -p rcfd-api --release --lib` (S2); `cargo test -p rcfd-api --release --test baseline_hashes` (B2); `git
   diff 068a0a28 --stat` (S3)

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K1 | c1 | the case of D5 written to a file and run by `run_solid_case_any`: a `CaseRun::NlTransient` whose end state bytes (`state().to_bytes()`), kinetic and strain energy, momentum and angular momentum after 50 steps equal those of the API run (`k1_case_reproduces_the_api_run`) | exact, 0 bytes differ | the acceptance of F-1142 (the bits of the API run over 50 steps) | exact (D5) | 1 | code verification |
| K2 | c1 | the same case text with `steps` 10, 20, 30, 40 and 50, each parsed, built and run by `run_nl_transient`: the FNV-1a digest of the five end states and the tail of the 50-step run equals the digest of the API run made the same way (states every 10 steps of one run) and the recorded `0x754aa415a2c1ce63` of ADR 0523 B1 (`k2_case_digest_is_the_recorded_api_digest`) | exact, both | the acceptance of F-1142; the record of ADR 0523 B1 (D9) | exact | 1 | code verification |
| K3 | c1 (control) | the case with `step = "method"`: its end state bytes after 50 steps equal those of the API run with `StepKind::Method` and differ from K1's (`k3_method_step_by_the_key`) | exact; differ | the acceptance of F-1142 (the key selects the step) | exact; differ | 1 | code verification |
| K4 | D2 | 11 texts each refused with a diagnostic at the registered key and at the line of that key, or of the header `[nonlinear]` where the key is absent (`case::locate_line`): rule 1 for `step`, `time_step`, `initial` and `spin_origin` with `study` absent; rule 2 (`time_step` missing; `time_step = 0.0`); rule 3 (`spin_origin` of 2; `initial_velocity` of 4); rule 4 (`spin_speed` absent); rule 5 (a constraint; a load) (`k4_refusals_at_the_key`) | 11 of 11 | ADR 0867 D1 (every problem a diagnostic at its key and line) | 11 of 11 | 1 | code verification |
| K5 | D3 | the K1 run's report: the keys of D3, `analysis = "nonlinear_transient"`, `study.step = "energy_momentum"`, 50 increments, `end` equal to the integrator's values; the `.vtu` holds the point arrays `displacement` and `velocity`; `run_nonlinear` of the same setup refused at `nonlinear.study` (`k5_report_vtu_and_static_refusal`) | holds, all | ADR 0867 D2 (the report and the `.vtu` of a run) | holds | 1 | code verification |
| B1 | c2 | the 34 case files of `tests/solid_cases/` and `tests/solid_cases_si/` but `nonlinear_block16.toml` (the heavy block of ADR 0867 H1), each run by `run_solid_case_any`: the digest of the report without `outputs` and of the bytes of the other files written (for a refused file the digest of its diagnostics, then 0) equal R0 (`b1_case_files_keep_their_bits`) | 68 of 68 equal | the acceptance of F-1142 (a case without the key keeps its output hashes); rule 3 | 68 of 68 | 1 | unchanged default output |
| S1 | c2, c3 | the digests of `schema()` and `intermediate_schema()` equal R0; the digest of `nonlinear_schema()` with the seven keys of D1 taken out of `properties.nonlinear.properties` equals R0; the whole digest is printed (`s1_schemas_gain_only_the_new_keys`) | exact, 3 of 3 | rule 3 (an additive change only); the acceptance of F-1142 (the schema change) | exact | 1 | unchanged default output |
| B2 | c2 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; the brief | pass | 1 | unchanged default output |
| B3 | c2, c3 | the nine existing test files of command 2, unedited: 0 failed, their ignored records not run (among them F-973 S0 and F-1028 A1, the schema digests, and F-1108 A2, the table coverage) | 0 failed | rule 3; the brief (golden rows unchanged) | 0 failed | 1 | unchanged default output |
| S2 | c2 | `rcfd-api --lib`, unedited: 0 failed | 0 failed | rule 7 | 0 failed | 1 | unchanged default output |
| S3 | c2 | `git diff 068a0a28 --stat` lists only the files of "Files" below | as stated | the brief (files owned) | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7, before the registered run: `python scripts/fmt_check.py rcfd-api` (or `cargo fmt -p rcfd-api
--check`) and `cargo clippy -p rcfd-api --release --all-targets -- -D warnings`. After the addendum: `cargo test -p
rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check --start 1144` on
`docs/roadmap/proposals/1002-F-1142.json` and `python scripts/process_report.py --check`. Each is made once on a given
tree; an output already shown is not made again.

Files: `crates/rcfd-api/src/solid_case.rs` (the seven schema fields, the refusals, the setup field, the dispatch, the
`CaseRun` variant, the module comment), `crates/rcfd-api/src/solid_case/nl_transient.rs` (new: D2 to D4 and the run),
`crates/rcfd-api/tests/solid_case_nl_transient_f1142.rs` (new) and its `.mutation.patch`, `docs/solid-case-file.md`,
this ADR, `docs/roadmap/proposals/1002-F-1142.json`.

## Negative controls and planned mutations

Controls: K3 (the method step through the same key gives the other bits, so K1's equality is the key's doing) and the rows
of K4 (texts that must be refused).

Mutations, each applied alone to one `git archive` copy of the branch head (after the patch commit) in the scratch folder,
made a git repository so that `git diff --stat` is shown before each mutant run and after each restore, built in the copy's
`target/mutation`; for each, `cargo test -p rcfd-api --release --target-dir target/mutation --test
solid_case_nl_transient_f1142 --no-fail-fast -- --test-threads=1 --nocapture` once. A mutant that does not compile is not a
run and is reported as such. "Caught" means a row named fails.

| Id | Mutation (in `solid_case/nl_transient.rs` unless named) | Reach | Must be caught by |
|---|---|---|---|
| MU1 (committed) | the key ignored: the step kind is always `StepKind::Method` | every transient case; K1, K2 run `energy_momentum` | K1, K2 |
| MU2 | the translation left out of `v0`: `+ velocity[0]` becomes `+ 0.0 * velocity[0]` | the start of every transient case | K1, K2 |
| MU3 | the steady solve skipped: `u0 = 0` with `steady_spin` | the start of K1 and K2 | K1, K2 |
| MU4 | the plane `u_z = 0` not held in the steady solve | the steady solve of K1 and K2 (the solve is singular or other bits) | K1, K2 |
| MU5 | refusal rule 1 removed for `step` (`step` accepted with `study` static) | `nonlinear_errors` on K4's first row | K4 |
| MU6 | the residual tolerance of the step taken as the default `1e-10`, not the key | every step of K1 (ADR 0514: the bar does not converge at `1e-10`) | K1 |
| MU7 | `run_solid_case_any` takes the `[nonlinear]` static branch before the transient one (`solid_case.rs`) | the file run of K1 and K5 | K1, K5 |

MU1 is committed as `crates/rcfd-api/tests/solid_case_nl_transient_f1142.mutation.patch` (made with `git diff`), first
line `# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test solid_case_nl_transient_f1142
k1_case_reproduces_the_api_run`. That test exists and is not ignored. Separately, every committed `*.mutation.patch` file
under `crates/rcfd-api/tests` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 2; 260000

(Expected done: the design repeats the operations of the API run, D5. No further registration. No heavy run: the bar has
297 unknowns; B1 runs the 34 small case files once. Two questions expected: the CLI and MCP arms of the new run, and the
scope of the steady spin. Bytes read: the brief's 46388 plus `solid_case.rs` in part, the tests named and the rcfd-fem
files, about 260000.)

## Decision rule

- **done** for F-1142: every row K1 to K5, B1, S1, B2, B3, S2 and S3 holds in the one registered run, with no amendment of
  this registration; the defaults are bit-identical (B1, S1, B2, B3, S2, S3); and each of MU1 to MU7 is caught by a row it
  must be caught by.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause; held by rule 2 as a `*_known_miss`
  record with its limit, which needs an amendment), a row met only after an amendment, a row not run, or a mutation not
  caught by a row named for it.
- **todo**: the code could not be built or run, or a default bit changed (B1, S1, B2, B3).

## What is not covered

- The `rcfd solid` command and the MCP tool `solid_run` run such a case through `run_solid_case_any` and write its files,
  but their `report_of` (`crates/rcfd-cli/src/cmd_solid.rs`, `crates/rcfd-mcp/src/solid.rs`) has no arm for the new
  `CaseRun` variant, so they print a null report and no file list, and `analysis_name` says `nonlinear`. Not this item's
  files; open question.
- The feature catalogue (`feature_catalogue.rs`, F-1026's line) gains no entry for the study: the keys are fields of the
  covered table `[nonlinear]`.
- Rayleigh damping, the method's parameters (Newmark `beta`, `gamma`, generalised-alpha), temperatures, the algorithmic
  stress of ADR 0523, the residual reference of ADR 0603, load histories other than constant, save and restore of the
  state: library options with no key here.
- The steady spin only about `z`, of a free unloaded body symmetric about the three planes through `c` (ADR 0479 D5); not
  checked for symmetry.
- No validation and no convergence study: the bits of the library path are the claim.

## For the lead: roadmap entries

Written in the addendum after the run.

## Addendum 1: results (2026-12-05)

Commits: the registration 0288d3ac (alone); the code, the test and the page 8d5d8108; the committed mutation MU1 51f7701d
(the patch file only); this addendum with the proposal file. Nothing was amended.

Record R0 (before any library line): `f1142_r0.rs` on a `git archive` copy of 068a0a28 in the scratch folder (`r0.log`):
the 34 files run in 0.0 to 1.6 s each (`cantilever_tet10_amg` refused by its CG solver, digest of its diagnostics, as
F-973's B0 holds it); `schema()` `0x979a761322874b6d` and `intermediate_schema()` `0xa2522fa6b9efe42a`, equal to F-973's
S0; `nonlinear_schema()` `0x8deda5eb44dc1225`. The digests were written into the test before the library code.

Before the run: `python scripts/fmt_check.py rcfd-api` exit 0; `cargo clippy -p rcfd-api --release --all-targets -- -D
warnings` first failed on `type_complexity` in the new module (a type alias added, code unchanged in behaviour), then
exit 0. The registered run, made once, at 51f7701d (logs `run1.log`, `run2.log`, `run3_lib.log`, `run3_bh.log`,
`run3_diff.log`): command 1, 7 passed; command 2, nine files, 0 failed (ignored records not run: F-1108 A3, F-973 H1 and
H2, two of F-1028); `rcfd-api --lib` 160 passed, 4 ignored; `baseline_hashes` 3 passed, 1 ignored; every command exit 0.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| K1 | exact, 0 bytes differ | 0 of 9968 bytes differ (state, energies, momenta after 50 steps); the case's options equal the API run's | yes |
| K2 | exact, both | case `0x754aa415a2c1ce63`, API `0x754aa415a2c1ce63`, ADR 0523 B1 `0x754aa415a2c1ce63` | yes |
| K3 | exact; differ | method step: 0 bytes differ from the API method run; 4637 bytes differ from the energy-momentum run | yes |
| K4 | 11 of 11 | 11 of 11, each at its key and line | yes |
| K5 | holds, all | report keys and values, 50 increments, `end` equal to the integrator; `.vtu` with `displacement` and `velocity`; `run_nonlinear` refused at `nonlinear.study` | yes |
| B1 | 68 of 68 | 68 of 68 digests equal R0 | yes |
| S1 | exact, 3 of 3 | 3 of 3 equal R0; whole `nonlinear_schema()` now `0x36e93dbbbab4ed76` (R0 `0x8deda5eb44dc1225`) | yes |
| B2 | pass | 3 passed, 1 ignored | yes |
| B3 | 0 failed | nine files, 0 failed | yes |
| S2 | 0 failed | 160 passed, 0 failed | yes |
| S3 | as stated | the six files of "Files" (the proposal is added with this addendum) | yes |

All 56 committed `*.mutation.patch` files of `crates/rcfd-api/tests` apply to 51f7701d (`git apply --check`).

**Mutations** (one `git archive` copy of 51f7701d made a git repository, `mutate.py`, `target/mutation` in the copy; one
changed file shown before each run and none after each restore; every mutant compiled; logs `mut_MU*.log`,
`mutations.out`; the copy deleted afterwards). A first start of the script stopped after MU1 on a Python 3.9 error of the
script (`write_text` has no `newline`) before MU2 was applied; the script was corrected and MU2 to MU7 run once each.

| Id | Must be caught by | Caught by (with its number) | As registered |
| --- | --- | --- | --- |
| MU1 key ignored (committed) | K1, K2 | K1 4637 bytes differ; K2 `0x34fe61bde25d84ef`; the patch's own command exit 101 | yes |
| MU2 translation left out of `v0` | K1, K2 | K1 4456 bytes; K2 `0x351e4d0e9d459b07`; also K3 | yes |
| MU3 steady solve skipped | K1, K2 | K1 7059 bytes; K2 `0x4c88398b9c3ff1bd`; also K3 | yes |
| MU4 plane `u_z` not held | K1, K2 | the steady solve refused (a free rigid translation in `z`) at `nonlinear.initial`: K1, K2, K3, K5 | yes |
| MU5 rule 1 removed for `step` | K4 | K4 10 of 11 (row 1 not refused) | yes |
| MU6 default residual tolerance | K1 | step 1 does not converge after 5 halvings: K1, K2, K5; K3 3910 bytes | yes |
| MU7 static branch first | K1, K5 | K1 and K5 refused at `nonlinear.study` by `run_nonlinear` | yes |

**Deviations.** None from the registration: no amendment, no limit changed, no test edited, ignored or run again. The
clippy finding and the script error above were corrected before any registered run of the code they concern.

What was not run: the ignored records of the named files (rule 2); the `rcfd solid` command and the MCP tool on such a
case (not covered, open question 1).

**Golden rows (c3).** As registered: no golden row changes. F-973 S0 and F-1028 A1 pass unedited (B3); no test or golden
file pins `nonlinear_schema()`, whose digest moves from `0x8deda5eb44dc1225` to `0x36e93dbbbab4ed76` by the seven added
fields alone (S1). Nothing waits for an additive golden edit at merge unless the lead wants that digest pinned.

Size (actual): done; 0; 0; 2; 300000

**Decision by the registered rule: done.** Every row K1 to K5, B1, S1, B2, B3, S2 and S3 holds in the one registered run
with no amendment, the defaults are bit-identical (B1, S1, B2, B3, S2, S3), and each of MU1 to MU7 is caught by a row it
had to be caught by.

### Open questions for the maintainer

1. **The CLI and MCP views of the run.** `rcfd solid` and `solid_run` run such a case and write its files, but their
   `report_of` has no arm for `CaseRun::NlTransient` (null report, no file list) and `analysis_name` says `nonlinear`.
   Options: (a) a small follow-up adds the arm and the name `nonlinear_transient` in `cmd_solid.rs` and `solid.rs`, with
   a check of each; (b) leave it. Recommendation (a), taken on the maintainer's standing instruction of 2026-11-11 (take
   the recommendation): proposed below as a follow-up; it changes no default output.
2. **The scope of the start.** The steady spin is only about `z`, of a free unloaded body, and damping, the method's
   parameters and temperatures have no key. Options: (a) leave them until a case needs them; (b) a follow-up for the
   spin axis and Rayleigh damping. Recommendation (a): the acceptance asked for the key and the bar's bits; a question of
   scope, left open.
3. **Pinning `nonlinear_schema()`.** Options: (a) leave it unpinned, as on main; (b) a digest row beside F-973's S0, an
   additive golden edit at merge. Recommendation (a): S1 already checks the change is additive.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 1002, 2026-12-05, done: [nonlinear] of the solid case file gains study = "transient" (rcfd_fem::nl_transient::Integrator through run_solid_case_any and run_nl_transient) with step = "method" or "energy_momentum", time_step, initial = "undeformed" or "steady_spin" (ADR 0479 D5) and spin_speed, spin_origin, initial_velocity; the spinning bar as a case file gives the bits of the API run over 50 steps (0 of 9968 bytes differ; digest 0x754aa415a2c1ce63 of ADR 0523 B1), the method step by the same key the API method bits; 11 refusals at key and line; 34 case files keep their report and file digests (68 of 68), schema() and intermediate_schema() unchanged, nonlinear_schema() gains only the seven fields; baseline_hashes unchanged; MU1 to MU7 caught (MU1 committed).

> Follow-up: Solid case runs of the nonlinear transient study in rcfd solid and the MCP tool solid_run. Deps F-1142. Acceptance: Every limit not stated here is registered in the ADR before the run. rcfd solid --json and solid_run on the spinning bar case of ADR 1002 return its report and the files written, with analysis nonlinear_transient; every other solid case keeps its CLI and tool output bytes.
