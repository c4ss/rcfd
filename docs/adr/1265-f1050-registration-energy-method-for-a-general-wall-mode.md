# ADR 1265: F-1050 registration: the energy method for a wall moving in a general mode shape on a deforming mesh

Status: **REGISTERED 2026-12-21, written before any code of F-1050 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1050-energy-method-mode-shape.md` ([the brief](briefs/f1050-energy-method-mode-shape.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1050-energy-method-mode-shape`,
on main at 17a6d9b70. Item: F-1050, scoped by [ADR 0933](0933-frequency-domain-flutter-milestone-plan.md), section 1.
Scratch folder `E:/projects/cfd/w49i-work/f1050-energy-method-mode-shape-scratch`.

Size (agent): done; 0; 4; 0; 330000

## What was read (no Rust run)

AGENTS.md, the rules and the brief in full; F-1050, F-421, F-444, F-530, F-531 and F-1070 in `docs/roadmap.json`; ADR 0446
(design D1 to D7, the checks, its amendments and addendum); ADR 0451 (amendment 1, addendum 1); ADR 0458 (addendum 1); the
head of ADR 0617; `docs/process/tolerances.md`; `crates/rcfd-post/src/solid_aerodamp.rs` (whole);
`crates/rcfd-post/tests/sa_aerodamp.rs` lines 1 to 420; `crates/rcfd-fv/src/cosim.rs` (whole);
`crates/rcfd-api/src/cosim_case.rs` (whole); `smooth_displacement`, `set_follow_conditions`, `patch_face_forces`,
`cylinder_ogrid`; the solver keys of the transient solver in `crates/rcfd-api/src/sim.rs` and `schema.rs`.

**The gaps of the dependencies, and what they mean here.** F-421 (ADR 0446): it moved one plane piston face only; its
Womersley-5 miss came from Symmetry planes, its Womersley-1 divergence from the plain PISO step. F-530 (ADR 0451): the
default step diverges above `nu dt/dy^2` of about 3; the consistent correctors with 8 outer iterations are stable and match
the discrete impedance within 0.6 percent at 25 to 100. F-531 (ADR 0455): the averaged component diagonal adds dissipation
where a Symmetry plane loads one velocity component's diagonal only. F-444 (ADR 0380): the table `[cosim]` makes a wall patch
of a case, with the case's smoothing, a `cosim::Fluid`; its open point is a schema approval, not a capability needed here.

**Arithmetic before this registration (disclosed).** Two Python scripts in the scratch folder, `prearith.py` and
`prearith2.py`: the closed forms D2 and D3 at the two Stokes numbers, their implicit-Euler forms D4, the transient after an
impulsive start (numerical inversion of the generating function), the far boundary's effect D5 and the mesh gradings D6. Every
number below is from them. The tests compute their own.

## Design

### D1. The library entry

`rcfd_post::solid_aerodamp` gains, beside `drive_mode` (not edited):

- `WallMode { shape, shape_imag: Option, amplitude, omega, steps_per_cycle, cycles }`: one vector per wall point of the
  fluid (the order of `Fluid::point_coordinates`), and optionally the imaginary part. The wall point `p` is displaced by
  `d_p(t) = q0 [Re_p sin(w t) + r(t) Im_p cos(w t)]`, the imaginary part of `(Re_p + i Im_p) q0 e^{i w t}` once `r = 1`.
  `r(t) = (1 - cos(pi t/T))/2` in the first cycle and 1 after it: the fluid starts with its wall at the reference, the
  start of the imaginary part is smooth, and the mean position stays the reference. Taken on the maintainer's standing
  instruction of 2026-11-11 (take the recommendation); the alternative `cos(w t) - 1` shifts the mean position.
- `drive_wall_mode(fluid, mode, projections) -> WallModeHistory`: `drive_mode`'s loop with the identity map on the wall
  points; the generalised force at every step on the real shape, on the imaginary shape if there is one, and on every
  further shape of `projections` (`Q_k = sum_f F_f . mean of shape_k over the points of face f`).
- `WallModeHistory::response(k, tolerance)`: the periodic response (ADR 0446 D1) of projection `k`, and
  `work_per_cycle(tolerance)`. With `Q_R = P_R sin + C_R cos` on the real shape and `Q_I` likewise on the imaginary one,
  the wall velocity is `q0 w (Re cos(w t) - Im sin(w t))` and the work per cycle is `W = pi q0 (C_R - P_I)`.

The flow case is the case with the table `[cosim]`: `rcfd_api::cosim_case::fluid_from_case` gives the fluid whose wall patch,
fixed patches and smoothing the case names. No case key, reply field, golden or inventory row is added and no file of
`rcfd-fv` or `rcfd-api/src` changes.

**The complex shape against the two real runs.** A linear fluid answers the shape `b sin(w t)` on projection `a` with
`P_ab sin + C_ab cos`. Then `b cos(w t)` gives `P_ab cos - C_ab sin`, so the run of `R + i I` has `C_R = C_RR + P_RI`,
`P_I = P_IR - C_II`, and `W = pi q0 (C_RR + C_II + P_RI - P_IR)`: the work of the two real runs, plus the cross term
that vanishes when the added-mass matrix is symmetric.

### D2. The cylinder oscillating transversely (derived)

A circular cylinder of radius `a` moves with the velocity `V e^{i w t}` along x in unbounded fluid at rest; small amplitude
(no convection). Write `u = grad(phi) + curl(psi z)`, `phi = B cos(theta)/r`, `psi = C K1(k r) sin(theta)`, `k = sqrt(i w/nu)`,
pressure `p = -rho i w phi`. This solves the unsteady Stokes equations and decays. No slip at `r = a`:
`-B/a^2 + C K1(ka)/a = V` and `B/a^2 + C k K1'(ka) = V`. With `z K1'(z) = -z K0(z) - K1(z)`: `C/a = -2V/(ka K0(ka))`. The force on
the cylinder is the pressure `pi rho i w B` plus the wall shear `mu omega x n`, `omega = -k^2 psi`, `mu k^2 = rho i w`, which adds
`pi rho i w a C K1(ka)`. The force resisting the motion per velocity and per length is

`Z_t = i w rho pi a^2 [1 + 4 K1(ka)/(ka K0(ka))] = c + i w m_a`.

Limits: `|ka| -> infinity` gives the potential-flow mass `rho pi a^2`. The Stokes number is `S = w a^2/nu` (`beta = f D^2/nu =
2 S/pi`). Two values, `S = 10` (`beta = 6.4`) and `S = 100` (`beta = 63.7`), with `Z_t/(w rho pi a^2)` = `1.08405 + 1.90204 i` and
`0.30249 + 1.28315 i`: the Stokes layer `sqrt(2 nu/w)` is `0.447 a` and `0.141 a`.

### D3. The cylinder oscillating in rotation (derived)

`v(r) = Omega a K1(k r)/K1(k a)` solves `i w v = nu (v'' + v'/r - v/r^2)`. The shear stress is `mu r (v/r)'`, so the torque resisting
the rotation, per angular velocity and per length, is

`Z_r = 2 pi mu a^2 [2 + ka K0(ka)/K1(ka)]`,

with the steady limit `4 pi mu a^2`. The bracket is `3.81420 + 2.18026 i` at `S = 10` and `8.59731 + 7.04796 i` at `S = 100`. The mode
shape is `e_z x r` (linear in the wall point), so the generalised force is the torque.

### D4. The time step: the lag, estimated and removed

As ADR 0446 D4: the implicit Euler step with the wall velocity `(q_n - q_{n-1})/dt` replaces `i w` in the field equations by `s = (1
- e^{-i w dt})/dt`, and the force per continuous velocity is `Z_dt = Z(s) s/(i w)`. The leading error is ADR 0446's lag: the
in-phase force read `dt` late, a damping ratio `tan(w dt)/2` times the fluid's share of the modal mass (here the fluid is all of
it): `6.3e-2`, `3.1e-2`, `1.6e-2` at `N = 50, 100, 200` steps per period. Relative to the physical damping of D2 at `N = 200` the lag is
`tan(w dt) Im Z/Re Z` = `+5.5e-2` (`S = 10`) and `+1.33e-1` (`S = 100`); the whole model gives `+4.8e-2` and `+1.26e-1`.

| `Z_dt/Z - 1` (real; imaginary) | `N = 50` | `N = 100` | `N = 200` | `2 Z_200 - Z_100` |
|---|---|---|---|---|
| transverse `S = 10` | `1.88e-1; -5.8e-2` | `9.6e-2; -2.7e-2` | `4.8e-2; -1.3e-2` | `6.8e-4; 9.1e-4` |
| transverse `S = 100` | `4.96e-1; -3.0e-2` | `2.50e-1; -1.3e-2` | `1.26e-1; -6.0e-3` | `8.3e-4; 1.0e-3` |
| rotation `S = 10` | `5.0e-2; -1.46e-1` | `2.6e-2; -7.2e-2` | `1.3e-2; -3.6e-2` | `5.4e-4; 6.6e-4` |
| rotation `S = 100` | `7.2e-2; -1.13e-1` | `3.7e-2; -5.5e-2` | `1.9e-2; -2.7e-2` | `6.3e-4; 6.6e-4` |

**The registered extrapolation** is `Z_ext = 2 Z_200 - Z_100` for both parts; the run at `N = 50` gives the observed order.

**Transient.** The start is impulsive and the vorticity of an unbounded fluid decays algebraically. The model's cycle-to-cycle
change at `N = 50` is at most `8.5e-5` in cycle 4 and `2.2e-5` in cycle 5, and cycle 5 is within `2.8e-5` of the periodic value. So
ADR 0446's tolerance `1e-6` cannot be used: `C = 5` cycles, periodicity tolerance `1e-4`.

### D5. The far boundary

The mesh ends at `r = 40 a` with `p = 0` and zero-gradient velocity (a fixed patch of the smoothing). There the flow is the dipole, and
`p = 0` replaces `1/r` by `1/r - r/(40 a)^2`: `Z_t` changes by `-1.8e-3; -1.2e-3` (`S = 10`) and `-1.4e-3; -1.2e-3` (`S = 100`). The pressure
boundary is used, not a wall, because a linear rotation shape grows the polygon's area by a relative `q0^2`, which a domain closed by
walls could not take. The rotating flow does not reach the boundary.

### D6. The case and the solver keys (fixed here, with the reason)

`mesh.generator = cylinder_ogrid`, one cell deep, `r_in = 1`, `r_out = 40`; `physics.rho = 1`, `w = 1`, `nu = 1/S`; `cylinder` fixed velocity
(moved by the participant), `farfield` as D5, `frontAndBack` empty. `[cosim]`: patch `cylinder`, fixed patch `farfield`, the
Laplacian smoothing.

- **Record meshes**: 64 cells around; 60 radial cells with `grading = 250` (first cell `0.0140`) at `S = 100`, 48 with `grading = 90`
  (first cell `0.0400`) at `S = 10`: a tenth of the Stokes layer, growth 1.10. **Fast mesh**: 32 x 28, `grading = 72`, `S = 10`.
- `algorithm = pimple`, `n_outer = 8`, `n_correctors = 2`, `alpha_u = alpha_p = 1`, `consistent_correctors.enabled = true`, `convection =
  central`, `time_scheme = euler`, relative linear tolerances `1e-10`. Reason: `nu dt/dr^2` at the wall is about `6.4` at `N = 50` and `3.2` at
  `N = 100` on the record meshes, above the default step's limit of about 3 (ADR 0446 amendment 2, ADR 0451 DG2), where the
  default diverges. The consistent correctors alone lose inertia (ADR 0451 A3); with 8 outer iterations they met the discrete
  impedance within `5.7e-3` at 25 to 100 (ADR 0451 A3o). Eight is taken from there, not searched for here.
- `component_diagonal` stays `averaged` (the consistent correctors refuse `corrected`). ADR 0455's excess needs a boundary that loads one
  component's diagonal only. No such boundary exists here: the walls fix all components, the far field none, the empty patch is
  not solved.
- Amplitude `q0 = 1e-3 a` for the closed forms: products of first harmonics fall in the mean and the second harmonic, so the first
  harmonic feels convection and geometry only at `(q0/delta)^2`, below `1e-4`.

Space error, estimated and not derived for the whole scheme: the inscribed polygon of 64 sides has an arm `-1.2e-3` and a perimeter
`-4e-4`, the difference across the angle `-8e-4`; the wall layer at a tenth of its thickness gives a few `1e-3`. In all `1e-2`, twice
that for the fast mesh.

### D7. The registered shapes of the superposition

On the fast mesh, `N = 32`, `C = 5`, `q0 = 2e-3 a`: `A = e_x` and `B = 0.5 e_x + cos(2 theta) e_r` (a non-uniform shape that overlaps `A`,
so that the cross terms count). Runs: `A`, `B`, `A + B`, `A + B` at `2 q0`, `A + i B`; every run is projected on `A` and `B`. The sum of the
parts is `Q_AA + Q_AB + Q_BA + Q_BB`. The cubic part is of the order of `(2.5 * 4e-3/0.447)^2 = 5e-4` at most.

## Checks

Test file `crates/rcfd-api/tests/aerodamp_wall_mode_f1050.rs`. Every value is printed. "Each part" is the relative error of the real
and of the imaginary part. T1, T2, R1, R2 are the four heavy records (`#[ignore]`), run once each; the others are fast.

| id | check | limit | source of the limit | estimate | margin | kind |
|---|---|---|---|---|---|---|
| T1 | transverse, `S = 10`: `Z_ext` against D2 (damping and added mass per length), each part | `<= 3e-2` | acceptance of the parent item F-421 (3 percent after the extrapolation) | `1e-2` | 3 | code verification |
| T2 | transverse, `S = 100`: the same | `<= 3e-2` | acceptance of the parent item F-421 | `1e-2` | 3 | code verification |
| R1 | rotation, `S = 10`: `Z_ext` against D3 (torque), each part | `<= 3e-2` | acceptance of the parent item F-421 | `1e-2` | 3 | code verification |
| R2 | rotation, `S = 100`: the same | `<= 3e-2` | acceptance of the parent item F-421 | `1e-2` | 3 | code verification |
| L | T1 to R2: every level `N = 50, 100, 200` against `Z_dt` of D4 (the lag as estimated), each part | `<= 3e-2` | ADR 0451, row A3o (each level within `3e-2` of `Z_dt`) | `1e-2` | 3 | code verification |
| O | T1 to R2: observed order of the complex `Z` from the three levels, `log2(abs(Z_50 - Z_100)/abs(Z_100 - Z_200))` | `0.5` to `1.5` | tolerance table, observed order (within 0.5 of the formal order 1) | `1.0` | 1 | solution verification |
| P | T1 to R2 and the fast runs: cycle-to-cycle change of the last two cycles | `<= 1e-4` | F-421's acceptance (a registered tolerance); D4 | `2.2e-5` | 4.5 | code verification |
| S | `Q` of `A + B` against `Q_AA + Q_AB + Q_BA + Q_BB`: difference of the first harmonics over the harmonic's norm | `<= 1e-3` | tolerance table, closed form exact only in a limit (here small amplitude) | `2e-4` | 5 | code verification |
| M | `A + B` at `q0` and `2 q0`: in-phase and quadrature parts per amplitude, each relative | `<= 1e-3` | tolerance table, the same row | `4e-4` | 2.5 | code verification |
| W | `A + i B`: work per cycle against `pi q0 (C_AA + C_BB + P_AB - P_BA)` of the two real runs, relative | `<= 1e-3` | tolerance table, the same row | `2e-4` | 5 | code verification |
| F | fast mesh, `S = 10`, `N = 50`: transverse and rotation against `Z_dt`, each part | `<= 5e-2` | ADR 0451, row QFo (`5e-2` of `Z_dt` on the fast mesh) | `2e-2` | 2.5 | code verification |
| D | `drive_wall_mode` with a real shape against `drive_mode` with the identity map, 2 cycles of 8 steps: every generalised force, face force and work | equal bits | tolerance table, bit-identity | equal | 1 | code verification |
| G | after a run the wall points are at the reference plus the prescribed displacement, `farfield` points have not moved, and interior points next to the wall have (at least `0.5 q0`) | `<= 1e-12` of `a`; `0`; holds | tolerance table, only rounding separates the two | `1e-16` | 1 | code verification |
| V | refusals by name: a shape of the wrong length (real, imaginary, projection), a non-finite entry, 7 steps, 1 cycle, amplitude 0, frequency 0 | each refused | F-421's driver (ADR 0446 D2) | refused | 1 | code verification |
| E | `cargo test -p rcfd-post --release --test sa_aerodamp`, file unedited | passes | the acceptance | passes | 1 | unchanged default output |

Also run: `cargo test -p rcfd-post --release --lib`, `--test docs_site` of `rcfd-cli` (a paragraph is added to
`docs/cosimulation-protocol.md`), rustfmt and clippy as the brief says, `git apply --check` on every mutation patch,
`process_report.py --check`. `baseline_hashes` is not run locally, because no shared solver file changes; the hosted gate runs it.

## Negative controls and mutations (rule 16)

- NC1: in T2 the finest level alone, not extrapolated, must miss the closed form's real part by at least `3e-2` (model `1.26e-1`).
- NC2: in S, the sum without the cross terms, `Q_AA + Q_BB`, must be off by at least `5e-2`.
- NC3: in F, the closed form itself (not `Z_dt`) must be missed by the transverse real part by at least `5e-2` (model `1.88e-1`).

| mutation | expected to be caught by |
|---|---|
| MU1 `work_per_cycle` with `C_R + P_I` (**committed** as `aerodamp_wall_mode_f1050.mutation.patch`) | W |
| MU2 the imaginary part moved with `-cos` | W |
| MU3 no ramp in the first cycle (`r = 1`) | a unit test of `WallMode::displacements` at `t = 0` |
| MU4 the projections taken in the wrong order (imaginary first) | W |
| MU5 the wall one step late | F |
| MU6 `cosim_case` moves the wall points only (no smoothing) | G |

## Decision rule

**Done** if every row meets its limit on its registered run, NC1 to NC3 hold and every mutation is caught. **Partial** if a limit is
missed with a recorded number, or met only after an amendment. **Todo** if the entry does not move a wall in a shape given per
point. No clause claims agreement with a measured case, so no validation row is needed.

## Not covered

Three-dimensional modes, turbulence, a mean flow, compressible flow, the map from a structural mode to the wall (the
next item of ADR 0933), a case key or command for the method, large amplitudes.

## Amendment 1 (2026-12-21): two misses of the rotation, written after the registered runs and before the added run

Every registered row was run once on 2ff2cd978 (logs `run1_fast.log`, `run2_*.log`, `run_sa.log` in the scratch folder). All rows met
their limits except two, both of the rotation and neither the comparison with the closed form:

- **F, rotation**: `5.046e-2` (real) and `7.774e-2` (imaginary) against `5e-2`. The transverse part met.
- **L, record R1** (rotation, `S = 10`), imaginary part: `3.075e-2` at `N = 50` and `3.008e-2` at `N = 100` against `3e-2` (`2.978e-2` at
  `N = 200`). R1 itself, the extrapolated torque against the closed form, met: `2.19e-2` and `2.89e-2`.

**Diagnosis** (no solver run: `diag_radial.py`, the rotating flow on the same radial cells as a one-dimensional finite-volume
model with the inscribed polygon). The wall stress that `patch_face_forces` integrates contains the transposed velocity gradient,
whose tangential part along a curved wall is `v/r`. The code takes it from the owner cell's gradient, not from the wall
velocity, so it is `v/r` half a cell inside the fluid: an error of first order in the wall cell. The model with that choice gives
`-5.047e-2; -7.773e-2` for F and `-2.292e-2; -3.074e-2`, `-2.268e-2; -3.007e-2`, `-2.255e-2; -2.977e-2` for the three levels of R1,
every measured number to four or five units of its last digit. With `v/r` of the wall it gives `-1.2e-2; -4.0e-2` and `-2.9e-3; -1.0e-2`. D6's
space estimate missed this term. It is a property of the shared force evaluation (defaults keep their bits, so it is not
changed here), and it vanishes for a translating wall, which is why T1 and T2 do not show it.

**The records.** `f_fast_cylinder_...` is split by motion: the transverse part keeps its name with `_transverse` and stays active; the
rotation part becomes the ignored `f_fast_rotation_known_miss`; `r1_rotation_stokes_10_record` becomes
`r1_rotation_stokes_10_known_miss`. Limits and set-ups are unchanged.

**Added check, not run before this was written** (a fast active test of the rotation, and a prediction of the diagnosis):

| id | check | limit | source of the limit | estimate | margin | kind |
|---|---|---|---|---|---|---|
| Fc | the rotation of F with the radial cells doubled (32 x 56, `grading = 72`), against `Z_dt`, each part | `<= 5e-2` | ADR 0451, row QFo, as F | `2.99e-2; 3.94e-2` (the model) | 1.3 | code verification |

F counts as missed whatever Fc gives, and by the registered rule the item is then partial.

## Addendum 1: results (2026-12-21)

Commits: 9e37f7470 (this registration, alone), 2ff2cd978 (the library entry, the registered tests, the paragraph in
`docs/cosimulation-protocol.md`; every registered run was made on it), then amendment 1, its test split with Fc, and the committed
mutation. Release profile; logs in the scratch folder.

| id | limit | measured | met |
|---|---|---|---|
| T1 transverse, `S = 10` | `3e-2` each part | damping `1.52e-3`, added mass `2.06e-3` | yes |
| T2 transverse, `S = 100` | `3e-2` | `3.32e-3`, `8.5e-4` | yes |
| R1 rotation, `S = 10` | `3e-2` | `2.19e-2`, `2.89e-2` | yes |
| R2 rotation, `S = 100` | `3e-2` | `7.9e-3`, `1.49e-2` | yes |
| L levels against `Z_dt` | `3e-2` | T1 `<= 3.3e-3`; T2 `<= 2.2e-3`; R2 `<= 1.65e-2`; R1 real `<= 2.29e-2`, imaginary `3.075e-2`, `3.008e-2`, `2.978e-2` at `N = 50, 100, 200` | **no** (R1, two levels) |
| O observed order | `0.5` to `1.5` | `1.007`, `1.002`, `1.002`, `1.000` | yes |
| P periodicity | `1e-4` | at most `2.2e-5` | yes |
| S superposition | `1e-3` | `2.7e-6` | yes |
| M amplitude ratio 2 | `1e-3` | in phase `1.0e-5`, quadrature `1.3e-5` | yes |
| W complex shape | `1e-3` | `1.3e-6` | yes |
| F fast, transverse | `5e-2` | `4.4e-3`, `5.7e-3` | yes |
| F fast, rotation | `5e-2` | `5.046e-2`, `7.774e-2` | **no** (`f_fast_rotation_known_miss`) |
| Fc (amendment 1) | `5e-2` | `2.989e-2`, `3.940e-2` (the diagnosis predicted `2.989e-2`, `3.939e-2`) | yes, added after the misses |
| D bits of `drive_mode` | equal | equal | yes |
| G mesh | `1e-12`; `0`; `0.5 q0` | `6.7e-17`; `0`; `0.977 q0` | yes |
| V refusals | each | ten refused by name | yes |
| E `sa_aerodamp`, unedited | passes | 6 passed, 7 ignored | yes |
| NC1, NC2, NC3 | at least `3e-2`, `5e-2`, `5e-2` | `1.28e-1`, `3.73e-1`, `1.94e-1` | hold |

**The lag.** At `N = 200` the damping exceeds the extrapolated one by `4.74e-2` (T1; D4's model `4.8e-2`, the plain estimate
`tan(w dt) Im Z/Re Z` `5.5e-2`) and `1.243e-1` (T2; model `1.26e-1`, estimate `1.33e-1`). The extrapolation removes it.

**The complex shape.** The cross term is `1e-6` of the work: the added-mass matrix of the cylinder is symmetric, so the work of `A + i B`
is also the plain sum of the two real runs. The face work of the last cycle, a trapezoid in each step, is `6e-3` lower (record).

**The two misses** have the cause of amendment 1: first order in the wall cell, in the wall force of a curved wall that moves along
itself. R1 met its limit with little to spare (`2.89e-2` of `3e-2`) for the same reason.

### Mutations (on a `git archive` copy with its own target folder; `mutate.py`, `mutations.log`)

| mutation | caught by |
|---|---|
| MU1 `C_R + P_I` (committed) | W (`1.55`) |
| MU2 `-cos` | W (`1.7e-1`), G, the unit test |
| MU3 no ramp | the unit test only, as planned |
| MU4 projections in the wrong order | W (`1.7e-1`) |
| MU5 the wall one step late | F, Fc, D, G |
| MU6 no smoothing | G (the interior point does not move) |

All six were caught.

### Other checks

- Unit tests of `rcfd-post`: 32 passed. `docs_site`: 2 passed. Fast tests of the new file: 7 passed, 5 ignored.
- `rustfmt --check` on the tracked files of `rcfd-post` and `rcfd-api`: clean. `cargo clippy -p rcfd-post -p rcfd-api --all-targets -- -D
  warnings`: clean. `git apply --check`: all 354 tracked mutation patches apply.
- `process_report.py --check`: only `docs/adr/index.md` is not current, which is the lead's file. `roadmap_proposals.py check`: passes.

### Not run, and deviations

- `baseline_hashes` and the workspace suite were not run locally: no file of `rcfd-fv` or of `rcfd-api/src` changed. The hosted gate
  runs them.
- The registered tests F and R1 were split and renamed by amendment 1. No existing test, golden or hash table was edited, no case
  key, reply field or inventory row was added, and no file of the dynamic-mesh case path was touched.
- Actual size: partial; 0; 4; 0; about 330000.

### Decision

**Partial**, by the registered rule: F (rotation) and L (two levels of R1) missed. Every clause of the acceptance of F-1050 was met
on its registered run: T1, T2, R1, R2, S, M, W, the lag (O, L for T1, T2, R2) and E. The misses are of a fast companion and of the
per-level comparison, not of the comparison with the closed forms. The lead may weigh that; the rule as registered says partial.

## Open questions for the maintainer

None. The follow-up below keeps default results; it needs no decision before it is issued.

## For the lead: roadmap entries

F-1050, proposed status **partial**.

> ADR 1265, 2026-12-21, partial: rcfd_post::solid_aerodamp::drive_wall_mode moves a wall patch of a [cosim] case in a real or complex shape given per wall point; the oscillating cylinder at Stokes numbers 10 and 100 gives the closed-form added mass and damping within 3.3e-3 (transverse) and the torque within 2.9e-2 (rotation) after the time-step extrapolation (limit 3e-2), superposition 2.7e-6, amplitude 1.3e-5, complex shape 1.3e-6; two companion rows of the rotation missed.

Gap:

> Every clause of the acceptance met on its registered run; two registered companions of the rotation missed: the fast mesh (5.0e-2 and 7.8e-2 against the discrete form, limit 5e-2) and the added-mass part of two levels at Stokes number 10 (3.08e-2, 3.01e-2, limit 3e-2). Cause: patch_face_forces takes the tangential v/r of the transposed gradient from the owner cell, first order in the wall cell on a curved wall that moves along itself (follow-up).

Follow-up (deps F-1050):

> Wall stress of a curved wall moving along itself: the transposed-gradient term from the wall velocity (opt-in). Acceptance: Every limit not stated here is registered in the ADR before the run. An opt-in evaluation of the wall force takes the tangential part of the transposed velocity gradient from the wall's own velocity instead of the owner cell's gradient. On the set-ups of ADR 1265 the rotating cylinder at Stokes number 10 (64 x 48 cells) gives both parts of the torque at N = 50, 100 and 200 within 3e-2 of the discrete closed form, and the fast mesh (32 x 28) is within 5e-2; the transverse results stay within their limits of ADR 1265; without the option every result keeps its bits (baseline_hashes).
