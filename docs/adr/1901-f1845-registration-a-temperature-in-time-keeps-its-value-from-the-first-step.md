# ADR 1901: F-1845 registration: a temperature in time keeps its value from the first step

- Status: registered 2027-01-02, before any code or run of F-1845. Nothing runs before the checks of F-1803 are green
- Item: F-1845
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1845-temperature-from-the-first-step`, on top of `f1803-transport-without-mass-error` ([ADR 1859](1859-f1803-registration-transport-without-the-mass-error-of-the-flow.md))

Size (agent): medium, one pull request for the comparison; the change of the default is one of its own

Brief: [docs/adr/briefs/f1845-temperature-from-the-first-step.md](briefs/f1845-temperature-from-the-first-step.md)

## What is wrong

In a run in time of constant density, the temperature is solved before the flow, on the flux at the start of the step. In step 1 that is the flux of the start velocity. It rarely goes around the bodies in the flow. In the cylinder example of `example-projects/wind-tunnel` a uniform 300 K becomes 86 to 546 K in step 1, and a hot cylinder takes heat in instead of giving it (ADR 1859, amendment 2). The user sees no sign. F-1803 gives a key against it and the warning SV339. This item finds out which default cures it, and what that costs.

## The ways

- **Today:** `transport_mass_error = "kept"`, the start flux as it is.
- **(a)** `removed` as the default of the temperature in time. Steady runs, scalars and species stay as they are.
- **(b)** A start flux that closes: before the first temperature step the start flux is projected once, `phi = phi* - a (psi_N - psi_P)` with the sum over each cell zero. Only the flux that carries the temperature in step 1 is changed. Velocity, pressure and the flux that the flow solver starts from stay, so the flow keeps every bit. Where SV339 would not see an open cell beyond rounding (1e-12), nothing is projected and the run keeps every bit.

`immersed_start::project_start` has such a projection. It needs a forcing and a side of fixed pressure, so (b) needs a form without both. In a closed or periodic domain `psi` is fixed up to a constant. Where the given velocities at the sides do not add up to zero, no flux closes; the rest is then spread over the cells by volume and the run says so.

For the comparison (b) is a third value of the key, `start_closed`, on this branch. What it is called in the end, if it is taken, is decided with the default.

**What is expected from the form alone.** (a) also cures a loose pressure solve, (b) does not. (a) changes the last digits of every run in time with a temperature, because `div(phi)` is never exactly zero. (b) changes no run whose start closes. So (b) should change fewer existing tests. These are expectations, not results.

## 1. Both ways on the same rows

The cylinder of ADR 1859 amendment 2: mesh, step of 0.0625 s and settings of the example, `piso`, uniform start velocity. The hot one has 310 K, `upwind`, and a scalar with the same numbers as the temperature. The scalar is carried by the flux after the step, so it is the reference of the heat.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| C1 | uniform temperature, every one of 20 steps, (a) and (b): largest relative departure | 1e-8 | ADR 1859 M5 | 1e-10 | 100 | code verification |
| C2 | hot cylinder, every one of 20 steps, (a) and (b): temperature beyond 300 and 310 K | 1e-7 K | ADR 1859 B2 | 1e-9 K | 100 | code verification |
| C3 | heat of the cylinder against the flux of the scalar after 1, 20, 80 and 640 steps, (a), (b) and today: the sign in step 1 | that of the scalar, with (a) and (b) | a cylinder hotter than the flow gives heat | right | exact | code verification (behaviour) |
| C4 | C3: the difference at 1, 20 and 80 steps with (a) and (b) | below today's | a cure may not make it worse; today is -385 %, 12 % and 1.9 % | a tenth | not stated | code verification (comparison) |
| C5 | flow of C1 with (b) against today: velocity, pressure, flux, scalar | equal bits | D of (b): the flow is not touched | equal | exact | code verification (equal bits) |

**The start or the lag?** After 80 steps 1.9 % are left today. With (b) the start flux closes, so what is then left is the lag of the flux by one step. The share of the start is today's difference minus that of (b). As a second look the three runs are repeated with half and a quarter of the step at the same time of 5 s. This alone would not tell the two apart: the lag falls with the step, and so does what one wrong first step leaves. Both numbers are reported, without a limit. If the lag holds more than half of the 1.9 %, a follow-up is proposed: to solve the temperature after the flow where no buoyancy and no property needs it before.

## 2. Accuracy in time

A flow with a known solution, in a periodic square of side 2 pi, `periodic_scheme = "internal"`, `central` convection, 64 by 64 cells, no buoyancy. A constant body force `a` accelerates a uniform flow, `U(t) = U0 + a t` along x with `U0 = 1`, `a = 1`. The temperature is a wave that it carries and that decays:

`T = 300 + 10 sin(x - U0 t - a t^2 / 2) exp(-alpha t)`, `alpha = 0.01`.

It solves `dT/dt + U dT/dx = alpha d2T/dx2` exactly. Its error in time is the distance, in the root of the mean square at t = 1, to the run with the smallest step, so that the error of the mesh drops out. The distance of that run to the formula is reported too. Steps are 1/20, 1/40, 1/80 and 1/160, against 1/1280. The order is taken from the last two. A scalar with the same numbers runs beside it.

- **O1:** the start velocity is exact and closes.
- **O2:** the start velocity has the gradient of `0.5 cos(x) cos(y)` added. It does not close. The first pressure solve takes the gradient out again, so the same solution holds after it.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| T1 | O1, `euler`, and O1, `bdf2`: order with (a) and with (b) against today's | not lower by more than 0.1 | a cure that costs the order is none; 0.1 is the scatter of an order from two steps | equal | not stated | solution verification |
| T2 | O1 with (b) against today | equal bits | (b) does nothing where the start closes | equal | exact | code verification (equal bits) |
| T3 | O2, `euler`: order with (a) and with (b) | 0.9 | first order of `euler`, less 0.1 | 1.0 | 0.1 | solution verification |
| T4 | O2, `euler`: error at a step of 1/160 with (a) and with (b) | below today's | the cure must be one here too | a tenth | not stated | code verification (comparison) |
| T5 | O2, `bdf2`: order with (a), (b), today and of the scalar | reported | the flux lags by a step, which alone gives first order | 1 for the temperature, 2 for the scalar | not stated | solution verification |

If T5 shows order 1 with `bdf2` in O1 too, the temperature is of first order today whatever the time scheme says. That is then a finding of its own, with a follow-up.

## 3. The same fault elsewhere

Read in the code first, before any run:

- **Variable density** (`fluid.density`): the temperature is solved after the pressure, on the new flux, in every inner iteration. The net outflow is always subtracted from its equation and the change in time takes the density of the old level, so a uniform temperature solves it whatever the flux does. Expected: no fault.
- **Moving meshes:** a temperature with constant density is refused with `dynamic_mesh` and with `mesh.sliding`. What is left is the gas on a moving mesh. It has the same equation, with the flux relative to the mesh. Expected: no fault.
- **Restart, same mesh:** the file holds the flux after the last step, with its older level. Expected: no fault.
- **Restart, other mesh** (`restart.from` with a file of another mesh): the velocity is transferred and the flux is interpolated from it, as at a start. Expected: the fault is there. SV339 is silent with `restart.from`, so nobody says so.

| Row | One small case each, uniform temperature of 300 K, default settings, 5 steps | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| E1 | gas of `low_mach` past the cylinder from a uniform velocity: largest relative departure | 1e-7 | reading; inner tolerance of the gas solver | 1e-9 | 100 | code verification |
| E2 | gas in a box with a wall that moves into it, open at the other end: the same | 1e-7 | as E1 | 1e-9 | 100 | code verification |
| E3 | cylinder stopped after 20 steps with `removed` and continued on the same mesh with `kept`: the same | 1e-8 | reading; the flux of the file closes to the pressure solve | 1e-10 | 100 | code verification |
| E4 | the state of E3 on a mesh of 48 by 36 cells, `kept`: the same | above 1e-4 | the reading says that the fault is there | 1e-2 | not stated | code verification (control) |
| E5 | E4 with (a) and with (b) | 1e-8 | as C1 | 1e-10 | 100 | code verification |

A miss of E1 to E3 is not a failure of this item. It is a further place with the fault, and the cure has to reach it. In E4 a run without the fault takes E5 away, and nothing is missing.

## 4. What a new default changes

Two branches that are never merged, `gate/f1845-a` and `gate/f1845-b`, carry the one or the other default in the schema and no other change. The full gate runs on each, on GitHub, and on their common base. Counted per way: tests that fail with it and not on the base, by file and name; of these the ones that compare bits or a golden and the ones that miss a physical limit; `baseline_hashes` lines; cases of `example-projects` and of the documents whose numbers move, with the largest relative change. No test, golden or hash is edited.

A test that misses a physical limit is looked at one by one: does it hold a value that the fault had made, or does the way do harm?

**Equal bits** (C5, T2) are compared between two runs inside one program on one machine. No bits recorded on one system are compared on another. The counts of section 4 compare each branch with the base on the same system.

## Decision rule

No default changes in this item. The maintainer gets both ways with the numbers of 1 to 4 and a recommendation by this rule, set before the runs:

1. A way that misses C1, C2, C3, T1 or T3, or that makes a test miss a physical limit by its own fault, is out.
2. If one is left, it is recommended.
3. If both are left, (b) is recommended if it changes fewer existing tests and its differences in C4 are not more than twice those of (a). Otherwise (a).
4. If none is left, the default stays, and SV339 with the key is the answer.

The item is done when every row has a result and the maintainer has the choice. A missed row is reported as missed. No limit changes after a run.

**Planted faults.** For (a): the sum is taken over the inner faces only, as in F-1803. For (b): the projected flux leaves out the faces of the body. C1 must fail with each.

**Not covered:** scalars and species, which are carried by the flux after the step; the cost of a projection on a large mesh; the turbulence equations in time.

## Sources

- The projection: A. J. Chorin, Math. Comp. 22 (1968) 745, as in ADR 0425; the discrete form follows from the sum over a cell.
- The known solution is checked by putting it into the equation above.

## Note, 2027-01-02, before any run: the price of `removed`

Measured for F-1803 (ADR 1859, amendment 5) on a steady channel of 200,000 bricks with thin wall layers: with `removed` a steady run solves the temperature to 1e-13 in place of 1e-4. The whole iteration is then 7 % dearer with `energy.relax = 0.9`, the default, and 10 % with `energy.relax = 1`; without the scalar of that case about 10 % and 14 %.

Way (a) is for runs in time. There the temperature is solved to 1e-10 with either value, so this price does not fall due. It belongs into the question for the maintainer as the price of going further, to `removed` in steady runs too, which neither way proposes.
