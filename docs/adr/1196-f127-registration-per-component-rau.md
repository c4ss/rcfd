# ADR 1196: F-127 registration: per-component pressure coupling `rAU_k = V/a_kk` in the VOF host (the remedy of ADR 1195)

Status: **REGISTERED 2026-12-17, written before any code of this registration and before any run of its checks.** What was
done before this text: reading (below), the free-memory check, and the arithmetic of the design section. No library or
test code of this registration is written and no check was run. Results go in addenda at the end; nothing above them is
changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the F-127 controller. It answers the brief
`docs/adr/briefs/f127-per-component-rau.md` ([the brief](briefs/f127-per-component-rau.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. It builds the remedy that
[ADR 1195](1195-f127-registration-wedge-thin-angle.md) located and recommended (its open question 2, option (a)); that
remedy adds no acceptance clause of F-127, so it is registered under F-127 by rule 13. Branch `f127-per-component-rau`,
at the brief's commit ef647d368 (`ef647d368add54350aa1f12a8e937fe10bbcf3a1`, on ADR 1195's head 5cb7b706e), the base B
of every comparison below. Scratch folder `E:/projects/cfd/w49i-work/f127-per-component-rau-scratch` (S below).

The lead took ADR 1195's question 2, option (a), on the standing instruction of 2026-11-11 (take the recommendation);
that is the lead's taking of the recommended option, not the maintainer's word. Whether `oblique_symmetry_flux` or the
option of this registration becomes a default stays with the maintainer (open, below).

Size (agent): partial; 1; 1; 1; 210000

## The item and this registration

F-127, partial. Acceptance (unchanged): "Bubble-column void-fraction profile and a cavitating hydrofoil/venturi
sheet-length trend match literature". No clause of it is measured here. This registration builds an opt-in
per-component pressure coupling in the VOF host and re-runs ADR 1194's rows W and V2 (with the 10-degree wedge beside
W) under new test names, then the 200-step probe of the venturi's cost.

## What was read

In full, before any other work: `AGENTS.md`, the rules (version 6), [ADR 1192](1192-f127-registration-venturi-sheet-length-trend.md),
[ADR 1193](1193-f127-registration-wedge-diagnosis.md), [ADR 1194](1194-f127-registration-oblique-symmetry-pressure.md) and
ADR 1195 with their amendments and addenda, the brief, and the test files `crates/rcfd-fv/tests/oblique_symmetry_pressure_f127.rs`
and `crates/rcfd-fv/tests/wedge_thin_angle_f127.rs`. In part, at B: `crates/rcfd-fv/src/vof.rs` (`VofSettings` and
`VofSettings::new`, lines 471 to 595; `reconstruct`, lines 1634 to 1657; `step`, lines 1659 to 1952, in particular the
momentum matrices and the averaged diagonal, lines 1778 to 1830, the correctors, lines 1832 to 1905;
`reconstruction_tensors`, lines 1976 to 2013), `crates/rcfd-fv/src/pressure.rs` (`face_interpolate`, lines 185 to 197),
`crates/rcfd-fv/src/pimple.rs` (`PimpleSettings::piso`, lines 1152 to 1200; `step_with` from line 1826: the averaged
diagonal at line 2436, `r_au` at line 2504, `component_diagonal` in `HbyA` at lines 2549 to 2553), the
`component_diag_correction` lines of `crates/rcfd-fv/src/simple.rs` (1035, 1084, 1105) and `varden.rs` (1298, 1320,
1336), the case keys `solver.component_diagonal` (`crates/rcfd-api/src/schema.rs` lines 1041 to 1042,
`crates/rcfd-api/src/sim.rs` line 2197) and `multiphase.component_diagonal` (`crates/rcfd-api/src/vof.rs` lines 70 and
818), `Mesh::set_periodic_rotation` (`crates/rcfd-mesh/src/mesh.rs` lines 708 to 724),
`crates/rcfd-fv/tests/vof_dambreak.rs` (whole), `crates/rcfd-fv/tests/rotational_sector_pressure_part_f753.rs` (lines 1
to 200, a rotational pair on the PISO solver), `.github/workflows/gate.yml` (the dispatch inputs) and
[the tolerance table](../process/tolerances.md). ADR 1233 of F-1066 was read with
`git show d4a008d0c:docs/adr/1233-f1066-registration-solved-rotation-on-the-sliding-join-explicit.md` (its probes 1 to 3,
lines 64 to 87 of that file, and addendum 1 with its open question 1); its branch was not checked out.

## Design

### The coupling, from first principles

The step builds, for each active velocity component `k`, the implicit-Euler momentum matrix (vof.rs lines 1793 to 1798).
In cell `P` its equation is

    a_kk,P u_k,P = H_k,P + V_P (g_k)_P,        H_k = b_k - sum_nb a_k,nb u_k,nb,        g = -grad p_rgh + f

with `b_k` the old-time term and the explicit sources, and `g` the face acceleration that the step reconstructs (the
`p_rgh` gradient and the force flux). The diagonals differ by component wherever a condition has a component-specific
implicit coefficient: `Symmetry` adds `mu |S|/d n_k^2` of each of its faces to component `k` only (bc.rs, `a = 1 - n_k^2`),
so on a thin wedge the azimuthal diagonal is about 1149 times the others at the 2-degree axis cell (ADR 1195, D1).
Dividing by the component's own diagonal,

    u_k = HbyA_k + rAU_k g_k,        HbyA_k = H_k / a_kk,        rAU_k = V / a_kk.

The face flux is `phi_f = S_f . u_f = sum_k S_k u_k,f`. Interpolating each part to the face as the present path does
(the `HbyA` part by its face flux, the acceleration part by its compact face value along the normal,
`g_f = n (g . n)_f`, the tangential part dropped as in the present orthogonal scheme):

    phi_f = phi_HbyA,f + sum_k S_k interp(rAU_k) n_k (g . n)_f = phi_HbyA,f + |S_f| (sum_k n_k^2 interp(rAU_k)) (g . n)_f,

so the face coefficient of the pressure equation is **`gamma_f = sum_k w_k interp(V/a_kk)`, `w_k = n_k^2 =
S_k^2 / (S_x^2 + S_y^2 + S_z^2)`**, summed over the active components. With equal diagonals it is `interp(V/a) sum_k w_k =
interp(V/a)`, the present averaged path. The transient Rhie-Chow term comes from the old-time part `rho V/dt u_old,k` of
`H_k`, which reaches `HbyA_k` as `(rho V/a_kk)/dt u_old,k`; projected the same way its coefficient is **`ddt_f = sum_k
w_k interp(rho V/a_kk)`** (the present `interp(rho rAU)` with the same per-component weighting; `rho` and `rAU` stay
interpolated together, the reason the comment at vof.rs lines 1827 to 1828 gives).

The correctors are consistent with it without further change: the pressure equation (`solve_pressure_parts_src`, or
`CavIter::solve` with cavitation) and `corrected_flux` take `gamma_f` per face as now; the cell acceleration is still
reconstructed from `q_f = (phi_f - phi_HbyA0,f) / gamma_f` (vof.rs lines 1885 to 1892), which is the face's `(g . n) |S|`
and does not depend on `rAU`; and the cell correction becomes **`u_k = HbyA_k + rAU_k rec_k`** (line 1896 with `r_au_k`
in place of `r_au`). The face flux of these cell velocities is the solved flux to interpolation error, by the same
derivation read backwards, which is the consistency the averaged path has with its single `rAU`.

Nothing here is taken from a source. ADR 1195's "Sources read" names Patankar's per-component `d` coefficient as the
textbook form, cited from memory there and not a source; the derivation above is the momentum equation of each component
and its projection on the face normal.

### How it combines with the existing settings

- `component_diagonal` (vof.rs lines 1839 to 1843, default `true` since ADR 0114): it makes `HbyA` consistent with the
  averaged `rAU`, `HbyA_k = (H_k + (a_p - a_kk) u_k) / a_p`. With the option `a_p` is replaced by `a_kk` in both of its
  forms: `true` gives `(H_k + 0 u_k) / a_kk`, `false` gives `H_k / a_kk`, the same value. So with the option on,
  `component_diagonal` has no effect; the option subsumes it.
- `oblique_symmetry_flux` (ADR 1194): independent. It decides which boundary faces are fixed-flux (their flux is `u_b . S`
  and `gamma_f` is not used there); the option decides the coefficient on the others. The rows W2, W10 and V2 set both on,
  as ADR 1194's W and ADR 1195's set-up P do.

### The opt-in

A new field `VofSettings::per_component_rau: bool`, **`false` in `VofSettings::new`** (the only constructor). With
`false` none of the new lines runs: the averaged path is the base code. With `true`, in `VofSolver::step`: after the
present `r_au`, `gamma_p` and `ddt_coeff` (lines 1825 to 1830, kept as they are), `r_au_k = V/a_kk` per active component
from the matrices `mats[k]`, and `gamma_p`, `ddt_coeff` overwritten on every non-empty face by the weighted sums above
(empty faces keep the present values); `HbyA_k = H_k / a_kk` in the corrector loop; `r_au_k` in the cell correction.
No other solver is touched; the case tree gets no key (out of scope, as ADR 1194).

## Relation to F-1066 (read and cited, not acted on)

ADR 1233's `solver.component_diagonal = "corrected"` is the single-phase transient solver's `PimpleSettings::component_diagonal`
(`crates/rcfd-api/src/sim.rs` line 2197), which in `PimpleSolver::step_with` makes `HbyA` consistent with the averaged
diagonal: `crates/rcfd-fv/src/pimple.rs` lines 2549 to 2553, the same formula as the VOF host's `component_diagonal`
(`crates/rcfd-fv/src/vof.rs` lines 1839 to 1843). Its `rAU` stays the averaged one (pimple.rs lines 2436 and 2504). **So
the counterpart of ADR 1233's `"corrected"` in the VOF host is the existing `component_diagonal = true`, not this
registration's option.** That one is the VOF default since ADR 0114, and it was on in every run of ADR 1195 that diverged:
the consistent `HbyA` removes the symmetry plane's momentum sink (ADR 1233 probe 2: torque 2.69 c with `"averaged"`,
within 1.6 % with `"corrected"`), but it leaves the pressure acting on the other components through `V / a_p`. The
per-component `rAU_k` of this registration goes one step further, into the pressure equation's face coefficient, the
transient Rhie-Chow coefficient and the cell correction. ADR 1233's probe 3 (`"corrected"` with six non-orthogonal
correctors divergent at a cell diffusion number of about 20) is a second sign of the same coupling at large `nu dt / h^2`;
whether `rAU_k` removes it is not measured here (the VOF rows run without non-orthogonal correctors).

Follow-ups, one item per solver family:

- **VOF host**: this registration (F-127, rule 13). Its default stays open (question 1).
- **Single-phase segregated kernels** (`PimpleSolver`, `SimpleSolver`, `VarDensitySolver`): one item, proposed in the
  addendum, that takes ADR 1195's proposed variable-density wedge diagnosis (key `varden-thin-wedge-divergence`, rows B2
  and B10) and ADR 1233's question 1 together: the same per-component `rAU_k` as an opt-in of the three kernels, checked
  on ADR 1195's wedges and on ADR 1233's annulus with symmetry ends.

## Checks

### Set-ups

- **P** (ADR 1195's set-up P, unchanged): the wedge builder of ADR 1195 (`box_mesh([20, 8, 1])` warped, `R = 0.01 m`,
  `L = 0.1 m`, `f = 0.01`, `phi = (s_z - 1/2) theta`), the pipe flow `rho = 1000`, `mu = 1`, `U = 0.01 m/s`, inlet and
  initial field the Poiseuille profile, outer wall no-slip, `ymin`, `zmin`, `zmax` `Symmetry`, `p_rgh = 0` on `xmax`,
  `n_correctors = 3`, `amg_pressure = false`, no cavitation, `oblique_symmetry_flux = true`, `transport.courant_max =
  infinity` (inert, ADR 1193), 200 steps of 0.01 s. **The W limit** (ADR 1194, row W): every value finite at every step and
  the host's Courant number of the new flux `<= 1` at every step, NaN-aware.
- **V2**: ADR 1194's `poiseuille(nr)` (ADR 1192's V2 set-up on the 2-degree wedge, nr 8 and 16, 200 steps of 0.01 s,
  `courant_max` left at its default, `oblique_symmetry_flux = true`), with `per_component_rau = true`.
- **D0-on**: ADR 0049's dam break as `crates/rcfd-fv/tests/vof_dambreak.rs` builds it (`box_2d` 120 x 40, all four walls
  `FixedValue` zero, gravity, `n_correctors = 3`, every other setting the default), 50 steps of 1.5e-3 s, once with the
  option off and once on. Why equality must hold there, worked out before any run: the mesh is 2-D (two active
  components) and every velocity condition is `FixedValue`, so the two momentum matrices are built by the same code from
  the same coefficients and their diagonals are equal bit for bit; then `a_p = (a + a)/2 = a` exactly, every face normal
  lies along `x` or `y` so `w_k` is exactly 1 or 0, `gamma_f` and `ddt_f` equal the present values, and `HbyA_k = (H_k +
  (a - a) u_k)/a` equals `H_k/a` as a number (only the sign of a zero could differ, so values are compared with IEEE `==`,
  under which `+0 == -0`; the equality of the bits is printed beside it). On a 3-D box the mean of three equal numbers
  `(a + a + a)/3` need not round back to `a`, so no 3-D case is registered for this row.
- **C** (measure only): the 2-degree wedge mesh of P with `zmin`, `zmax` made a rotationally periodic pair
  (`Mesh::set_periodic_rotation("zmin", "zmax", origin 0, axis e_x, 2 degrees)`), on the single-phase PISO solver
  `PimpleSolver` (`PimpleSettings::piso(nu = 1e-3)`, every other setting its default, so `component_diagonal = false`, the
  averaged path), the pipe flow of P (`ymin` `Symmetry`, `ymax` no-slip, inlet profile, `p = 0` on `xmax`), 200 steps of
  0.01 s. Built because it costs minutes: the library has the rotational pair and the PISO solver takes it (F-753's test
  uses one). It shows whether cyclic sides, which put no symmetry coefficient on the azimuthal diagonal, avoid the fault;
  only the axis strip `ymin` keeps a `Symmetry` face (its normal is `-e_y` on the straight wedge).

### Table of checks

The roadmap acceptance of F-127 has no clause measured here (see "The item").

| row | check | limit | source of the limit | estimate | margin | kind |
|---|---|---|---|---|---|---|
| D0-on | D0-on: `u`, `p_rgh`, `p`, `phi`, `alpha` after 50 steps, option off against on | every value equal (IEEE `==`) | rule 3; tolerance table, "Bit-identity of default output" (exact) | equal | n.a. | unchanged default output |
| D0-off | option off is the base code: `git diff B..head -- crates/rcfd-fv/src/vof.rs` shows only the new field, its default `false`, and lines inside branches on `per_component_rau`; the existing files of "Runs" pass unedited | as stated | rule 3 | met | n.a. | unchanged default output |
| Dh | `cargo test -p rcfd-api --release --test baseline_hashes`, the file unedited | passes | rule 3 | passes | n.a. | unchanged default output |
| NC-W2 | option off, P on `W2`: first non-finite step; largest Courant number | step 16; 2.043e42 at 4 significant digits | ADR 1195 addendum 1, row A2; tolerance table, "Agreement with a published value" (the published digits where the same discrete problem is reproduced) | equal | n.a. | code verification |
| NC-W10 | option off, P on `W10` | step 39; 2.157e36 at 4 digits | ADR 1195 addendum 1, row A10; as NC-W2 | equal | n.a. | code verification |
| W2 | option on, P on `W2` | the W limit | ADR 1194 row W (from ADR 1192 R0, ADR 0056 addendum item 4) | finite; 0.04 | 25 | code verification |
| W10 | option on, P on `W10` | the W limit | as W2 | finite; 0.05 | 20 | code verification |
| V2a | option on, V2: observed order `log2(E(8)/E(16))` | `>= 1.5` | ADR 1192 V2a (tolerance table, "Observed order of accuracy": formal order 2 less 0.5) | 2.0 | 1.3 | solution verification |
| V2b | `E(16)`; the pressure-gradient error against `-8 mu U/R^2` at nr 8 and 16 | reported | n.a. (measurement, ADR 1192 V2b) | 3e-3; 5e-3 | n.a. | solution verification |
| C | cyclic sides, single phase: first non-finite step, largest Courant number, `E(8)` | reported | n.a. (measurement) | finite; 0.04; 1e-2 | n.a. | code verification |
| F1 | `rustfmt --edition 2021 --check` over every tracked `.rs` of `rcfd-fv`; `cargo clippy -p rcfd-fv --release --all-targets -- -D warnings` | clean | rule 7 | clean | n.a. | code verification |
| F2 | `python scripts/roadmap_proposals.py check --start 1219` on the proposal; `python scripts/process_report.py --check` | pass, except a generated file only not current | rules 7 and 9 | pass | n.a. | code verification |
| G | the one full gate on GitHub (`windows-latest`, shards 4) on the final head | every non-ignored test of the new file `ok` in its log and every ignored one `ignored`; its failed set holds no test not failed in base run 49802544622 | the brief, task 5 | met | n.a. | unchanged default output |

### The probe P1 (not a check)

ADR 1194's P1 (ADR 1192's venturi, 6900 cells, `sigma = 0.40`, the lowest of its four, its settings, `amg_pressure =
true`, cavitation as registered there) with `oblique_symmetry_flux = true` and `per_component_rau = true`, up to 200
steps of 1e-5 s on 4 threads; per step the wall time, `p_iters`, `cav_iters`, `n_sub`, the flow Courant number. It stops
after the first step whose wall time exceeds 1 s and reports it: the cost line then stops there (the brief; ADR 1197's
work); else it reports the mean per step and the scaled cost of ADR 1192's four runs. `#[ignore]`d as a heavy record, run
once.

### Tests (one new file, `crates/rcfd-fv/tests/per_component_rau_f127.rs`)

`d0_dam_break_option_off_and_on_equal`, `nc_w2_option_off_reproduces_adr_1195`, `nc_w10_option_off_reproduces_adr_1195`,
`w2_two_degree_wedge_meets_the_w_limit_with_per_component_rau`, `w10_ten_degree_wedge_meets_the_w_limit_with_per_component_rau`,
`v2_pipe_poiseuille_order_with_per_component_rau` (V2a asserted, V2b printed), `c_cyclic_sides_single_phase_reported`
(no assertion), and the ignored `p1_probe_venturi_with_per_component_rau`. A row that misses is kept as an ignored
`*_known_miss` test with the limit intact and the measured number in its ignore reason (rule 2).

### Runs and their order

Local, release, one at a time, `CARGO_BUILD_JOBS=2`, `RAYON_NUM_THREADS=4`, `CARGO_TARGET_DIR` in S, the free commit
memory checked before each build (wait below 12 GB), each registered run once: the new file's fast tests once; P1 once;
the mutations on the worktree with the files restored from git after each (as ADR 1195); then `--lib` of `rcfd-fv`,
`baseline_hashes`, and the existing files that exercise `vof.rs`: `wedge_thin_angle_f127`, `wedge_diagnosis_f127`,
`oblique_symmetry_pressure_f127`, `mixture_bubble_column_f127`, `cavitation_venturi_sheet_f127`, `mixture_drift`,
`cavitation`, `cavitating_venturi`, the `vof_*` files of `rcfd-fv` (`vof_advection`, `vof_bubble`,
`vof_bubble_diagnosis_w41c`, `vof_bubble_refinement_w40d`, `vof_dambreak`, `vof_dambreak_amg`, `vof_droplet`,
`vof_height_function_fallback_w43a`, `vof_height_function_w42b`, `vof_masstransfer`, `vof_static`, `vof_waves`), and the
VOF tree tests of `rcfd-api` (`vof_tree`, `vof_wiring_tree`, `mixture_cavitation_tree`), in groups that each stay under
30 minutes on 4 threads; any left to the gate is named with the reason. Then F1, F2, and G last, once, on the final head,
only when no test is known to fail. No venturi validation run (R of ADR 1192).

### Negative controls and mutations (rule 16)

Negative controls: NC-W2 and NC-W10 (the option off reproduces ADR 1195's divergence at the same steps and Courant
numbers); D0-on is the control that the option changes nothing where the diagonals are equal. Mutations, each on the
worktree (restored from git after its run), against the tests named; "caught" means at least one named test fails:

- **Q1** the option is never read in `step` (the averaged path always): `w2_..._with_per_component_rau` must fail.
- **Q2** `gamma_p` and `ddt_coeff` left averaged (per-component `HbyA` and cell correction kept): W2, W10 or V2a must fail.
- **Q3** the cell correction with the averaged `r_au` (per-component face coefficients and `HbyA` kept): W2, W10 or V2a
  must fail.
- **Q4** `HbyA_k = H_k / a_p` (the averaged diagonal) with the per-component coefficients and correction: W2, W10 or
  V2a must fail.
- **Q5** `r_au_k` taken from the next component's diagonal (`(k + 1) mod 3`, active components only): W2, W10 or V2a must
  fail.

Committed: Q1, as `crates/rcfd-fv/tests/per_component_rau_f127.mutation.patch` (a `git diff` of `vof.rs`), first line
`# expect-fail: cargo test -p rcfd-fv --release --target-dir target/mutation --test per_component_rau_f127 w2_two_degree_wedge_meets_the_w_limit_with_per_component_rau`.

### The base gate run (G)

Run 49802544622 at c7260ba40 (`windows-latest`, shards 4). Its failed tests are read again from the `times.tsv` of its
`gate-*` artifacts when G is compared; ADR 1192's section "The base gate run" lists five
(`write_new_f998::n3_...`, `sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`,
`feature_registry_f1113` and `feature_registry_f1112` `::z3c_solid_files_accepted_and_no_violation`,
`rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`).

## Decision rule

**Done for this part** if every row above holds with no amendment, the defaults are bit-identical (D0-on, D0-off, Dh)
and Q1 to Q5 are each caught. **Partial** otherwise, with the rows that missed or were not run. A probe step above 1 s
stops the cost line there (the brief) and is not a miss of a row. F-127 stays partial whatever this gives: its clause 2
is not measured here.

## What is not covered

The venturi validation runs (R of ADR 1192); the cost diagnosis (F-1210, ADR 1197); the option in any other solver and in
the case tree (no key); non-orthogonal correctors with the option; meshes finer than nr 16; the defaults of
`oblique_symmetry_flux` and of this option (question 1); turbulence; the 3-D O-grid alternative.

## Open questions for the maintainer

1. The defaults. (a) Keep `oblique_symmetry_flux` and `per_component_rau` opt-in. (b) Make both the VOF default by a
   later registration, with the rows of ADRs 1193 to 1195 that read the default path re-recorded by the maintainer's word
   and the baseline hashes re-checked. (c) Make `oblique_symmetry_flux` the default of `pressure_bc` (ADR 1194 question
   1, option (b)) and keep this option opt-in until the single-phase family has its counterpart. Recommended: (c) if the
   rows below hold, as the classification fault is an accident of orientation for every solver, while the coefficient
   change is better made once for all segregated kernels. Not taken (rule 6: it changes default results).

## Addendum 1: results (2026-12-17)

Commits after the registration 231394773: 3affa338f (the opt-in in `vof.rs` and the test file, before their run),
0f7662699 (V2a kept as a known miss), dcc7e8e67 (`rustfmt` layout of both files), 7211b79da (mutation patch Q1). The new
file's fast tests were run once at 3affa338f, the probe once at 0f7662699, local, release, `CARGO_BUILD_JOBS=2`,
`RAYON_NUM_THREADS=4`, the target in S (logs `S/run.log`, `S/run_p1.log`, `S/mut_Q*.log`, `S/checks.log`). No limit
above is changed and no amendment was written.

### Results

| row | measured | limit | result |
|---|---|---|---|
| D0-on | 48160 values (`u`, `p_rgh`, `p`, `phi`, `alpha`) equal, bits equal too, largest difference 0 | IEEE `==` | met |
| D0-off | `git diff ef647d368..head -- crates/rcfd-fv/src/vof.rs` (+41, -4): the field and its default (lines 548 to 551, 597), the per-component block inside `if let Some(rk) = &r_au_k` (lines 1835 to 1864, `r_au_k` is `Some` only with the option), the `HbyA` branch (lines 1873 to 1875), and three lines outside a branch: `let mut` on `gamma_p` (1831) and `ddt_coeff` (1836), and the cell correction's `r_au_k.as_ref().map_or(r_au[c], ..)` (1932 to 1933), which is `r_au[c]` with the option off; every existing file of "Runs" passes unedited | as stated | **not met as worded** (three lines lie outside a branch; with the option off they compute the base values, and NC-W2, NC-W10, Dh and the existing files show the same results) |
| Dh | `baseline_hashes`: 3 passed, 1 ignored, file unedited | passes | met |
| NC-W2 | non-finite from step 16, largest Courant 2.0430e42 | step 16; 2.043e42 | met |
| NC-W10 | non-finite from step 39, largest Courant 2.1566e36 | step 39; 2.157e36 | met |
| W2 | finite at every step; largest Courant 4.0559e-2; `E(8)` 8.366e-3 | the W limit | met |
| W10 | finite at every step; largest Courant 4.0771e-2; `E(8)` 2.796e-3 | the W limit | met |
| V2a | nr 8 finite (largest Courant 4.056e-2); **nr 16 refused by the host** at a step (`multiphase.alpha_courant`: "the phase-fraction Courant number 716.539 needs 2867 sub-steps (limit 2000)"), so no order was measured | `>= 1.5` | **missed** (not measured) |
| V2b | none (as V2a) | reported | not measured |
| C | cyclic sides on the PISO solver (averaged diagonal): finite at every step, the divergence guard not tripped, largest Courant 3.968e-2, `E(8)` 3.930e-3 | reported | measured |
| F1 | `rustfmt --edition 2021 --check` over the 289 tracked `.rs` files of `rcfd-fv`: exit 0 (after `rustfmt` changed the layout of the two files, dcc7e8e67); `cargo clippy -p rcfd-fv --release --all-targets -- -D warnings`: exit 0 | clean | met |
| F2 | `python scripts/roadmap_proposals.py check --start 1219 docs/roadmap/proposals/1196-F-127.json` and `process_report.py --check`: in the report | pass | see the report |
| G | the gate on the final head: its number and result are in the report | as registered | see the report |

Existing files run at 7211b79da (`S/checks.log`, 1024 s in all, each passed): `rcfd-fv --lib` 117 passed, 6 ignored;
`wedge_thin_angle_f127` 9, 4 ignored; `wedge_diagnosis_f127` 18, 13; `oblique_symmetry_pressure_f127` 12, 3;
`mixture_bubble_column_f127` 5, 1; `cavitation_venturi_sheet_f127` 2, 9; `mixture_drift` 10, 4; `cavitation` 4;
`cavitating_venturi` 2, 2; `vof_advection` 4, 1; `vof_bubble` 2; `vof_bubble_diagnosis_w41c` 1, 20;
`vof_bubble_refinement_w40d` 1, 12; `vof_dambreak` 1; `vof_dambreak_amg` 1; `vof_droplet` 1;
`vof_height_function_fallback_w43a` 4; `vof_height_function_w42b` 2, 2; `vof_masstransfer` 5; `vof_static` 2; `vof_waves`
6, 2; `rcfd-api` `vof_tree` 6, `vof_wiring_tree` 4, `mixture_cavitation_tree` 3, 2. None was left to the gate.

### The probe P1

Step 1: 0.199 s, `p_iters` 231, `cav_iters` 40, `n_sub` 1, flow Courant 0.145. Step 2: **15.923 s**, `p_iters` 464,
`cav_iters` 77, flow Courant 0.155, pressure finite. Stopped there (a step above 1 s): the cost line stops, ADR 1197's
work. Against ADR 1194's P1 (24.554 s at step 2, 77 re-linearisations) the re-linearisations are the same, at about
0.21 s each; the machine's load differs between the two runs, so the wall times are not comparable in absolute terms.

### Mutations and negative controls

| mutation | tests run (W2, W10; V2a is an ignored known miss) | caught |
|---|---|---|
| Q1 the option never read | W2 non-finite from step 16, W10 from step 39 | caught |
| Q2 face coefficients averaged | W2 step 10, W10 step 14 | caught |
| Q3 cell correction averaged | W2 step 23, W10 step 44 | caught |
| Q4 `HbyA_k = H_k / a_p` | W2 and W10 met the W limit (finite; Courant 4.96e-2, 5.74e-2), though `E(8)` rose to 4.84e-1 and 7.16e-1 | **not caught** (the row meant to catch it, V2a, does not run) |
| Q5 `r_au_k` of the next component | W2 step 21; W10 finite, Courant 190.1 | caught |

Negative controls: NC-W2 and NC-W10 reproduce ADR 1195's divergence at the same steps and Courant numbers; D0-on holds.
Q1 is committed as `crates/rcfd-fv/tests/per_component_rau_f127.mutation.patch` (regenerated after the layout commit;
`git apply --check` passes).

### Deviations

- V2a is kept as the ignored `v2_pipe_poiseuille_order_with_per_component_rau_known_miss`, limit intact (rule 2). Not
  diagnosed (no run beyond the registered ones was made): why the nr 16 wedge, whose axis cell is twice as thin
  (azimuthal width 1.6e-5 m, `nu dt / w^2` four times nr 8's), still diverges with the option at `dt = 0.01 s`, while nr 8
  stays finite. A candidate from reading, unchecked: the `Symmetry` side planes' explicit cross-component part or the
  explicit transposed stress at that diffusion number; ADR 1233's probe 3 shows the single-phase `"corrected"` path also
  unstable at a cell diffusion number of about 20.
- D0-off is not met as worded (above). The registration said "only ... lines inside branches"; three lines that compute
  the base values with the option off lie outside.
- Mutations ran on the worktree, `vof.rs` restored from git after each (`S/mutate.py`), as ADR 1195.

### Size

Size (agent), actual: partial; 1; 1; 1; 230000 (one probe, 16 s; the further registration is ADR 1197's cost
diagnosis, or a diagnosis of V2's nr 16).

### Decision

**Partial** by the registered rule: V2a missed (nr 16 refused, no order measured), V2b was not measured, D0-off is not
met as worded, and Q4 was not caught. W2 and W10 now meet the W limit, the defaults' outputs are unchanged (D0-on, Dh,
NC-W2, NC-W10, the existing files), and Q1, Q2, Q3 and Q5 were caught. The probe's step 2 costs 15.9 s, so the cost line
stops there. F-127 stays partial: its clause 2 is not measured here.

## Open questions for the maintainer (addendum 1)

1. The defaults, as in the registration's question 1, still open. Recommended (c): make `oblique_symmetry_flux` the default
   of `pressure_bc`, and keep `per_component_rau` opt-in until V2 passes and the single-phase family has its counterpart.
2. How the wedge goes on. (a) A diagnosis under F-127 (rule 13) of V2's nr 16 divergence with the option, with the
   `Symmetry` cross-coupling and the transposed stress as candidates and a smaller `dt` as the control. (b) Register
   V2 at the venturi's `nu` and `dt`, where the diffusion number is small, and use the wedge for the venturi if it passes.
   (c) The 3-D O-grid duct. Recommended: (a). ADR 1192's rule needs V2a before the wedge is used, and nr 16 is the first
   refinement of it.

## For the lead: roadmap entries

> Status of F-127: partial (unchanged).

> Note: "ADR 1196, 2026-12-17, partial: an opt-in per-component pressure coupling rAU_k = V/a_kk in the VOF host (face coefficient sum_k n_k^2 interp(V/a_kk)), defaults unchanged, keeps ADR 1195's 2-degree and 10-degree wedge pipe flows finite with a Courant number of 0.04 for 200 steps (non-finite at steps 16 and 39 without it), but V2's nr 16 wedge was still refused (phase-fraction Courant 717), so the order was not measured; a cavitating venturi step costs 15.9 s; cyclic sides on the PISO solver stay finite."

> Gap: "No cavitating venturi sheet-length trend matched with literature: ADR 1192's runs were not made. ADR 1196: with per_component_rau the 2- and 10-degree wedge pipe flows stay finite at nr 8, but V2 at nr 16 still diverges, so V2a is not measured; a venturi step costs 15.9 s (cost diagnosis ADR 1197). Bubble-column profile: part A (ADR 1191). No full multi-fluid Euler-Euler. Known misses: N3, N4, N4', N5, bitwise tree equality."

> Follow-up: "Per-component pressure coupling rAU_k = V/a_kk in the single-phase segregated kernels (PISO/PIMPLE, SIMPLE, variable density)"; deps F-127; acceptance: every limit not stated here is registered in the ADR before the run; an opt-in of the three kernels, the defaults bit-identical, takes the face coefficient sum_k n_k^2 interp(V/a_kk) and the cell correction with rAU_k; with it the variable-density pipe flow of ADR 1195's rows B2 and B10 (non-finite from step 6) stays finite with a Courant number <= 1 for 200 steps of 0.01 s, and ADR 1233's annulus with symmetry ends at lz = 0.1, nu = 1, dt = 0.01 gives a torque within ADR 1233's T0 limit of c; it replaces ADR 1195's proposed variable-density wedge diagnosis (one item for the family).

The same entries are in `docs/roadmap/proposals/1196-F-127.json`.

## Sources read (2026-12-17)

| citation | status | where | finding |
|---|---|---|---|
| Patankar's per-component `d` coefficient, named in the design (after ADR 1195) as the textbook form of a per-component pressure-velocity coupling; nothing is taken from it, the coupling follows from the momentum equation of component `k`, `a_kk u_k = H_k + V g_k`, and its projection on the face normal, derived in section "The coupling, from first principles" | not a source | n.a. | n.a. |

## Addendum 2: the gate (2026-12-17)

Run 49988511271 (head e17757d3e, `windows-latest`, shards 4) concluded **failure**: shard 1 failed, shards 2 to 4,
`decide` and `complete` passed. The failed set, read from the four `times.tsv` artifacts, is one test:
`analysis_setup_f1123::t3_a_mode_whose_case_is_absent_is_refused`. The failure is
`crates/rcfd-api/tests/analysis_setup_f1123.rs` line 103, `read_to_string` of `cases/<name>.setup.toml` under
`CARGO_TARGET_TMPDIR/f1123/proj`: "The system cannot find the path specified".

- The base run 49802544622 failed five tests (ADR 1192's list, read again from its artifacts): `write_new_f998`,
  `sa_beam_opt_ins_default_f672_bits`, `feature_registry_f1113`, `feature_registry_f1112` and `rcfd_workspace`. None of
  them failed here. The lead says these were fixed on main since then.
- The failed test is neither of the two known flaky tests (`runner_w47b::s1_concurrency_never_exceeds_max_runs` and
  `w49j_warnings::ls_cli_sv301_comes_from_the_settled_step`).
- Attribution: **not this work, by reading** (not by a run). This work changes no file of `rcfd-api` and nothing that
  test reaches: the only library change is the opt-in of `VofSolver`. The other seven tests of the same binary passed.
  The failing line reads a file under a folder that every process of this binary deletes and rebuilds in `run()`
  (`remove_dir_all`, then copying, from line 109). The gate ran each of its tests in its own process. That is a race
  between processes, which fits "path not found".
- This work's tests in the gate: `d0_...`, `nc_w2_...`, `nc_w10_...`, `w2_...`, `w10_...` and `c_...` `ok`;
  `v2_..._known_miss` and `p1_...` `ignored`.

**Row G: missed as registered.** Every test of the new file is `ok` or `ignored` as it must be, but the failed set holds
one test that the base run did not fail. The attribution above is a reading, not a rule of the registration. The gate
branch is deleted. No second gate was dispatched (the lead's word). The verdict stays **partial**.

## Addendum 3: origin/main merged, the checks re-run, a second gate (2026-12-18)

On the controller's word, origin/main 68a452745 was merged into this branch as 7718e5bc7. Main holds the fixes for the
flaky tests, among them `analysis_setup_f1123`, the one failure of gate run 49988511271. The merge had no conflict and
nothing was edited by hand. Main changed `crates/rcfd-fv/src/pressure.rs`, `pimple.rs` and `crates/rcfd-linalg/src/amg.rs`,
which the rows' code paths use. So every local check was run again on the merged tree, once, with the settings of
addendum 1 (`S/checks_merged.log`, 1377 s), and every file passed unedited:

- `per_component_rau_f127`: 6 passed, 2 ignored. The printed numbers match addendum 1's: NC-W2 at step 16 and
  2.043e42, NC-W10 at step 39 and 2.157e36.
- `rcfd-fv --lib`: 117 passed. `baseline_hashes`: 3 passed, 1 ignored.
- The 23 existing files of addendum 1: all passed, with the same counts.
- `rustfmt --check` over the 294 tracked `.rs` files of `rcfd-fv`: clean. Clippy (`-D warnings`): clean.
- The mutation patch still applies.

No limit, row or verdict above changes. This addendum does not re-run the registered run and does not replace its
results; it is a check of the merged tree.

The proposal `docs/roadmap/proposals/1196-F-127.json` failed `stale-item` on the merged roadmap. Main had changed
F-127's note and gap (ADR 1191's clause-1 result), and F-1219 is now taken. It now takes the base 68a452745 and
`--start 1234`, and it passes `python scripts/roadmap_proposals.py check --start 1234 docs/roadmap/proposals/1196-F-127.json`.
The gap keeps main's clause-1 text. This replaces the gap of addendum 1:

> Gap: "Clause 2 (venturi sheet-length trend, ADR 1192) not compared: with ADR 1196's opt-in per-component coupling the 2- and 10-degree wedge pipe flows stay finite at nr 8, but V2 at nr 16 still diverges; a venturi step costs 15.9 s (ADR 1197). Clause 1 compared (ADR 1191), missed: M-shape met, RMS 0.0228, 0.0133, 0.0183 against band 0.007144; measured-case band open. Multi-fluid Euler-Euler and multiphase turbulence not built. Known misses: N5, N3, N4, N4-prime, tree equality."

The status, the note and the follow-up are those of addendum 1. A second hosted gate is dispatched on the merged head,
on the controller's word; its result goes in a later addendum.

## Addendum 4: the second gate (2026-12-18)

Run 50279611718 (head 1daa39c2f, the merged tree of addendum 3, `windows-latest`, shards 4) concluded **success**:
`decide`, the four shards and `complete` passed. The four `times.tsv` artifacts hold 7248 tests `ok`, 2003 `ignored`
and **no failed test**, so the failed set has no test that is not failed in base run 49802544622. This work's tests:
`d0_...`, `nc_w2_...`, `nc_w10_...`, `w2_...`, `w10_...` and `c_...` are `ok`, and `v2_..._known_miss` and `p1_...` are
`ignored`, as they must be. The gate branch is deleted.

Row G. The registration has one gate run, and that run (49988511271, addendum 2) stays **missed as registered**. This
second run was made on the controller's word, on the merged tree. It meets G's conditions, and it shows that the
failure of addendum 2 was not of this work: that test was fixed on main and passes here. The verdict stays **partial**,
for the reasons of addendum 1: V2a missed, V2b not measured, D0-off not met as worded, and Q4 not caught.
