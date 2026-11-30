# ADR 0948: F-1062 registration: solved rigid DOFs of a motion with named linear connectors, in the library

Status: **REGISTERED 2026-11-30, written before any code of F-1062 and before any run of its checks.** Before this text
nothing of F-1062 was written in the repository and none of its checks was run; the files under "What was read" were
read, and the arithmetic under "Arithmetic beforehand" was done on a Python model in the scratch folder. Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1062-region-dof-connectors.md` ([the brief](briefs/f1062-region-dof-connectors.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1062-region-dof-connectors`,
at the brief's commit ccc33433. Scratch folder `E:/projects/cfd/w49i-work/f1062-region-dof-connectors-scratch`. Parent:
the scoping record [ADR 0941](0941-solved-region-motion-connectors-and-setup-diagnostics-scoping-record.md), key
`region-dof-model-and-linear-connectors`, its decisions D1, D2 and D4 and its closed forms D10.

Size (agent): done; 0; 0; 1; 130000

## The item

The acceptance of F-1062, as `docs/roadmap.json` holds it (read with a script, equal to the brief's text):

> Every limit not stated here is registered in the ADR before the run. In rcfd-fv, a motion holds a DOF set (a rotation about a given axis through a given origin; a translation along an axis), an inertia about each DOF, and named connectors, each a linear or torsional spring, a damper or a constant load acting between one DOF and ground or between two DOFs of two motions; a motion may have no region (a lumped inertia); it is built on or beside Body of F-229 (crates/rcfd-fv/src/sixdof.rs), whose tests pass unedited. Checks: a free rotation keeps its speed to round-off over a registered number of steps; a constant torque Q gives Omega = Q t/I within 1e-12 relative; a torsional spring and damper give the damped frequency and logarithmic decrement of the closed form within registered limits for both integrators; a shaft spring between two inertias oscillates at sqrt(k (I1 + I2)/(I1 I2)) within a registered limit; the work of every connector balances the kinetic and spring energy within a registered limit over ten periods; a DOF with zero inertia and no connector is refused naming the motion and the DOF; F-229's existing body runs keep their bits.

Clauses: **a1** in `rcfd-fv`, a motion holds a DOF set (rotation about an axis through an origin; translation along an
axis) with an inertia about each DOF; **a2** named connectors: linear spring, torsional spring, damper, constant load,
between one DOF and ground or between two DOFs of two motions; **a3** a motion may have no region; **a4** beside `Body`,
whose tests pass unedited; **c1** free rotation keeps its speed; **c2** constant torque, `Omega = Q t/I` within 1e-12
relative; **c3** torsional spring and damper: damped frequency and logarithmic decrement, both integrators; **c4** shaft
spring between two inertias, `sqrt(k (I1 + I2)/(I1 I2))`; **c5** the work of every connector balances kinetic and spring
energy over ten periods; **c6** zero inertia and no connector refused naming the motion and the DOF; **c7** F-229's
existing body runs keep their bits.

Where the code lives. The brief's list of owned files says "a new library module ... in `crates/rcfd-api/` or
`crates/rcfd-mesh/`", while the acceptance, which the brief names as the measure, says "In rcfd-fv" and "on or beside Body
of F-229 (`crates/rcfd-fv/src/sixdof.rs`)". The module is put in `rcfd-fv`, beside `sixdof.rs`, as the acceptance says:
`crates/rcfd-fv/src/region_dof.rs`, one line `pub mod region_dof;` in `crates/rcfd-fv/src/lib.rs`, and the test file
`crates/rcfd-fv/tests/region_dof_f1062.rs` with its mutation patch. This changes no scope, default or golden; taken on the
maintainer's standing instruction of 2026-11-11 (take the recommendation).

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. ADR 0941 in full (the gap, D1 to D10, the data model, the
catalogue row MO001, the items and the answers of 2026-11-30). `crates/rcfd-fv/src/sixdof.rs` lines 1 to 560: the
quaternion helpers, `Rotation`, `Integrator` (RK4; Newmark average acceleration, `beta = 1/4`, `gamma = 1/2`, forces at the
new state by fixed-point iteration), `BodySpec` with its fixed spring fields (`stiffness`, `damping` per world axis,
`torsion_stiffness`, `torsion_damping`, `rest_angle`), `Body::new`, `applied` (the torsional moment
`tau = -k (theta - rest) - c theta_dot` along the axis, line 379), `accel`, `deriv`, `offset`, `advance` (RK4 stages) and
`newmark`, and `patch_force_moment`. The head of `crates/rcfd-fv/tests/sixdof.rs` and the module list of
`crates/rcfd-fv/src/lib.rs`. The [tolerance table](../process/tolerances.md). The registration of ADR 0944 for the form.
`scripts/process_report.py` lines 487 to 575 (`checks_table`, `sec_r`). The form of a committed mutation patch
(`crates/rcfd-api/tests/case_facts_estimate_adr0812.mutation.patch`, its first lines) and of a roadmap proposal
(`docs/roadmap/proposals/0944-F-1087.json`).

No published source is needed: every closed form below is derived here from first principles (rule 4). No vendor
document was read or used.

## Design

**D1. Data.** In `rcfd_fv::region_dof`:

- `DofKind::Rotation { axis: Vec3, origin: Vec3 }` (the angle about the axis through the origin, right-handed) and
  `DofKind::Translation { axis: Vec3 }` (the displacement along the axis). The axis is any finite non-zero vector and is
  stored as a unit vector.
- `DofSpec { name, kind, inertia, initial_position, initial_rate }`: the inertia is the moment of inertia about the axis
  for a rotation and the mass for a translation.
- `MotionSpec { name, region: Option<String>, dofs: Vec<DofSpec> }`. `region: None` is a lumped inertia (a3). A motion
  holds at most one rotation and at most one translation in this item (the six of F-229's free body are a later item, D1 of
  ADR 0941). The DOFs are dynamically independent: the inertia is diagonal, each DOF has its own inertia (the axes are taken
  as principal axes through the centre of mass, as `Rotation::AboutAxis` of F-229 requires). The DOFs couple only through
  connectors.
- `DofRef { motion, dof }`, and `ConnectorSpec { name, kind, a: DofRef, b: Option<DofRef> }`, `b: None` being ground.
  `ConnectorKind::LinearSpring { stiffness, rest }` (translation DOFs only), `TorsionalSpring { stiffness, rest }` (rotation
  DOFs only), `Damper { damping }` and `ConstantLoad { value }` (either kind; both ends of one kind). With
  `d = q_a - q_b` (`q_b = 0` for ground) and `d' = q_a' - q_b'`, the connector's load is `L = -k (d - rest)` for a spring,
  `L = -c d'` for a damper and `L = value` for a constant load; it acts as `+L` on `a` and `-L` on `b` (action and
  reaction: a motor torque between rotor and stator, a shaft between two inertias).
- `DofSystem::new(motions, connectors) -> Result<DofSystem, String>` builds the system and refuses, each with a message
  that names the object: an empty or repeated motion, DOF or connector name; a motion with two rotations or two
  translations, or with no DOF; a zero, non-finite axis or origin; a non-finite or negative inertia; **a DOF with zero
  inertia that no connector names: "motion '<m>', DOF '<d>': zero inertia and no connector: the DOF floats" (c6, MO001 of
  ADR 0941)**; a DOF with zero inertia that a connector names: "motion '<m>', DOF '<d>': zero inertia: a massless DOF is not
  supported (give an inertia)" (open question 1); a connector whose end names no motion or DOF, whose two ends are the same
  DOF, whose spring kind does not match its DOFs (a linear spring on a rotation, a torsional spring on a translation), whose
  two ends are of different kinds, or whose stiffness or damping is negative or whose parameters are not finite.

**D2. Equations.** For DOF `i` with inertia `m_i`, `m_i q_i'' = sum_c L_c e_c,i + E_i`, where `e_c,i` is `+1` for `i = a`,
`-1` for `i = b`, and `E_i` the external generalised load of the step (the fluid's, from D5), held constant over the step
(explicit loose coupling, as `Body::advance`). `DofSystem::advance(dt, integrator, loads: &[f64])` takes one load per DOF in
the order of the motions and their DOFs (a wrong length is refused). The integrators are F-229's `sixdof::Integrator`:

- `Rk4`: the classical stages on `(q, q')`, written as `Body::advance` writes them (stage states `q + h k`, the update
  `q += (dt/6) (k1 + 2 k2 + 2 k3 + k4)`), the connectors' loads summed in their order of declaration.
- `Newmark` (average acceleration, `beta = 1/4`, `gamma = 1/2`): the connectors are linear, so the new acceleration is
  solved directly, not iterated: `(M + (dt/2) D + (dt^2/4) K) a1 = P + E - K (q0 + dt q0' + (dt^2/4) a0) - D (q0' + (dt/2)
  a0)`, with `K`, `D` the assembled stiffness and damping matrices, `P` the springs' rest terms and the constant loads, and
  `a0` the acceleration at the start with the step's `E`; then `q1 = q0 + dt q0' + (dt^2/4) (a0 + a1)`,
  `q1' = q0' + (dt/2) (a0 + a1)`. The system is small and solved by Gaussian elimination with partial pivoting.

**D3. The connector's load history** (D2 of ADR 0941: "a connector carries its own load history"). `connector_load(c)`
is `L_c` at the current state, `connector_work(c)` the work done by the connector on the DOFs since the start, and
`spring_energy(c)` is `k (d - rest)^2 / 2` for a spring. The work is integrated by the integrator's own rule, so that the
balance of c5 is a property of the discrete scheme:

- RK4: the power `P_c = L_c d'` is a third component of the state and is integrated with the same four stages.
- Newmark: `W_c += (L_c(t0) + L_c(t1)) (d(t1) - d(t0)) / 2`. Derivation: with `beta = 1/4`, `gamma = 1/2`,
  `q1 - q0 = dt (q0' + q1')/2` and `M (q1' - q0') = dt (F0 + F1)/2`, so `Delta KE = (q1' - q0') M (q1' + q0')/2 =
  (F0 + F1)/2 . (q1 - q0)`, which is the sum of the connector terms above plus the external `E . (q1 - q0)`. For a spring,
  `(L0 + L1)/2 (d1 - d0) = -k ((d1 - r)^2 - (d0 - r)^2)/2 = -Delta(spring energy)`. Both identities are exact in exact
  arithmetic, so c5 for Newmark is bounded by rounding.

Also: `position(i)`, `rate(i)`, `acceleration(i)` (at the current state with the last step's loads), `time()`,
`dof_index(motion, dof)`, `kinetic_energy()` (`sum m_i q_i'^2/2`) and `motion_region(motion)`.

**D4. Geometry of a motion.** `map_point(motion, p0)`: the point `p0` of the region at the initial pose, at the current
pose: `origin + R(axis, theta) (p0 - origin) + s a_t` (Rodrigues' rotation), with `theta` and `s` the motion's rotation and
translation (zero when absent; positions are relative to the initial pose, so `initial_position` is the pose at `t = 0`
measured from the reference in which `p0` is given).

**D5. Generalised loads.** `generalized_loads(motion, force, moment, about) -> Vec<f64>`: for a force `F` and a moment `M`
about the point `about` (as `patch_force_moment` returns them), the load on a rotation DOF is
`axis . (M + (about - origin) x F)` (the moment about the origin, projected), and on a translation DOF `axis . F`; one value
per DOF of the motion in its order. This is the bridge to the fluid loads of the later items; nothing calls it here but the
tests.

Nothing in `sixdof.rs`, in any other source file or in any case path changes: the module is new and nothing calls it.
Every case, mesh and tool call gives its bytes as before.

## Closed forms (first principles)

- **Free rotation.** `I theta'' = 0`: `theta' = Omega0`, `theta = Omega0 t`. Both integrators compute zero acceleration
  exactly (no connector, zero load), so the speed does not change at all.
- **Constant torque.** `I theta'' = Q`: `Omega = Omega0 + Q t/I`. Both integrators are exact for a constant acceleration;
  only rounding separates them from it.
- **Torsional spring and damper.** `I theta'' + c theta' + k theta = 0` with `c^2 < 4 k I`: `theta = A exp(-g t) cos(w_d t +
  phi)`, `g = c/(2I)`, `w_d = sqrt(k/I - g^2)`, damped period `T_d = 2 pi/w_d`. Zeros of `theta` are spaced `T_d/2`. The
  maxima, where `theta' = 0`, are spaced `T_d`, and the ratio of successive maxima is `exp(g T_d)`, so the logarithmic
  decrement is `delta = g T_d = 2 pi g/w_d`.
- **Shaft spring between two inertias.** `I1 theta1'' = -k (theta1 - theta2)`, `I2 theta2'' = k (theta1 - theta2)`. With
  `d = theta1 - theta2`, `d'' = -k (1/I1 + 1/I2) d`, so `d` oscillates at `w = sqrt(k (I1 + I2)/(I1 I2))` and the total
  angular momentum `I1 theta1' + I2 theta2'` is constant.
- **Energy.** `d/dt (sum m_i q_i'^2/2) = sum_i q_i' (sum_c L_c e_c,i + E_i) = sum_c L_c d_c' + E . q'`, so the kinetic
  energy's change equals the total work of the connectors and the external loads; for a spring, `L_c d_c' =
  -d/dt (k (d_c - r)^2/2)`, so kinetic plus spring energy changes by the work of the dampers and constant loads.

## Arithmetic beforehand

A Python model of D2 and D3 (`proto.py` and `proto_e.py` in the scratch folder, the same stage formulas and the same
measurements as below, not the Rust code) gave the estimates in the table of checks:

| Case | Quantity | RK4 | Newmark |
|---|---|---|---|
| c3, 2600 steps of 0.005 | relative error of `T_d` | 8.1e-8 | 5.2e-5 |
| c3 | relative error of `delta` | 7.2e-8 | 1.0e-4 |
| c4, 2505 steps of `T/250` | relative error of the period | 3.3e-9 | 5.3e-5 |
| c5, 2500 steps of `T/250` | largest energy residual over the largest energy | 3.6e-9 | 2.7e-15 |

The Newmark period error agrees with the trapezoidal rule's period elongation `(w dt)^2/12` (for c3,
`w dt = 0.02497`, giving 5.2e-5), which is a check of the model.

## Checks

The test file `crates/rcfd-fv/tests/region_dof_f1062.rs` (header `ADR 0948`, `F-1062`). Each test prints its numbers and
`met` or `MISSED` per row before its assertions. Measurements, fixed now: a **period** from the sign changes of a sampled
signal `x_n` (a change between `n` and `n + 1` with `x_n != 0` and `x_n`, `x_(n+1)` not of the same strict sign; its time by
linear interpolation `t_n + dt x_n/(x_n - x_(n+1))`), `T = 2 (t_last - t_first)/(count - 1)`; a **decrement** from the
interior maxima (`x_n > x_(n-1)`, `x_n >= x_(n+1)`, `x_n > 0`, `1 <= n <= N - 1`), each refined by the parabola through the
three samples (`x_n - (x_(n-1) - x_(n+1))^2/(8 (x_(n-1) - 2 x_n + x_(n+1)))`), `delta = ln(p_first/p_last)/(count - 1)`.
"Relative" is `|measured - closed form|/|closed form|`.

The models, fixed now:

- **c1**: one motion `spinner`, no region, one rotation `spin` about `(0, 0, 1)` through the origin, `I = 0.5`,
  `Omega0 = 7.3`, no connector, loads `[0]`, `dt = 1e-3`, 100000 steps, each integrator.
- **c2**: motion `rotor`, region `rotor_zone`, rotation `spin` about `(0, 0, 1)`, `I = 2.0`, at rest; (a) a connector
  `drive` of `ConstantLoad { value: 0.6 }` to ground, loads `[0]`; (b) no connector, loads `[0.6]`; `dt = 1e-3`, 1000 steps,
  each integrator.
- **c3**: motion `flap`, no region, rotation `hinge` about `(1, 2, 2)` through `(0.5, 0, 0)`, `I = 2.0`, `theta0 = 0.1`, at
  rest; `TorsionalSpring { stiffness: 50, rest: 0 }` and `Damper { damping: 1 }` to ground; `dt = 0.005`, 2600 steps
  (10.3 periods), each integrator. Closed form: `w_d = 4.99374608885954`, `T_d = 1.25821080915520`,
  `delta = 0.314552702288800`.
- **c4**: motions `rotor` (region `rotor_zone`, rotation `spin` about `(0, 0, 1)`, `I1 = 1.0`, `Omega0 = 0.5`) and
  `flywheel` (no region, rotation `spin` about `(0, 0, 1)`, `I2 = 3.0`, at rest); connector `shaft`,
  `TorsionalSpring { stiffness: 12, rest: 0 }` between `rotor.spin` and `flywheel.spin`; `w = 4`, `T = pi/2`,
  `dt = T/250`, 2505 steps; the period of `d = theta1 - theta2`; each integrator.
- **c5**: motions `rotor` (region `rotor_zone`, rotation about `(0, 0, 1)`, `I = 1`, `theta0 = 0.2`, `Omega0 = 1.0`),
  `flywheel` (no region, rotation about `(0, 0, 1)`, `I = 3`, `theta0 = -0.1`) and `slider` (region `piston_zone`,
  translation along `(1, 0, 0)`, mass 2, velocity `-0.5`); nine connectors: torsional spring 12 between rotor and flywheel,
  torsional spring 5 with rest 0.1 rotor to ground, damper 0.3 flywheel to ground, damper 0.1 between rotor and flywheel,
  constant 0.7 on the rotor, constant 0.2 between rotor and flywheel, linear spring 8 with rest 0.05 slider to ground,
  damper 0.2 slider to ground, constant 0.4 on the slider; `dt = T/250` with `T = pi/2`, 2500 steps (ten periods of the
  shaft mode at `T`), each integrator. The residual is the largest over the steps of three quantities, each divided by the
  largest kinetic plus spring energy over the steps: `|Delta KE + Delta PE - sum of the work of the dampers and constant
  loads|`, `|Delta KE - sum of the work of every connector|`, and for each spring `|W_c + Delta PE_c|`.
- **c6**: (a) motions `rotor` (`I = 1`, a torsional spring to ground) and `flywheel` with rotation `spin`, `I = 0`, no
  connector naming it; (b) `flywheel` alone with `spin`, `I = 0`.
- **X1**: c3's flap with axis `(0, 0, 1)` through the origin, against `Body` with `BodySpec::new(1.0, [1.0, 1.0, 2.0])`,
  `Rotation::AboutAxis { axis: (0, 0, 1) }`, translations locked, `torsion_stiffness = 50`, `torsion_damping = 1`,
  `theta = 0.1`: 2600 steps of 0.005 with each integrator, the largest difference of angle and of rate over the largest
  magnitude of each in the `Body` run.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | c1, a1, a3 | the largest relative change of the speed over 100000 steps, RK4 and Newmark; and the angle against `Omega0 t` at the last step (`c1_free_rotation_keeps_its_speed`) | speed `<= 1e-15` relative (to round-off); angle `<= 1e-9` relative | the acceptance (c1, "to round-off"); the tolerance table, row "Same discrete problem by two routes" (`1e-8`), tightened | speed 0; angle 3e-11 | n/a; 30 | code verification |
| C2 | c2, a2 | the largest relative error of `Omega` against `Q t/I` over the 1000 steps, (a) connector and (b) external load, each integrator (`c2_constant_torque_gives_q_t_over_i`) | `<= 1e-12` relative | the acceptance (c2) | 2e-13 | 5 | code verification |
| C3 | c3, a2 | damped period and logarithmic decrement from the history of `theta`, against `T_d` and `delta`, each integrator (`c3_torsional_spring_and_damper_frequency_and_decrement`) | RK4: `T_d` and `delta` `<= 1e-6` relative; Newmark: `T_d` `<= 2e-4`, `delta` `<= 3e-4` relative | the tolerance table, row "Agreement with a closed form" (`<= 1e-3` where exact only for the continuum), tightened | RK4 8.1e-8, 7.2e-8; Newmark 5.2e-5, 1.0e-4 | 12, 14; 3.8, 2.9 | code verification |
| C4 | c4, a2, a3 | period of `theta1 - theta2` against `2 pi/sqrt(k (I1 + I2)/(I1 I2))`, each integrator (`c4_shaft_spring_between_two_inertias`) | RK4 `<= 1e-8`; Newmark `<= 1e-4` relative | the tolerance table, row "Agreement with a closed form" (`<= 1e-3`), tightened | RK4 3.3e-9; Newmark 5.3e-5 | 3.0; 1.9 | code verification |
| C5 | c5, D3 | the energy residual of the nine-connector system over ten periods, each integrator (`c5_connector_work_balances_kinetic_and_spring_energy`) | RK4 `<= 1e-8`; Newmark `<= 1e-12` | RK4: the tolerance table, row "Agreement with a closed form" (`<= 1e-6` to `<= 1e-9` where exact for the discrete problem; the RK4 balance holds only to truncation, so the looser end tightened by a factor 100); Newmark: row "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates) | RK4 3.6e-9; Newmark 2.7e-15 | 2.8; 370 | code verification |
| C6 | c6, D1 | (a) and (b) refused; the message contains `flywheel` and `spin`; the control: the same with `I = 1e-6` builds (`c6_zero_inertia_without_connector_is_refused`) | 2 of 2 refused naming both; control builds | the acceptance (c6) | as stated | 1 | code verification |
| C7 | c7, a4 | `git diff --stat ccc33433 -- crates/rcfd-fv/src/sixdof.rs crates/rcfd-fv/tests/sixdof.rs crates/rcfd-fv/tests/sixdof_coupled.rs crates/rcfd-fv/tests/sixdof_flow_f244.rs` is empty, and the three test files pass in release, unedited | empty diff; all pass | the acceptance (c7, a4); the tolerance table, row "Bit-identity of default output" | empty; pass | 1 | unchanged default output |
| B1 | rule 3 | `cargo test -p rcfd-api --release --test baseline_hashes`, unedited | pass | rule 3; the tolerance table, row "Bit-identity of default output" | pass | 1 | unchanged default output |
| X1 | a4, D2 | the single rotation DOF with a torsional spring and a damper against `Body` with the equal fixed fields, each integrator (`x1_same_oscillator_as_body_of_f229`) | `<= 1e-10` relative (angle and rate) | the tolerance table, row "Same discrete problem by two routes" (`<= 1e-8`), tightened | RK4 0; Newmark 1e-13 | n/a; 1000 | code verification |
| U1 | D4, D5 | `map_point`: `(1, 0, 0)` about `(0, 0, 1)` through `(0, 0, 0)` at `pi/2` gives `(0, 1, 0)`; `(2, 1, 0)` about `(0, 0, 1)` through `(1, 1, 0)` at `pi` plus a translation of 0.5 along `(0, 0, 2)` gives `(0, 1, 0.5)`. `generalized_loads`: `F = (0, 1, 0)`, `M = (0, 0, 0.25)` about `(1, 0, 0)`, for a rotation about `(0, 0, 1)` through the origin, gives `1.25`; a translation along `(0, 3, 4)` gives `0.6` (`u1_map_point_and_generalized_loads`) | `<= 1e-14` absolute | the tolerance table, row "Agreement with a closed form" (`<= 1e-9` where exact for the discrete problem), tightened | 2e-16 | 50 | code verification |
| N1 | D1 | refusals, each with a message naming the object: a repeated motion name, a repeated DOF name, two rotations in one motion, a zero axis, a negative inertia, a zero inertia named by a connector (massless), a connector to an unknown motion, to an unknown DOF, with both ends the same DOF, a linear spring on a rotation, a torsional spring on a translation, a damper between a rotation and a translation, a negative stiffness, a loads vector of the wrong length (`n1_set_up_errors_are_refused_with_names`) | 14 of 14 | rule 16 (a check that cannot fail is no check) | 14 of 14 | 1 | code verification |
| DE | rule 7 | `cargo test -p rcfd-fv --release --lib`; `cargo fmt -p rcfd-fv --check`; `cargo clippy -p rcfd-fv --all-targets -- -D warnings`; `cargo test -p rcfd-cli --release --test docs_site` | pass | rule 7 | pass | 1 | unchanged default output |

The registered run, once each, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`: `cargo test -p rcfd-fv --release --test region_dof_f1062 -- --test-threads=1 --nocapture` (C1 to C6,
X1, U1, N1); `cargo test -p rcfd-fv --release --test sixdof --test sixdof_coupled --test sixdof_flow_f244` and the
`git diff` of C7; `cargo test -p rcfd-api --release --test baseline_hashes` (B1); then DE.

## Negative controls and mutations

Negative controls: C6's control (a tiny positive inertia builds), N1's fourteen refusals, and C1's speed (a check whose
estimate is exactly zero, kept so that a mutation that adds any load is seen).

Mutations, each on a `git archive` copy of the branch's tip in the scratch folder, built with `--target-dir
target/mutation`, the mutated line reached (checked by `git diff --stat` and by the test that catches it), each run once
against the registered test file:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | the damper's load `+c d'` instead of `-c d'` | C3 (decrement), C5 |
| M2 | the reaction `-L` on the second DOF of a two-DOF connector dropped | C4, C5 |
| M3 | the zero-inertia check of D1 removed | C6 |
| M4 | Newmark's velocity update with `gamma = 0.6` (`q1' = q0' + dt (0.4 a0 + 0.6 a1)`) | C3 (Newmark), C5 (Newmark) |
| M5 | the RK4 work integrated with the first stage's power only (`W += dt P1`) | C5 (RK4) |
| M6 | the constant load applied at half its value | C2 |

M2 is committed as `crates/rcfd-fv/tests/region_dof_f1062.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-fv --test region_dof_f1062 c4_`.

## Decision rule

**Done** for F-1062 if every row C1 to C7, B1, X1, U1, N1 and DE holds in its registered run with no amendment, the
defaults are bit-identical (C7, B1) and each of M1 to M6 is caught by a registered check. **Partial** otherwise, with the
missed rows held as `*_known_miss` records (rule 2).

## Not covered

- A massless DOF (zero inertia with a connector): refused here (open question 1). The MO001 rule of ADR 0941 lets a
  zero-inertia DOF connected to one with inertia pass; that needs a constraint or first-order equation and is not built.
- More than one rotation and one translation per motion, the inertia coupling of DOFs whose axes are not principal or do
  not pass through the centre of mass, and the free rotation of F-229 as a DOF set (D1 of ADR 0941: later).
- Table, limit, brake and controller connectors (F-1063, F-1064), case keys (F-1069), the fluid coupling and the mesh
  techniques (F-1065 on), the motion history file (F-1072), the MO diagnostics (F-1077). No case key, schema entry or MCP
  tool is added.

## Open questions for the maintainer

**Q1. A massless DOF.** A DOF with zero inertia and a connector (ADR 0941's MO001 lets it pass when it is connected to a
DOF with inertia) needs an algebraic or first-order equation. This changes the scope of the item, so it is not taken
(rule 6).

- (a) Refuse it in F-1062 (as registered) and add it to the acceptance of F-1063 or a follow-up item.
- (b) Build it in F-1062 by an amendment: the massless DOF eliminated by static condensation of its springs and dampers.
- Recommendation: (a). The acceptance of F-1062 does not ask for it, and the condensation needs its own checks.

## Addendum 1: results (2026-11-30)

Commits: the registration 84889830 alone; the code and tests a82d3987 (`crates/rcfd-fv/src/region_dof.rs` new, one line
`pub mod region_dof;` in `crates/rcfd-fv/src/lib.rs`, `crates/rcfd-fv/tests/region_dof_f1062.rs` new); this addendum with
the mutation patch and the roadmap proposal. No other file changed. Every registered run was made once, in release, with
`CARGO_TARGET_DIR` the scratch folder's `target` and `CARGO_BUILD_JOBS=8`; no limit was changed, no test ignored or run
again.

| Id | Measured | Limit | Met |
|---|---|---|---|
| C1 | speed: 0 change over 100000 steps (RK4, Newmark); angle 1.50e-12 (both) | `1e-15`; `1e-9` | met |
| C2 | 1.23e-14 for each of RK4 and Newmark, (a) connector and (b) external load | `1e-12` | met |
| C3 | RK4: `T_d` 8.06e-8, `delta` 7.16e-8; Newmark: `T_d` 5.17e-5, `delta` 1.04e-4 (21 sign changes, 10 maxima) | `1e-6`, `1e-6`; `2e-4`, `3e-4` | met |
| C4 | RK4 3.32e-9; Newmark 5.26e-5 (20 sign changes) | `1e-8`; `1e-4` | met |
| C5 | RK4 3.57e-9; Newmark 5.03e-15 (largest energy 1.456) | `1e-8`; `1e-12` | met |
| C6 | 2 of 2 refused ("motion 'flywheel', DOF 'spin': zero inertia and no connector: the DOF floats"); the control builds | as registered | met |
| C7 | the `git diff --stat` from ccc33433 of `sixdof.rs` and its three test files is empty; `sixdof` 7 passed (1 ignored, an existing record), `sixdof_coupled` 2 passed (1 ignored, existing), `sixdof_flow_f244` 8 passed (1 ignored, existing) | empty; pass | met |
| B1 | `baseline_hashes`: 3 passed, 1 ignored (existing) | pass | met |
| X1 | RK4: angle and rate 0 (bit for bit); Newmark: angle 1.22e-16, rate 1.20e-16 | `1e-10` | met |
| U1 | 2.22e-16 | `1e-14` | met |
| N1 | 14 of 14 refused, each naming its object | 14 of 14 | met |
| DE | `rcfd-fv --lib` 116 passed, 6 ignored (existing); `cargo fmt -p rcfd-fv --check` clean; `cargo clippy -p rcfd-fv --all-targets -- -D warnings` clean; `docs_site` below | pass | met |

Mutations, on a `git archive` copy of a82d3987 built with `--target-dir target/mutation`, each with a one-line
`git diff --stat` and run once against the registered test file:

| Id | Caught by |
|---|---|
| M1 | C3 (RK4 decrement 2.0; Newmark period and decrement), C5 (both), X1 (both) |
| M2 | C4 (RK4 1.5e-1, Newmark 6.9e-2), C5 (Newmark 1.5e-1) |
| M3 | C6 (0 of 2 refused), N1 (13 of 14) |
| M4 | C3 (Newmark period 2.2e-4, decrement 2.5e-2), C5 (Newmark 4.3e-2), X1 (Newmark) |
| M5 | C5 (RK4 1.6e-2) |
| M6 | C2 (RK4 5.0e-1, Newmark 2.5e-1), C5 (Newmark 6.4e-2) |

6 of 6 caught. M2 is committed as `crates/rcfd-fv/tests/region_dof_f1062.mutation.patch`; `git apply --check` accepts it
at the tip. The mutation copy was deleted after the runs.

Deviations: none from the registration. Not run: nothing registered was left out. The location of the module (in
`rcfd-fv`, by the acceptance, not in `rcfd-api` or `rcfd-mesh` as the brief's list of owned files says) was registered
before the code.

Size (actual): done; 0; 0; 1; 135000

Decision by the registered rule: **done**. Every row C1 to C7, B1, X1, U1, N1 and DE held in its registered run with no
amendment, the defaults are bit-identical (no existing source or test file but the one module line changed; B1 and the
F-229 tests pass) and each of M1 to M6 was caught by a registered check. Open question Q1 (a massless DOF) stays open
for the maintainer; it does not bear on the acceptance of F-1062.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 0948, 2026-11-30, done: rcfd_fv::region_dof beside Body of F-229 holds motions (a rotation about an axis through an origin, a translation along an axis, each with its inertia, with or without a region) and named linear and torsional springs, dampers and constant loads between a DOF and ground or two DOFs, integrated by RK4 and a direct Newmark solve with each connector's load and work; free spin keeps its speed exactly, constant torque within 1.2e-14 of Q t/I, damped period and decrement within 8.1e-8 and 7.2e-8 (RK4) and 5.2e-5 and 1.0e-4 (Newmark), shaft frequency within 3.3e-9 and 5.3e-5, energy balance within 3.6e-9 and 5.0e-15 over ten periods, a floating DOF refused by name; sixdof.rs untouched; 6 of 6 mutations caught.

> Follow-ups: none proposed; a massless DOF waits for the answer to Q1.

The same entries are in `docs/roadmap/proposals/0948-F-1062.json`.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1, option (a); massless DOFs move to F-1063, whose acceptance now names them.

Merged at 4c3d8622.
