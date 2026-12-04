# ADR 0953: F-1064 registration: PI and expression controller connectors, in the library

Status: **REGISTERED 2026-11-30, written before any code of F-1064 and before any run of its checks.** Before this text
nothing of F-1064 was written in the repository and none of its checks was run; the files under "What was read" were
read, and the arithmetic under "Arithmetic beforehand" was done on Python models and on one scratch probe of the existing
code in the scratch folder. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1064-controller-connectors.md` ([the brief](briefs/f1064-controller-connectors.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1064-controller-connectors`,
at the brief's commit f3c4a578. Scratch folder `E:/projects/cfd/w49i-work/f1064-controller-connectors-scratch`. Parents:
the scoping record [ADR 0941](0941-solved-region-motion-connectors-and-setup-diagnostics-scoping-record.md), key
`controller-connectors`, its decision D2 and its data model's `controller` line; and the registrations of F-1062
([ADR 0948](0948-f1062-registration-region-dofs-and-named-linear-connectors.md)) and F-1063
([ADR 0950](0950-f1063-registration-table-limit-and-brake-connectors-and-massless-dofs.md)), whose module this item
extends.

Size (agent): done; 0; 0; 0; 200000

## The item

The acceptance of F-1064, as `docs/roadmap.json` holds it (read with a script, equal to the brief's text):

> Every limit not stated here is registered in the ADR before the run. A controller connector applies a torque or force from a PI law on a measured DOF quantity (position or speed) against a setpoint, with output limits and the anti-windup rule the registration fixes, or from an expression of the measured quantities and t. Checks: an inertia with a linear damper under a step load, held at a speed setpoint by the PI law, follows the closed-form response of a first-order plant under PI control within a registered limit; the same law written as an expression gives the same history within 1e-12; with the output limit active the integrator does not wind up (registered check); an expression that names an unknown DOF is refused naming the connector; cases without a controller keep their bits.

Clauses: **a1** a controller connector applies a torque or force from a PI law on a measured DOF quantity, position or
speed, against a setpoint, with output limits and the anti-windup rule fixed here; **a2** or from an expression of the
measured quantities and `t`; **k1** an inertia with a linear damper under a step load, held at a speed setpoint by the PI
law, follows the closed-form response of a first-order plant under PI control within a registered limit; **k2** the same
law written as an expression gives the same history within 1e-12; **k3** with the output limit active the integrator does
not wind up (registered check); **k4** an expression that names an unknown DOF is refused naming the connector; **k5**
cases without a controller keep their bits.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. `crates/rcfd-fv/src/region_dof.rs` in full (1719 lines: F-1062's
types and integrators, F-1063's extra connectors, constraints, events and the extended path). ADR 0950 in full (D1 to D6,
the checks, Amendment 1 on the slip direction held over a step, Addendum 1 and the answer). ADR 0941: the decision D2, the
data model's connector lines (`controller: law = "pi", measured, setpoint, kp, ki, output_limits; or expression`) and the
item text of `controller-connectors`. `crates/rcfd-fv/tests/region_dof_f1063.rs` (the helpers and the builders of T1, L2,
B2-A1, MS1 and R2) and the committed patches `region_dof_f1062.mutation.patch` and `region_dof_f1063.mutation.patch`.
`crates/rcfd-core/src/expr.rs` (F-104's expression language: the lexer, whose names may hold dots, `Expr::parse`,
`Context::add_var`, `Expr::compile` and its "unknown name" error, `Compiled::eval`, the dimension of a result). The
[tolerance table](../process/tolerances.md). `scripts/process_report.py` lines 360 to 575. The F-1064 entry of
`docs/roadmap.json` (by a script) and the proposal `docs/roadmap/proposals/0950-F-1063.json`.

No published source is read here, and none is needed: every closed form below is derived in this record from first
principles (rule 4), and the expression language is the repository's own. No vendor document was read or used.

## Design

Everything is added to `crates/rcfd-fv/src/region_dof.rs` and is reached only through F-1063's entry point
`DofSystem::with_connectors`, as a new kind of extra connector. `DofSystem::new` and F-1062's code path are not edited. In
the extended path of F-1063 the private functions that evaluate loads gain the controller's state as an argument; for a
system without a controller every value they compute, and the order of every floating-point operation, is as before (k5,
checked by K0 below). Nothing in the solver calls the module.

**D1. Types.** `ExtraKind` gains the variant `Controller(ControlLaw)`, with

- `ControlLaw::Pi { measured: DofRef, quantity: Measure, setpoint: f64, kp: f64, ki: f64, min: Option<f64>, max:
  Option<f64> }`, `Measure::Position | Speed` (a1);
- `ControlLaw::Expression { source: String }` (a2).

The connector's load `L` acts `+L` on `a` and `-L` on `b` (ground when `b` is `None`), as every connector of F-1062 and
F-1063. `EventKind` gains `Saturated` and `Unsaturated`. `DofSystem::controller_integral(c)` returns the integral state
`z` of extra connector `c` when it is a PI controller (`None` otherwise). Adding variants to the two public enums breaks no
existing use (the tests of F-1062 and F-1063 build and compare them, and match on neither). That the controller is an
extra connector of F-1063's entry point, not a new entry point, is taken on the maintainer's standing instruction of
2026-11-11 (take the recommendation); it changes no default, golden or scope.

**D2. The PI law and its anti-windup rule** (a1, k3). The measured value `m` is the position `q_i` or the rate `q_i'` of
the measured DOF `i` (absolute, not relative to `b`), the error `e = setpoint - m`, the integral state `z` with `z(0) = 0`,
and the unclamped output `u = kp e + ki z`. The connector is in one of three modes:

- *free*: `L = u`, `z' = e`;
- *at max*: `L = max`, `z' = 0`;
- *at min*: `L = min`, `z' = 0`.

The anti-windup rule is clamping (conditional integration): the integral is frozen while the output is held at a limit.
The mode changes are events: free to at max when `u > max`, free to at min when `u < min`, at max to free when `u < max`
(with `z` frozen, `u` moves only through `e`), at min to free when `u > min`. At each change `u` equals the limit, so `L` is
continuous; only `z'` jumps. The initial mode follows `u(0)`: above `max` at max, below `min` at min, else free; an
initial saturation is recorded as a `Saturated` event at the build's time. Refused at build, naming the connector: a
measured DOF not in the system (no motion, or no such DOF), a non-finite `setpoint`, `kp` or `ki`, a non-finite limit, and
`min > max`. The gains may have either sign.

**How the output is held over a step.** The mode is held over each step and each sub-step after an event; it is never
re-evaluated inside a step, at an RK4 stage or at a Newmark iterate (the lesson of ADR 0950, Amendment 1). Within the held
mode `L` is evaluated at every RK4 stage and every Newmark iterate from that stage's `q`, `q'` and `z` (no sample and hold
of the output). In the free mode `L` is linear in the state and in the saturated modes it is constant, so nothing in the
law is discontinuous inside a (sub-)step. A mode change is found as an event by ADR 0950 D4: the crossing function is
evaluated at the end of the trial step, and the crossing located by bisection on the trial's length to `4 eps h`; the step
is made to the event, the mode changed and the event recorded, and the rest of the step made in the new mode. A crossing
and recrossing within one trial step is not seen (as for every event of ADR 0950 D4).

**Integration.** `z` is integrated with `q` and `q'` by the same integrator: RK4 carries `z` through its four stages with
the stage derivatives `z'`; Newmark (average acceleration) takes `z_1 = z_0 + (h/2)(z_0' + z_1')` within the fixed-point
iteration of ADR 0950 D6, where the controller's load is one of the extra loads iterated. The controller's work is
integrated as every extra connector's (ADR 0950 D6).

**D3. The expression law** (a2, k4). The source is parsed and compiled with `rcfd_core::expr` (F-104's language) against
these names, each a plain number in SI units: `t`, and for every DOF of the system `<motion>.<dof>.position` and
`<motion>.<dof>.speed` (the absolute position and rate). The result must be dimensionless (a plain number, the torque in
N m or the force in N). The load `L` is the value at every RK4 stage and every Newmark iterate, with that evaluation's `t`,
`q` and `q'`. Refused at build, naming the connector: a syntax error, an unknown name (the message gives the name: an
unknown motion, DOF or quantity, the clause k4), a result with a dimension, and a value that is not finite at the initial
state. A value that is not finite at an evaluation in a step refuses the `advance`, naming the connector, and the state is
left as before the call (ADR 0950's restore). Output limits are a property of the PI law; an expression limits itself with
`clamp`, `min` or `max`. That the names are plain SI numbers (not dimensioned slots) is taken on the maintainer's standing
instruction of 2026-11-11 (take the recommendation): it changes no default, golden or scope, and a later item can give
them dimensions.

**D4. What is unchanged** (k5). A system without a controller computes the same bits: the new state (`z`, the mode) is
read only for a controller, F-1062's path is not edited, and the extended path evaluates the same expressions in the same
order for every other connector. Checked by K0 (a fingerprint of histories taken from the base commit before any code), by
F-1062's and F-1063's test files and patches unedited (R1), and by `baseline_hashes` (B0).

## Closed forms (first principles)

- **First-order plant under PI control on speed (k1).** The inertia `I` with a damper `c` to ground, a constant load `Q`
  (the step load, on from `t = 0`), from rest, and the PI law on its speed `w` with setpoint `w_s`, no limits:
  `I w' = -c w + Q + kp e + ki z`, `z' = e = w_s - w`. Then `I e' = -I w' = c (w_s - e) - Q - kp e - ki z`, and
  differentiating, `I e'' + (c + kp) e' + ki e = 0`, with `e(0) = w_s` and
  `e'(0) = (c w(0) - Q - kp e(0) - ki z(0))/I = -(Q + kp w_s)/I` (from rest, `w(0) = 0`, `z(0) = 0`). With `sigma = (c + kp)/(2 I)`
  and `omega_d = sqrt(ki/I - sigma^2)` (underdamped), `e(t) = exp(-sigma t) (e(0) cos(omega_d t) + (e'(0) + sigma e(0))
  sin(omega_d t)/omega_d)` and `w = w_s - e`. In steady state `e = 0` and `z = (c w_s - Q)/ki`.
- **The same law as an expression (k2).** From `z' = w_s - w`, `z(0) = 0` and `q(0) = 0`: `z(t) = w_s t - q(t)`. So the PI
  law without limits is the expression `kp (w_s - w) + ki (w_s t - q)` of the measured position, speed and `t`. RK4 and the
  trapezoidal rule integrate `z' = w_s - q'` and `q' = w` with the same stage values, so `z_n = w_s t_n - q_n` holds for the
  discrete histories too, up to rounding.
- **Saturated start and release with clamping (k3).** The plant of k1 with the limit `max` and `kp w_s > max` starts at
  max: `I w' = -c w + Q + max`, `w = w_inf (1 - exp(-c t/I))`, `w_inf = (Q + max)/c`, and `z = 0` (frozen). The unclamped
  output `kp (w_s - w)` falls to `max` at `w_sw = w_s - max/kp`, at `t_sw = (I/c) ln(w_inf/(w_inf - w_sw))`. From there the
  law is linear: `e(t_sw) = max/kp`, `I e'(t_sw) = c w_sw - Q - max`, and `e` follows the form of k1 shifted to `t_sw`.
  Without anti-windup `z` would grow by `integral of e` over the saturated phase and the release would come later with a
  larger overshoot.
- **Mirror (k3).** Under `w -> -w`, `Q -> -Q`, `w_s -> -w_s`, `max -> -min` every equation above maps onto itself, so the
  history with the lower limit is the negative of the history with the upper one.
- **PI on position (a1).** An inertia `I` with a damper `c` to ground and a constant load `Q`, from rest, the PI law on its
  position `q` with setpoint `q_s`: `I q'' = -c q' + Q + kp e + ki z`, `z' = e = q_s - q`. Differentiating once,
  `I e''' + c e'' + kp e' + ki e = 0`. With `I = 1`, `c = 6`, `kp = 11`, `ki = 6` the characteristic polynomial is
  `s^3 + 6 s^2 + 11 s + 6 = (s + 1)(s + 2)(s + 3)`, so `e = A exp(-t) + B exp(-2 t) + C exp(-3 t)` with
  `A + B + C = e(0) = q_s`, `-A - 2 B - 3 C = e'(0) = 0` and `A + 4 B + 9 C = e''(0) = -(kp q_s + Q)/I`. For `q_s = 1`,
  `Q = -0.5`: `e''(0) = -10.5` and `A = -2.25`, `B = 7.5`, `C = -4.25`.

## Arithmetic beforehand

Python models (`proto.py` and `proto_p2.py` in the scratch folder: the same formulas as D2, RK4 and the trapezoidal rule
with the fixed point, the event bisection as ADR 0950 D4; not the Rust code) of the models below:

- P1: the largest `abs(w - closed form)/w_s` over 1500 steps of 0.01 is 8.31e-11 (RK4) and 8.41e-6 (Newmark).
- W1: one release, at `t_sw` within 1.3e-13 (RK4) and 3.3e-7 (Newmark) relative of `5 ln(4/2.6) = 2.1539145804622715`;
  `z` stays 0 to the release; the output never exceeds 0.6 after it (no second saturation); the history within 2.26e-11
  (RK4) and 9.89e-7 (Newmark) of the piecewise closed form over `w_s`. The same model with the integral not frozen (windup)
  is 0.428 from the closed form, with a peak speed 2.86 against 2.004.
- P2: the largest `abs(q - closed form)/q_s` over 1000 steps of 0.01 is 7.46e-9 (RK4) and 4.12e-5 (Newmark).
- The contraction factor of the Newmark fixed point for the controller's load is about `(kp + ki h/2)(h/2)/(I + c h/2)`,
  1.0e-2 for P1 and 3e-4 for P2: a few passes.
- K0: the probe `k0_probe.rs` (the fingerprint function of the test below, unchanged) run on a `git archive` copy of the
  base commit f3c4a578 gave the fingerprint `19f1f61871c9a17b`.

## Checks

The test file `crates/rcfd-fv/tests/region_dof_f1064.rs` (header `ADR 0953`, `F-1064`), beside F-1062's and F-1063's.
Each test prints its numbers and `met` or `MISSED` per row before its assertions. "Relative" is `abs(measured - closed
form)/abs(closed form)` unless a scale is named. Each model runs with each integrator (RK4, Newmark) unless said. The
models, fixed now (`Z = (0, 0, 1)`, rotations about `Z` through the origin, no region):

- **P1** (k1, a1): motion `wheel`, rotation `spin`, `I = 0.5`, at rest; connectors `bearing` (damper 0.1 to ground) and
  `load` (constant load -0.2, the step load); extra `governor`, PI on `wheel.spin` speed, setpoint 2, `kp = 1`, `ki = 0.8`,
  no limits; `dt = 0.01`, 1500 steps. The largest `abs(w - closed form)/2` over the steps (`sigma = 1.1`,
  `omega_d = sqrt(0.39)`, `e(0) = 2`, `e'(0) = -3.6`).
- **E1** (k2, a2): P1's model with `governor` the expression `1.0 * (2.0 - wheel.spin.speed) + 0.8 * (2.0 * t -
  wheel.spin.position)`. Against P1's run with the same integrator, step by step: the largest `abs(w_E - w_P)/2`, the
  largest `abs(q_E - q_P)` over the largest `abs(q_P)`, and the largest difference of the connector's load
  (`extra_load`) over the largest `abs(L_P)`.
- **W1** (k3, a1): P1's model with `max = 0.6`. (a) the events: `Saturated` at 0, then `Unsaturated`, no other; the
  release's time against `t_sw`; (b) `controller_integral` equal to 0 bit for bit after every step that ends before the
  release; (c) the controller's load at most `0.6 (1 + 1e-12)` after every step; (d) the largest `abs(w - piecewise
  closed form)/2` over the steps.
- **W2** (k3, a1): the mirror of W1: setpoint -2, `load` +0.2, `min = -0.6`, no `max`. The events `Saturated`,
  `Unsaturated`; the largest `abs(w_W2 + w_W1)/2` and `abs(L_W2 + L_W1)/0.6` over the steps, and the release times'
  relative difference.
- **P2** (a1): motion `arm`, rotation `swing`, `I = 1`, at rest; connectors `friction` (damper 6 to ground) and `weight`
  (constant load -0.5); extra `positioner`, PI on `arm.swing` position, setpoint 1, `kp = 11`, `ki = 6`, no limits;
  `dt = 0.01`, 1000 steps. The largest `abs(q - closed form)` over the steps (scale `q_s = 1`).
- **N3** (k4, D2, D3): refusals at build of P1's system with `governor` replaced, each message containing `'governor'`:
  (1) an expression naming an unknown DOF, `wheel.axle.speed`, the message also giving that name; (2) one naming an unknown
  motion, `hub.spin.speed`; (3) one naming an unknown quantity, `wheel.spin.torque`; (4) a syntax error, `1.0 +`; (5) a
  result with a dimension, `2 [m]`; (6) a value not finite at the initial state, `1.0 / wheel.spin.speed`; (7) a PI whose
  measured DOF is `wheel.axle`; (8) a PI with `min = 1`, `max = 0`; (9) a PI with `kp` NaN; (10) a PI with an infinite
  setpoint. 10 cases. And the controls: P1's and E1's systems build.
- **K0** (k5, D4): the fingerprint (64-bit FNV-1a over the bits of the time, every position and rate and the named
  connectors' work after every step, and every event) of five models without a controller, each with each integrator:
  F-1062's nine-connector model of ADR 0950 R2 by `new` (500 steps of 0.01); and by `with_connectors` the table spin-up
  of ADR 0950 T1 (500 of 0.01), the stop under load of L2 (400 of 0.01), the brake engaged at speed of B2-A1 (1500 of
  0.007) and the massless node of MS1 (500 of 0.01). Equal to the value the probe gave at the base commit.
- **R1** (k5): `git diff --stat f3c4a578 -- crates/rcfd-fv/tests/region_dof_f1062.rs crates/rcfd-fv/tests/region_dof_f1063.rs
  crates/rcfd-fv/tests/region_dof_f1062.mutation.patch crates/rcfd-fv/tests/region_dof_f1063.mutation.patch` is empty;
  `region_dof_f1062` and `region_dof_f1063` pass; both patches apply at the tip (`git apply --check`).

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | k1, a1 | speed PI on a damped inertia under a step load against the closed form, largest error over `w_s` (`p1_pi_speed_against_closed_form`) | RK4 `<= 3e-10`; Newmark `<= 3e-5` | the acceptance (k1, "a registered limit"); the tolerance table, row "Agreement with a closed form" (`<= 1e-3` where exact only for the continuum), tightened | RK4 8.3e-11; Newmark 8.4e-6 | 3.6; 3.6 | code verification |
| E1 | k2, a2 | the same law as an expression, step by step against P1: speed, position, load (`e1_expression_equals_pi_law`) | each `<= 1e-12` | the acceptance (k2, "within 1e-12") | 1e-14 | 100 | code verification |
| W1 | k3, a1 | output limit 0.6 with clamping: (a) events and release time; (b) integral frozen; (c) load within the limit; (d) history against the piecewise closed form (`w1_output_limit_does_not_wind_up`) | (a) two events in order, time RK4 `<= 1e-10`, Newmark `<= 3e-6` relative; (b) `z = 0` bit for bit; (c) `<= 0.6 (1 + 1e-12)`; (d) RK4 `<= 1e-10`, Newmark `<= 3e-6` | the acceptance (k3, "registered check"); the tolerance table, row "Agreement with a closed form", tightened | (a) 1.3e-13, 3.3e-7; (b) 0; (c) 0.6; (d) 2.3e-11, 9.9e-7 | 770, 9; n/a; 1; 4.4, 3.0 | code verification |
| W2 | k3, a1 | the lower limit, the mirror of W1 (`w2_lower_limit_mirrors_upper`) | events as W1; speed, load and release time `<= 1e-12` | the tolerance table, row "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates) | 0 | n/a | code verification |
| P2 | a1 | position PI on a damped inertia under a load against the closed form (`p2_pi_position_against_closed_form`) | RK4 `<= 3e-8`; Newmark `<= 1.2e-4` | the acceptance (a1); the tolerance table, row "Agreement with a closed form" (`<= 1e-3`), tightened | RK4 7.5e-9; Newmark 4.1e-5 | 4.0; 2.9 | code verification |
| N3 | k4, D2, D3 | 10 refusals at build naming `governor` (1: also the name `wheel.axle.speed`); the controls build (`n3_controller_set_up_errors_are_refused_with_names`) | 10 of 10; the controls build | the acceptance (k4); rule 16 | 10 of 10 | 1 | code verification |
| K0 | k5, D4 | fingerprint of five models without a controller against the base commit's (`k0_models_without_a_controller_keep_their_bits`) | equal | the acceptance (k5); the tolerance table, row "Bit-identity of default output" | equal | 1 | unchanged default output |
| R1 | k5 | F-1062's and F-1063's test files and patches unedited, passing and applying | empty; pass; applies | the acceptance (k5); the brief | as stated | 1 | unchanged default output |
| B0 | k5, rule 3 | `cargo test -p rcfd-api --release --test baseline_hashes`, unedited | pass | rule 3; the tolerance table, row "Bit-identity of default output" | pass | 1 | unchanged default output |
| DE | rule 7 | `cargo test -p rcfd-fv --release --lib`; `cargo fmt -p rcfd-fv --check`; `cargo clippy -p rcfd-fv --all-targets -- -D warnings`; `cargo test -p rcfd-cli --release --test docs_site` | pass | rule 7 | pass | 1 | unchanged default output |

The registered run, once each, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`: `cargo test -p rcfd-fv --release --test region_dof_f1064 -- --test-threads=1 --nocapture` (P1, E1,
W1, W2, P2, N3, K0); `cargo test -p rcfd-fv --release --test region_dof_f1062` and `--test region_dof_f1063`, the
`git diff` and the two `git apply --check` of R1; `cargo test -p rcfd-api --release --test baseline_hashes` (B0); then
DE. No golden, hash table, case key, schema entry or MCP tool is touched; `baseline_hashes` is run because the brief's goal
names it.

## Negative controls and mutations

Negative controls: N3's ten refusals and its controls; W1 (b), whose estimate is exactly zero, kept so that any growth of
the integral while saturated is seen; the windup model of "Arithmetic beforehand" (0.428 from the closed form), which is
what M2 makes of W1.

Mutations, each on a `git archive` copy of the tip of the code commit in the scratch folder, built with `--target-dir
target/mutation`, the mutated line reached (checked by `git diff --stat` and by the test that catches it), each run once
against the registered test file:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | the integral term dropped from the PI output (`ki z` multiplied by 0) | P1, P2, E1, W1 |
| M2 | no anti-windup: `z' = e` also while saturated | W1 (b), (d) |
| M3 | the saturated output not clamped (`L = u` at a limit) | W1 (c), (d) |
| M4 | the expression's position and speed slots swapped | E1 |
| M5 | the expression evaluated at the step's start time at every RK4 stage | E1 |
| M6 | the mode change not an event candidate (no release) | W1 (a), (d) |
| M7 | a PI's measured DOF that is not found taken as DOF 0 | N3 |

M1 is committed as `crates/rcfd-fv/tests/region_dof_f1064.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-fv --test region_dof_f1064 p1_`.

## Decision rule

**Done** for F-1064 if every row P1, E1, W1, W2, P2, N3, K0, R1, B0 and DE holds in its registered run with no amendment,
the defaults are bit-identical (K0, R1, B0) and each of the mutations M1 to M7 is caught by a registered check. **Partial**
otherwise, with the missed rows held as `*_known_miss` records (rule 2).

## Not covered

- A derivative term (PID), a sampled-data (discrete-time) controller, a controller that measures a relative quantity or
  several DOFs (an expression may combine any of them), units in expressions (D3), output limits on an expression law.
- The kinks and jumps of an expression (`if`, `step`, `sign`, `min`, `max`, `clamp`) are not located inside a step, as the
  kinks of a table in ADR 0950. A mode change of a PI law that crosses and recrosses within one trial step is not seen.
- A controller whose end is a massless DOF is refused, as every extra connector (ADR 0950 D5); a massless measured DOF is
  allowed and not checked. A controller's work balance (the accessor exists, no check is registered). The Newmark fixed
  point of ADR 0950 D6 may not converge for gains large against `I/h`; such a step is refused by ADR 0950's message.
- Case keys (F-1069), the MO diagnostics as such (F-1077), the fluid coupling (F-1065 on). No case key, schema entry or MCP
  tool is added.

## Open questions for the maintainer

None. The two choices of this design (the controller as an extra connector of F-1063's entry point, D1; plain SI numbers
in expressions, D3) are taken on the maintainer's standing instruction of 2026-11-11 and change no default, golden or
scope.

## Addendum 1: results (2026-11-30)

Commits: the registration 26595797 alone; the code and tests b1e5bb15 (`crates/rcfd-fv/src/region_dof.rs`: the module
comment and imports, `ExtraKind::Controller`, `Measure`, `ControlLaw`, two `EventKind` variants, the fields `measured`,
`compiled`, `mode` and `z`, the build of a controller in `with_connectors`, `controller_integral` and three private helpers,
the controller arms of `xfree`, `crossed`, `first_event` and `apply`, and the argument `z` of `eval` with the integral state
carried through `trial_rk4` and `trial_newmark`; F-1062's `impl` block is not edited; `crates/rcfd-fv/tests/region_dof_f1064.rs`
new); this addendum with the mutation patch and the roadmap proposal. Every registered run was made once, in release, with
`CARGO_TARGET_DIR` the scratch folder's `target` and `CARGO_BUILD_JOBS=8`; no limit was changed, no test ignored, and no
amendment was needed.

Registered run (code b1e5bb15), `region_dof_f1064`: 7 passed.

| Id | Measured | Limit | Met |
|---|---|---|---|
| P1 | RK4 8.314e-11; Newmark 8.412e-6 | `3e-10`; `3e-5` | met |
| E1 | speed RK4 2.89e-14, Newmark 2.82e-14; position 1.83e-14, 1.65e-14; load 8.27e-15, 8.89e-15 | `1e-12` each | met |
| W1 | (a) `Saturated` at 0, `Unsaturated` at 2.153914580462557 (RK4, 1.33e-13) and 2.153913863595327 (Newmark, 3.33e-7), no other; (b) `z` 0 bit for bit over the 215 steps before the release, each integrator; (c) largest load 0.59999999999999998; (d) RK4 2.261e-11, Newmark 9.891e-7 | (a) `1e-10`, `3e-6`; (b) bits; (c) `0.6 (1 + 1e-12)`; (d) `1e-10`, `3e-6` | met |
| W2 | events `Saturated`, `Unsaturated`; release time, speed and load differences 0, each integrator | `1e-12` | met |
| P2 | RK4 7.460e-9; Newmark 4.121e-5 | `3e-8`; `1.2e-4` | met |
| N3 | 10 of 10 refused naming `'governor'` (1 to 3 also name `wheel.axle.speed`, `hub.spin.speed`, `wheel.spin.torque`); the controls build | 10 of 10 | met |
| K0 | fingerprint 19f1f61871c9a17b, equal to the base commit's | equal | met |
| R1 | the `git diff --stat` from f3c4a578 of F-1062's and F-1063's test files and patches is empty; `region_dof_f1062` 9 passed, `region_dof_f1063` 10 passed, 1 ignored (its existing known miss); both patches apply at the tip (`git apply --check`) | as registered | met |
| B0 | `baseline_hashes`: 3 passed, 1 ignored (existing) | pass | met |
| DE | `rcfd-fv --lib` 116 passed, 6 ignored (existing); `python scripts/fmt_check.py rcfd-fv` clean (the batch form of `cargo fmt -p rcfd-fv --check`); `cargo clippy -p rcfd-fv --all-targets -- -D warnings` clean; `docs_site` in the report | pass | met |

Mutations, on a `git archive` copy of b1e5bb15 built with `--target-dir target/mutation`, each a one-line change
(`git diff --stat`: 1 file changed, 1 insertion, 1 deletion), run once against the test file:

| Id | Caught by |
|---|---|
| M1 | P1 (2.77e-1), P2, E1 (2.77e-1), W1 |
| M2 | W1 (a) release 1.88 relative, (b) the integral not frozen, (d) 4.28e-1 |
| M3 | W1 (c), (d) 3.83e-1; W2 |
| M4 | E1 (2.36e-1) |
| M5 | E1 RK4 (2.56e-3; Newmark has no stages and is unaffected) |
| M6 | W1 (a), (d) 9.00e-1; W2 |
| M7 | N3 (9 of 10) |

7 of 7 caught. M1 is committed as `crates/rcfd-fv/tests/region_dof_f1064.mutation.patch`; F-1062's and F-1063's
patches still apply. The mutation copy and the base copy of the K0 probe were deleted after the runs.

Deviations: the fingerprint functions of the test file were laid out by rustfmt after the probe ran; their tokens are
those of the probe (checked with whitespace and commas removed), and K0 gave the probe's value. Not run: nothing registered
was left out.

Size (actual): done; 0; 0; 0; 190000

Decision by the registered rule: **done**. Every row P1, E1, W1, W2, P2, N3, K0, R1, B0 and DE held in its registered
run with no amendment, the defaults are bit-identical (K0, R1, B0) and 7 of 7 mutations were caught by registered checks.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 0953, 2026-11-30, done: rcfd_fv::region_dof gains, through DofSystem::with_connectors, controller connectors: a PI law on a measured position or speed with output limits and clamping anti-windup (mode changes located as events), and an expression of t and every DOF's position and speed (rcfd_core::expr); the speed PI on a damped inertia under a step load is within 8.3e-11 (RK4) and 8.4e-6 (Newmark) of its closed form, the expression form within 2.9e-14 of the PI history, the saturated integral stays 0 bit for bit and the release lands within 1.3e-13 of its closed-form time; models without a controller keep their bits; 7 of 7 mutations caught.

> Follow-ups: none proposed.

The same entries are in `docs/roadmap/proposals/0953-F-1064.json`.

## Answers of the maintainer (2026-11-30), written by the lead

No open questions of scope; the two design choices taken on the standing instruction are accepted. F-1064 recorded done.

Merged at a799279b.
