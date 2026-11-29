# ADR 0863: F-403 registration: buckling, pre-stressed modes and rotating modes with a Campbell table in the solid case file

Status: **REGISTERED 2026-11-29, written before any code of F-403 and before any run of its checks.** Before this text no
library or test code of F-403 was written and nothing of it was compiled or run: the files under "What was read" were read
and the arithmetic below was done by hand from closed forms and from numbers recorded in earlier ADRs. Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f403-solid-case-intermediate-analyses.md` ([the brief](briefs/f403-solid-case-intermediate-analyses.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 5. Branch
`f403-solid-case-intermediate-analyses`, at the brief's commit 719fe334. Scratch folder
`E:/projects/cfd/w49i-work/f403-solid-case-intermediate-analyses-scratch`. Stub:
[ADR 0306](0306-solid-case-file-intermediate-analyses.md); the file it extends:
[ADR 0438](0438-f386-registration-solid-case-file.md) and [docs/solid-case-file.md](../solid-case-file.md).

## The item

The acceptance of F-403 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. Each new analysis run from a file gives the bits of the same model run by library calls (limit 1e-12, expected identical), and the closed-form checks of the library pass from files: the Euler column (ADR 0298), the rotating radial bar and a Campbell table with its crossings (ADR 0299), the ring at harmonic index 2 (ADR 0297), the resonance peak (ADR 0302), the free vibration of the bar (ADR 0301), the skew roller (ADR 0296). An unknown key, an analysis that lacks a required table, a harmonic index above N/2, a speed list that is not increasing and a property that names a missing set are each refused with the key and the line. Every solid case file of the basic tier's tests gives the same report and the same .vtu bytes as before. No flow case key, CLI help text, MCP tool list, hash table or golden changes (the existing schema, CLI and tool-list tests pass unedited).

Clauses: (c1) each new analysis from a file has the bits of the library run, limit 1e-12, expected identical; (c2) the
closed forms from files: (c2a) the Euler column, (c2b) the rotating radial bar, (c2c) a Campbell table with its crossings,
(c2d) the ring at harmonic index 2, (c2e) the resonance peak, (c2f) the free vibration of the bar, (c2g) the skew roller;
(c3) refusals with the key and the line: (c3a) an unknown key, (c3b) an analysis lacking a required table, (c3c) a harmonic
index above N/2, (c3d) a speed list that is not increasing, (c3e) a property naming a missing set; (c4) every solid case file
of the basic tier's tests gives the same report and `.vtu` bytes; (c5) no flow case key, CLI help, MCP tool list, hash table
or golden changes.

## Scope of this registration: a first part, whole by itself

The brief allows a first part that is whole by itself when the item is too large for one registration. This registration
is that first part: **the three analyses built on a pre-stress** — linear buckling (F-395, ADR 0390), pre-stressed modes
(F-395, ADR 0390) and the modes of a rotating part over a speed list with its Campbell table (F-396, ADR 0403) — with
clauses c1, c2a, c2b, c2c, c3a, c3b, c3d, c4 and c5 for them. They share one design (a pre-stress from one static solve of
the model, then an eigenproblem) and their checks use the box generator of the file as it is.

Left to a second registration of F-403 (named in open question 1): cyclic symmetry by harmonic index (c2d, c3c), harmonic
response (c2e), linear transient (c2f), the linear constraints, rigid sets, supports and element properties with the skew
roller (c2g, c3e). Each needs a part of the file this work does not add: a sector mesh of a ring (the box generator has no
annular map and no Hex20), a load proportional to `M phi_1` or a harmonic tip load, an initial state from a mode, and a
generator of an inclined block or per-node directions. F-403 stays partial after this registration by its own rule.

## What was read

AGENTS.md, the rules (version 5) and the brief in full; ADR 0306 in full; ADR 0438 in full (design D1 to D7, checks A, K,
N, S, mutations, amendments); `docs/solid-case-file.md` in full; ADR 0852 (the newest registration on this file, its form,
its finding 1 on the two schema digests and the lead's answer); the roadmap entries of F-386, F-393 to F-396, F-398, F-399
and F-405 (by a script); ADR 0390 (the checks table, arithmetic 6: `P_c = pi^2 E I/(4 L^2) = 1.028084e6 N`, the A6, A7, A10
rows and results); ADR 0403 (arithmetic 1 and 2, rows A2a and A6, results 1.92e-9 and 2.2e-16).
Code: `crates/rcfd-api/src/solid_case.rs` (the schema, `parse_toml_in`, `given`, `semantic_errors`, `analysis`, `build`,
`run`, `report_json`, `modal_vtu_string`, `point_arrays_vtu`, `run_solid_case_file`, `run_solid_case_any`, `CaseRun`,
`other_entry`); `crates/rcfd-api/src/case.rs` (`collect_errors`, `locate_line`); `crates/rcfd-fem/src/buckling.rs`
(`BucklingOptions::new`: backward test, 1e-10, 200 iterations; `BucklingResult`; `factors`); `geometric.rs` (`Prestress`,
`from_static`, `prestressed_modes`); `rotating.rs` (`RotatingOptions`, `RotatingPart::new`: the model's own loads are not
part of the pre-stress, `campbell`, `CampbellTable`, `crossings`, `to_csv`, `to_json`, `engine_order_crossings`: linear in
`Omega^2`); the tests `crates/rcfd-fem/tests/si_geometric.rs` (beam B, column C) and `si_rotating.rs` (bar B, A2, A7); the
existing solid case tests of `crates/rcfd-api/tests/` (`sb_solid_case.rs`, `sb_solid_case_iterative.rs`,
`f616_superelement_case.rs`, `f616_superelement_case_default_bits.rs`, `solid_case_fan_blade_f593.rs`,
`solid_case_reduction_keys_f889.rs`) and `tests/solid_cases/` (nine files).

Two findings that shape the design:

1. **The schema digests are goldens.** `f616_superelement_case_default_bits.rs` (`S1`), `solid_case_reduction_keys_f889.rs`
   (`S1`) and `solid_case_fan_blade_f593.rs` (`G1`) hash `solid_case::schema().to_json_schema()`; any key added to
   `schema()` fails them (ADR 0852 finding 1, re-recorded by the lead). The brief forbids a golden change in this work. So
   `schema()` is not touched: the new tables have a schema of their own (D1).
2. **Two public enums are matched exhaustively by existing tests.** `SolidOutcome` is matched with two arms in
   `f616_superelement_case_default_bits.rs`, `sb_solid_case.rs` and others; a new variant would not compile them, and
   existing tests are not edited. `CaseRun` is `#[non_exhaustive]`. So the new analyses run through `run_solid_case_any`
   and a new `CaseRun` variant, as the tables of F-616 do, and `SolidOutcome` and `SolidAnalysis` stay as they are.

## Arithmetic before this registration (by hand)

1. **Column C** (ADR 0390 D7 and arithmetic 6, reused): `L = 2`, `H = B = 0.1`, `A = 0.01`, `I = B H^3/12 = 8.3333e-6`,
   `E = 2e11`, `nu = 0`, `rho = 7850`; clamped at `x = 0` (all components of `xmin`), the traction `(-s, 0, 0)` with
   `s = 1e6 Pa` on `xmax`: the reference load `P_ref = s A = 1e4 N`. `P_c = pi^2 E I/(4 L^2) = 9.8696 x 1.6667e6/16 =
   1.028084e6 N`, so `lambda_1 = 102.81` expected; Engesser's shear term lowers it by `1.23e-3` (ADR 0390). The library ran
   it on Hex20 `40 x 2 x 2` (1.73e-3); the file has no Hex20, so the file runs Tet10 `40 x 2 x 2`. The Tet10 cantilever of
   the same section and divisions was 5.29e-4 stiff in deflection (ADR 0433); the factor is a Rayleigh quotient of the
   same kind, so the estimate is 1e-3 to 4e-3 against the library's limit 0.01.
2. **Beam B, knife edges** (ADR 0390 D7, reused): the box `[0, 2] x [0, 0.1] x [0, 0.1]`, divisions `40 x 2 x 1`, `nu = 0`;
   `ke0` the nodes at `x = 0, y = H/2` (u_x, u_y held), `ke1` at `x = L, y = H/2` (u_y held), `u_z = 0` on `all`; tractions
   `(s, 0, 0)` on `xmax` and `(-s, 0, 0)` on `xmin`, `s = +-1e8`. `Delta_n,ref = (n pi/L)^2 s/rho`: n = 1: `2.4674 x
   1.27389e4 = 3.1432e4 (rad/s)^2`; n = 2: `1.2573e5`. The lowest two modes are the in-plane bending modes (first
   `(pi/L)^2 sqrt(E I/(rho A)) = 359 rad/s`, second 1439; the first axial mode is about 3960). In a file the knife-edge
   lines are node sets by a box of `+-1e-9` around `y = 0.05` over the whole `z` range. The library ran Hex20 (6.8e-4,
   2.4e-3 tension; 5.0e-4, 2.2e-3 compression); the file runs Tet10 `40 x 2 x 1`: estimate 1e-3 to 5e-3, limit 0.01.
3. **Radial bar B** (ADR 0403 D7, reused): `hex_box([0, -0.025, -0.025], [1, 0.05, 0.05], [40, 1, 1])`, `E = 2e11`,
   `nu = 0`, `rho = 7850`, `xmin` held in x, y, z, `all` held in y and z, axis z through the origin. `c = sqrt(E/rho) =
   5047.5 m/s`, `omega_1 = pi c/(2 L) = 7928.6 rad/s`, `omega_2 = 3 omega_1`. With the stress stiffening off and only axial
   motion, `M_perp` restricted to the x unknowns is `M` (`delta_xx - a_x a_x = 1` for the axis z), so the discrete family is
   exactly `lambda_n(Omega) = lambda_n(0) - Omega^2`: the synthetic family of ADR 0403 A6 with `S = -1`, and its crossings
   with order k are `Omega_k = omega_n,h / sqrt(k^2 + 1)` with `omega_n,h = sqrt(lambda_n(0))` of the file run; the table
   interpolates linearly in `Omega^2`, exact for this family. Speed list `[0, 50, 500, 1000, ..., 7000]` (16 speeds, every
   speed below `omega_1`, so no loss of stiffness): track 0 crosses k = 1, 2, 3, 4 at `5606, 3546, 2507, 1923 rad/s`, once
   each; track 1 (`3 omega_1 = 23786`) crosses k = 4 at `3 x 7928.6/sqrt(17) = 5769 rad/s` only (k = 3 would be 7522, above
   the list). The A2a measure at every speed `Omega_j > 0`: `(lambda_n(0) - lambda_n(Omega_j))/Omega_j^2`, 1 exactly in exact
   arithmetic; ADR 0403 measured 1.9e-9 at 50.48 rad/s (the eigen tolerance against a small `Omega^2`).
4. **The full operator** of the same bar (stress stiffening on): `lambda_1 = lambda_1(0) + Omega^2 (Q_1 - 1)`, `Q_1 = 1.0725`
   (ADR 0403 arithmetic 2), so its k = 4 crossing is at `omega_1/sqrt(16 - 0.0725)`, `1.033` times the softening-only
   form: the negative control N3 sees it (error about 3e-2 against the limit 1e-8 of A4).

## Design

### D1. The tables and their own schema (clauses c1, c5)

Three optional top-level tables, at most one per case, each an analysis built on a pre-stress. They are checked against
`solid_case::intermediate_schema()`, a `rcfd_core::settings::Schema` of their own; `schema()` is not changed, so its JSON
Schema, its three digest tests and every golden stay as they are. In `parse_toml_in` the three tables are taken out of the
parsed value before `collect_errors(&schema(), ..)` and checked by `collect_errors(&intermediate_schema(), ..)`; a file
without them takes exactly the code path it took before (the second check is not called).

- `[buckling]`: `factors` (integer >= 1, default 2), `tolerance` (default 1e-10), `residual_test` = `backward` (default, as
  `BucklingOptions::new`) / `relative`. `BucklingOptions::new(factors).tolerance(..).residual_test(..)`.
- `[prestressed_modal]`: `modes` (default 6), `tolerance` (1e-10), `residual_test` = `relative` (default, as `[analysis]`)
  / `backward`. `ModalOptions::new(modes).tolerance(..).residual_test(..)`.
- `[rotating]`: `axis` (3 numbers, required, not zero), `origin` (3 lengths, default the origin), `speeds` (a list of plain
  numbers in rad/s, required, at least one, finite, at least 0, strictly increasing), `modes` (default 4), `tolerance`
  (1e-10), `residual_test` (`relative` default / `backward`), `stress_stiffening` (default true), `spin_softening` (default
  true), `orders` (engine orders of the crossings, integers >= 1, default `[1, 2, 3, 4]`), `table` (the CSV file written,
  default `campbell.csv`; empty: none). `RotatingOptions::new(modes).modal(ModalOptions::new(modes).tolerance(..)
  .residual_test(..)).stress_stiffening(..).spin_softening(..)` with `static_options` from `[solver]`.

The pre-stress of `[buckling]` and `[prestressed_modal]` is the static solve of the case's own constraints and loads with
the options of `[solver]` (`rcfd_fem::solve::solve_static`, then `Prestress::from_static`): the same calls as the library
tests. The pre-stress of `[rotating]` is the centrifugal load at 1 rad/s of `RotatingPart::new`.

### D2. Refusals (clauses c3a, c3b, c3d), each a diagnostic with the dotted key and its line

- an unknown key in a new table (`collect_errors` with the new schema): `unknown setting`, path and line of the key (c3a);
- `[buckling]` or `[prestressed_modal]` without any `[loads.<name>]`: path `loads`, the line of the analysis table's header,
  message `requires the pre-stress load: at least one [loads.<name>]` (c3b: the analysis lacks a required table);
- `[rotating]` without `axis` or `speeds`: `required`, path of the key, line of `[rotating]` (c3b);
- `speeds` not strictly increasing: path `rotating.speeds`, line of `speeds`, message naming the index and the two values
  (c3d); a negative or non-finite speed and an empty list likewise; a zero or non-finite axis: path `rotating.axis`;
- two of the three tables: path of the second in name order, `one analysis per case`;
- `[analysis]` with one of them: path `analysis`, `does not apply: the analysis is [<table>]`;
- `[rotating]` with `[loads.<name>]`: path `loads.<name>`, `does not apply: the pre-stress of a rotating part is its
  centrifugal load` (the library leaves the model's loads out; a key is not silently ignored, ADR 0438 D1);
- `[rotating]` with `output.vtu` given: path `output.vtu` (the rotating run writes the table and the report);
- one of them with `[reduction]` or `[superelements.<name>]`: path of the analysis table;
- `run_solid_case_file` and `run` with one of them: path of the table, naming `run_solid_case_any`.

### D3. The run and its outputs

`SolidSetup` gains `pub intermediate: Option<IntermediateAnalysis>` (`None` for every file without the tables). The new
`run_intermediate(setup) -> Result<IntermediateRun, Vec<Diagnostic>>` and the variant `CaseRun::Intermediate` of
`run_solid_case_any`:

- buckling: `buckling::factors(model, &Prestress::from_static(model, &solve_static(model, &opts)?)?, &options)`; the `.vtu`
  with one point array `mode_<k>` per factor (the modes on the result's `DofMap`); the report `analysis` = `buckling`,
  `unknowns`, `factors`, `exhausted`, `solver` (`iterations`, `residuals`, `sturm_shift`, `sturm_counted`);
- pre-stressed modes: `geometric::prestressed_modes(model, &prestress, &options)`; the `.vtu` of `modal_vtu_string`; the
  report as a modal one with `analysis` = `prestressed_modal`;
- rotating: `RotatingPart::new(model, axis, origin, &options)?.campbell(&speeds)`; the CSV file `table` with the bytes of
  `CampbellTable::to_csv`; the report `analysis` = `rotating_modal`, `axis`, `origin`, `orders`, and `campbell`, the value
  of `CampbellTable::to_json(orders)` parsed.

`format` stays `rcfd-solid-report/1`; `outputs` as before. A library error is a diagnostic with the path of the table.

## Checks

All new tests in `crates/rcfd-api/tests/si_solid_case.rs` (the file the stub names), the case files of the closed forms
under `crates/rcfd-api/tests/solid_cases/` (not hashed by `case_hashes_w48u`, ADR 0438), refusal texts in the test file
parsed in memory. Release profile, each registered run once:
`cargo test -p rcfd-api --release --test si_solid_case -- --nocapture --test-threads=1`. The bit measure is ADR 0438's:
largest `|a - b| / max |b|` over every value compared, with the bits compared as well.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| B1 | c1 | `buckling_column.toml` (Tet10 `40 x 2 x 2`, column C, 2 factors) against the library calls: factors and modes | 1e-12, identical expected | acceptance of F-403 | 0 | inf | code verification |
| B2 | c1 | `prestressed_beam_tension.toml` and `prestressed_beam_compression.toml` (beam B, Tet10 `40 x 2 x 1`, 2 modes, backward test) against the library: eigenvalues, frequencies, modes | 1e-12, identical | acceptance of F-403 | 0 | inf | code verification |
| B3 | c1 | `rotating_bar.toml` (bar B, `stress_stiffening = false`) and `rotating_bar_full.toml` (both effects) against `RotatingPart::new(..).campbell(..)` by library calls: every track's eigenvalues, frequencies and modes at every speed, the losses, the CSV text | 1e-12, identical | acceptance of F-403 | 0 | inf | code verification |
| A1 | c2a | `buckling_column.toml`: `abs(lambda_1 s A / P_c - 1)`, `P_c = 1.028084e6 N` | <= 0.01 | ADR 0390 A10 (F-395) | 1e-3 to 4e-3 | 2.5 to 10 | solution verification |
| A2 | c2b | `rotating_bar.toml`: `abs((lambda_n(0) - lambda_n(Omega_j))/Omega_j^2 - 1)`, n = 1, 2, every `Omega_j > 0` of the list | each <= 1e-3 | ADR 0403 A2a (F-396) | <= 2e-9 | 5e5 | code verification |
| A3 | c2c | `rotating_bar.toml`: the crossings of the report and of `crossings(k)`: track 0 exactly one with each k = 1..4; track 1 none with k = 1..3, one with k = 4 | as stated | arithmetic 3 | as stated | | code verification |
| A4 | c2c | each crossing of A3 against `sqrt(lambda_t(0)/(k^2 + 1))` (relative) | each <= 1e-8 | ADR 0403 A6 (F-396) | 1e-13 | 1e5 | code verification |
| A5 | c2 (stub) | beam B from the two pre-stressed files and `prestressed_beam_rest.toml` (the same model, `[analysis] type = "modal"`, 2 modes, backward): `abs(Delta_n / Delta_n,ref - 1)`, n = 1, 2, tension and compression | each <= 0.01 | ADR 0390 A6, A7 (F-395) | 1e-3 to 5e-3 | 2 to 10 | solution verification |
| K1 | c1 | the reports: buckling `factors` and the prestressed `eigenvalues` equal the results' (bits); the CSV file's bytes equal `to_csv()` of the run; the report's `campbell` equals `to_json(orders)` parsed; the buckling `.vtu` has `mode_1`, `mode_2` and equals the text built from the result | as stated | ADR 0438 K3 | by construction | | code verification |
| R1 | c3a | `[rotating]` with `speed = [..]`, and `[buckling]` with `factor = 2`: path and line of the key, `unknown setting` | as stated | acceptance | D2 | | code verification |
| R2 | c3b | `[buckling]` with no `[loads.<name>]`: path `loads`, line of `[buckling]`; `[prestressed_modal]` the same; `[rotating]` without `speeds`: path `rotating.speeds`, line of `[rotating]` | as stated | acceptance | D2 | | code verification |
| R4 | c3d | `speeds = [0.0, 100.0, 100.0]` and `speeds = [0.0, 200.0, 100.0]`: path `rotating.speeds`, the line of `speeds`, the message naming index 2 | as stated | acceptance | D2 | | code verification |
| R6 | D2 | the other refusals of D2, one text each (two tables; `[analysis]` with `[buckling]`; `[rotating]` with a load; `[rotating]` with `output.vtu`; `[rotating]` with `axis = [0, 0, 0]`; a negative speed; `[buckling]` with `[reduction]`; `run_solid_case_file` of `buckling_column.toml`): path and line as D2 | as stated | D2 | D2 | | code verification |
| S1 | c4 | every file of `crates/rcfd-api/tests/solid_cases/` of the base (nine files) run by `run_solid_case_file` into a temporary folder: the FNV-1a 64 digest of the report text with `outputs` removed and of the `.vtu` bytes, against the digests of the same function on a `git archive` copy of 719fe334, recorded in amendment 1 before any library line (`crates/rcfd-api/tests/si_solid_case_default_bits.rs`, which uses only the API of 719fe334) | equal | acceptance of F-403 | equal | | unchanged default output |
| S2 | c5 | unedited existing tests pass: `rcfd-api` `sb_solid_case`, `sb_solid_case_iterative`, `f616_superelement_case`, `f616_superelement_case_default_bits`, `solid_case_fan_blade_f593`, `solid_case_reduction_keys_f889` (the three schema digests among them), `physics_schema`, `case_hashes_w48u`, `w48v_case_hashes`, `rules_w19c`, `baseline_hashes`; `rcfd-cli` `cli`; `rcfd-mcp` `tool_list_f275` | all pass, none edited | acceptance of F-403; rule 3 | pass | | unchanged default output |
| S3 | c5 | `git diff 719fe334 --stat` lists only `solid_case.rs`, `docs/solid-case-file.md`, the new tests, case files and patch, ADR 0863 and the proposal file | as stated | brief, files owned | as stated | | unchanged default output |

### Negative controls

| Id | Control | Expected |
| --- | --- | --- |
| N1 | B1's measure with the library column built with `E = 2.0000000002e11` | above 0, below 1e-6 (the comparison can fail) |
| N2 | `buckling_column.toml` with the traction reversed (tension), in memory | no factor: `factors` empty and `exhausted` given in the report, not an error |
| N3 | A4's measure on `rotating_bar_full.toml` (stress stiffening on) for track 0, k = 4, against the softening-only form | above 1e-3 (the stiffening is seen; arithmetic 4: about 3e-2) |

### Mutations (rule 16)

Run on a scratch copy (`git archive` of the branch in the scratch folder), each once; MU1 also committed as
`crates/rcfd-api/tests/si_solid_case.mutation.patch` with
`# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test si_solid_case r4`.

| Id | Mutation (in `solid_case.rs`) | Expected to be caught by |
| --- | --- | --- |
| MU1 | the increase test of `speeds` accepts equal speeds (`<=` for `<`) | R4 |
| MU2 | `stress_stiffening` ignored (always true) | A2, A4, B3 |
| MU3 | `buckling.factors` ignored (always 1) | B1, K1 |
| MU4 | the pre-stress of `[prestressed_modal]` negated (`scaled(-1.0)`) | A5, B2 |
| MU5 | the refusal of `[analysis]` with a new table removed | R6 |
| MU6 | the axis read as `(axis[2], axis[1], axis[0])` | B3, A2 |
| MU7 | the new tables not checked against their schema (an unknown key accepted) | R1 |
| MU8 | the report's crossings built with the orders `k + 1` | A3, A4 |

## Size

Size (agent): partial; 1; 0; 2; 160000

## Decision rule

- **done for this part**: B1 to B3, A1 to A5, K1, R1, R2, R4, R6 and S1 to S3 met on the single run, N1 to N3 as expected,
  every mutation caught, no amendment after a run except the one S1 names (the base digests, before the code).
- **partial for this part**: any of them missed (kept as a `*_known_miss` record with the limit intact), a mutation not
  caught, or a check met only after an amendment made after its run.
- **F-403** is partial after this registration whatever its outcome: c2d to c2g, c3c and c3e are the second
  registration's (open question 1). Proposed status partial.

## What is not covered

The analyses and model data of the second part (above). Pre-stress from anything but the case's own linear static solve
(no nonlinear pre-stress, no thermal pre-stress beyond what the static solve already carries). Rotating modes of a sector,
Coriolis and whirl. Buckling and pre-stressed modes on the transformation path are what the library gives (the file adds
no linear constraint, rigid set or support). The CLI subcommand and MCP tools are F-405's.

## Open questions for the maintainer

1. **The rest of F-403.** Options: (a) a second registration of F-403 (rule 13: no acceptance of its own) for cyclic modes
   by harmonic index, harmonic response, linear transient, the linear constraints, rigid sets, supports and element
   properties, with the file keys they need (an annular sector map of the box and Hex20, a mode-shaped or harmonic load,
   an initial state from a mode, a skew direction); (b) split the rest into new items with their own acceptance, one per
   analysis. Recommendation: (a), issued next so that F-405 starts on the whole file. Not taken here (rule 6: scope).
2. **One schema or two.** The new tables have `intermediate_schema()` beside `schema()`, so that no digest test and no
   golden changes in this work. Options: (a) keep two schemas, F-405 validates against both; (b) fold them into `schema()`
   in a later item as an additive golden edit of the three digests. Recommendation: (a) until a schema export of the solid
   case file is needed, then (b). Not taken here (rule 6: it would change goldens).

## Amendment 1 (2026-11-29): the base digests of S1 and the folder of the new case files, before any library line

Written after the base run that S1 names and before any library line of F-403; no check of this registration has run.

1. **The base digests of S1.** `crates/rcfd-api/tests/si_solid_case_default_bits.rs` (the API of 719fe334 only) was run once
   on a `git archive` copy of 719fe334 in the scratch folder (`cargo test -p rcfd-api --release --test
   si_solid_case_default_bits`, log `base_s1.log`). Its digests, FNV-1a 64 of the report without `outputs` and of the
   `.vtu` bytes, are now the constants of that file: `bar_hex8` `0x71d9853df694dc18`, `0x8768e683116457a9`;
   `box_exact_bounds` `0xc7825639084ee23f`, `0xe6eef6a7466fe599`; `cantilever_f381_hex8` `0x26001aecd0e30e80`,
   `0xe6eef6a7466fe599`; `cantilever_hex8` `0x7f75b31da515730f`, `0x03d6666f4abe98b2`; `cantilever_tet10`
   `0x1606c37ced5fd0bd`, `0xcdf4cbb6f54e636b`; `cantilever_tet10_amg` `0x44b8b5dcc003876b` (the run is refused at the
   rounding floor of ADR 0849: the digest is of its diagnostics), no `.vtu`; `cantilever_tet10_amg_1e8`
   `0xe836549e332e5c5a`, `0x9cadc6fd22673639`; `gmsh_uniaxial` `0xadc90d29e14e9994`, `0xaa42e24872ef0ea8`;
   `gmsh_uniaxial_v22` `0xf95c618169205855`, `0x755a552e375fa0a3`. S1 on the branch compares with these, equal.
2. **The folder of the new case files.** The registration put them under `crates/rcfd-api/tests/solid_cases/`. The unit
   test `r1_f990_solid_case_files_are_told_from_flow_cases` of `crates/rcfd-runner/src/mesh.rs` (ADR 0840) counts the
   `.toml` files of that folder and asserts 9: a new file there would fail an existing test. They go to
   `crates/rcfd-api/tests/solid_cases_si/` instead (no test walks it; `case_hashes_w48u` hashes `tests/fixtures/` only).
   S2 adds that test: `cargo test -p rcfd-runner --release --lib r1_f990`. S3's list reads `tests/solid_cases_si/` for
   `tests/solid_cases/`.

## Addendum 1: results (2026-11-29)

The registered run was made once, at b353acfb (`cargo test -p rcfd-api --release --test si_solid_case --test
si_solid_case_default_bits -- --nocapture --test-threads=1`, log `run1.log` in the scratch folder): 6 tests, all passed. No
amendment after a run.

| Id | Measured | Limit | Met |
| --- | --- | --- | --- |
| B1 | factors and modes 0 (bit-identical) | 1e-12 | yes |
| B2 | tension and compression: eigenvalues, frequencies, modes 0 (bit-identical) | 1e-12 | yes |
| B3 | softening only and both effects: every track's eigenvalues, frequencies, modes 0 (bit-identical), the same losses (none) and CSV text | 1e-12 | yes |
| A1 | `lambda_1 s A / P_c`: 1.728e-3 from 1 (Tet10 `40 x 2 x 2`) | 0.01 | yes |
| A2 | n = 1: 7.03e-10, n = 2: 5.72e-10 (largest over the 15 speeds above 0) | 1e-3 | yes |
| A3 | track 0 one crossing with each k = 1..4, track 1 none with k = 1..3 and one with k = 4 | as stated | yes |
| A4 | largest 3.1e-14 (track 0 k = 2); the others 2.0e-14, 4.4e-16, 1.8e-14, track 1 k = 4 1.8e-15 | 1e-8 | yes |
| A5 | tension n = 1, 2: 6.01e-4, 2.11e-3; compression 4.44e-4, 1.96e-3 | 0.01 | yes |
| K1 | report factors and eigenvalues by bits, the `.vtu` arrays `mode_1`, `mode_2`, the CSV file equal to `to_csv`, the report's `campbell` equal to `to_json(orders)`, no `.vtu` of a rotating run | as stated | yes |
| R1 | `rotating.speed` line 17, `buckling.factor` line 21, `unknown setting` | as stated | yes |
| R2 | `loads` at the line of `[buckling]` and of `[prestressed_modal]`; `rotating.speeds` `required` at the line of `[rotating]` | as stated | yes |
| R4 | equal and decreasing speeds: `rotating.speeds` at the line of `speeds`, `not increasing: index 2 ...` | as stated | yes |
| R6 | all eight refusals with their path and line | as stated | yes |
| S1 | the nine basic files: report and `.vtu` digests equal to amendment 1's | equal | yes |
| S2 | `rcfd-api` `sb_solid_case`, `sb_solid_case_iterative`, `sb_solid_case_tet10_floor_adr0849` (added, it runs the changed code), `f616_superelement_case`, `f616_superelement_case_default_bits`, `solid_case_fan_blade_f593`, `solid_case_reduction_keys_f889`, `physics_schema`, `case_hashes_w48u`, `w48v_case_hashes`, `rules_w19c`, `baseline_hashes` in one run, exit 0; `rcfd-cli` `cli` 8 passed; `rcfd-mcp` `tool_list_f275` 8 passed; `rcfd-runner` `r1_f990` 1 passed; none edited | all pass | yes |
| S3 | `git diff 719fe334 --stat`: `solid_case.rs`, `docs/solid-case-file.md`, the two new tests, the six files of `tests/solid_cases_si/`, this ADR (and, after this addendum, the patch and the proposal file) | as stated | yes |

Negative controls: N1 4.21e-11 (above 0, below 1e-6), as expected; N2 tension: no factor, `exhausted` = 1.026e10 in the
report, as expected; N3 3.30e-2 (above 1e-3), as expected.

Mutations, each run once on a `git archive` copy of b353acfb (logs `MU1.log` to `MU8.log`), all caught:

| Id | Caught by |
| --- | --- |
| MU1 equal speeds accepted | R4 (the library then refuses the list under the path `rotating`, not at `speeds`) |
| MU2 `stress_stiffening` ignored | B3, A2, A3, A4 |
| MU3 `factors` ignored | B1, K1 (the `.vtu` array count), N1 |
| MU4 pre-stress negated | B2, A5 (2.0 from 1) |
| MU5 `[analysis]` refusal removed | R6 |
| MU6 axis reversed in order | B3, A2, A3, A4 |
| MU7 the new tables not checked | R1 |
| MU8 report crossings with `k + 1` | K1 only (registered: A3, A4; those read the table's own crossings, not the report, a deviation of the expectation, not of a limit) |

MU1 is committed as `crates/rcfd-api/tests/si_solid_case.mutation.patch`; all 115 committed mutation patches still apply
(`git apply --check`).

Also run: `cargo test -p rcfd-api --release --lib` 160 passed, 4 ignored; `cargo clippy -p rcfd-api --all-targets -- -D
warnings` clean; `cargo fmt -p rcfd-api --check` stops on os error 206 on this machine, so `rustfmt --edition 2021
--check` was run on the three changed Rust files: clean. Not run: the whole workspace and the whole crates' integration
suites (rule 7); nothing heavy.

Deviations: the case files are in `tests/solid_cases_si/` (amendment 1, before the code); S2 has one more test than
registered (`sb_solid_case_tet10_floor_adr0849`); MU8's catcher as above.

Size (agent): partial; 1; 0; 2; about 170000

Decision by the registered rule: **done for this part** (every check met on the single run, every control as expected,
every mutation caught, the one amendment before the code). **F-403 is partial**: c2d to c2g, c3c and c3e are not covered
and wait for the second registration of open question 1.

## For the lead: roadmap entries

> F-403 status partial.

> ADR 0863, 2026-11-29, partial: the solid case file gains [buckling], [prestressed_modal] and [rotating] (a schema of their own, intermediate_schema(); schema() and its digests unchanged; run by run_solid_case_any), each bit-identical to the library run; from files the clamped-free column is 1.73e-3 from pi^2 E I/(4 L^2) (limit 0.01), the knife-edge beam's pre-stress shifts 4.4e-4 to 2.1e-3 (0.01), the radial bar's spin softening 7.0e-10 (1e-3) and its Campbell crossings 3.1e-14 (1e-8); unknown key, missing pre-stress load, missing speeds and a non-increasing speed list are refused with key and line; the nine basic files give the same report and .vtu digests; 8 of 8 mutations caught.

> F-403 gap: Done in ADR 0863: buckling, pre-stressed modes, rotating modes with the Campbell table, their closed forms and refusals. Missing: cyclic modes by harmonic index (the ring at index 2, the refusal of an index above N/2), harmonic response (the resonance peak), linear transient (free vibration of the bar), linear constraints, rigid sets, supports and element properties (the skew roller, the refusal of a property naming a missing set). A second registration of F-403 (ADR 0863 Q1).

The same entries are in `docs/roadmap/proposals/0863-F-403.json`.

## Answers of the maintainer (2026-11-29), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

1. Q1: option (a). A second registration under F-403 (rule 13), ADR 0866, for cyclic modes by harmonic index, the
   harmonic response, the linear transient, and the constraints, supports and element properties.
2. Q2: option (a). The new tables keep `intermediate_schema()` beside `schema()` until a schema export is needed.

Merged at ce4400b6 and pushed at d9420fc9. F-403 stays partial until ADR 0866.
