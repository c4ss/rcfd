# ADR 1859: F-1803 registration: transport without the mass error of the flow

- Status: registered 2027-01-01, before any code of F-1803
- Item: F-1803
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1803-transport-without-mass-error`, on top of `f1796-heat-in-sst-runs` (682e96244), whose `SweepExtras::advective` it uses

Size (agent): small, one pull request

Brief: [docs/adr/briefs/f1803-transport-without-mass-error.md](briefs/f1803-transport-without-mass-error.md)

## What is wrong

Temperature, scalars and species share one sweep, `div(phi s) - div(D grad s) = S`. In a cell whose fluxes do not add up to zero, `s div(phi)` is a source. So a scalar that is 1 everywhere does not stay 1 in a flow that has not settled, and a scalar with 1 at the inlet can stand above 1. A user's run that hovered showed values of that kind. That this is the cause there is likely, not proven.

## Design

- **D1.** A key `solver.transport_mass_error`: `kept` (default, every bit as before) or `removed`. With `removed` the sweep solves `div(phi s) - s div(phi) - div(D grad s) = S`, implicitly. With the upwind part the diagonal is then the sum of the inflows, so a sweep with `upwind` makes no new extreme.
- **D2.** It acts on the temperature, the scalars and the species of runs of constant density: `simple`, `simplec`, `coupled`, `piso`, `pimple`. The turbulent temperature of F-1796 has this form always; the key changes nothing there.
- **D3.** In time too: with constant density on a mesh at rest the fluxes of a cell add up to zero in the exact solution, whatever the time step. On a moving mesh they do not, but those runs refuse temperature and scalars already.
- **D4.** Periodic faces: the sum of the outflows takes the flux of the face itself, which is known, so `solver.periodic_scheme = "internal"` needs nothing more.
- **D5.** The price: the balance over the domain closes to the mass error only. Monitors give what is missing: `mass_error_heat` (W), and `mass_error_<name>` for every scalar and species that the flow carries, counted from the mean value.
- **D6.** Refused, with the key named: variable density, VOF, the compressible solver, `phase_change`, and a case without temperature, scalars and species.
- **D7.** The default stays `kept`. Whether it should change is a question for the maintainer once cases have been run with it.

## Checks

A channel, 40 by 10 cells, laminar, Reynolds number 100 on its height, uniform inlet; where not stated, stopped early or with a loose pressure solve so that it is not settled.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | key left out against `kept`: case hash, written case, all fields | equal bits | default unchanged | equal | exact | unchanged default output |
| M1 | `simplec` stopped after 6 iterations: temperature, a scalar and a species, uniform at the start and at the inlet, no flux through walls: largest relative departure with `removed` | 1e-10 | a uniform field solves the equation exactly; linear tolerance | 1e-13 | 1000 | code verification |
| M2 | the same with `kept` | above 1e-6 | the fault has to be there for M1 to mean anything | 1e-2 | not stated | code verification (control) |
| M3 | M1 and M2 with `pimple`, pressure solves to 1e-2 only, 5 steps | 1e-8; above 1e-6 | linear tolerance in time is 1e-10 per step | 1e-10 | 100 | code verification |
| M4 | M3 on a channel periodic along the flow with `periodic_scheme = "internal"`, started from an uneven velocity | as M3 | as M3 | 1e-10 | 100 | code verification |
| B1 | inlet 1, start 0, `upwind`, every one of the first 40 iterations of `simplec`: lowest and highest value with `removed`; with `kept` reported | beyond 0 and 1 by 1e-10 at most | D1: no new extreme | 1e-13 | 1000 | code verification |
| S1 | settled flow, two streams of different scalar and temperature, `linear_upwind`: `removed` against `kept`, over the range | 1e-8 | both solve the same equation once the fluxes add up; two orders above the tolerance of the run | 1e-10 | 100 | code verification |
| S2 | S1: outflow through all sides plus the monitor of D5, over the flow through the inlet | 1e-9 | tolerances.md, one sum by two routes | 1e-11 | 100 | code verification |
| R1 | every refusal of D6 | an error at the key | D6 | | not stated | code verification (behaviour) |
| U1 | all tests and `baseline_hashes` that exist | unedited, green | | green | not stated | unchanged default output |

**Planted fault.** The sum is taken over the inner faces only, so cells at the sides keep theirs: M1 must fail.

**Decision rule.** Done when every row holds. A miss of A1, S1 or U1: nothing is merged. Another miss: partial. No limit changes after a run.

**Not covered:** whether it cures a given run that hovers; the turbulence equations, which have sweeps of their own.

## Sources

The form follows from the product rule, `div(phi s) = phi . grad s + s div(phi)`, summed over a cell.

## Amendment 1, 2027-01-01: how large the fault is in time, before the first judged run

The cases were run by hand with the program without the key, so in the form `kept`, to see whether the control rows have a fault to show. All start and enter at 300 K and have no heat through their walls.

| Case | Lowest and highest temperature | Continuity residual at the end |
|---|---|---|
| M2, `simplec`, 6 iterations | 299.94 and 300.07 K | 1e-4 |
| M3, `pimple`, 5 steps | 299.998 and 300.002 K | 3e-6 |
| M4, periodic box, `pimple`, 5 steps, start velocity that does not conserve mass | 269.4 and 333.7 K | 3e-6 |

So runs in time have the fault as well, and it is largest where the start does not conserve mass: the temperature then keeps an error of a tenth of its value although the residual at the end looks small. M4 is the row in time that matters most. It gets no new limit; its `kept` side must in addition be above 1e-2, so that the row keeps showing a fault of this size.

## Amendment 2, 2027-01-02: a flow that a user meets, before the first judged run

Another agent compared both values in three flows that had nearly settled. They gave the same digits, as S1 asks. M1 to M4 show the fault, but with settings chosen to show it. So the question was whether an ordinary case has it.

It has. The case is the cylinder in cross-flow at Reynolds number 100 of `example-projects/wind-tunnel`, with its mesh, its time step and its default solver settings. Added are a temperature and a scalar that are the same in the whole flow and at the far field, no heat through the cylinder, and a uniform start velocity of 1 m/s. Run by hand with the program without the key, so in the form `kept`:

| Run | Lowest and highest temperature, 300 K everywhere at the start | Lowest and highest scalar, 1 everywhere | Continuity residual |
|---|---|---|---|
| `piso`, 1 step | 85.8 and 545.8 K | within 1.1e-8 | 6e-11 |
| `piso` and `pimple`, 20 steps (1.25 s) | 231.6 and 313.2 K | within 5e-10 | not above 1e-10 |
| the start velocity of the example, 80 steps (5 s) | 289.1 and 303.0 K | within 1e-10 | not above 1e-10 |
| the same, 640 steps (40 s) | 297.0 and 300.6 K | within 1e-10 | not above 1e-10 |
| `simplec`, stopped after 10 iterations | 299.96 and 300.06 K | within 2.8e-4 | 1.2e-7 |
| `simplec`, stopped after 200 iterations | 299.9996 and 300.002 K | within 3e-5 | 7e-14 |

**Cause in time.** The temperature is solved before the flow in each step, because buoyancy needs it. It is carried by the flux at the start of the step. In the first step that is the flux of the start velocity, which does not go around the cylinder. Scalars and species are solved after the flow, with a flux that closes. The continuity residual belongs to the flux after the step, so it does not show the fault.

With the cylinder at 310 K, `upwind` and a conductivity of 0.0143 W/(m K) the temperature of step 1 lies between 220 and 427 K. The scalar with the same numbers stays within 300 and 310. The heat of the cylinder has the wrong sign in step 1 (4.3 W into it instead of 1.5 W out), is 12 % too large after 1.25 s, 1.9 % after 5 s and right to 5e-6 after 40 s.

So the key is worth having for runs in time with a temperature. For steady runs the gain is small.

**Design, D5 changed.** `mass_error_heat` must be counted with the flux that carried the temperature. The code so far used the flux after the step, so in time it would have given nearly zero in exactly this case.

New rows. All on the cylinder above with `piso`, 20 steps, uniform start velocity:

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| M5 | uniform temperature, every step: largest relative departure with `removed`; with `kept` | 1e-8; above 1e-2 | as M3 | 1e-10 | 100 | code verification |
| B2 | cylinder at 310 K, `upwind`, every step: temperature beyond 300 and 310 K with `removed`; with `kept` | 1e-7 K; above 1 K | D1: no new extreme; 1e-8 of the range of 10 K | 1e-9 K | 100 | code verification |
| S3 | step 1 of B2 with `removed`: heat stored, plus heat out of the cylinder and the far field, minus `mass_error_heat`, over the heat of the cylinder | 1e-6 | one sum by two routes; the heat stored is a difference of sums about 1e5 larger | 1e-8 | 100 | code verification |

The heat of the cylinder with `removed` against the flux of the scalar is printed, not judged: the two use fluxes of different times.

**Not changed:** the default. That an ordinary run in time starts with such a temperature is a fault of the default form too. Its cure would be to carry the temperature by a start flux that closes, or to make `removed` the default in time. Both change results that exist, so that is a question for the maintainer.

## Amendment 3, 2027-01-02: a warning for today's user, before its code

Until the default is settled (F-1845), a run as in amendment 2 must not stay silent.

**Design, D8.** The set-up rule SV339, a warning at `solver.transport_mass_error`, for a run in time of constant density with a temperature that leaves the key at `kept`. It looks at the flux of the start velocity, the one that carries the temperature in step 1. Let `d` be the net outflow of a cell, `q` its total outflow, `V` its volume and `dt` the time step. The part is the largest `|d| / (V/dt + q)` of any cell: what does not close, over what the cell holds and passes on in the step. The rule warns above 1e-3, which for one cell alone is 0.3 K of 300 K. It names the cell, the part and the key. It refuses nothing and has no automatic fix, because the key changes results.

The part is taken per cell and not over the flow through the domain. The fault is local: a far field twice as far away doubles the flow through the domain and leaves the temperature at the body just as wrong. The volume over the time step keeps cells almost at rest, where `d` and `q` are both rounding, from giving a warning.

Silent: with `removed`; where the key is refused; once a step has been taken; with `restart.from`, whose flux is not that of the start velocity (F-1845 looks at it).

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| W1 | the cylinder of M5 with `piso` and with `pimple`: SV339 once, as a warning, with the key and the cell beside the cylinder | present | D8 | present | exact | code verification (behaviour) |
| W2 | the same with `removed`; without a temperature; after one step; the channel of M3, whose uniform start closes; the steady channel of M1 | absent | D8 | absent | exact | code verification (behaviour) |
| W3 | the cylinder with its far field at 15 and at 30 m, same cells at the wall to the grading: both warn | present | D8: the part is local | present | exact | code verification (behaviour) |

An existing test that lists the warnings of such a case exactly would fail. It is not edited; it is reported.

## Amendment 4, 2027-01-02, after the first judged run: B1 and M4 missed

Run 53254158436 (Ubuntu, 97cfb4acb), the test file of this record and nine files that list warnings. All nine and ten of the twelve tests here are green; no existing test met SV339 with a changed list. Two rows missed:

| Row | Limit | Measured |
|---|---|---|
| B1, `removed` | 1e-10 beyond 0 and 1 | **MISSED**: 3.160e-4 (`kept`: 1.2e-4) |
| M4, `removed` | 1e-8 | held: 7e-16 |
| M4, control `kept` | above 1e-2 | temperature 0.11; **MISSED** by scalar and species: 1.1e-4 |

**B1: the equation is right, it was not solved.** The case has first-order upwind, straight equal cells and no time step, so nothing in the scheme may leave the range. The equation of D1 was built a second time outside the program, from the face fluxes of iterations 1 to 10 and 40 (written by the program without the key), and solved twice:

| Iteration 1 | `kept` | `removed` |
|---|---|---|
| solved exactly: beyond 0 and 1 | 1.0e-4 | 1.3e-15 |
| solved to a relative residual of 1e-4 | 3.2e-4 | 3.160e-4 |

No other iteration leaves the range by more than 1.6e-15 with `removed` when solved exactly. A steady run solves the temperature only to 1e-4 in every iteration, but scalars and species to 1e-13. The miss is the number of that loose solve to all four digits. D1 promised "no new extreme" and did not say that this needs the solve.

**Design, D9.** With `removed` a steady run solves the temperature as it solves the scalars: to 1e-13. `kept` stays at 1e-4, every bit as before (A1). Runs in time solve to 1e-10 at least already. The row B1 and its limit stay; its test now prints the three quantities apart.

**M4: the case was too weak for its control.** The 1e-2 of amendment 1 was measured on the temperature. Scalar and species are carried by the flux after the pressure solve, so they see only what that solve leaves. The case now has `pressure_rel_tol = 0.5` in place of 1e-2, and the start velocity varies along the flow by 4 in place of 0.5 of its mean. By hand with the program without the key, `kept` then gives 0.81 for the temperature and 0.13 for scalar and species. **This case was changed after a run.** Its limits, 1e-8 and above 1e-2, were not.

F-1803 stays open until both rows have run again.

## Amendment 5, 2027-01-02: what the tight solve costs

Measured by hand, reported, no row and no limit. The case: a channel with a wavy lower wall, 200,000 bricks (100 x 50 x 40), layers at both walls with a first cell of 1e-3 of the height and an aspect of 40, laminar at Reynolds number 500, `simplec`, `linear_upwind`, one hot wall, one scalar; 50 iterations, 2 threads. The program is a8e74d5c8 with printed counters and times, on Windows. Each pair ran twice, in turn.

| `energy.relax` | `kept`, inner iterations mean (largest) | `removed` | Temperature over the rest of the iteration, `kept` | `removed` | Whole iteration dearer by |
|---|---|---|---|---|---|
| 0.9 (default) | 4.6 (5) | 13.4 (15) | 0.081, 0.083 | 0.152, 0.155 | 6.6 %, 6.7 % |
| 1 | 24.0 (33) | 37.8 (41) | 0.237, 0.237 | 0.358, 0.355 | 9.8 %, 9.5 % |

Other calculations ran on the machine at the same time, and the seconds of an iteration scattered by up to a half. So the cost is taken from the time of the temperature over the time of everything else in the same run, which repeats to 3 % or better. Without the scalar, whose time is taken out by calculation and not by a run, it is about 10 % and 14 %.

**Is 1e-13 a need or a habit?** B1 in the program, all 40 iterations, beyond 0 and 1 (limit 1e-10):

| Solved to | 1e-4 | 1e-8 | 1e-10 | 1e-11 | 1e-12 | 1e-13 |
|---|---|---|---|---|---|---|
| beyond | 3.2e-4 | 4.8e-9 | 6.9e-10 | 2.5e-11 | 0 | 0 |

A tight solve is a need: 1e-10 misses. 1e-11 would hold with a margin of 4 and save 2 of 13 inner iterations on the channel (5 of 38 at `relax = 1`). 1e-13 stays, the value of the scalars.

Without the key nothing changes, neither results nor cost. In time the temperature is solved to 1e-10 with either value, so D9 costs nothing there, and the default asked about in F-1845, which is for runs in time, does not carry this price. A default for steady runs would.
