# ADR 1274: F-1067 registration: sub-iterated coupling of a solved rotation on the sliding mesh

Status: **REGISTERED 2026-12-21, written before any code of F-1067 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1067-solved-rotation-implicit.md` and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1067-solved-rotation-implicit`, base 6079d6da6, scratch folder
`E:/projects/cfd/w49i-work/f1067-solved-rotation-implicit-scratch`. The part is the whole item.

Size (agent): done; 0; 1; 1; 500000

(Expected done; no further registration; one heavy record, S1 on the annulus; one question, the case keys; about 500 000
bytes read.)

## What was read

AGENTS.md, the rules and the brief, whole. The entries of F-1063, F-1064, F-1066 and F-1067 in `docs/roadmap.json`. ADR
0941 (D1 to D10, the data model, the item's text), ADR 1233 whole, ADR 1258 whole, the section list of ADR 0261. The code:
`crates/rcfd-fv/src/fsi.rs` and `motion_mesh.rs` whole, `cosim.rs` (the settings, the relaxers, `coupled_step`),
`region_dof.rs` (`advance`, `rk4`), `pimple.rs` (the solver's fields, `snapshot`, `restore`), `pimple/moving.rs`
(`sliding_advance`), `crates/rcfd-api/src/motion_history.rs`, `sim/sliding.rs` (the checks, `new_sliding`, `SlidingRun`)
and the tests `solved_rotation_f1066.rs` (whole), `motions_connectors_f1069.rs` (the refusal rows and `ROWS`).
`docs/process/tolerances.md`. No vendor document was read. Everything below is derived here or in the ADRs named.

## Derivation

Units as in ADR 1233: `R1 = 1`, `R2 = 2`, `L = 0.1`, `rho = nu = 1`, `dt = 0.005`, so `c = 4 pi mu L R1^2 R2^2/(R2^2 - R1^2)
= 1.6755160819145563`, the fluid's inertia for a slowly changing speed `I_a = 0.19829`, its rigid inertia `I_f = 2.35619`.

**The torque of an unsteady rotor.** For a speed `Omega e^{st}` the flow is `u = a I_1(q r) + b K_1(q r)`, `q = sqrt(s/nu)`,
with `u(R1) = Omega R1`, `u(R2) = 0`, and the torque on the rotor is `T = -K(s) Omega`, `K(s) = 2 pi R1^2 L mu (1 - u'(R1)/
Omega)`. `K(0) = c` and `K'(0) = I_a`. For a thin layer `K(s) -> 2 pi rho L R1^3 sqrt(nu s)`.

**The explicit bound.** With the torque of the start of the step, `I (Omega_{n+1} - Omega_n) = dt T_n`, and the flow stepped
by implicit Euler, a mode `z^n` has the flow's `s = (1 - 1/z)/dt`. The run leaves stability at `z = -1`, `s = 2/dt`, where
`2 I = dt K(2/dt)`. Written as ADR 0941 D10:

    dt < 2 I_eff/c,    I_eff = I - I_1,    I_1 = (dt/2) (K(2/dt) - c)

`K(400) = 13.520`, `I_1 = 0.02961`, so the bound on the inertia is `I > I_1 + c dt/2 = 0.0338` (`I/I_f = 0.0143`). ADR 1233's
`I > I_a + c dt/2 = 0.2025` is sufficient only: one step does not move the whole of `I_a`.

**The sub-iteration.** The torque `F` held over the step gives `Omega^k = Omega_n + dt F/I`, and the flow stepped with the
walls at `Omega^k` gives `Ft = T0 - (I_1s/dt) Omega^k`, `I_1s = dt K(1/dt)` the fluid moved in one step (`s = 1/dt`). So `F ->
Ft` has the slope `-I_1s/I`, the unrelaxed iteration converges only for `I > I_1s`, and

    w = I/(I + I_1s)

converges in one update of the linear problem: F-251's added-mass relaxation (`2M/(2M + m_a)`) written for a rotation. The
factor 2 is absent because the rotor walls take the speed of the end of the step, not the displacement over the step. For
a thin layer `I_1s = 2 pi rho L R1^3 sqrt(nu dt) = 0.04443`.

**At convergence** the step is `I (Omega_{n+1} - Omega_n)/dt = T_{n+1} + Q`: implicit Euler for rotor and flow together.

**A light rotor's decay.** D10's `exp(-c t/I)` holds for `I` large against the fluid's inertia. ADR 0941 D10 says the
registration adds the fluid's inertia. For a light rotor the decay is that of the slowest mode of rotor and fluid
together, `exp(-lambda t)` with `I lambda = K(-lambda)`, the smallest root. It tends to `c/I` for a heavy rotor.

| `I` | `I/I_f` | `lambda` [1/s] | second root |
| --- | --- | --- | --- |
| 0.01 | 0.00424 | 5.0784941 | 24.7 |
| 0.1 | 0.0424 | 4.3108007 | 19.4 |

So "the decay of D10" is read here as: `exp(-c t/I)` at F-1066's own case `I = 20`, and `exp(-lambda t)`, once the second mode
is gone, at the two light rotors, all with F-1066's limit and its exposure (0.5027 time constants). The balance speeds of D10
are steady and hold for every inertia. This is a reading of the acceptance, and it is repeated in the results.

**The torsionally sprung rotor.** D10: `sqrt(k/I - (c/(2I))^2)`. With the fluid in it, the frequency is the imaginary part of
the root of `I s^2 + s K(s) + k = 0`. The added inertia `Im K(i omega)/omega` is at most `I_a`, so D10's frequency is high by
at most `I_a/(2 I)`. For `I = 20`, `k = 1280` (8 rad/s): D10 `7.99989034`, the exact root `7.96933961`, a shift of
`-3.82e-3` against the bound `4.96e-3`.

## Arithmetic done beforehand

Scripts `model.py`, `cases.py`, `more.py` in the scratch folder; no solver run was made. `K(s)` is by Chebyshev collocation (81
points). The roots `lambda` were found a second way, as eigenvalues of a finite-volume model with 800 and 1600 radial
cells, extrapolated at first order: 5.0784955 and 4.3108011, equal to 3e-7.

The same finite-volume model with the pair's own radial cells (16 and 8) and the wall torque as `patch_force_moment` takes
it gives `c_h/c - 1 = -1.560e-2`, where ADR 1233 measured `-1.566e-2`. The estimates below come from it.

- Explicit run, growth per step: 4.19 at `I = 0.01`, 1.39 at 0.025; largest root 0.977 at 0.042, 0.979 at 0.1. The model's own
  bound is 0.0318.
- The relaxed factor `1 - w (1 + I_1s/I)` with the thin-layer `I_1s`: -0.054 at 0.01, -0.020 at 0.1, -1.5e-4 at 20.

## Design

**`crates/rcfd-fv/src/motion_coupling.rs`**, a module of its own:

```rust
pub struct RotationCoupling { pub relaxation: Relaxation, pub tolerance: f64, pub torque_scale: f64, pub max_iterations: usize }
pub struct RotationStep { pub iterations: usize, pub converged: bool, pub residuals: Vec<f64>, pub factors: Vec<f64>,
                          pub torque: f64, pub residual_torque: f64, pub flow: StepInfo }
pub fn relaxation_from_added_inertia(inertia: f64, added_inertia: f64) -> f64;   // I/(I + I_1s)
pub fn step_implicit(source: &mut dyn MotionSource, join: &mut SlidingJoin, s: &mut PimpleSolver, dt: f64,
                     coupling: &RotationCoupling) -> Result<RotationStep, String>;
```

- `Relaxation` is F-251's: `Fixed`, `Aitken` and `LeastSquares`. The relaxers of `cosim.rs` (Aitken's factor and F-361's update
  for a vector) become visible in the crate and are used on a vector of one entry. Nothing is written twice. For one
  unknown both are the secant method. The added-inertia relaxation is the function's factor as the fixed factor or as the
  start of Aitken or least squares, as in F-251.
- The unknown is the torque about the motion's axis. The other components of the force and moment, which a sector
  has and the rotation does not feel, are not in the test. Converged when `|Ft - F| <= tolerance max(|Ft|, torque_scale)`,
  torques on the whole rotor: `MotionSource` gains `sectors()`, 1 by default, `SolvedRotation`'s number.
- One iteration is the explicit step: the same operations as `step_explicit`, no test, never an error at the cap.
- With more, the solver's state at `t_n` is kept (geometry, velocity with its conditions, pressure, flux, histories,
  records) and put back before each further iteration. The source starts every trial from its accepted state and the join
  from its current mesh already.
- At the cap, or at an error of the source, the join or the flow step, the solver is put back, neither source nor join
  accepts, and the error names the step, its time, the iterations, the torque residual and the tolerance.
- Refused before anything is touched: invalid settings (the texts of `CouplingSettings::validate`), a source that takes no
  load, a pose that is not a rotation; with more than one iteration, `corrector_control` and `outer_scale_window` (their
  schedules span steps and are not restored).
- `strong_step_motion` (F-1070) is not used: it moves a mesh by points (`move_mesh`, `step_ale_with_walls`), and the join
  builds a new mesh each step. Its shape is followed.

**History (F-1072).** `Recorder` gets a step that runs a given stepping function through the same reading of the source;
`step` is that with `step_explicit`. The iterations and the residual then come out of the reading itself.

**The run.** `SlidingRun::Turning` holds an optional `RotationCoupling`; `Simulation::set_rotation_coupling` sets it, and
refuses a run without a solved motion on `[mesh.sliding]`. A step that does not converge stops the run through the path
every sliding error takes ("[mesh.sliding] step N").

**Held: the case keys.** ADR 0941 names `scheme = "implicit"`, `relaxation`, `tolerance`, `max_iterations` under
`motions.<n>.coupling`. `motions_connectors_f1069.rs` has a row that wants `scheme = "implicit"` refused and a list `ROWS` that
wants no further key there. Both would need an edit of an existing test, so no key is added. F-1067's acceptance names none.

## The cases

ADR 1233's pairs, text and settings. `sectors = 6` on the sector. `torque_scale = c`, tolerance `1e-8` and cap 20 unless said.
"ai" is the fixed factor `I/(I + 0.04443)`; Aitken (cap 2) and least squares (filter 1e-2) start from 0.5, a factor with which the
fixed iteration diverges at `I = 0.01`.

- **E** explicit, annulus, from the Couette field at speed 1, no drive, 40 steps or until the step fails.
- **M** from the same start, sector, 30 steps, `I` = 0.01 and 0.1, tolerance 1e-10, with fixed 0.2 (0.6 at `I = 0.1`), ai, Aitken and
  least squares.
- **S1** ADR 1233's S1 (`I = 20`, 1200 steps): sector and annulus with Aitken; the annulus is a heavy record (about 4 minutes).
- **DL** the decay at `I` = 0.01 and 0.1, both pairs, least squares: from step 60 over 20 and 23 steps.
- **S2** constant torque `c` from rest, 400 steps, **S3** table `2c - c Omega` from rest, 250 steps, `I` = 0.01 and 0.1, both pairs.
  S2 with Aitken on the annulus and ai on the sector, S3 with least squares.
- **O** spring `k = 1280` with rest angle 0.2 rad, `I = 20`, from rest at 0, 486 steps, both pairs, each with Aitken and with least
  squares. The frequency is `pi` over the mean spacing of the crossings of the rest angle (linear between steps).
- **R** sector, `I = 0.01`: five converged steps with Aitken, then a step with the fixed factor 1 and the cap 5 (slope -4.7:
  it diverges), then five with Aitken.

## Checks

`e_q`, `e_m` are ADR 1233's. "Acceptance" is F-1067's. Rows hold on every pair named in the cases.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| E1 explicit above the bound, `I = 0.01`: the largest speed within 12 steps | `>= 10` | acceptance ("grows or diverges above the bound (registered control)"); ten times the start | 45 at step 4 | 4.5 | code verification (negative control of M, DL, S2, S3) |
| E2 explicit below the bound, `I = 0.1`, 40 steps: the largest speed | `<= 1` | acceptance ("on either side of the explicit bound"); a decay does not exceed its start | 1 | exact | code verification |
| E3 the derived bound 0.0338 bracketed: explicit at `I` = 0.025 and 0.042, 40 steps, the largest speed | `>= 10`; `<= 1` | acceptance ("derived in the registration") | 5e4; 1 | 5000; exact | code verification |
| C every step of M, S1, DL, S2, S3, O converges; iterations a step, mean and largest, recorded | all; `<= 20` | acceptance ("converges every step, its iteration counts recorded") | 3 to 13 | 1.5 | code verification |
| M the speed, over the start's, after 30 steps with each relaxation against Aitken's | `<= 1e-8` | tolerances row 2 | 1e-10 | 100 | code verification |
| S1 `I = 20` against `exp(-c t/I)`, every step | `<= 2.15e-2` | acceptance; ADR 1233 S1 | `1.28e-2` | 1.7 | code verification |
| S1h the same against `exp(-c_h t/I)`, `c_h` of ADR 1233's T0 measured again | `<= 9.7e-3` | ADR 1233 S1h | `4.9e-3` | 2.0 | code verification |
| DL light rotors against `exp(-lambda (t - t_60))`, every step of the window | `<= 2.15e-2` | acceptance; ADR 1233 S1 at the same exposure | `5.4e-3`, `3.4e-3` | 4.0 | code verification |
| S2 `abs(Omega_end c/Q0 - 1)` | `<= 2.45e-2` | acceptance; ADR 1233 S2 | `1.58e-2` | 1.5 | code verification |
| S2h with `c_h` | `<= 1e-3` | ADR 1233 S2h; tolerances row 3 | `1.5e-4` | 6.7 | code verification |
| S3 `abs(Omega_end (b + c)/a - 1)` | `<= 1.28e-2` | acceptance; ADR 1233 S3 | `7.8e-3` | 1.6 | code verification |
| S3h with `c_h` | `<= 1e-3` | ADR 1233 S3h; tolerances row 3 | `1.4e-4` | 7.1 | code verification |
| X implicit: in S2 every `Omega_{n+1}` against `Omega_n + dt (Q0 + sectors T_{n+1})/I`, `T_{n+1}` read by the test after the step | `<= 1e-8` | tolerances row 2; `dt tol c/I = 8.4e-9` | `8e-9` at most | 1.2 | code verification |
| O `abs(omega_m/omega_D10 - 1)` | `<= 9.91e-3` | acceptance ("a registered limit"); `I_a/I`, twice the bound of the quasi-steady error | `3.9e-3` | 2.5 | code verification |
| Oh `abs(omega_m/7.96933961 - 1)`, the root with the fluid in it | `<= 1e-3` | tolerances row 3 | `3.6e-5` | 28 | code verification |
| G interface mass and GCL at every step of S1, DL, S2, S3, O | `<= 1e-10`, `<= 1e-12` | F-250 acceptance; ADR 1233 G | `5e-14`, `2e-14` | 2000, 50 | code verification |
| B1 one sub-iteration against `step_explicit`, both pairs, 40 steps of S2 at `I = 1`, with each relaxation: bits of velocity, pressure, flux, mesh points, angle and speed after every step | equal | acceptance ("equals the explicit run bit for bit"); tolerances row 1 | equal | exact | unchanged default output |
| R1 the step at the cap: the error | names step 6, its time and the 5 iterations | acceptance ("stops the run naming the step") | as stated | exact | code verification |
| R2 after it: bits of the solver's fields, boundary values, time, record and mesh and of the motion against before; the five further steps against a run without the failed step | equal; equal | acceptance ("with the flow and the motion restored"); tolerances row 1 | equal | exact | code verification |
| R3 a source that fails in its second trial: R2's bits | equal | as R2 | equal | exact | code verification |
| R4 the refusals of the design: settings, a prescribed source, `corrector_control`, `outer_scale_window` | refused, the solver unchanged | rule 1 (the design) | refused | exact | code verification |
| H1 a case with `[motions]` and `Simulation::set_rotation_coupling`, both pairs, `I = 0.01`, 10 steps, against the library run: bits of the speed; the history's iterations equal the library's, its residual at most `tol max(abs(T), c)` | equal; equal; met | the brief ("F-1072 records coupling_iterations and coupling_residual_nm: feed them"); tolerances row 1 | equal | exact | code verification |
| H2 the same case with the fixed factor 1 and the cap 5 | the run stops, the failure names `[mesh.sliding] step 1`, no history row and the time 0 | acceptance ("stops the run naming the step") | as stated | exact | code verification |
| H3 `set_rotation_coupling` on a run without a solved motion | refused | rule 1 (the design) | refused | exact | code verification |
| DLc DL's window against the rate `c/(I + I_a)` | `> 2.15e-2` | negative control of DL | 0.34, 0.16 | 7 | code verification (negative control of DL) |
| S2c, S3c the runs of S2 and S3 at steps 60 and 30 | `> 2.45e-2`, `> 1.28e-2` | negative control of S2, S3 | 0.12, 0.12 | 4.7 | code verification (negative control of S2, S3) |
| Oc `sqrt(k/I)`, the rotor without fluid, in place of the root in Oh | `> 1e-3` | negative control of Oh | `3.8e-3` | 3.8 | code verification (negative control of Oh) |
| B the hashes of `motion_mesh_bits_f1065`, unedited | equal | tolerances row 1 | equal | exact | unchanged default output |
| BH `baseline_hashes`, unedited | passing | rule 3 | passing | exact | unchanged default output |
| X0 existing files, unedited: rcfd-api `solved_rotation_f1066`, `motion_history_f1072`, `motion_outcomes_f1072`, `motion_files_default_f1072`, `motions_connectors_f1069`, `motion_mesh_f1065`, `region_motion_f1070`, `frame_motion_f1071`, `sliding_case_f303`, `sliding_sector_case_f711`, `sliding_pressure_keys_f1199`, `sliding_turned_axis_f1209`, `sliding_planar_case_f729`; every other file that names a shaft wall (F-1224); rcfd-fv `region_dof_f1062`, `_f1063`, `_f1064`, `strong_fsi_f251` and the co-simulation files; `--lib` of both; rcfd-cli `docs_site` | pass (heavy ignored records not run) | rules 3 and 7 | pass | exact | unchanged default output |

### Mutations (rule 16)

On the worktree, the file restored after each. MU4 is committed as
`crates/rcfd-api/tests/solved_rotation_implicit_f1067.mutation.patch`.

- MU1 the solver is not put back between iterations: M and S2 expected.
- MU2 the relaxed torque is not given to the source (every trial takes the first load): M, S2, R expected.
- MU3 the convergence test is always met: M, X expected.
- MU4 the solver is not put back after a failed step: R2 expected.
- MU5 the velocity's boundary conditions are not put back: R2 expected.
- MU6 least squares runs as its first factor: M expected.
- MU7 the source accepts a step that failed: R2 expected.
- MU8 the run ignores its coupling: H1 expected.
- MU9 the residual is not multiplied by the number of sectors: H1 on the sector expected.

## Decision rule

Done when every row is met. Partial when a row that carries an acceptance clause (E1, E2, C, S1, DL, S2, S3, O, B1, R1, R2, M)
misses or is not run; a miss is kept as a `*_known_miss` test with its limit and diagnosed. A miss of another row is diagnosed
and makes the item partial too, as it carries the proof that the acceptance rows hold for the right reason. A failed
negative control leaves its check unproven and the item partial. Todo if the sub-iteration cannot run the join at all.

## What is not covered

The case keys (held, above). A sprung rotor below the explicit bound: the registered one is heavy, so its explicit run is
stable too. More than one DOF loaded by the fluid. The dynamic mesh (F-1070 has its own coupling) and the rotating frame
(F-1071). Turbulent flow. The angle's effect on the torque within a step is in the iteration but not in the derivation.
Validation against a measured rotor (ADR 0941's later items).

## Open question, stated beforehand

The case keys need two edits in `crates/rcfd-api/tests/motions_connectors_f1069.rs`: the refusal row "implicit coupling" goes, and
`ROWS` gains the keys. It goes to the maintainer in the results.

## Amendment 1 (2026-12-21): four tests of the registered run failed; three set-ups corrected, one miss diagnosed

The registered run was made once, at b5fff1256: 18 of 22 tests passed. Written after it and after the probes below, before any
run of the corrected tests. No limit changes, no library code changes. The failed tests stay as ignored records.

**DL on the sector, `I = 0.01`: a miss, `4.85e-2` against `2.15e-2`** (the annulus: `4.90e-3`). `I = 0.1` on the sector was not
reached, because the test stopped at the first inertia. Probes (`probe_f1067.rs`, `probe1.log`, `probe_rpi.log` in the scratch
folder) with the wall speed *prescribed* as `exp(-5.0784941 t)`, so with no coupling at all: the sector's torque over the speed
is 1.0 percent below the annulus's after 2 steps, 4.6 percent after 10 and 53 percent after 60 (`0.1407` against `0.2988`). The
sub-iteration is therefore not the cause. The cause is the momentum predictor's lagged partner across a rotationally periodic
pair, known from ADR 0664 (F-743): with one outer iteration the seam cells see the partner's velocity of the old time level,
which acts as a source in a flow that slows down and vanishes in a steady one (why T0 and the balance speeds hold). Three
probes agree: with 2 and 3 outer iterations the asymptotic rate at `I = 0.01` goes from 4.58 to 4.80 and 4.90 against the
annulus's 5.02; with F-743's opt-in `PimpleSettings::rotational_periodic_implicit` it is 5.021, and the prescribed torque
equals the annulus's within `1e-3` at step 60; coupling at node coincidences (F-730) changes nothing.

The corrected check, DL on the sector with `rotational_periodic_implicit = true`, same limit. **It is not blind**: the probe has
shown the rates 5.021 and 4.264. The setting has no case key (ADR 0664 Q2), so a sector *case* keeps the miss.

**S3 at `I = 0.01`: the table's range.** Both pairs stopped in step 1: the second trial's speed was -0.50 (-0.56), outside the
table `[0, 4]` with `refuse`. Least squares starts from the factor 0.5, which overshoots at this inertia (registered as a factor with
which the fixed iteration diverges), and I gave the table no room for a trial speed. The corrected set-up is the same line
over `[-4, 4]`: the points `[-4, 6c]` and `[4, -2c]`. The sector's `I = 0.1`, not reached, runs as registered.
What this shows of the method: a trial outside a table's range stops the step though the converged speed is inside. The added
inertia's factor as the start avoids the overshoot. It goes into the documentation of `step_implicit`.

**H2: the pair.** On the sector the diverging iteration asks for a negative angle in its third iteration, which a sector refuses,
so the run stopped at step 1 with that error in place of the cap's. The row asks for the cap. The corrected test runs on the
annulus.

**The other runs** keep the registered set-up. The sector's S1 and O passed with the lag in them (S1h `5.46e-3` against the
annulus's `4.91e-3`, Oh `2.9e-4` against `3.1e-5`).

## Amendment 2 (2026-12-21): S3 on the sector at `I = 0.01`, the start of the relaxation

The run of amendment 1's tests, made once at 90eb1b90c: DL on the sector, S3 on the annulus and H2 passed. S3 on the sector
stopped again in step 1, now at the sector's own guard: the overshooting second trial asked for the angle -2.2e-3 rad. Widening
the table treated the symptom. The cause named in amendment 1 is the start factor 0.5, so the corrected test starts least
squares from the added inertia's factor `0.01/(0.01 + 0.04443) = 0.1837`, with the registered table `[0, 4]`. Arithmetic from the
finite-volume model for step 1: trial speeds 1.134, 0.466 and the solution 0.27, none negative. No limit changes. The sector at
`I = 0.1`, still not reached, runs as registered in a test of its own. The failed test stays as an ignored record.

## Addendum 1: results (2026-12-22)

Release profile, `CARGO_BUILD_JOBS=2`, a target folder of this job. The registered run (all 22 tests, the heavy record included,
174 s) was made once at b5fff1256; the tests of amendment 1 once at 90eb1b90c; those of amendment 2 once at 8e94c2fb1. After
these runs `Recorder::step_by` was reworded without a change of what it does: my first form had changed the line that the
committed mutation patch of F-1072 needs, and that patch no longer applied. No other library code changed after the first run
(a documentation comment apart). At the final state the whole test file, the files that use the recorder and the sliding
run, `baseline_hashes`, clippy and rustfmt were run again: all pass, and the numbers of the new file equal those below to
every printed digit.

| Check | Limit | Measured (annulus; sector) | Met |
| --- | --- | --- | --- |
| E1 explicit, `I = 0.01`, 12 steps | `>= 10` | 43.6 at step 4, 1.3e9 at step 12 | yes |
| E2 explicit, `I = 0.1`, 40 steps | `<= 1` | 1 (the start) | yes |
| E3 explicit, `I` = 0.025; 0.042 | `>= 10`; `<= 1` | 8.1e9; 1 | yes |
| C converged steps | all, `<= 20` | every step of every completed run; counts below | yes |
| M the four relaxations | `<= 1e-8` | at most 4.2e-11 (sector) | yes |
| S1 `I = 20` | `2.15e-2` | `1.286e-2`; `1.361e-2` | yes |
| S1h | `9.7e-3` | `4.91e-3`; `5.46e-3` | yes |
| DL `I = 0.01` | `2.15e-2` | `4.90e-3`; **`4.85e-2`** | annulus yes; **sector no** |
| DL `I = 0.1` | `2.15e-2` | `3.07e-3`; not reached | annulus yes; sector not run as registered |
| DL on the sector with the implicit partner (amendment 1, not blind), `I` = 0.01; 0.1 | `2.15e-2` | `4.82e-3`; `2.98e-3` | yes |
| S2 `I = 0.01` | `2.45e-2` | `1.587e-2`; `1.624e-2` | yes |
| S2 `I = 0.1` | `2.45e-2` | `1.575e-2`; `1.601e-2` | yes |
| S2h, `I` = 0.01 and 0.1 | `1e-3` | `3.5e-5`, `1.5e-4`; `8.6e-5`, `3.1e-4` | yes |
| S3 `I = 0.1` | `1.28e-2` | `7.75e-3`; `7.51e-3` | yes |
| S3 `I = 0.01` | `1.28e-2` | stopped in step 1 as registered; amended: `7.83e-3` (amendment 1); `7.71e-3` (amendment 2) | **no** as registered; yes amended |
| S3h, `I` = 0.01 and 0.1 | `1e-3` | `6.2e-5`, `1.5e-4`; `3.9e-4`, `5.8e-4` | yes (0.01 amended) |
| X the implicit balance | `1e-8` | at most `5.4e-9`; `8.4e-9` | yes |
| O against D10, Aitken and least squares alike | `9.91e-3` | `3.85e-3`; `4.11e-3` | yes |
| Oh against the root with the fluid | `1e-3` | `3.1e-5`; `2.9e-4` | yes |
| G interface mass; GCL | `1e-10`; `1e-12` | at most `2.0e-14`, `2.1e-14`; `8.7e-14`, `1.8e-14` | yes |
| B1 one sub-iteration, 40 steps, three relaxations | bits equal | equal; equal | yes |
| R1 the error at the cap | names step, time, iterations | "step 6 (t = 0.025 to ...): the torque did not converge in 5 iterations (torque residual 3.3e1 N m, ...)" | yes |
| R2, R3 restored; five further steps | bits equal | equal | yes |
| R4 refusals | refused, unchanged | seven of seven | yes |
| H1 the case and its history against the library | bits, counts equal; residual | equal; at most `1.42e-8` N m (limit `1.68e-8`) | yes |
| H2 the run stops at step 1 | as stated | registered (sector): stopped at step 1 by the sector's angle guard, not the cap; amended (annulus): by the cap | yes amended |
| H3 no solved motion | refused | refused | yes |
| DLc, S2c, S3c, Oc | fail their check | at least 0.166, 0.115, 0.122; `3.85e-3` | yes |
| B, BH | equal, passing | 9 passed; 3 passed, 1 ignored | yes |
| X0 existing files, unedited | pass | 0 failed: rcfd-api lib 162 and 17 files, rcfd-fv lib 117 and 8 files, `docs_site` 2 | yes |

Iterations a step (mean, largest), tolerance 1e-8: Aitken and least squares 3.0 to 3.1 and 3 to 5 in S1, DL, S2, S3 and O at every
inertia; the added-inertia factor 4.9 and 10 at `I = 0.01`, 4.3 and 7 at 0.1. At 1e-10 (M, `I = 0.01`): Aitken and least squares
4.07 and 5, added inertia 9.4 and 12, fixed 0.2 12.7 and 16.

The reading of "the decay of D10" for light rotors is the registration's: against the slowest mode of rotor and fluid
together. `exp(-c t/I)` itself is checked at `I = 20` only, where it holds.

Mutations, on the worktree, the file restored after each; nine of nine caught, each by what was expected:

- MU1: every sub-iterated run (18 tests). MU2: 17 tests, M, S2 and R among them. MU3: 11, M, DL, S2, R, H among them.
- MU4 (committed as `solved_rotation_implicit_f1067.mutation.patch`): R and H2. MU5: R. MU7: R.
- MU6: M, DL, O and S3 with least squares. MU8: H1, H2. MU9: H1 and X on the sector.

`rustfmt --check` passes on the 810 tracked `.rs` files of rcfd-fv and rcfd-api; `cargo clippy --release -p rcfd-fv -p rcfd-api
--all-targets -- -D warnings` is clean.

Deviations. Amendments 1 and 2. The probes of amendment 1. Mutations on the worktree. Not run: the known-miss records again.
The case keys are held, as registered: `motions.<n>.coupling.scheme = "implicit"` is still refused, and the sub-iteration is
reached by `Simulation::set_rotation_coupling` and the library only.

Behaviour of existing cases: none changes. A run without `set_rotation_coupling` takes `step_explicit` as before.

Size (actual): partial; 1; 1; 2; 600000

Decision by the registered rule: **partial**. DL, which carries an acceptance clause, missed on the sector, and S3 at `I = 0.01`
did not run as registered. Both have a named cause and pass with the corrected set-up, but one of the corrected checks was not
blind. A run of the corrected set of checks under a registration of its own, without amendment (rule 13, as ADR 0952
did for ADR 0950), would settle it.

### Open questions for the maintainer

1. The case keys of the implicit coupling. (a) Allow one edit of `crates/rcfd-api/tests/motions_connectors_f1069.rs`: remove the
   refusal row "implicit coupling" (its count 18 becomes 17) and add to `ROWS` `motions.*.coupling.relaxation`, `.tolerance`,
   `.max_iterations` and the two numbers ADR 0941 did not draw, a first factor (or an added inertia) and a torque floor;
   (b) leave the coupling to the library. Recommendation: (a), together with ADR 1258's question 1, which asks for an edit of the
   same list.
2. The lagged periodic partner on a sector (ADR 0664 Q1 and Q2, still open). A solved rotor on a sector pair whose speed changes on
   the time scale of the fluid gets a torque that is wrong by several percent and more with one outer iteration. (a) a case key
   `solver.periodic_momentum = "implicit"` (golden, additive); (b) the implicit partner as the default, which changes results
   and hashes; (c) nothing. Recommendation: (a) now. F-1066's explicit sector runs carry the same lag; their limits held
   because their rotors were slow.

### For the lead: roadmap entries

> status: partial

> ADR 1274, 2026-12-22, partial: rcfd_fv::motion_coupling::step_implicit sub-iterates the step of a solved rotation on the sliding join to a torque tolerance with a fixed factor, the added-inertia factor I/(I + I_1), Aitken or least squares, and Simulation::set_rotation_coupling runs a case with it, its iterations and residual in the motion history; below the derived explicit bound I > 0.0338 kg m^2 the explicit run grows to 1e9 in 12 steps while the implicit run converges every step (3 to 5 iterations with Aitken or least squares), the balance speeds hold within F-1066's limits, a sprung rotor oscillates within 4.1e-3 of D10's frequency (limit 9.9e-3), a step at its cap stops with flow and motion restored bit for bit, and one sub-iteration equals the explicit run bit for bit; the light rotor's decay holds on the annulus (4.9e-3, limit 2.15e-2) and missed on the sector (4.85e-2) through the lagged periodic partner of ADR 0664, with whose implicit form it is 4.8e-3.

> gap: The light rotor's decay missed on the sector pair (4.85e-2, limit 2.15e-2): the momentum predictor lags the periodic partner; it holds with rotational_periodic_implicit (ADR 0664). That check and the table torque at the light inertia passed only after ADR 1274's amendments: an unamended re-run is needed. No case key selects the implicit coupling: motions.<n>.coupling waits for the maintainer's word on an edit of motions_connectors_f1069.rs.

> follow-up (key implicit-rotation-coupling-case-keys, phase 9, deps F-1067, F-1069, F-743): Case keys of the implicit coupling of a solved rotation and of the implicit periodic partner. Acceptance: Every limit not stated here is registered in the ADR before the run. motions.<n>.coupling takes scheme = implicit with relaxation, tolerance, max_iterations, the first factor and a torque floor, and a solver key selects the implicit rotational periodic partner of ADR 0664; a case with the keys equals the library run of ADR 1274 bit for bit on the annulus and the sector pair; invalid numbers are refused at their key; a solved motion with the implicit coupling on a sector pair without the implicit partner gives a warning that names the key; cases without the keys keep their bits and hashes.

The same entries are in `docs/roadmap/proposals/1274-F-1067.json`.
