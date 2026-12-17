# ADR 1194: F-127 registration: a fixed-flux pressure condition on symmetry and slip planes whatever their normal

Status: **REGISTERED 2026-12-16, written before any code of this registration and before any run of its checks.** What was
done before this text: reading (below) and the listing of the fault's width by `git grep` (section "The width of the
fault"). No library or test code of this registration is written and no check was run. Results go in addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the F-127 controller. It answers the brief
`docs/adr/briefs/f127-oblique-symmetry-pressure.md` ([the brief](briefs/f127-oblique-symmetry-pressure.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. It builds the remedy that
[ADR 1193](1193-f127-registration-wedge-diagnosis.md) located and proposed as F-1209; that remedy adds no acceptance
clause of F-127, so it is registered under F-127 by rule 13. Branch `f127-oblique-symmetry-pressure`, at the brief's
commit aa7710b7d (`aa7710b7d`, on the wedge diagnosis's head cb720058d), the base B of every comparison below. Scratch
folder `E:/projects/cfd/w49i-work/f127-oblique-symmetry-pressure-scratch` (S below).

The lead took ADR 1193's question 1, option (a), and question 2, option (b), on the standing instruction of 2026-11-11
(take the recommendation); that is the lead's taking of the recommended option, not the maintainer's word.

Size (agent): partial; 1; 1; 1; 200000

## The item and this registration

F-127, partial. Acceptance (unchanged): "Bubble-column void-fraction profile and a cavitating hydrofoil/venturi
sheet-length trend match literature". This registration adds no clause. It builds ADR 1193's proposed F-1209 (a symmetry
or slip face fixed-flux in the pressure equation whatever its normal, opt-in, defaults bit-identical) and re-runs ADR
1192's V1 (corrected set-up of ADR 1193) and V2 on the wedge, then a probe of the venturi's cost.

## What was read

In full, before any other work: `AGENTS.md`, the rules (version 6), [ADR 1190](1190-f127-bubble-column-and-sheet-cavity-scoping-record.md),
[ADR 1192](1192-f127-registration-venturi-sheet-length-trend.md) and ADR 1193 with their addenda, the brief, and the test
files `crates/rcfd-fv/tests/cavitation_venturi_sheet_f127.rs` and `crates/rcfd-fv/tests/wedge_diagnosis_f127.rs`. In
part, at B: `crates/rcfd-fv/src/pressure.rs` (`PressureBc` and `pressure_bc`, lines 21 to 89; `corrected_flux_impl`,
lines 707 to 762; `boundary_hby_a`, lines 768 to 779), `crates/rcfd-fv/src/bc.rs` (the `Bc` trait with `type_name`, lines
63 to 79; `Symmetry`, lines 234 to 255; `SlipWall`, lines 257 to 319), `crates/rcfd-fv/src/varden.rs` (`effective_pbc`,
lines 689 to 709), `crates/rcfd-fv/src/vof.rs` (`VofSettings` and `VofSettings::new`, lines 473 to 555; the four calls of
`pressure_bc`, lines 1053, 1116, 1732, 1944, and the uses of `fixed_u` at lines 1745 and 1860), the enclosing function of
every library caller of `pressure_bc`, `crates/rcfd-api/src/sim.rs` (the engine choice, lines 2049 to 2056),
[the tolerance table](../process/tolerances.md), and the case files and tests named in the width list.

## The width of the fault

### Every caller of `pressure_bc`

Command: `git grep -n "pressure_bc("` at B; the enclosing `impl` and function found by reading up from each line.

| file:line | function | solver |
|---|---|---|
| `crates/rcfd-fv/src/simple.rs:848` | `SimpleSolver::iterate` | steady SIMPLE/SIMPLEC |
| `crates/rcfd-fv/src/pimple.rs:1790` | `PimpleSolver::consistent_context` | PISO/PIMPLE (consistent correctors) |
| `crates/rcfd-fv/src/pimple.rs:2057` | `PimpleSolver::step_with` | PISO/PIMPLE |
| `crates/rcfd-fv/src/pimple/fractional.rs:143` | `PimpleSolver::step_fractional` | PISO/PIMPLE fractional step |
| `crates/rcfd-fv/src/pimple/face_consistent.rs:147, 235, 276` | unit tests `g1_...`, `p0_...`, `p1_...` | PISO/PIMPLE (unit tests) |
| `crates/rcfd-fv/src/coupled.rs:303` | `CoupledSolver::with_solids` | pressure-velocity coupled solver |
| `crates/rcfd-fv/src/overset.rs:1318` | `OversetSolver::advance` | overset |
| `crates/rcfd-fv/src/overset.rs:1692` | `OversetSolver::piso` | overset |
| `crates/rcfd-fv/src/immersed_start.rs:151` | `project_start` | immersed-boundary start projection |
| `crates/rcfd-fv/src/varden.rs:693` | `VarDensitySolver::effective_pbc` | variable density; **already fixed-flux on every `symmetry` patch whatever its normal** (lines 689 to 709, since ADR 0005) |
| `crates/rcfd-fv/src/vof.rs:1053, 1116` | `VofSolver::validate_extensions` | VOF (only `has_dirichlet`) |
| `crates/rcfd-fv/src/vof.rs:1732` | `VofSolver::step` | VOF |
| `crates/rcfd-fv/src/vof.rs:1944` | `VofSolver::boundary_p_rgh` | VOF (diagnostic) |
| `crates/rcfd-api/src/sim.rs:3180` | `Simulation::steady_divergence_message` | case tree, report of any engine |
| `crates/rcfd-api/src/sim.rs:4947` | `Simulation::pressure_face_values` | case tree, report of any engine |
| `crates/rcfd-api/src/mixing_run.rs:348` | `MixingRun::exchange` | mixing-plane runner (PIMPLE blocks) |

Tests that call `pressure_bc` directly (to read `fixed_u`, the coefficients or face values): 23 call sites in
`crates/rcfd-api/tests` (consistent_correctors_case_f301, f869 two files, f881, fan01_rotor_frame_w36c, mixing_plane_run,
validation_cylinder_re100 three files), `crates/rcfd-fv/tests` (consistent_correctors_f301, consistent_periodic_f367,
flux_boundary_f298, fractional_body_force_f771, fractional_step_consistent_f454, gradient_pressure_f291, immersed_solid_f219,
overset_f487, w34c_symmetry, w35a_seam, warped_kernel_f285_diag, wedge_diagnosis_f127) and `crates/rcfd-post/tests`
(f966_second_order_wall_force). They call it without the option, so they are unaffected by an opt-in.

### Tests, examples and case files with a symmetry or slip face whose normal is not along an axis

Method. (1) `git grep -l -E "Symmetry\b|SlipWall|\"symmetry\"|= \"symmetry|partialSlip|Symmetry\)"` over the test
directories of every crate, `cases`, `example-projects`, `bench` and `crates/rcfd-mcp/tests`; (2) of these files, those
that also contain a word of a geometry that can make a plane oblique (`warp`, `wedge`, `sector`, `ogrid`, `annulus`,
`circular`, `rotated`, `revolve`, `import`, `fluent`, `openfoam`, `skew`, `naca`), and separately those with `.cos()`,
`.sin()`, `sin_cos` or `rotate` (a rotation written by hand); (3) for each, the symmetry/slip patch and the mesh that
carries it were read. A face is axis-aligned if all points of its patch share one coordinate (a plane `x`, `y` or `z` =
const), which `warp`s that move points within that plane keep.

Oblique, on a solver that uses `pressure_bc` without the varden treatment:

- `crates/rcfd-fv/tests/cavitation_venturi_sheet_f127.rs` (ADR 1192): the wedge's `zmin`, `zmax` (at -+1 deg) and, on the
  venturi, `ymin` (a cone); VOF.
- `crates/rcfd-fv/tests/wedge_diagnosis_f127.rs` (ADR 1193): W, Qr side planes; also the axis strip `ymin` of the
  quarter wedges Qa, Qr and Q90 is one planar facet from `phi0` to `phi0 + 90 deg`, normal at 45 deg to the axes for Qa
  and Q90 (for Qr it lies along `-e_y`); and Qa's free-slip outer wall `ymax` under the uniform flow; VOF. ADR 1193's K
  counted only `zmin`, `zmax`.

Oblique, but on the variable-density solver, whose `effective_pbc` already makes every `symmetry` face fixed-flux:
`crates/rcfd-fv/tests/varden_nozzle.rs`, `varden_realgas_nozzle.rs`, `varden_transient_duct.rs`, `varden_ideal_hash.rs`
(`ymax` warped by the nozzle profile), and `crates/rcfd-api/tests/convergence_diagnosis.rs` (generator `nozzle_2d`, `ymax`
the cosine wall; `density = "ideal_gas"` selects `Engine::VarDensity`, sim.rs line 2053).

Oblique, not a `pressure_bc` caller: `cases/wedge/wedge.toml` (`wedge_2d` ramp, `compressible_bc = "slip"`, the
compressible engine). Oblique and only a mesh import check (no solver run): `crates/rcfd-io/tests/fluent_3d_w39a.rs`
(`outer` of a warped annulus as `symmetry`), `crates/rcfd-io/tests/f1022_region_role_eval.rs` (role names).

Axis-aligned (every other hit, by reading): the `zmin`/`zmax` end planes of every `annulus_3d*` case (bc_catalogue,
cyclic_partner_h1_w45c, mrf_cyclic_seams_w44c, revolved_sector_w45b, rotating_foundation, rotating_mesh_study, sliding_case_f303
in rcfd-api and rcfd-cli, sliding_planar_case_f729, sliding_sector_case_f711, symmetry_uniform_f712,
`bench/speed/c11_sliding_annulus.toml`, the rotor_rules_f1033 cases); the `ymax` of the sheared boxes of
consistent_extensions_f322 and consistent_periodic(_defaults)_f367 (`x += SHEAR y` keeps `y` = const); boxes and channels
(far_field_w49f, sa_relax_nut_second_case_f967, consistent_correctors_case_f301, ale_flows, immersed_unsteady_force_f346,
`cases/packed_bed/packed_bed.toml` on `channel_2d`, wall_motion, w34c_symmetry, symmetry_flux_f531,
relaxed_pimple_diagonal_f538 on unmoved points); the compliant-wall cosim tests (cosim_f139, f361, f362, the f360/f444/f481
case tests), whose wall displacement is along `x` only, so `ymin`/`ymax` stay planes `y` = const. The `cos`/`sin` hits of
the other files are initial fields, sources or closed forms. The rotated NACA example cases (`rotate_z_deg`) have no
symmetry or slip patch.

So outside F-127's own two test files no test or case runs an oblique symmetry or slip face through a solver that uses
`pressure_bc` without the varden treatment. The limit of this method: a mesh read from a file, or built by a generator not
named in a file, is classified only through its patch names; no case of that kind with a symmetry patch was found.

## Design

### The condition, from first principles

A symmetry plane and an impermeable slip wall have zero normal velocity on the plane: `u . n = 0`. The face flux is then
`phi_f = u_f . S_f = 0` whatever the pressure, so the flux is prescribed. In the projection, a face whose flux is prescribed
contributes its known flux to the continuity balance of its cell and nothing that depends on the pressure: the pressure
equation's boundary term is homogeneous Neumann, `dp/dn = 0` in the discrete equation, coefficients `a = 1, b = c = d = 0`.
This is exactly what `pressure_bc` already sets for a face whose velocity coefficient `a` of the normal's largest component
is zero (the axis-aligned branch, lines 49 to 72), and what `VarDensitySolver::effective_pbc` sets for every `symmetry`
face. The flux the fixed branch uses is `u_b . S_f` (pressure.rs line 743) with `u_b` the face value of the velocity
condition; for `Symmetry` that value is `u_P - n (n . u_P)` (bc.rs line 250: component `k` is `(1 - n_k^2) u_k - n_k
sum_{j != k} n_j u_j`), and for `SlipWall` `kappa (u_P - n (n . u_P)) + g` with `g` tangential (lines 293 to 314); in both
`u_b . n = 0` to rounding, so the flux is zero to rounding (row F0 checks it). Nothing in this is new physics; the change is
which faces are classified as fixed-flux.

### Where it lives and how it is reached

- `pressure.rs`: a new `pub fn pressure_bc_with(geom, u, p, oblique_symmetry: bool) -> PressureBc`. `pressure_bc(geom, u,
  p)` becomes `pressure_bc_with(geom, u, p, false)`. With `false` the classification is the present code unchanged, so
  every caller gets the bytes it gets now. With `true`, after the present classification, every face of a patch whose
  velocity condition has `type_name()` `"symmetry"` (`Symmetry`), `"shear"` or `"partialSlip"` (`SlipWall`) and whose
  pressure condition is not coupled is set `fixed_u = true` with coefficients `(1, 0, 0, 0)`, as the axis-aligned branch.
  These three names are the only `Bc` types with an impermeable normal (`git grep -n -A1 "fn type_name"`).
- The VOF solver asks for it through a new field of `VofSettings`, `oblique_symmetry_flux: bool`, `false` in
  `VofSettings::new` (the only constructor; `git grep "VofSettings {"` finds no other literal), and its four calls of
  `pressure_bc` become `pressure_bc_with(.., settings.oblique_symmetry_flux)`. These are lines in `vof.rs`, which part A
  owns: by the brief (task 4) the work builds and checks `pressure.rs` and the new test file first, then hands back WAITING
  ON FILE with the exact lines, and goes on after merging part A's finished head. No other solver is wired (opt-in, out of
  scope; the case tree gets no key, ADR 1190).

### The tests (one new file, `crates/rcfd-fv/tests/oblique_symmetry_pressure_f127.rs`)

Meshes and flows as ADR 1193 (`W`, `Qa`, `Qr`, `Q90`, the box `B`, uniform flow U, pipe flow P with its set-up and
`courant_max = infinity`), and ADR 1192's V1 and V2 set-ups and venturi, rebuilt in the new file (existing test files are
not edited). Every maximum is NaN-aware (ADR 1193 amendment 1). Part 1 (pressure.rs only): K0, K1, K2, F0, D0a. Part 2
(after the `vof.rs` lines): D0, Qr, W, NC-Qr, NC-W, A2-d', A2-e', V1c, V2a, V2b, then the probe P1.

### Table of checks

| row | check | limit | source of the limit | estimate | margin | kind |
|---|---|---|---|---|---|---|
| K0 | option off: faces of `zmin`+`zmax` not fixed-flux on W, Qa, Qr; venturi `ymin`, `zmin`, `zmax` | equal to ADR 1193's K: 320, 0, 320; 171, 6900, 6900 | ADR 1193 addendum 1, row K (same code by the same route) | equal | n.a. | unchanged default output |
| K1 | option on: faces of every symmetry/slip patch not fixed-flux, on W, Qa, Qr (all four lateral patches), the venturi (`ymin`, `zmin`, `zmax`) and Qr with `SlipWall` (Navier, `l = 1e-3`) side planes; their coefficients | 0 everywhere; coefficients exactly `(1, 0, 0, 0)` | the design (F-1209's acceptance, ADR 1193) | 0 | n.a. | code verification |
| K2 | `p_rgh` fixed (`FixedValue` 0) on `zmin`, `zmax`: option on Qr gives `(1, 0, 0, 0)` there, as the option off does on Qa (control) | exact | the axis-aligned branch (pressure.rs lines 61 to 68) | equal | n.a. | code verification |
| F0 | option on, Qr and W, a cell field with all three components non-zero: `max abs(u_b . S_f) / (abs(u_P) abs(S_f))` over the symmetry faces | `<= 1e-12` | tolerance table, "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates) | 1e-16 | 1e4 | code verification |
| D0a | box B (`Symmetry` on `ymin`, `ymax`, `zmin`, `zmax`, `p_rgh` fixed on `xmax`): `pressure_bc_with(.., true)` against `pressure_bc` | every coefficient, `fixed_u` and `coupled` bit-equal | rule 3; tolerance table, "Bit-identity of default output" | equal | n.a. | unchanged default output |
| D0 | B under U from rest (ADR 1193's B0 set-up), 20 steps, `oblique_symmetry_flux` off and on: `u`, `p_rgh`, `phi` | bit-equal | as D0a | equal | n.a. | unchanged default output |
| Dh | `cargo test -p rcfd-api --release --test baseline_hashes`, the file unedited | passes | rule 3 | passes | n.a. | unchanged default output |
| Qr | option on, Qr under P (ADR 1193's set-up), 200 steps: every value finite; the host's Courant number of the new flux at every step | finite; `<= 1` | F-1209's acceptance (ADR 1193); ADR 1192 R0 (ADR 0056 addendum item 4) | 0.04 | 25 | code verification |
| W | as Qr on W | as Qr | as Qr | 0.04 | 25 | code verification |
| NC-Qr | negative control: option off, Qr under P: the first non-finite step (ADR 1193: 65) | non-finite at a step `<= 200`; the step reported against 65 | ADR 1193 addendum 1, A2-PE | 65 | n.a. | code verification |
| NC-W | as NC-Qr on W (ADR 1193: 14) | non-finite at a step `<= 200`; reported against 14 | as NC-Qr | 14 | n.a. | code verification |
| A2-d' | option on for both: rotation residual Qr-Qa under P (ADR 1193 A2-d's measure, `D_p` scaled by `8 mu U L / R^2`) | each `<= 1e-8` | ADR 1193 A2-d (tolerance table, "Same discrete problem by two routes") | 1e-9 | 10 | code verification |
| A2-e' | option on for both: rotation residual Q90-Qa under U and P (ADR 1193 A2-e's measure; addresses its miss 1.696e-8) | each `<= 1e-8` | ADR 1193 A2-e | 1e-8 | 1 | code verification |
| V1c | option on: ADR 1192's V1 on its wedge started from the exact field (ADR 1193's correction, A1-W), 20 steps: `E_u`, `E_p` | each `<= 1e-6` | ADR 1192 V1 (tolerance table, "Agreement with a closed form") | 1e-15 | 1e9 | code verification |
| V2a | option on: ADR 1192's V2 (its set-up unchanged: no-slip wall, `mu = 1`, `U = 0.01`, 200 steps of 0.01 s, nr 8 and 16): observed order `log2(E(8)/E(16))` | `>= 1.5` | ADR 1192 V2a (tolerance table, "Observed order of accuracy") | 2.0 | 1.3 | solution verification |
| V2b | `E(16)`; pressure-gradient error against `-8 mu U/R^2` at nr 8 and 16 | reported | n.a. (measurement, ADR 1192 V2b) | 3e-3; 5e-3 | n.a. | solution verification |
| D1 | `git diff --stat B..head`: new files plus the opt-in lines of `pressure.rs` and, after the merge, of `vof.rs` | as stated | rule 3 | met | n.a. | unchanged default output |
| D2 | `cargo fmt -p rcfd-fv --check`; `cargo clippy -p rcfd-fv --all-targets -- -D warnings` | clean | rule 7 | clean | n.a. | code verification |
| D3 | `python scripts/roadmap_proposals.py check --start 1209` on the proposal; `python scripts/process_report.py --check` | pass, except a generated file only not current | rules 7 and 9 | pass | n.a. | code verification |
| D4 | the one full gate on GitHub (`windows-latest`, shards 4) on the final head | every non-ignored test of the new file `ok` in its log, every ignored one `ignored`; its failed set holds no test not failed in base run 49802544622 | the brief, task 6 | met | n.a. | unchanged default output |

### The probe (not a check)

P1: ADR 1192's venturi (6900 cells, `sigma = 0.40`, its settings) with `oblique_symmetry_flux = true`, up to 200 steps of
1e-5 s on 4 threads; per step the wall time, `p_iters`, `cav_iters`, `n_sub`, the flow Courant number. It stops after the
first step whose wall time exceeds 1 s and reports it (the brief: the cost diagnosis is a later part); else it reports the
mean per step and the scaled cost of ADR 1192's four runs (4 x 15000 steps). `#[ignore]`d as a heavy record, run once. The
run of ADR 1193's C3c shared the machine with part A's run; so may this one, and its wall times are stated with that.

### Runs and their order

All local, release, one at a time, `CARGO_BUILD_JOBS=2`, `RAYON_NUM_THREADS=4`, `CARGO_TARGET_DIR` in S, each registered run
once: part 1 rows; the mutations of part 1; WAITING ON FILE; after part A's merge, the `vof.rs` lines, part 2 rows, P1, the
remaining mutations; `--lib` of `rcfd-fv`; `baseline_hashes`; the existing files that run `pressure_bc` with symmetry
faces through the changed code: `wedge_diagnosis_f127` (oblique, default path), `w34c_symmetry`,
`consistent_extensions_f322` and `consistent_periodic_f367` (axis-aligned), as many as stay under 30 minutes in total, the
others left to the gate D4; then D2, D3, D4.

### Negative controls and mutations (rule 16)

Negative controls: NC-Qr and NC-W (the option off reproduces the divergence), K0 (the option off reproduces the present
classification), K2's Qa control. Mutations, on copies in S, each against the test that should catch it:

- **Z1** the option's patch loop removed (the option does nothing): K1 must fail.
- **Z2** the option sets `fixed_u` but leaves the pressure coefficients of the field: K2 must fail.
- **Z3** only `"symmetry"` is matched (slip walls dropped): K1 must fail (its `SlipWall` part).
- **Z4** the option makes every uncoupled boundary face fixed-flux: D0a must fail (`xmax`'s fixed pressure).
- **Z5** (part 2) `VofSolver::step` calls `pressure_bc` without the option: the Qr row must fail.

Committed: Z1, as `crates/rcfd-fv/tests/oblique_symmetry_pressure_f127.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-fv --release --target-dir target/mutation --test oblique_symmetry_pressure_f127 k1_option_makes_every_symmetry_and_slip_face_fixed_flux`.

## Decision rule

**Done for this part** if every row above holds with no amendment, the defaults are bit-identical (K0, D0a, D0, Dh, D1)
and Z1 to Z5 are each caught. **Partial** otherwise, with the rows that missed or were not run. A probe step above 1 s
stops the work there (the brief) and is not a miss of a row. F-127 stays partial whatever this gives: its clause 2 is not
measured here.

## What is not covered

The venturi validation runs (R of ADR 1192); the cost diagnosis (F-1210); the option in the steady, PISO/PIMPLE, coupled,
overset and immersed solvers and in the case tree (no key); the default of the option (question 1); turbulence; the
O-grid alternative.

## Open questions for the maintainer

1. Should the condition become the default? It changes results wherever a symmetry or slip face is not along an axis, in
   every solver that uses `pressure_bc` (by the width list: in the repository only F-127's own two test files, whose
   default-path rows of ADR 1193 would change). (a) Keep it opt-in. (b) Make it the default of `pressure_bc` by a later
   registration, with the ADR 1193 rows that read the default re-recorded by the maintainer's word; the variable-density
   solver already does this by default. (c) Default in the VOF solver only. Recommended: (b), because the present
   classification makes an impermeable plane permeable by an accident of orientation, and no other case relies on it;
   not taken here (rule 6: it changes default results).

## Addendum 1: results (2026-12-17)

Commits after the registration 96987941f: e43007f9b (`pressure_bc_with`, part 1 tests), e883ebd81 (mutation patch Z1,
rustfmt layout), 1c59b3b8d (merge of part A's finished head ab1fb45d3, as the brief's task 4 says), 677a16c8f (the
`vof.rs` lines, part 2 tests), a28de9fc8 (W and V2a kept as known misses). Every run below was made once, local, release,
`CARGO_BUILD_JOBS=2`, `RAYON_NUM_THREADS=4`, the target in S. No limit above is changed. Logs: `S/run_part1.log` (part 1,
at e43007f9b), `S/run_part2.log` (part 2, at 677a16c8f), `S/run_p1.log`, `S/mutations.log`, `S/mut_Z*.log`, `S/checks.log`.

### Results

| row | measured | limit | result |
|---|---|---|---|
| K0 | 320, 0, 320; 171, 6900, 6900 | equal to ADR 1193's K | met |
| K1 | 0 faces not fixed-flux on every symmetry/slip patch of W, Qa, Qr, Qr with `SlipWall` sides and the venturi; coefficients exactly `(1, 0, 0, 0)` | 0; exact | met |
| K2 | Qa option off: Neumann and fixed-flux; Qr option on: the same (Qr option off: not, reported) | exact | met |
| F0 | W 1.185e-16, Qr 1.051e-16 | `<= 1e-12` | met |
| D0a | bit-equal (368 of 376 boundary faces fixed-flux on B) | bit-equal | met |
| D0 | `u`, `p_rgh`, `phi` bit-equal after 20 steps | bit-equal | met |
| Dh | `baseline_hashes`: 3 passed, 1 ignored, file unedited | passes | met |
| Qr | finite at every step; largest Courant 7.064e-2 (`E(8)` 4.780e-1, as Qa's 4.764e-1 of ADR 1193) | finite; `<= 1` | met |
| W | **non-finite from step 16**; largest Courant 2.043e42 | finite; `<= 1` | **missed** |
| NC-Qr | non-finite from step 65 (ADR 1193: 65) | non-finite at a step `<= 200` | met |
| NC-W | non-finite from step 14 (ADR 1193: 14) | non-finite at a step `<= 200` | met |
| A2-d' | `D_u` 1.087e-9, `D_p` 6.557e-10 | each `<= 1e-8` | met |
| A2-e' | U: 2.600e-9, 3.765e-14; P: 1.877e-9, 6.301e-9 | each `<= 1e-8` | met (ADR 1193's A2-e miss, 1.696e-8, is addressed: with Qa's and Q90's oblique axis strip fixed-flux the residual is 6.3e-9) |
| V1c | `E_u` 1.110e-15, `E_p` 0 | each `<= 1e-6` | met |
| V2a | no measurement: the host refused nr 8 (`multiphase.alpha_courant`: "the phase-fraction Courant number 1050.851 needs 4204 sub-steps (limit 2000)") | `>= 1.5` | **missed** (not measured) |
| V2b | none (as V2a) | reported | not measured |
| D1 | `git diff --stat aa7710b7d..e883ebd81`: `pressure.rs` (+26, -2: the new function and two `let mut`), the test, its patch, this ADR; `git diff --stat 1c59b3b8d..a28de9fc8`: `vof.rs` (+10, -6: the field, its default `false`, the import and the five calls), the test | as stated | met |
| D2 | `cargo fmt -p rcfd-fv --check` exit 0 (every tracked `.rs` of the crate); `cargo clippy -p rcfd-fv --all-targets -- -D warnings` exit 0 | clean | met |
| D3 | `python scripts/roadmap_proposals.py check --start 1209 docs/roadmap/proposals/1194-F-127.json` exit 0; `process_report.py --check` in the report | pass | met (proposal); report |
| D4 | the gate run on the final head: its number and result are in the report (the lead records it in the ledger) | as registered | see the report |

Existing files run at 677a16c8f (S/checks.log): `rcfd-fv --lib` 117 passed, 6 ignored; `wedge_diagnosis_f127` 18 passed,
13 ignored; `w34c_symmetry` 9 passed, 4 ignored; `consistent_extensions_f322` 8 passed; `consistent_periodic_f367` 13
passed, 2 ignored; part A's `mixture_bubble_column_f127` 5 passed, 1 ignored; `cavitation_venturi_sheet_f127` 2 passed,
9 ignored. About 7 minutes in all; the other VOF test files are left to the gate D4.

### The probe P1

Step 1: 0.251 s, `p_iters` 244, `cav_iters` 40, `n_sub` 1, flow Courant 0.145. Step 2: **24.554 s**, `p_iters` 469,
`cav_iters` 77, flow Courant 0.155, pressure finite. Stopped there (a step above 1 s, the brief). Against ADR 1193's C3c
step 2 (310.37 s, 180 re-linearisations, at the cap): 77 re-linearisations, below the cap, at about 0.32 s each. At 12.4 s
per step the four runs of ADR 1192 would take 7.4e5 s. Part A's heavy run had finished, so the machine was less loaded than
for C3c; the two wall times are not comparable in absolute terms.

### Mutations and negative controls

| mutation | test | caught |
|---|---|---|
| Z1 the option does nothing | `k1_option_makes_every_symmetry_and_slip_face_fixed_flux` | caught (exit 101) |
| Z2 coefficients of the field kept | `k2_option_overrides_a_fixed_pressure_like_the_axis_aligned_branch` | caught |
| Z3 slip walls dropped | `k1_option_makes_every_symmetry_and_slip_face_fixed_flux` | caught |
| Z4 every uncoupled boundary face fixed | `d0a_axis_aligned_box_pressure_conditions_bit_equal` | caught |
| Z5 `VofSolver::step` without the option | `qr_rotated_quarter_wedge_pipe_flow_finite_with_the_option` | caught (non-finite from step 65) |

Negative controls: NC-Qr and NC-W reproduce ADR 1193's divergence at the same steps; K0 reproduces ADR 1193's
classification; K2's Qa control holds. Z1 is committed as `crates/rcfd-fv/tests/oblique_symmetry_pressure_f127.mutation.patch`.

### Deviations

- W and V2a are kept as the ignored `w_wedge_pipe_flow_finite_with_the_option_known_miss` and
  `v2_pipe_poiseuille_on_the_wedge_with_the_option_known_miss`, limits intact (rule 2).
- The design said "its four calls"; part A's head added a fifth (`validate_extensions`, a `has_dirichlet` test), which
  takes the option too. All five read the setting.
- The run of part 2 also ran the part 1 rows again (deterministic; the same numbers). No verdict uses the repeat.
- Not diagnosed (no run beyond the registered ones was made): why W diverges with every side face fixed-flux, when Qr is
  stable and ADR 1193's Sa (the same slivers with fixed-value sides) is stable. A candidate from reading, unchecked: the
  `Symmetry` condition couples the velocity components explicitly through the lagged cell value (bc.rs line 249), and
  in V2's set-up (`nu = 1e-3`, `dt = 0.01 s`) the diffusion number across W's azimuthal cell width is large: `nu dt / w^2` is
  about 1e4 at the axis cell (width 3.1e-5 m, ADR 1193 C1) and 80 at the wall (3.5e-4 m), against below 1 across Qr's wide
  cells, in V1's set-up (`nu = 1e-6`, `dt = 1e-3 s`) and on the venturi (`nu = 1e-6`, `dt = 1e-5 s`). V2's refusal at nr 8 is the
  same divergence through the host's sub-step check.

### Size

Size (agent), actual: partial; 1; 1; 2; 230000 (one probe, 25 s; the further registration is the diagnosis of W).

### Decision

**Partial** by the registered rule: W and V2a missed (V2b not measured). Every other row was met, the defaults are
bit-identical (K0, D0a, D0, Dh, D1), and Z1 to Z5 were each caught. A probe step above 1 s stopped the cost line, as the
brief says. F-127 stays partial: clause 2 is not measured here.

## Open questions for the maintainer (addendum 1)

1. The default of the option: as in the registration's question 1, still open. Recommended (b).
2. How the thin wedge goes on. (a) A diagnosis under F-127 (rule 13) of W's remaining divergence: W's pipe flow at
   V2's set-up with smaller time steps and wider wedges, and a `Symmetry` whose cross-component coupling is implicit, to
   test the candidate above. (b) Use the wedge with the option for the venturi, whose diffusion number is small, after a
   registered V2 at the venturi's `nu` and `dt`. (c) The 3-D O-grid duct. Recommended: (a). The wedge has not passed V2a,
   and ADR 1192's rule needs V2a before the wedge is used.
3. The cost (F-1210, ADR 1193 question 2): a step still costs 24.6 s, with 77 re-linearisations. Recommended: register
   F-1210's diagnosis now that `vof.rs` is free. It can run before or alongside question 2's diagnosis.

## For the lead: roadmap entries

> Status of F-127: partial (unchanged).

> Note: "ADR 1194, 2026-12-16, partial: ADR 1193's proposed F-1209 was built under F-127 (rule 13) as an opt-in fixed-flux pressure condition on symmetry and slip planes whatever their normal, defaults bit-identical; the rotated quarter wedge's pipe flow is now finite (rotation residual 1.1e-9 against 1e-8), but the 2-degree wedge's pipe flow still diverges (non-finite at step 16) and ADR 1192's V2 was refused, so the located fault was not the whole cause on the thin wedge."

> Gap: "No cavitating venturi sheet-length trend matched with literature: ADR 1192's runs were not made. ADR 1194: with oblique symmetry planes fixed-flux (opt-in) the 2-degree wedge's pipe flow still diverges at step 16 and V2's order is not measured; a venturi step costs 24.6 s. Bubble-column profile: part A (ADR 1191). No full multi-fluid Euler-Euler. Known misses: N3, N4, N4', N5, bitwise tree equality."

> Follow-ups: none new; ADR 1193's F-1209 is built here under F-127 (not done), and its F-1210 stands.

The same entries are in `docs/roadmap/proposals/1194-F-127.json`.
