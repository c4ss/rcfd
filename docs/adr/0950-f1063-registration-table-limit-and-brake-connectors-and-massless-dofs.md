# ADR 0950: F-1063 registration: table, limit and brake connectors and massless DOFs, in the library

Status: **REGISTERED 2026-11-30, written before any code of F-1063 and before any run of its checks.** Before this text
nothing of F-1063 was written in the repository and none of its checks was run; the files under "What was read" were
read, and the arithmetic under "Arithmetic beforehand" was done on a Python model in the scratch folder. Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1063-table-limit-brake-connectors.md` ([the brief](briefs/f1063-table-limit-brake-connectors.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1063-table-limit-brake-connectors`, at the brief's commit 1bfbc820. Scratch folder
`E:/projects/cfd/w49i-work/f1063-table-limit-brake-connectors-scratch`. Parents: the scoping record
[ADR 0941](0941-solved-region-motion-connectors-and-setup-diagnostics-scoping-record.md), key
`table-limit-and-brake-connectors`, its decisions D2 and D4, its catalogue rows MO001 and MO007 and its closed forms D10;
and [ADR 0948](0948-f1062-registration-region-dofs-and-named-linear-connectors.md) (F-1062), whose module this item
extends and whose question 1 (a) moved massless DOFs here.

Size (agent): done; 0; 0; 1; 170000

## The item

The acceptance of F-1063, as `docs/roadmap.json` holds it (read with a script, equal to the brief's text):

> Every limit not stated here is registered in the ADR before the run. Connector types table (a torque or force given by points against speed, position or time, piecewise linear, with extrapolation refuse or hold), limit (an end stop at a position or a speed with action stop or end_run, the event recorded) and brake (a friction torque with stick and slip, engaged at a speed or a time). Checks: a table torque a - b Omega on an inertia I spins up as Omega = a/b (1 - exp(-b t/I)) (the linear model of a cup rotor, Pedersen and Dahlberg 2024 Eq. 52 form, ADR 0941 D10) within a registered limit; a position stop holds the DOF at the stop with the registered restitution and records the time; a brake holds a DOF whose load is below its torque (speed zero to round-off) and lets it slip with the friction torque above it, against the closed form of a constant load and a Coulomb friction; a table whose argument leaves its range stops the step with refuse naming the connector and holds the end value with hold; a non-monotone argument column or fewer than two points is refused naming the connector; the connectors of region-dof-model-and-linear-connectors keep their results. (Lead, 2026-11-30, ADR 0948 Q1 (a): also a DOF with zero inertia that a connector names, solved by static condensation, checked against its closed form; MO001's floating check then lets it pass.)

Clauses: **a1** a table connector (a torque or force by points against speed, position or time, piecewise linear,
extrapolation refuse or hold); **a2** a limit connector (an end stop at a position or a speed, action stop or end_run, the
event recorded); **a3** a brake connector (a friction torque with stick and slip, engaged at a speed or a time); **k1** the
table spin-up `Omega = a/b (1 - exp(-b t/I))` within a registered limit; **k2** a position stop holds the DOF at the stop
with the registered restitution and records the time; **k3** a brake sticks under a load below its torque (speed zero to
round-off) and slips with the friction torque above it, against the closed form of a constant load and Coulomb friction;
**k4** a table outside its range stops the step with refuse, naming the connector, and holds the end value with hold;
**k5** a non-monotone argument column or fewer than two points is refused, naming the connector; **k6** the connectors of
F-1062 keep their results; **k7** a DOF with zero inertia that a connector names is solved by static condensation, checked
against its closed form, and passes MO001's floating check.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. ADR 0948 in full (the design D1 to D5, the checks, the addendum
and the answer to its question 1). `crates/rcfd-fv/src/region_dof.rs` in full (638 lines) and
`crates/rcfd-fv/tests/region_dof_f1062.rs` (the helpers, C1 and N1 in full) with its committed patch
`crates/rcfd-fv/tests/region_dof_f1062.mutation.patch`. ADR 0941: the decisions D1 to D10, the data model's connector lines
(the `table`, `limit`, `brake` keys), the catalogue rows MO001, MO007 and MO104, the item text of
`table-limit-and-brake-connectors` and its row of "Sources read (2026-11-30)". The [tolerance table](../process/tolerances.md).
`scripts/process_report.py` lines 487 to 575. The F-1063 entry of `docs/roadmap.json` (by a script) and the proposal
`docs/roadmap/proposals/0948-F-1062.json`.

No published source is read here, and none is needed: every closed form below is derived in this record from first
principles (rule 4). The table-torque spin-up is the form ADR 0941 D10 derives and records against Pedersen and Dahlberg
(2024), Eq. 50 to 52, which that record read; this record re-derives it and takes no value from the paper. No vendor
document was read or used.

## Design

Everything is added to `crates/rcfd-fv/src/region_dof.rs` (F-1062's module) and is reached only through a new entry
point. `DofSystem::new` and every type and function of F-1062 keep their behaviour: `ConnectorKind` stays `Copy` and
`ConnectorSpec` keeps its four fields (F-1062's tests build them by value and by literal), `new` still refuses a massless
DOF with F-1062's message (F-1062's N1 expects that refusal), and a system built without the new connectors and without a
massless DOF takes F-1062's code path, byte for byte. Nothing in the solver calls the module.

**D1. Entry point.** `DofSystem::with_connectors(motions, connectors, extras: Vec<ExtraConnectorSpec>, allow_massless:
bool) -> Result<DofSystem, String>`. With no extra connector and `allow_massless == false` it is `new`. Otherwise it builds
the same system and adds the extra connectors and the massless DOFs; such a system is advanced by the path of D6. That the
new connectors and massless DOFs come through a separate entry point, so that F-1062's types and its refusal stay as they
are, is taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation); it changes no default,
golden or scope.

**D2. Extra connectors.** `ExtraConnectorSpec { name, kind: ExtraKind, a: DofRef, b: Option<DofRef> }`, with `d = q_a -
q_b` and `d' = q_a' - q_b'` as in F-1062 (`q_b = 0` for ground), the load `L` acting `+L` on `a` and `-L` on `b`. Names
are unique over the linear and the extra connectors together. Both ends of one kind (rotation or translation); neither end
a massless DOF (D5). The kinds:

- **Table** `{ against: Argument::Speed | Position | Time, points: Vec<[f64; 2]>, extrapolation: Extrapolation::Refuse |
  Hold }` (a1). The argument is `d'`, `d` or `t`. The load is the piecewise linear interpolant of the points,
  `y_j + (x - x_j) (y_(j+1) - y_j)/(x_(j+1) - x_j)` on `[x_j, x_(j+1)]`. Refused at build, naming the connector (k5,
  MO007): fewer than two points, a non-finite value, an argument column that is not strictly increasing ("non-monotone");
  and with `Refuse`, an initial argument outside `[x_0, x_N]`. In a step, with `Refuse`, an argument outside the range at
  any evaluation of the step (any RK4 stage, any Newmark iterate) refuses the whole `advance` with a message naming the
  connector, the argument and the range, and the system is left exactly as it was before the call (k4). With `Hold` the
  load is `y_0` below and `y_N` above the range.
- **Limit** `{ on: LimitOn::Position | Speed, min: Option<f64>, max: Option<f64>, action: LimitAction::Stop { restitution }
  | EndRun }` (a2). The limited quantity `g` is `d` (position) or `d'` (speed). Refused at build: neither bound, a bound not
  finite, `min > max`, a restitution outside `[0, 1]`, a non-zero restitution on a speed limit, or an initial `g` outside
  `[min, max]`. In a step, the crossing of a bound is an event (D4). Its action:
  - Position, `Stop`: the DOF arrives at the bound and its relative rate is reversed with the restitution `e`: the impulse
    `J = -(1 + e) d'_- / (1/m_a + 1/m_b)` (`1/m_b = 0` for ground) changes `q_a'` by `J/m_a` and `q_b'` by `-J/m_b`, so
    `d'_+ = -e d'_-` and the momentum of the pair is kept. If after it the free relative acceleration (D3) points into the
    stop and `abs(d'_+) <= abs(free relative acceleration) dt` (the DOF would come back within one step; with `e = 0`
    always), the DOF rests on the stop: `d'` is set to zero by the same kind of impulse and the stop is a contact (D3).
  - Speed, `Stop`: the relative rate is set to the bound (a correcting impulse of the order of the event's location error)
    and held there as a contact (D3) while the other loads drive it beyond (a governor).
  - `EndRun`: the advance ends at the event's time with `Ok`; `run_ended()` returns the event and every later `advance` is
    refused naming the connector.
  Each event is recorded (D4).
- **Brake** `{ torque: f64, engage: Engage::AtSpeed(w) | AtTime(t) }` (a3), a friction torque (or force) `T >= 0`, finite.
  It is idle until engaged: at time `t_e` (an event at `t_e`; engaged at build if `t_e <= 0`), or when `abs(d')` first
  reaches `w >= 0` (an event; at build if `abs(d'_0) >= w`). Once engaged it stays engaged. Engaged, it slips with
  `L = -T sign(d')` while `d' != 0`; when `d'` reaches zero (an event, the "stick" event) `d'` is set to zero by a
  correcting impulse and the brake sticks: it is a two-sided constraint (D3) whose load is bounded by `T`. It slips again
  when the load needed to hold exceeds `T`, in the direction of the free relative acceleration, with
  `L = -T sign(that acceleration)` until `d'` leaves zero.

**D3. Constraints (contacts and stuck brakes).** A contact or stuck brake `k` keeps its relative acceleration zero. At an
evaluation with state `(t, q, q')`, the free accelerations `a_f` are those of every connector and the external loads
without the constraints; the constraint loads `lambda_k` solve `sum_l A_kl lambda_l = -r_k`, with `r_k = sum_i e_ki
a_f,i` and `A_kl = sum_i e_ki e_li / m_i` (the relative acceleration of `k` under a unit load of `l`). Each `lambda_k` is
then clamped to its bound: a contact on a `max` bound to `lambda <= 0`, on a `min` bound to `lambda >= 0`; a stuck brake to
`abs(lambda) <= T`. At the start of each step (and of each sub-step after an event) the set of constraints is revised: a
constraint whose unclamped `lambda` violates its bound is released (a contact ends; a brake starts to slip in the
direction of `-lambda`), the one with the largest violation first, then solved again, until none violates. Within a step
the set is held; a load that comes to exceed a bound inside a step is clamped there and the release is seen at the next
step's start.

**D4. Events.** After a trial step from `(t_0, q_0, q_0')` of length `h`, each event function is evaluated at both ends:
for a limit bound `g - max` or `min - g` (an event when it is `<= 0` at the start, the bound not a contact, and `> 0` at
the end), for a brake's speed engagement `abs(d') - w` (from `< 0` to `>= 0`), for a slipping brake `s d'` with `s` the
slip direction (an event when it is `< 0` at the end), and for a time engagement `t_e` in `(t_0, t_0 + h]`. The time of
each crossing is found by bisection on the length of the trial step from the same start, `[0, h]`, until the bracket is no
longer than `4 eps h` (`eps` the machine epsilon), the time engagement exactly at `t_e - t_0`. The earliest event is taken:
the step is made with its length (the upper end of the bracket), the state set onto the bound (a position bound: `q_a =
bound + q_b`), the action applied, the event recorded as `DofEvent { connector, time, kind, rate_before, rate_after }`
(`kind` one of `Stop`, `SpeedHeld`, `EndRun`, `BrakeEngaged`, `BrakeStick`), and the rest of the step made in the same way.
More than 1000 events in one `advance` refuse it. `events()` returns the list, `run_ended()` the end-run event if any.

**D5. Massless DOFs** (k7). With `allow_massless`, a DOF of zero inertia that a connector names is massless. Its
connectors may be linear or torsional springs and constant loads only: a damper or an extra connector on it is refused
naming the connector and the DOF (a damper makes its equation first-order, not static; open question 1). With `M` the
massless DOFs and `O` the others, the massless equations `0 = P_M + E_M - K_MM q_M - K_MO q_O` (the linear connectors' rest
terms and constant loads `P`, the stiffness `K` assembled as in ADR 0948 D2) are solved for `q_M` at every evaluation:
`q_M = K_MM^-1 (P_M + E_M - K_MO q_O)` (static condensation: the massless DOFs follow the others with no inertia), and its
rate `q_M' = -K_MM^-1 K_MO q_O'` and acceleration `-K_MM^-1 K_MO q_O''` (the external load is held over the step). If
`K_MM` is singular (a massless DOF, or a group of them, with no spring path to ground or to a DOF with inertia) the build is
refused: "motion '<m>', DOF '<d>': zero inertia and no spring to ground or to a DOF with inertia: the DOF floats" (MO001 of
ADR 0941, now letting a massless DOF that is held pass). A zero-inertia DOF that no connector names is refused with F-1062's
message. The given initial position of a massless DOF is replaced by the condensed one at build.

**D6. Integration of the new path.** The integrators are F-229's `Integrator`, as in F-1062.

- RK4: the stages of ADR 0948 D2 on the DOFs with inertia, each stage's state completed by D5 and its accelerations from
  every linear connector, every extra connector and the constraints of D3; the work of each connector is the integral of
  its power by the same stages (ADR 0948 D3).
- Newmark (average acceleration): ADR 0948 D2's direct solve with the extra and constraint loads of the new state on its
  right-hand side, found by fixed-point iteration: start from those of the start of the step; solve; evaluate them at the
  new state; repeat until the largest change is `<= 1e-14 (1 + largest load)`, at most 100 times (else the step is refused
  naming the integrator). With massless DOFs the solve keeps their rows (their inertia is zero, their stiffness rows make
  the matrix regular) and their state is completed by D5 after it.

`extra_index(name)`, `extra_load(c)` (the load at the current state, a constraint's clamped `lambda` included) and
`extra_work(c)` mirror F-1062's accessors.

## Closed forms (first principles)

- **Table spin-up (k1).** `I Omega' = a - b Omega`, `Omega(0) = 0`, `b > 0`: with `u = a - b Omega`, `u' = -(b/I) u`, so
  `u = a exp(-b t/I)` and `Omega = (a/b) (1 - exp(-b t/I))`, rising to `a/b` with time constant `I/b` (ADR 0941 D10 with
  `c = 0`). A table whose points all lie on the line `y = a - b x` gives this torque exactly at every speed in its range.
- **Uniform motion into a stop (k2).** No load: `q = q_0 + v_0 t` reaches the bound `s` at `t* = (s - q_0)/v_0`; after the
  impact `q' = -e v_0` and `q = s - e v_0 (t - t*)`.
- **Constant load into a stop with `e = 0` (k2).** `I theta'' = Q` from rest: `theta = Q t^2/(2 I)` reaches `s` at
  `t* = sqrt(2 I s/Q)`; then the stop holds `theta = s`, `theta' = 0` with the reaction `-Q`.
- **Constant load and Coulomb friction (k3).** `I Omega' = Q + L_f`, `abs(L_f) <= T`, from rest. If `abs(Q) <= T` the
  brake holds: `L_f = -Q`, `Omega = 0`. If `Q > T` it slips: `L_f = -T`, `Omega = (Q - T) (t - t_e)/I` from the engagement
  `t_e` (before it `Omega = Q t/I`). Engaged at speed `w` under `Q < T` from rest: `Omega = Q t/I` up to `t_e = I w/Q`, then
  `Omega = w - (T - Q)(t - t_e)/I` down to zero at `t_s = t_e + I w/(T - Q)`, then held at zero (`Q < T`).
- **Speed limit (a2).** Under `Q` from rest, `Omega = Q t/I` reaches `w_max` at `t = I w_max/Q`; held there by the load
  `-Q` with `Stop`, the run ended there with `EndRun`.
- **Time table with hold (k4).** Points `(0, 1)` and `(1, 2)`: `I Omega' = 1 + t` on `[0, 1]`, `= 2` after (hold):
  `Omega = (t + t^2/2)/I` up to 1, then `(1.5 + 2 (t - 1))/I`. Both integrators integrate a load linear in time over a step
  exactly in the rate, so with step ends on `t = 1` only rounding separates them from it.
- **Speed table with refuse (k4).** The spin-up of k1 with points `(0, 0.4)`, `(2, 0.2)` (`a = 0.4`, `b = 0.1`) reaches
  the end of the range, `Omega = 2`, at `t_c = (I/b) ln(a/(a - 2 b)) = 5 ln 2` for `I = 0.5`.
- **Two springs in series through a massless DOF (k7).** Rotor `I` at `theta`, spring `k1` from the rotor to the massless
  node at `phi`, spring `k2` from the node to ground, constant load `P` on the node. The node's equation
  `0 = -k1 (phi - theta) - k2 phi + P` gives `phi = (k1 theta + P)/(k1 + k2)`, and the rotor's `I theta'' = -k1 (theta -
  phi) = -(k1 k2/(k1 + k2)) theta + k1 P/(k1 + k2)`: an oscillator of stiffness `k_s = k1 k2/(k1 + k2)` about
  `theta* = P/k2`, at `w = sqrt(k_s/I)`.

## Arithmetic beforehand

A Python model (`proto.py` in the scratch folder, the same formulas as D6, not the Rust code) of the k1 model below: the
largest error of `Omega` over the run divided by `a/b` is 4.9e-14 for RK4 and 1.23e-7 for Newmark. The Newmark value
agrees with the trapezoidal rule's growth error: with `z = b dt/I = 0.002` the exponent errs by `z^2/12` per unit of
`b t/I`, largest in `Omega` at `b t/I = 1`, `(a/b) exp(-1) z^2/12 = 1.23e-7 (a/b)`. For k7 the condensed oscillator has
`w dt = 2 pi/250`, as F-1062's C4, whose measured errors (RK4 3.32e-9, Newmark 5.26e-5, ADR 0948 addendum 1) are the
estimates; the Newmark period elongation `(w dt)^2/12 = 5.26e-5` agrees. `t*` of the k2 model with a load is
`sqrt(10/3) = 1.8257418583505538`. Every other model has a constant acceleration between events, which both integrators
integrate exactly; their estimates are rounding and the event location (`4 eps h`).

## Checks

The test file `crates/rcfd-fv/tests/region_dof_f1063.rs` (header `ADR 0950`, `F-1063`), beside F-1062's. Each test prints
its numbers and `met` or `MISSED` per row before its assertions. "Relative" is `abs(measured - closed form)/abs(closed
form)` unless a scale is named. Each model runs with each integrator (RK4, Newmark) unless said. The models, fixed now
(`Z = (0, 0, 1)`, rotations about `Z` through the origin, no region unless named):

- **T1** (k1, a1): motion `cup`, region `cup_zone`, rotation `spin`, `I = 0.5`, at rest; extra `generator`, table against
  speed, points `(-0.5, 0.45)`, `(1, 0.3)`, `(2, 0.2)`, `(3, 0.1)`, `(5, -0.1)` (the line `0.4 - 0.1 x`), `Refuse`;
  `dt = 0.01`, 2500 steps (five time constants). The largest `abs(Omega - 4 (1 - exp(-0.2 t)))/4` over the steps.
- **T2** (k4, a1): motion `wheel`, rotation `spin`, `I = 2`, at rest. (a) extra `drive`, table against time, points
  `(0, 1)`, `(1, 2)`, `Hold`; `dt = 0.125`, 16 steps; the largest relative error of `Omega` against the time-table closed
  form. (b) the same with `Refuse`: 8 steps succeed, the 9th is refused with a message that contains `'drive'`, and after
  it `time()`, `position(0)` and `rate(0)` equal their values before the call bit for bit. (c) T1's cup with the points
  `(0, 0.4)`, `(2, 0.2)`, `Refuse`, `dt = 0.01`: advanced until a step is refused; the message contains `'generator'`, the
  state is unchanged as in (b), and the refused step's start `t_0` satisfies `t_0 - 1e-9 < t_c <= t_0 + dt + 1e-9`,
  `t_c = 5 ln 2`.
- **L1** (k2, a2): motion `slider`, translation `x` along `(1, 0, 0)`, mass 2, `q_0 = 0`, `v_0 = 0.8`; extra `end`, limit
  on position, `max = 0.3`, `Stop { restitution: 0.5 }`; `dt = 0.01`, 100 steps. One event `Stop` of `end`; its time
  against `t* = 0.375`, its `rate_after` against `-0.4`, and `q` at the end against `0.05` (scale 0.3).
- **L2** (k2, a2): motion `flap`, rotation `hinge`, `I = 2`, at rest; connector `push`, `ConstantLoad { value: 0.6 }` to
  ground; extra `stop`, limit on position, `max = 0.5`, `Stop { restitution: 0 }`; `dt = 0.01`, 400 steps. One event `Stop`;
  its time against `t* = sqrt(10/3)`; after it at every step `abs(theta - 0.5)` and `abs(Omega)`; the stop's load at the end
  against `-0.6`.
- **S1** (a2): motion `rotor`, rotation `spin`, `I = 2`, at rest; `ConstantLoad 0.6` (`push`); extra `governor`, limit on
  speed, `max = 0.9`; `dt = 0.007`, 1000 steps. (a) `Stop { restitution: 0 }`: one event `SpeedHeld` at `t = 3`, and the
  largest `abs(Omega - min(0.3 t, 0.9))/0.9` over the steps. (b) `EndRun`: one event `EndRun` at `t = 3`; `time()` equals
  the event's time after the `advance` that met it; the next `advance` is refused with a message that contains
  `'governor'`.
- **B1** (k3, a3): motion `drum`, rotation `spin`, `I = 2`, at rest; `ConstantLoad` `load` of value `Q`; extra `brake`,
  `torque = 1.0`, `dt = 0.01`, 1000 steps. (a) `Q = 0.6`, `AtTime(0)`: the largest `abs(Omega)` over the steps, and the
  brake's load at the end against `-0.6`. (b) `Q = 1.5`, `AtTime(0.5)`: one event `BrakeEngaged` at 0.5; the largest
  relative error of `Omega` against `0.75 t` (up to 0.5) and `0.375 + 0.25 (t - 0.5)` (after), and the brake's load at the
  end against `-1.0`.
- **B2** (k3, a3): B1's drum with `Q = 0.6`, the brake `torque = 1.0`, `AtSpeed(0.9)`, `dt = 0.007`, 1500 steps. Events
  `BrakeEngaged` at `t_e = 3` and `BrakeStick` at `t_s = 7.5`, in that order and no other; the largest
  `abs(Omega - closed form)/0.9` over the steps; after `t_s` the largest `abs(Omega)`.
- **MS1** (k7): motions `rotor` (rotation `spin`, `I = 2`, `theta_0 = 0.1`) and `node` (rotation `spin`, `I = 0`); connectors
  `shaft` (torsional spring 30, `rotor.spin` to `node.spin`), `mount` (torsional spring 20, `node.spin` to ground),
  `preload` (`ConstantLoad 0.5` on `node.spin`); built with `allow_massless = true`. `k_s = 12`, `w = sqrt(6)`,
  `T = 2 pi/sqrt(6)`, `theta* = 0.025`; `dt = T/250`, 2505 steps. The period of `theta - 0.025` (F-1062's sign-change
  measure, ADR 0948 "Checks") against `T`; and the largest `abs(phi - (30 theta + 0.5)/50)` over the steps.
- **R1** (k6): F-1062's test file and patch, unedited, against the tip of this work.
- **R2** (k6, D1, D6): F-1062's C5 model (nine connectors, ADR 0948 "Checks") through three routes: `new`;
  `with_connectors(.., vec![], false)`; and `with_connectors` with one extra connector `zero`, a table against time on
  `rotor.spin`, points `(0, 0)`, `(100, 0)`, `Hold`, which takes the path of D6. 2500 steps of `T/250` each; the largest
  difference of every position and rate from the `new` route over the steps, over the largest magnitude of each.
- **N2** (k5, D2, D5): refusals at build, each with a message that names the connector (or, for MO001, the motion and the
  DOF): a table with one point; a table whose argument column repeats a value; one whose column decreases; a table with a
  NaN; a speed table with `Refuse` whose range does not hold the initial speed; a limit with `min > max`; a limit with
  neither bound; a restitution of 1.5; a speed limit with restitution 0.5; a position limit whose bound the initial
  position is beyond; a brake with a negative torque; a brake with a negative engagement speed; a brake on a massless DOF;
  a damper on a massless DOF; a massless DOF held by a constant load only (floats: names `node` and `spin`); an extra
  connector whose name a linear connector has. 16 cases. And the control: MS1's system builds.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | k1, a1 | table spin-up against `(a/b)(1 - exp(-b t/I))`, the largest error over `a/b` (`t1_table_torque_spin_up`) | RK4 `<= 1e-12`; Newmark `<= 3e-7` | the acceptance (k1, "a registered limit"); the tolerance table, row "Agreement with a closed form" (`<= 1e-3` where exact only for the continuum), tightened | RK4 4.9e-14; Newmark 1.23e-7 | 20; 2.4 | code verification |
| T2 | k4, a1 | (a) time table with hold, relative error of `Omega`; (b) refused at the 9th step naming `drive`, state unchanged bit for bit; (c) speed table refused naming `generator` in the step holding `t_c`, state unchanged (`t2_table_out_of_range_refuse_and_hold`) | (a) `<= 1e-12`; (b), (c) as stated | (a) the tolerance table, row "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates); (b), (c) the acceptance (k4) | (a) 1e-15; (b), (c) as stated | (a) 1000; 1 | code verification |
| L1 | k2, a2 | uniform motion into a stop with restitution 0.5: event time, rate after, final position (`l1_position_stop_with_restitution`) | each `<= 1e-12` relative; one event | the acceptance (k2, "the registered restitution", "records the time"); the tolerance table, row "Agreement with a closed form" (`<= 1e-9` where exact for the discrete problem), tightened | 1e-14 | 100 | code verification |
| L2 | k2, a2 | constant load into a stop with restitution 0: event time; position and rate held; the stop's load (`l2_position_stop_holds_under_load`) | time and load `<= 1e-12` relative; `abs(theta - 0.5)` and `abs(Omega)` `<= 1e-12` | as L1 | 1e-15 | 1000 | code verification |
| S1 | a2 | speed limit: (a) `Stop` holds `0.9` from `t = 3`; (b) `EndRun` ends the run at 3 and refuses the next step naming `governor` (`s1_speed_limit_stop_and_end_run`) | (a) `<= 1e-12`; event time `<= 1e-12` relative; (b) as stated | as L1; (b) the acceptance (a2) | 1e-15 | 1000 | code verification |
| B1 | k3, a3 | (a) stick under `Q < T`: `abs(Omega)`, the brake's load; (b) slip under `Q > T` from the engagement at 0.5: `Omega`, the load (`b1_brake_sticks_below_and_slips_above_its_torque`) | (a) `abs(Omega) <= 1e-14` ("to round-off": against `Q t/I = 3`), load `<= 1e-12` relative; (b) `<= 1e-12` relative | the acceptance (k3, "speed zero to round-off"); the tolerance table, row "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates) | (a) 0; (b) 2e-14 | n/a; 50 | code verification |
| B2 | k3, a3 | engaged at speed 0.9, slip to rest, stick: event times, `Omega` against the closed form, `Omega` after `t_s` (`b2_brake_engaged_at_speed_slips_to_rest_and_sticks`) | times and `Omega` `<= 1e-12`; after `t_s` `abs(Omega) <= 1e-14` | as B1 | 1e-14; 0 | 100; n/a | code verification |
| MS1 | k7 | massless node between two springs: period of `theta - theta*` against `2 pi/sqrt(6)`; the condensation identity (`m1_massless_dof_by_static_condensation`) | period: RK4 `<= 1e-8`, Newmark `<= 1e-4` relative; identity `<= 1e-14` | the acceptance (k7, "its closed form"); the tolerance table, row "Agreement with a closed form" (`<= 1e-3`), tightened as ADR 0948's C4 | RK4 3.3e-9, Newmark 5.3e-5; identity 2e-17 | 3.0, 1.9; 500 | code verification |
| R1 | k6 | `git diff --stat 1bfbc820 -- crates/rcfd-fv/tests/region_dof_f1062.rs crates/rcfd-fv/tests/region_dof_f1062.mutation.patch` is empty; `cargo test -p rcfd-fv --release --test region_dof_f1062` passes; `git apply --check` of its patch at the tip succeeds | empty; pass; applies | the acceptance (k6); the brief (F-1062's tests and patch stay passing and applying) | as stated | 1 | unchanged default output |
| R2 | k6, D1, D6 | C5's model by `new`, by `with_connectors` with nothing extra, and by the path of D6 with a zero table (`r2_f1062_connectors_keep_their_results`) | the first two equal bit for bit; the third `<= 1e-13` relative | the tolerance table, rows "Bit-identity of default output" and "Same discrete problem by two routes" (`<= 1e-12`), tightened | 0; 1e-16 | n/a; 1000 | unchanged default output |
| N2 | k5, D2, D5 | 16 refusals at build, each naming its connector (MO001: the motion and DOF); MS1's system builds (`n2_set_up_errors_are_refused_with_names`) | 16 of 16; the control builds | the acceptance (k5, k7); rule 16 | 16 of 16 | 1 | code verification |
| B0 | rule 3 | `cargo test -p rcfd-api --release --test baseline_hashes`, unedited | pass | rule 3; the tolerance table, row "Bit-identity of default output" | pass | 1 | unchanged default output |
| DE | rule 7 | `cargo test -p rcfd-fv --release --lib`; `cargo fmt -p rcfd-fv --check`; `cargo clippy -p rcfd-fv --all-targets -- -D warnings`; `cargo test -p rcfd-cli --release --test docs_site` | pass | rule 7 | pass | 1 | unchanged default output |

The registered run, once each, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`: `cargo test -p rcfd-fv --release --test region_dof_f1063 -- --test-threads=1 --nocapture` (T1, T2,
L1, L2, S1, B1, B2, MS1, R2, N2); `cargo test -p rcfd-fv --release --test region_dof_f1062`, the `git diff` and the
`git apply --check` of R1; `cargo test -p rcfd-api --release --test baseline_hashes` (B0); then DE. No golden, hash table,
case key, schema entry or MCP tool is touched; `baseline_hashes` is run because the brief's goal names it.

## Negative controls and mutations

Negative controls: N2's sixteen refusals and its control (MS1's system builds); the bit-for-bit state after a refused step
in T2; B1 (a), whose estimate is exactly zero, kept so that any leak of load through a stuck brake is seen.

Mutations, each on a `git archive` copy of the tip of the code commit in the scratch folder, built with `--target-dir
target/mutation`, the mutated line reached (checked by `git diff --stat` and by the test that catches it), each run once
against the registered test file:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | the table's interpolation replaced by the value of the left point of the segment | T1 |
| M2 | the slipping brake's load `+T sign(d')` instead of `-T sign(d')` | B1 (b), B2 |
| M3 | the restitution ignored (`d'_+ = -d'_-`) | L1 |
| M4 | `Refuse` treated as `Hold` in a step | T2 (b), (c) |
| M5 | the condensation of D5 without the constant loads on massless DOFs | MS1 |
| M6 | the stuck brake's constraint load set to zero | B1 (a), B2 |
| M7 | the check that the argument column increases removed | N2 |

M1 is committed as `crates/rcfd-fv/tests/region_dof_f1063.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-fv --test region_dof_f1063 t1_`.

## Decision rule

**Done** for F-1063 if every row T1, T2, L1, L2, S1, B1, B2, MS1, R1, R2, N2, B0 and DE holds in its registered run with no
amendment, the defaults are bit-identical (R1, R2, B0) and each of the mutations M1 to M7 is caught by a registered check.
**Partial** otherwise, with the missed rows held as `*_known_miss` records (rule 2).

## Not covered

- A damper or an extra connector on a massless DOF (refused; open question 1), and a massless DOF in a translation-rotation
  mix beyond what the springs of F-1062 allow.
- The release of a contact or a stuck brake is seen at the start of the next step (D3); within a step the constraint load
  is clamped. Several coupled constraints are solved together and clamped one by one. The kinks of a table inside a step
  are not located. A stop with `e > 0` under a load that pushes into it comes to rest by the rule of D2, not by an infinite
  sequence of bounces.
- Static and kinetic friction are one coefficient (one torque `T`); a brake that disengages; a limit's or brake's work
  balance (the accessors exist, no check is registered); a controller connector (F-1064); case keys (F-1069); the MO
  diagnostics as such (F-1077); the fluid coupling (F-1065 on). No case key, schema entry or MCP tool is added.

## Open questions for the maintainer

**Q1. A damper on a massless DOF.** Its equation `D_MM q_M' + K_MM q_M = ...` is first-order, not static; condensing it
needs a first-order state for the massless DOF (or its exclusion). This changes the scope, so it is not taken (rule 6).

- (a) Leave it refused (as registered) until a case needs it, then a follow-up item.
- (b) A follow-up now: the massless DOF with dampers as a first-order DOF integrated with the others.
- Recommendation: (a). No item of ADR 0941 asks for it, and every massless case of the motion line so far is a spring
  between inertias.

## Amendment 1 (2026-11-30): the slip direction of a brake held over a step

Written after the registered run of `region_dof_f1063` (code commit eb9c7554) and before any code or run it covers.

**The miss.** B2 missed in the registered run: with RK4 only the engagement was recorded, no stick event, the largest
error of `Omega` over 0.9 was 3.000e-3 and the largest `abs(Omega)` after `t_s` 2.700e-3 (limits `1e-12` and `1e-14`);
with Newmark a step was refused ("the Newmark iteration for the table, limit and brake loads did not converge in 100
passes"), so its rows were not measured. Every other row of the run held (Addendum 1 gives the numbers). The test is kept
as `b2_brake_engaged_at_speed_slips_to_rest_and_sticks_known_miss`, ignored, with its limits intact (rule 2).

**Diagnosis.** D2 gave a slipping brake the load `-T sign(d')` evaluated at each evaluation of a step. In the step where
`d'` passes zero an RK4 stage, or a Newmark iterate, sees `d' < 0` and reverses the load, which pushes `d'` back above zero:
the trial step's end does not cross zero, so D4 never finds the stick event, and the speed chatters about zero with an
amplitude of the order of `dt (T + Q)/I` (`0.007 x 0.8 = 5.6e-3`, as seen). The Newmark fixed point alternates between
`+T` and `-T` and does not converge. The set-up of the test is not at fault; the law of D2 is.

**Correction (D2, slipping brake).** The slip direction `s` is fixed over each trial step at the start of the step (or
sub-step after an event): `s = sign(d')` when `d' != 0` there, else the direction stored at engagement or release (D2, D3).
A slipping brake's load is `-T s` at every evaluation of the step. The load is then constant within a step (as the
continuous law is between events), the trial's end crosses zero, and D4 locates the stick event by bisection, as
registered. Nothing else changes.

**Checks of this amendment**, with the model, measurement and limits of B2 unchanged:

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B2-A1 | k3, a3 | B2's model and rows (`b2a1_brake_engaged_at_speed_slips_to_rest_and_sticks`) | as B2 | as B2 | as B2 | as B2 | code verification |

The amendment's run, once, after the code change: `cargo test -p rcfd-fv --release --test region_dof_f1063 --
--test-threads=1 --nocapture` (B2-A1 and, again, every other non-ignored test of the file, since the code they run has
changed; their limits are unchanged). The mutations M1 to M7 are run against the corrected code, and those registered to be
caught by B2 count B2-A1. By the decision rule F-1063 is **partial** whatever this run gives (a registered row missed and
an amendment was needed); a passing B2-A1 is the remedy of the miss under rule 13.

## Addendum 1: results (2026-11-30)

Commits: the registration bd0d8e53 alone; the code and tests eb9c7554 (`crates/rcfd-fv/src/region_dof.rs`: F-1062's `new`
now calls a private `build` with the same body and one `continue` for an allowed massless DOF, one field `x`, two lines in
`advance` that send an extended system to the new path, and the new types and functions after F-1062's `impl` block;
`crates/rcfd-fv/tests/region_dof_f1063.rs` new), with B2 held as a known miss; Amendment 1 98700849 alone; its code and
test e5492283; this addendum with the mutation patch and the roadmap proposal. Every registered run was made once, in
release, with `CARGO_TARGET_DIR` the scratch folder's `target` and `CARGO_BUILD_JOBS=8`; no limit was changed and no test
ignored but B2 as a known miss (rule 2).

Registered run (code eb9c7554):

| Id | Measured | Limit | Met |
|---|---|---|---|
| T1 | RK4 4.47e-14; Newmark 1.226e-7 | `1e-12`; `3e-7` | met |
| T2 | (a) 0 for each integrator; (b) 8 steps, the 9th refused naming `drive`, state equal bit for bit; (c) refused at `t_0 = 3.46` (`t_c = 3.4657`) naming `generator`, state equal, each integrator | as registered | met |
| L1 | one `Stop` of `end` at 0.37499999999999994 (1.5e-16), rate after 2.8e-16, final position 1.2e-15, each integrator | `1e-12` | met |
| L2 | one `Stop`; time RK4 3.6e-16, Newmark 1.6e-15; position and rate after 0; the stop's load 0 | `1e-12` | met |
| S1 | (a) one `SpeedHeld` at 3 (4.6e-15), `Omega` 4.6e-15; (b) one `EndRun` at 3 (4.6e-15), time equal to it, the next step refused naming `governor`; each integrator | `1e-12`; as registered | met |
| B1 | (a) `abs(Omega)` 0, load 0; (b) one `BrakeEngaged` at 0.5 (0), `Omega` 7.3e-15, load 0; each integrator | `1e-14`, `1e-12`; `1e-12` | met |
| B2 | RK4: the engagement only, no stick; `Omega` 3.000e-3; after `t_s` 2.700e-3. Newmark: a step refused (fixed point did not converge), rows not measured | `1e-12`; `1e-14` | **missed** |
| MS1 | period RK4 3.32e-9, Newmark 5.26e-5 (20 sign changes); identity 0 | `1e-8`, `1e-4`; `1e-14` | met |
| R2 | `new` and `with_connectors` without extras equal bit for bit; the path of D6 with a zero table 0 difference; each integrator | bits; `1e-13` | met |
| N2 | 16 of 16 refused, each naming its connector (MO001: `'node', DOF 'spin'`); the control builds | 16 of 16 | met |

Amendment 1's run (code e5492283), once: B2-A1 held with each integrator: events `BrakeEngaged` at 3.0000000000000133
(4.4e-15) and `BrakeStick` at 7.499999999999913 (1.2e-14), no other; `Omega` 1.94e-14; `abs(Omega)` after `t_s` 0. Every
other test of the file gave the same numbers as in the registered run (10 passed, 1 ignored: the known miss).

| Id | Measured | Met |
|---|---|---|
| R1 | the `git diff --stat` from 1bfbc820 of F-1062's test file and patch is empty; `region_dof_f1062` 9 passed; its patch applies at the tip (`git apply --check`) | met |
| B0 | `baseline_hashes`: 3 passed, 1 ignored (existing) | met |
| DE | `rcfd-fv --lib` 116 passed, 6 ignored (existing); `cargo fmt -p rcfd-fv --check` clean; `cargo clippy -p rcfd-fv --all-targets -- -D warnings` clean; `docs_site` in the report | met |

Mutations, on a `git archive` copy of e5492283 built with `--target-dir target/mutation`, each with a one-line `git diff
--stat`, run once against the test file:

| Id | Caught by |
|---|---|
| M1 | T1 (the speed leaves the table and the step is refused, the test panics), T2 (a) 3.2e-1 and (c) |
| M2 | B1 (b) 3.5, B2-A1 7.7 |
| M3 | L1 (rate after 1.0), L2 (no rest) |
| M4 | T2 (b), (c) |
| M5 | MS1 (period 8.5e-3 RK4, 4.9e-3 Newmark; identity 1e-2) |
| M6 | B1 (a) 3.0, B2-A1 1.0 |
| M7 | N2 (14 of 16) |

7 of 7 caught. M1 is committed as `crates/rcfd-fv/tests/region_dof_f1063.mutation.patch`; F-1062's patch still applies.
The mutation copy was deleted after the runs.

Deviations: B2 missed and Amendment 1 changed the slipping brake's law (D2) before its own run. The mutations ran on the
amended code, so B2's role in them is played by B2-A1, as the amendment says. Not run: nothing registered was left out.

Size (actual): partial; 0 (one amendment in this record); 0; 1; 175000

Decision by the registered rule: **partial**. Row B2 missed in the registered run and an amendment was needed. Every
other row held with no amendment, the defaults are bit-identical (R1, R2, B0) and 7 of 7 mutations were caught. The
remedy B2-A1 passed, so under rule 13 the lead may record the item done on B2-A1.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 0950, 2026-11-30, partial: rcfd_fv::region_dof gains, through DofSystem::with_connectors, table loads against speed, position or time (refuse or hold), position and speed limits (stop with restitution, or end_run, events recorded), brakes with stick and slip engaged at a speed or a time, and massless DOFs by static condensation; table spin-up within 4.5e-14 (RK4) and 1.2e-7 (Newmark) of a/b, stops, limits and stick within 1e-14, series-spring period within 3.3e-9 and 5.3e-5; the brake test B2 missed in the registered run and passed after Amendment 1; 7 of 7 mutations caught.

> Gap: The registered run missed B2 of ADR 0950 (a brake engaged at speed that slips to rest and sticks): the slip direction was taken per stage and chattered at zero speed. Amendment 1 held it over the step and B2-A1 then held with every other row, but by the registered rule the item is partial; it can close on B2-A1 under rule 13. A damper on a massless DOF stays refused (ADR 0950 Q1).

> Follow-ups: none proposed; Q1 waits for the maintainer.

The same entries are in `docs/roadmap/proposals/0950-F-1063.json`.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1, option (a). The partial status is answered with ADR 0952, ADR 0950's checks run again on main from the start with B2 in amendment 1's form (rule 13).

Merged at be650ae6.
