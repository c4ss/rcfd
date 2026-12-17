# ADR 1195: F-127 registration: diagnosis of the thin-angle divergence of the wedge pipe flow (W of ADR 1194)

Status: **REGISTERED 2026-12-17, written before any code of this registration and before any run of its checks.** What was
done before this text: reading (below) and the arithmetic of section "Arithmetic before any run" (script
`S/arith.py`). No test or library code of this registration is written and no check was run. Results go in addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the F-127 controller. It answers the brief
`docs/adr/briefs/f127-wedge-thin-angle.md` ([the brief](briefs/f127-wedge-thin-angle.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. It diagnoses a miss of F-127 (ADR
1194's row W) and adds no acceptance clause, so it is registered under F-127 by rule 13. Branch `f127-wedge-thin-angle`,
at the brief's commit 58e93656c (on ADR 1194's head 41bd69a33), the base B of every comparison below. Scratch folder
`E:/projects/cfd/w49i-work/f127-wedge-thin-angle-scratch` (S below).

The lead took the controller's recommended option (a registered diagnosis of the thin-angle divergence) on the standing
instruction of 2026-11-11; that is the lead's taking, not the maintainer's word.

Size (agent): done; 1; 0; 1; 230000

## The item and this registration

F-127, partial. Acceptance (unchanged): "Bubble-column void-fraction profile and a cavitating hydrofoil/venturi
sheet-length trend match literature". No clause of it is measured here; this registration locates why ADR 1194's row W
(the 2-degree wedge's pipe flow with `oblique_symmetry_flux = true`) is non-finite from step 16, when the rotated quarter
wedge Qr of the same registration and ADR 1193's Sa (the 2-degree wedge with fixed-value side planes) stay finite.

## What was read

In full, before any other work: `AGENTS.md`, the rules (version 6), [ADR 1192](1192-f127-registration-venturi-sheet-length-trend.md),
[ADR 1193](1193-f127-registration-wedge-diagnosis.md) and [ADR 1194](1194-f127-registration-oblique-symmetry-pressure.md)
with their addenda, the brief, and the test files `crates/rcfd-fv/tests/wedge_diagnosis_f127.rs` and
`crates/rcfd-fv/tests/oblique_symmetry_pressure_f127.rs`. In part, at B: `crates/rcfd-fv/src/vof.rs` (`VofSettings` and
`VofSettings::new`, lines 471 to 595; `reconstruct`, lines 1634 to 1657; `step`, lines 1660 to 1952, in particular the
predictor source, lines 1756 to 1777, the momentum matrices and the averaged diagonal, lines 1778 to 1830, and the
correctors, lines 1832 to 1905; `reconstruction_tensors`, lines 1976 to 2013), `crates/rcfd-fv/src/pimple.rs`
(`transposed_stress_source`, lines 1258 to 1318), `crates/rcfd-fv/src/varden.rs` (`VdSettings`, lines 171 to 277;
`build_reconstruction` and `reconstruct`, lines 466 to 516; `effective_pbc`, lines 689 to 709; `advance`, lines 1025 to
1098), the signatures of `diffusion::laplacian`, `convection::convection`, `VectorField::boundary_coeffs`,
`pressure::face_interpolate`, `ddt::TimeScheme` and `simple::Coupling`, `crates/rcfd-fv/tests/varden_transient_duct.rs`
(lines 1 to 90, the use of the variable-density solver) and [the tolerance table](../process/tolerances.md).

### What the reading shows, before any run (mechanisms to be checked, not results)

- **The reconstruction (R).** `reconstruct` maps face fluxes `q_f` to a cell vector `T^-1 sum_f (S_f/|S_f|) q_f`, with
  `T = sum_f S_f S_f / |S_f|` over every non-empty face (`reconstruction_tensors`). For a uniform vector `g` and
  `q_f = S_f . g` on every face this returns `g` exactly. The step sets `q_f = 0` on every fixed-flux boundary face (lines
  1767 to 1772 and 1887), which with the option includes the side planes, while `T` still counts them: the result is
  `g - T^-1 T_side g`. On a wedge cell the side normals have a radial component `-sin(theta/2)`, so the radial part of a
  radial `g` is short by `T_side,yy / T_yy`.
- **The averaged diagonal (D).** The host solves each velocity component with its own matrix but builds `rAU = V / a_p`
  from the mean `a_p` of the three diagonals (lines 1818 to 1825) and uses it in the face coefficient `gamma_p` of the
  pressure equation and in the cell correction `u = HbyA + rAU rec` (line 1896); `component_diagonal = true` (the
  default) makes `HbyA` consistent (line 1840) but not `rAU`. `Symmetry` puts the implicit coefficient `mu |S|/d n_k^2`
  of each face on component `k` (bc.rs, `a = 1 - n_k^2`). On a thin wedge the side faces are large (`|S| = dr dx`) and
  close to the centre (`d = r sin(theta/2)`), so the azimuthal component (`z`) gets a diagonal of order `mu dr dx / (r
  sin(theta/2))` that the axial and radial components do not have: `a_p` is then far above `a_xx` and `a_yy`, and the
  pressure acts on `x` and `r` through a `rAU` that is too small by `a_p / a_kk`. The ratio grows as `nu dt / w^2` (`w`
  the azimuthal cell width), which is also ADR 1194 addendum 1's diffusion number.
- **The explicit transposed stress (X).** `full_viscous_stress = true` (the default) adds `div(mu (grad u)^T)` from the
  previous iterate as an explicit source, summed over internal faces only; it is also scaled by `nu dt` over cell
  sizes, so it is a second candidate of the same kind.
- **The end columns (E).** ADR 1194's controller saw the radial velocity of the axis layer grow first at the inlet and
  outlet columns (unregistered scratch look; not a result).
- **The `Symmetry` cross-coupling** (ADR 1194 addendum 1's unchecked candidate): the explicit part `-n_k n_j u_j` of the
  two side faces of one wedge cell has opposite signs (`n_y n_z` changes sign between `zmin` and `zmax`, the faces being
  mirror images), so per cell it cancels to rounding. It is not registered as a candidate; D and X take its place.
- **The single-phase control (b).** `VarDensitySolver::effective_pbc` makes every `symmetry` patch fixed-flux whatever
  its normal since ADR 0005, so the same wedge pipe flow runs in it with no new wiring; in the low-Mach mode with a
  uniform temperature the density is uniform (`rho = P_th/(R T)`), a single-phase incompressible flow. It builds its own
  reconstruction tensor of the same form and its own averaged diagonal (its `component_diag_correction` is off by
  default), and has no transposed-stress source (`git grep transposed crates/rcfd-fv/src/varden.rs`: none). It marches
  with SIMPLE-inner iterations per step, not PISO correctors.

### Arithmetic before any run (`S/arith.py`)

Meshes of ADR 1193 (`R = 0.01 m`, `L = 0.1 m`, nx 20, nr 8, `f = 0.01`), centred wedges of angle theta; pipe flow `mu = 1`,
`rho = 1000`, `dt = 0.01 s`. The axis cell (row 0): centroid radius 8.963e-4 m, side face area 6.19e-6 m^2.

| theta | width w at the centroid | `T_xx`, `T_yy`, `T_zz` | condition `max/min` | radial loss `T_side,yy / T_yy` | `a_p / min(a_xx, a_yy)` (convection left out) | `4 nu dt / w^2` |
|---|---|---|---|---|---|---|
| 2 deg | 3.13e-5 m | 6.21e-8, 2.55e-7, 1.24e-5 | 199 | 1.48e-2 | 1219 | 4.1e4 |
| 10 deg | 1.56e-4 m | 3.09e-7, 1.35e-6, 1.23e-5 | 40 | 6.98e-2 | 50 | 1.6e3 |
| 30 deg | 4.64e-4 m | 8.90e-7, 4.55e-6, 1.16e-5 | 13 | 1.82e-1 | 6.6 | 1.9e2 |

The reconstruction's loss and its conditioning get **better** as the angle shrinks, while the divergence appears at the
small angles (ADR 1194: 2 degrees; the controller's scratch: 2 and 10 diverge, 30 stays finite); the diagonal ratio gets
worse. The time step that makes `4 nu dt / w^2 = 1` on the 2-degree axis cell is `w^2 / (4 nu) = 2.45e-7 s`.

## Design

### Set-ups

All meshes are built by ADR 1193's builder, rebuilt in the new test file: `box_mesh([20, nr, 1], [L, 1, 1])` and
`warp` to `x = s_x`, `r = R (f + (1 - f) s)`, `phi = (s_z - 1/2) theta`, nr 8, `f = 0.01`, patches as ADR 1192. Wedges
`W2`, `W10`, `W30` (theta 2, 10, 30 degrees); `W2` is ADR 1194's W.

**P** (ADR 1194's row W, unchanged): ADR 1192's V2 pipe flow at nr 8, `rho = 1000`, `mu = 1`, `U = 0.01 m/s`, inlet
`xmin` the Poiseuille profile at the face centres, initial field the same profile at the cell centres, outer wall `ymax`
no-slip, `ymin`, `zmin`, `zmax` `Symmetry`, `p_rgh = 0` fixed on `xmax`, velocity zero-gradient on `xmax`, one phase
(`alpha = 1`, equal phase properties), `n_correctors = 3`, `amg_pressure = false`, no cavitation,
`oblique_symmetry_flux = true`, `transport.courant_max = infinity` (inert, ADR 1193), every other setting the default;
200 steps of `dt = 0.01 s`. **The W limit** (ADR 1194, row W): every value finite at every step and the host's Courant
number of the new flux (`transport.courant(&phi, dt)`) `<= 1` at every step, NaN-aware.

### Candidate R: the reconstruction

The test applies the formula of `reconstruction_tensors` and `reconstruct` (vof.rs lines 1976 to 2013 and 1636 to 1657,
copied into the test with that citation, since both are private) to the geometry of `W2`, `W10`, `W30`:

- **R1** every face counted: `q_f = S_f . g` on every face, `g = (0.3, 1.0, -0.2)`: `max_c |rec_c - g| / |g|`.
- **R2** the side faces uncounted, as the step does for fixed-flux faces (`q_f = 0` on `zmin`, `zmax`), `g = e_y`: the
  relative error of the reconstructed vector on the axis-layer cells, reported per angle.
- **R3** the conditioning of `T` on the axis-layer cells: `||T||_F ||T^-1||_F` (an upper bound of the 2-norm condition
  number).

R is **not a cause** of the thin-angle divergence if R1 is met at the three angles, R3 is met at 2 degrees and R2's
largest axis-layer error at 2 degrees is not above that at 30 degrees (the reconstruction is no worse where W diverges
than where it is expected finite). R is **a cause** if R1 or R3 misses at 2 degrees, or R2 at 2 degrees exceeds R2 at 30
degrees. Negative control **NC-R**: R1's measure with the side faces uncounted on `W30` exceeds `1e-9` (the measure sees an
uncounted face).

### Candidate A: the wedge angle

P on `W2`, `W10` and `W30`, one registered set-up, each once:

- **A2**: P on `W2` misses the W limit (ADR 1194 measured non-finite from step 16). This row is also the negative control
  of A30, X, D and E: the same check fails on this mesh at the base settings.
- **A10**: P on `W10`, reported (first non-finite step, largest Courant number).
- **A30**: P on `W30` meets the W limit.

A is **a factor** (the divergence depends on the angle) if A2 misses and A30 is met; **not a factor** if both miss or both
are met. A10 is reported with its outcome.

### Candidate E: the end columns

- **E1** (reported, in A2's run): at each step up to the first non-finite one (at most 20), the cell of the largest
  `|u_r| / (2 U)` (`u_r = (y u_y + z u_z)/r` at the cell centre; the exact `u_r` is 0), its column `i = c mod 20` and row
  `j`, and the largest `|u_r|` of the end columns (`i = 0, 19`) against that of the others. The growth is **located at
  the ends** if, at the first step where the largest `|u_r| / (2U)` exceeds `1e-9`, its cell lies in column 0 or 19.
- **E2**: P on `W2` with both end conditions changed to a pressure-driven pipe: velocity zero-gradient on `xmin` and
  `xmax`, `p_rgh` fixed at `8 mu U L / R^2 = 80 Pa` on `xmin` and 0 on `xmax` (the fully developed Poiseuille flow is
  exact for these conditions), everything else as P. Limit: the W limit. Reported beside it: E2 with the option off.

E is **a cause** (the end conditions are needed for the divergence) if E2 meets the W limit; **not a cause** if E2 misses
it. Negative control: A2 (the check fails with the base ends).

### Candidate X: the explicit transposed viscous stress

- **X**: P on `W2` with `full_viscous_stress = false`. Limit: the W limit.

X is **a cause** if X is met; **not a cause** if X misses. Negative control: A2 (the same run with the term on fails).

### Candidate D: the averaged momentum diagonal

- **D1** (reported): on `W2`, `W10`, `W30` and on ADR 1193's Sa (`W2` with `FixedValue` side planes of the exact
  velocity, a contrast whose three diagonals get the same side-face term), at the initial state of P: the diagonals
  `a_kk` of the three momentum matrices built with the library's own `convection::convection` (upwind, flux `rho phi`
  of the solver's initial flux), `diffusion::laplacian` (`mu` at the faces by `pressure::face_interpolate`, the
  component's `boundary_coeffs`) and `rho V / dt`, as vof.rs lines 1793 to 1797 build them; reported: the largest
  `a_p / min(a_xx, a_yy)` over the axis-layer cells and over all cells, `a_p` the mean of the three.
- **D2**: P on `W2` with `dt = 2e-7 s` (below `w^2 / (4 nu) = 2.45e-7 s`, so the side term no longer dominates the axis
  cell's diagonals), 200 steps. Limit: the W limit.

D is **located** (a cause by measurement) if D2 is met, X misses (so the remaining `nu dt`-scaled term of the step is the
diagonal) and D1's axis-layer ratio falls with the angle (2 above 10 above 30 degrees). D is **not a cause** if D2
misses (the divergence does not need a large `nu dt / w^2`). **Undecided** otherwise. Negative control: A2 (the same
check fails at `dt = 0.01 s`).

### The single-phase control (b)

`VarDensitySolver` (`crates/rcfd-fv/src/varden.rs`), low-Mach mode, uniform temperature 300 K, gas `R = 101325/(1000 x
300) J/kg/K` and `cp = 1000 J/kg/K` (so `rho = 1000 kg/m^3`), `mu = 1`, conditions of P (inlet profile fixed, outer wall
no-slip, `Symmetry` on `ymin`, `zmin`, `zmax`, `p` fixed 0 on `xmax`), the exact initial profile, `Coupling::Simplec`,
`transient = TransientSettings::new(ImplicitEuler)` (30 inner iterations, tolerance 1e-8), every other setting the
default; 200 steps of 0.01 s. The side planes need no new wiring because `effective_pbc` already makes every
`symmetry` face fixed-flux. The Courant number is the host's formula applied by the test to the volume flux
`phi_f / rho_owner`.

- **B2**, **B10**: on `W2` and `W10`: the W limit. `E(8)` (ADR 1192's measure over `0.03 <= x <= 0.07`) reported.
- **NC-B**: B2's set-up with `dt = 1 s`, 2 steps: the Courant number exceeds 1 (estimate 4: the centreline speed 0.02 m/s
  over `dx = 5e-3 m`), so the check fails on this host.

The thin-angle fault is **the VOF host's alone** (as far as this control tells) if B2 and B10 are met; **shared** with the
single-phase host if either misses.

### Table of checks

The roadmap acceptance of F-127 has no clause measured here (see "The item"). Rows:

| row | check | limit | source of the limit | estimate | margin | kind |
|---|---|---|---|---|---|---|
| R1 | reconstruction of a uniform `g`, every face counted, `W2`, `W10`, `W30`: `max |rec - g| / |g|` | `<= 1e-9` | tolerance table, "Agreement with a closed form" (exact for the discrete problem) | 1e-15 | 1e6 | code verification |
| R2 | sides uncounted, `g = e_y`: largest axis-layer relative error per angle | reported; decision 2 deg against 30 deg | n.a. (measurement) | 1.5e-2, 7.0e-2, 1.8e-1 | n.a. | code verification |
| R3 | `||T||_F ||T^-1||_F` on the axis-layer cells of `W2` | `<= 4.5e7` | tolerance table, "Same discrete problem by two routes" (`1e-8`) over the double-precision unit roundoff `2.2e-16` | 2e2 | 2e5 | code verification |
| NC-R | R1's measure with the sides uncounted on `W30` | `> 1e-9` | the negation of R1's limit | 1.8e-1 | 2e8 | code verification |
| A2 | P on `W2`: the W limit | **missed** (the row asserts the miss) | ADR 1194 addendum 1, row W (non-finite from step 16) | non-finite at 16 | n.a. | code verification |
| A10 | P on `W10`: first non-finite step, largest Courant number | reported | n.a. | non-finite | n.a. | code verification |
| A30 | P on `W30`: the W limit | finite; Courant `<= 1` | ADR 1194 row W (from ADR 1192 R0, ADR 0056 addendum item 4) | 0.07 | 14 | code verification |
| E1 | in A2's run: the cell of the largest `|u_r|` per step, its column and row | reported; "at the ends" by the rule above | n.a. | columns 0, 19 | n.a. | code verification |
| E2 | pressure-driven ends on `W2`: the W limit (option off reported) | finite; Courant `<= 1` | as A30 | non-finite | n.a. | code verification |
| X | P on `W2`, `full_viscous_stress = false`: the W limit | finite; Courant `<= 1` | as A30 | non-finite | n.a. | code verification |
| D1 | `a_p / min(a_xx, a_yy)`, axis layer and all cells, `W2`, `W10`, `W30`, Sa | reported | n.a. | 1.2e3, 50, 6.6, 1.0 | n.a. | code verification |
| D2 | P on `W2` at `dt = 2e-7 s`: the W limit | finite; Courant `<= 1` | as A30 | met | n.a. | code verification |
| B2 | single-phase control on `W2`: the W limit; `E(8)` reported | finite; Courant `<= 1` | as A30 | met | n.a. | code verification |
| B10 | as B2 on `W10` | as B2 | as A30 | met | n.a. | code verification |
| NC-B | B2 at `dt = 1 s`, 2 steps: Courant number | `> 1` | the negation of A30's Courant limit | 4 | 4 | code verification |
| D0 | `git diff --stat B..head` lists only new files (this ADR, the test, its patch, the proposal) unless a remedy is registered by amendment | as stated | rule 3 | met | n.a. | unchanged default output |
| C1 | `rustfmt --check` over every tracked `.rs` of `rcfd-fv`; `cargo clippy -p rcfd-fv --all-targets -- -D warnings` | clean | rule 7 | clean | n.a. | code verification |
| C2 | `python scripts/roadmap_proposals.py check --start 1219` on the proposal; `python scripts/process_report.py --check` | pass, except a generated file only not current | rules 7 and 9 | pass | n.a. | code verification |

The estimates of E2, X and D2 are what the reading predicts (D the cause, E and X not); they are not limits.

### Tests (one new file, `crates/rcfd-fv/tests/wedge_thin_angle_f127.rs`)

One test per row (A2's test asserts the miss; NC-R and NC-B assert their negated limits); every maximum NaN-aware. All
rows run on 160 cells and are fast; no heavy record. A row that misses is kept as an ignored `*_known_miss` test with the
limit intact and the measured number in its ignore reason (rule 2).

### Runs and their order

Local, release, `CARGO_BUILD_JOBS=2`, `RAYON_NUM_THREADS=4`, `CARGO_TARGET_DIR` in S, one at a time: the whole new file
once; the mutations on copies in S; `--lib` of `rcfd-fv`; then C1 and C2. No venturi run and no probe unless a remedy is
registered by amendment.

### Remedy

None is planned before the measurements. If a cause is located inside `vof.rs` or `pressure.rs`, its opt-in remedy is
registered by an amendment before any of its code or runs, with a row that an existing VOF case is bit-equal with the
option off and on, `baseline_hashes` unedited and passing, and then W, V2a (and V2b) of ADR 1194 and the 200-step probe
under new test names with the limits of ADR 1192 and 1194 (the brief, task 3); a probe step above 1 s is reported and the
cost line stops there. A remedy outside these files, or one needing a single-phase solver change, is proposed as a
follow-up item (F-1219 or later), not built.

### Negative controls and mutations (rule 16)

Negative controls: NC-R, A2 (for A30, E2, X, D2), NC-B; the contrast Sa in D1. Mutations, each on a copy of the test in S
against the test that should catch it:

- **M1** the reconstruction tensor and the face sum both skip `zmin`, `zmax` (the sides dropped from `T` too): R1 must
  fail (`T` loses its `zz` entries).
- **M2** the Courant number of the control computed from the mass flux without dividing by the density: B2 must fail (if
  B2 is met).
- **M3** A30 built with `oblique_symmetry_flux = false`: A30 must fail (if A30 is met).
- **M4** D2 run at `dt = 0.01 s`: D2 must fail (if D2 is met).
- **M5** E1's column taken as `c mod nr` instead of `c mod nx`: no test is expected to catch it (E1 has no limit);
  recorded as a test of the controls' reach.

Committed: M1, as `crates/rcfd-fv/tests/wedge_thin_angle_f127.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-fv --release --target-dir target/mutation --test wedge_thin_angle_f127 r1_reconstruction_exact_with_every_face_counted`.

## Decision rule

**Done for this diagnosis** if each candidate R, E, A, X and D is decided (a cause or not; for A a factor or not; for D
located or not a cause) by its registered check, with its negative control behaving as registered (NC-R for R; A2 for A,
E, X and D), the control (b) measured with NC-B behaving as registered, and, if a remedy is built by amendment, W and V2a
meet their limits. **Partial** otherwise, with the rows that missed their decision or were not run. F-127 stays partial
whatever this gives: its clause 2 is not measured here.

## What is not covered

The venturi validation runs (R of ADR 1192); the cost diagnosis (F-1210, ADR 1196); turbulence; the default of
`oblique_symmetry_flux` (open, ADR 1194 question 1); wedges finer than nr 8 except through a remedy's V2a; the 3-D O-grid
alternative; any change of a single-phase solver.

## Addendum 1: results (2026-12-17)

Commits after the registration ac282bb56: ff1fccb97 (the test file, before its run), a42c4138f (E2, X, B2, B10 kept as
known misses), 059f12343 (mutation patch M1, `rustfmt` layout of the test). The whole new file was run once at
ff1fccb97, local, release, `CARGO_BUILD_JOBS=2`, `RAYON_NUM_THREADS=4`, the target in S (53 s with the build check; log
`S/run.log`). No limit above is changed and no amendment was written.

### Results

| row | measured | limit | result |
|---|---|---|---|
| R1 | 2.23e-16, 3.19e-16, 4.19e-16 (2, 10, 30 deg) | `<= 1e-9` | met |
| R2 | axis layer, sides uncounted: 1.4802e-2, 6.9793e-2, 1.8221e-1 (2, 10, 30 deg; equal to the arithmetic's estimates) | reported; 2 deg not above 30 deg | not above |
| R3 | 2.05e2 at 2 deg (4.11e1 at 10, 1.43e1 at 30) | `<= 4.5e7` | met |
| NC-R | 2.545e-1 | `> 1e-9` | met |
| A2 | non-finite from step 16, largest Courant 2.043e42 (ADR 1194: step 16) | missed (asserted) | missed, as registered |
| A10 | non-finite from step 39, largest Courant 2.157e36 | reported | missed the W limit |
| A30 | finite; largest Courant 4.466e-2 | finite; `<= 1` | met |
| E1 | step 1: largest `|u_r|/(2U)` 9.145e-2 in column 0, row 4 (other columns 2.508e-2); steps 2 to 6 in columns 0 or 19, rows 0 and 1, growing by about 20 to 50 per step; from step 7 interior columns too | "at the ends" if column 0 or 19 at the first step above 1e-9 | at the ends (step 1) |
| E2 | non-finite from step 17, largest Courant 1.629e62; option off: non-finite from step 14 | finite; `<= 1` | **missed** |
| X | non-finite from step 20, largest Courant 2.536e51 | finite; `<= 1` | **missed** |
| D1 | axis layer (and all cells): W2 1.1486e3, W10 4.7078e1, W30 6.2838, Sa 1.0000 | reported | as estimated |
| D2 | finite; largest Courant 7.936e-7 | finite; `<= 1` | met |
| B2 | non-finite from step 6, Courant infinite, `E(8)` infinite | finite; `<= 1` | **missed** |
| B10 | non-finite from step 6, Courant infinite, `E(8)` infinite | finite; `<= 1` | **missed** |
| NC-B | 1.4885e4 | `> 1` | met |
| D0 | `git diff --stat 58e93656c..head`: this ADR, the test, its patch, the proposal (all new files) | as stated | met |
| C1 | `rustfmt --edition 2021 --check` over the 288 tracked `.rs` files of `rcfd-fv`: exit 0; `cargo clippy -p rcfd-fv --all-targets -- -D warnings`: exit 0 | clean | met |
| C2 | `python scripts/roadmap_proposals.py check --start 1219 docs/roadmap/proposals/1195-F-127.json`: exit 0; `process_report.py --check` in the report | pass | met (proposal); report |

Also run: `cargo test -p rcfd-fv --release --lib`: 117 passed, 6 ignored. No library file changed, so no existing test
file exercises changed code, `baseline_hashes` is not needed, and there is no gate (the brief, task 5).

### Mutations and negative controls

| mutation | test | caught |
|---|---|---|
| M1 sides dropped from `T` and the face sum | `r1_reconstruction_exact_with_every_face_counted` | caught (exit 101; error infinite) |
| M2 control's Courant number without the density | `b2_..._known_miss` | **not run**: B2 misses unmutated, so it cannot tell |
| M3 A30 with the option off | `a30_thirty_degree_wedge_meets_the_w_limit` | caught (non-finite from step 40) |
| M4 D2 at `dt = 0.01 s` | `d2_small_step_meets_the_w_limit` | caught (non-finite from step 16) |
| M5 E1's column as `c mod nr` | `a2_two_degree_wedge_fails_the_w_limit` | not caught (exit 0), as registered |

Negative controls: NC-R met, A2 missed as registered, NC-B met. M1 is committed as
`crates/rcfd-fv/tests/wedge_thin_angle_f127.mutation.patch`.

### Decisions by the registered rules

- **R, the reconstruction: not a cause.** R1 and R3 are met, and R2's loss at 2 degrees (1.5e-2) is below that at 30
  degrees (1.8e-1), where W stays finite. NC-R behaves as registered.
- **A, the wedge angle: a factor.** A2 misses and A30 is met. A10 also diverges, later (step 39).
- **E, the end columns: not a cause.** E2 misses with pressure-driven ends (step 17). E1 locates the first growth at the
  ends: the end columns are where the flow is first disturbed, but the divergence does not need their conditions.
- **X, the explicit transposed stress: not a cause.** X misses (step 20).
- **D, the averaged momentum diagonal: located.** D2 is met (finite, Courant 7.9e-7 at `dt = 2e-7 s`), X misses, and
  D1 falls with the angle (1149, 47, 6.3; 1.0 with fixed-value sides, which ADR 1193 found stable). The cause is the
  pressure-velocity coupling's `rAU = V / a_p` with `a_p` the mean of the three component diagonals,
  `crates/rcfd-fv/src/vof.rs` lines 1818 to 1830 (with its uses in the face coefficient `gamma_p`, line 1826, the
  transient Rhie-Chow coefficient, lines 1829 and 1830, and the cell correction, line 1896). On a thin wedge `Symmetry`
  puts `mu |S|/d n_z^2` of the side faces (bc.rs, `a = 1 - n_k^2`) on the azimuthal component only. `a_p` is then about
  1149 times `a_xx` and `a_yy` on the 2-degree axis cell, so the pressure acts on the axial and radial velocity through
  a `rAU` about 1000 times too small.
- **(b), the single-phase control: shared.** The variable-density solver, whose symmetry planes are fixed-flux by its
  own `effective_pbc` and which has no transposed stress, diverges on both the 2-degree and the 10-degree wedge (step 6).
  It also averages its component diagonals (`component_diag_correction` off by default), but this control does not
  show that its cause is the same.

**Verdict: done for this diagnosis** by the registered rule. Each candidate is decided by its registered check, with its
negative control behaving as registered, and the control (b) was measured with NC-B behaving as registered. No remedy
was built. F-127 stays partial: its clause 2 is not measured here.

### Deviations

- No remedy was registered or built. The located cause lies in `vof.rs`, where the brief allows an opt-in remedy by
  amendment. But its design (below, question 2) changes the pressure equation's face coefficient. The control shows that
  the single-phase host diverges too. So the choice of remedy is put to the maintainer, and W, V2a, V2b and the probe are
  not re-run here.
- The four missed rows are kept as ignored `*_known_miss` tests with their limits intact (rule 2). A2 asserts its
  registered miss and passes.
- Mutations were run by copying each mutant from `S/mut` over the test file for one run and restoring it from git
  (`S/runmut.sh`). No mutant was committed except as the M1 patch.

### Size

Size (agent), actual: done; 1; 0; 2; 240000. No heavy run. The further registration is the remedy (question 2). Two
questions: the default of the option and the remedy.

## Open questions for the maintainer

1. The default of `oblique_symmetry_flux` (ADR 1194, question 1): still open. Recommended (b) there: make it the default
   of `pressure_bc` by a later registration.
2. The remedy of the averaged diagonal on thin wedges. (a) An amendment under F-127 (rule 13) that builds an opt-in in
   `vof.rs`: per-component `rAU_k = V / a_kk` in the cell correction. The face coefficient of the pressure equation
   would be `sum_k n_k^2 interp(V / a_kk)`, Patankar's per-component `d` coefficient generalised to a face normal (from
   first principles; the textbook cited from memory). It needs a bit-equality row with the option off, `baseline_hashes`,
   then W, V2a, V2b and the probe, and the gate. (b) Leave the symmetry faces' normal coefficient out of `a_p` only. It
   is smaller, but by the reading it makes the corrector iteration on the azimuthal component grow by `a_zz / a_p`, so it
   is not recommended. (c) The 3-D O-grid duct. Recommended: (a). It is the located cause, the remedy stays in the VOF
   host, and the single-phase host is handled by the proposed follow-up F-1219.

## For the lead: roadmap entries

> Status of F-127: partial (unchanged).

> Note: "ADR 1195, 2026-12-17, done for the diagnosis, F-127 partial: the 2-degree wedge's pipe-flow divergence was located in the VOF host's component-averaged momentum diagonal (vof.rs lines 1822 to 1825), which the symmetry side planes inflate on thin cells (a_p 1149 times the axial and radial diagonals at 2 degrees, 47 at 10, 6.3 at 30, 1.0 with fixed-value sides); a step of 2e-7 s keeps the flow finite, while the reconstruction, the end conditions and the explicit transposed stress were ruled out, and a single-phase control on the variable-density solver diverges as well (step 6)."

> Gap: "No cavitating venturi sheet-length trend matched with literature: ADR 1192's runs were not made. ADR 1195: the thin wedge's pipe flow diverges because the side planes inflate the averaged momentum diagonal (1149 times at 2 degrees); no remedy built, V2 not measured; the variable-density solver also diverges there. Bubble-column profile: part A (ADR 1191). No full multi-fluid Euler-Euler. Known misses: N3, N4, N4', N5, bitwise tree equality."

> Follow-up F-1219: "Diagnosis of the variable-density solver's divergence on the thin axisymmetric wedge pipe flow"; deps F-127; acceptance: every limit not stated here is registered in the ADR before the run; on ADR 1195's 2-degree and 10-degree wedges (nr 8, f = 0.01), the low-Mach constant-density pipe flow of ADR 1195's rows B2 and B10 (non-finite from step 6 at both angles) is diagnosed with a registered check per candidate, the averaged momentum diagonal among them, and either it stays finite with a Courant number <= 1 for 200 steps of 0.01 s through an opt-in with the defaults bit-identical, or its cause is located with its numbers.

The same entries are in `docs/roadmap/proposals/1195-F-127.json`.

## Sources read (2026-12-17)

| citation | status | where | finding |
|---|---|---|---|
| Patankar's per-component `d` coefficient (open question 2, option (a)), named as the textbook form of a per-component pressure-velocity coupling; nothing is taken from it, the option follows from the momentum equation of component `k`, `a_kk u_k = H_k - V d_k p`, so `u_k = H_k / a_kk - (V / a_kk) d_k p` and the face flux's pressure coefficient is `sum_k n_k^2 V / a_kk` | not a source | n.a. | n.a. |
