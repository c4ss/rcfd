# ADR 1780: F-1695 registration: a gas run says when it does not keep its mass

Status: **REGISTERED 2026-12-31, before any code.**

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Branch `f1695-mass-said`, on top of F-1555 (ADR 1693).

Size (agent): small, one pull request

## Why

A trial of our own: a duct of 1080 tetrahedra, 0.1 x 0.015 x 0.015 m, `fluid.density = "ideal_gas"` with `pimple`. One end moves in and out by 30 mm, the other end is open to gas of 300 K. One cycle in 400 steps, up to 100 inner iterations, `convection = "upwind"`, everything else as by default.

| Gas inside at the start | mass error at the end | sum of the errors of the steps |
|---|---|---|
| 300 K | 1e-9 | 1e-8 |
| 400 K | +0.04 % | 0.4 % |
| 600 K | -0.2 % | 2.7 % |
| 900 K | -1.4 % | 4.5 % |
| 900 K, mesh at rest, small steady overpressure | 4e-9 | 4e-9 |

The run ends as finished and says nothing, although more than half of the steps used up their inner iterations. F-1555 has a balance for a gas of several species in a closed vessel. This item gives one to the gas without species. The repair of the flux is F-1696 (ADR 1781).

## Decision

- **D1, mass.** For runs in time of `ideal_gas` and `real_gas` without species, in both modes, with openings and on a moving mesh. In each step the solver takes the mass it holds less the mass that the equation of the step asks for, with the flows through the boundary. The errors of the steps are added with their signs. `mass_error` is the largest size of that sum so far, over the mass at the start plus the mass that has come in.
- **D2, energy.** The same for `sum V (rho h0 - p)` with the enthalpy that flows through the openings, the heat through the walls and the work of moving walls: `ideal_gas` in the compressible mode, implicit Euler, without gravity, heat source and viscous heating. Over the thermal energy of the start plus what has come in. In other runs there is no `energy_error`, and the text says nothing about energy.
- **D3, what is said.** Above 1e-4, the limit of ADR 1693, one of the two makes the run "not sound": in the reason for the end, in the report and in `gas_balance` of the status. A warning `gas_not_kept` comes once, in the step in which the limit is passed. It names the error, the limit and what helps: `fluid.density_scheme = "central"` with `solver.convection = "upwind"`.
- **D4, open steps.** When at least a quarter of the steps so far, and at least 20, used up their inner iterations with a change of more than 1e-4 left, the warning `gas_steps_open` comes once.
- **D5, no result moves.** The balance only reads. Monitors `mass_error` and `energy_error` are new; if an existing test or golden moves by them, they are left out and the rest stays (lead, 2026-12-31).

## Registered checks

| Id | Quantity | Setting | Metric | Threshold | Source | Mesh | Expected | Rationale |
|---|---|---|---|---|---|---|---|---|
| M1 | `mass_error` | the duct of the trial, 900 K, 100 steps of the cycle | against the balance made from the fields and `mass_flow` in the test, both at the end | 1e-10 of the start mass | sum by hand | 1080 tetrahedra | equal | the number is right |
| M2 | what is said | M1 | warning `gas_not_kept` once; "not sound" in reason, status and report; the text names `density_scheme` | all | D3 | same | met | a user sees it |
| M3 | what is said | M1 with 300 K | `mass_error`, `energy_error`; no warning, sound | below 1e-5 | trial | same | met | no false alarm |
| M4 | `energy_error` | M3, and a closed box with a moving wall, gas of 300 K, walls of 400 K | the balance of energy | below 1e-5 | first law | 1080 tetrahedra | met | work, heat and enthalpy flow are right |
| M5 | BDF2 and `real_gas` and `low_mach` | hot gas of 600 K beside cold in a duct at rest with a small flow through it | `mass_error` | below 1e-6 | trial of `ideal_gas` | 1080 tetrahedra | met | D1 covers them |
| M6 | open steps | M1 with `inner_iterations = 2` | warning `gas_steps_open` once | once | D4 | same | met | |
| M7 | every result | the existing tests of this solver, `baseline_hashes`, `case_hashes` | unedited | pass | D5 | theirs | pass | unchanged default output |

**Planted fault,** committed as a patch: the flow through the openings is left out of the balance; M3 must fail.

## Not covered

Steady runs: there the imbalance of the openings is a report of its own. The first step after a restart. The loss itself (F-1696).

## Amendment 1, 2026-12-31, before any run of the code: where the loss of the trial comes from

The duct of the trial had `temperature = "fixed"` with 300 K at its open end, and the hot gas was pushed out through it. More runs of the program, same duct and steps:

| Case | mass error at the end |
|---|---|
| as in the trial, 900 K | -1.4 % |
| 900 K, `temperature = "zero_gradient"` at the open end | -9e-10 |
| gas of 300 to 900 K side by side inside, `zero_gradient` at the open end | 2e-8 |

So hot gas beside cold is not the cause. It is the density of the given temperature on a face through which gas of another temperature leaves.

**Changes.** The text of D3 and D4 names first an opening with a fixed temperature through which gas leaves, with `temperature = "zero_gradient"` as the way out, and then the density scheme. M2 asks for `zero_gradient` in the text as well. New row M8: the case M1 with `zero_gradient` at the open end has a `mass_error` below 1e-6 and no warning. M5 uses `zero_gradient` where gas leaves.

## Amendment 2, 2026-12-31, before any run of the code: the text names a cause only if the run has it

The solver looks in every step for an opening of fixed temperature through which gas leaves that is more than 5 percent warmer or colder. If there was one, the text names the patch and `temperature = "zero_gradient"`. Otherwise it does not guess: it asks for more inner iterations if steps used them up, else for a smaller `fluid.inner_tolerance`. The density scheme is no longer named, because it treats the symptom. M2 asks for the name of the patch and `zero_gradient`; it no longer asks for `density_scheme`.

## Amendment 3, 2026-12-31: the first hosted run

Run 53000176457. All 34 test files of earlier work that ran pass unedited, `baseline_hashes` and the case hashes among them (M7). M3 (3.9e-9, 5.4e-9), M4 (1.3e-14, 2.6e-8), M8 (3.0e-10, 4.1e-10) and M6 are met. Two rows are not:

- **M5, `bdf2`: a fault of the code.** The first step of a BDF2 run is an implicit Euler step, so its energy was balanced, and the run showed `energy_error` for that one step. D1 says that there is none. The balance now asks for the scheme of the run.
- **M1 did not reach its end:** with 900 K the run diverged at step 45. In the program the same case runs through; with a viscosity 5 percent larger it diverges at step 73. A run that solves few of its steps has no sure end. M1 and M2 now take gas of 600 K and end after 60 steps; the limits stay. In the program 600 K gave 9e-4 and 1.3e-3 by step 45 with the two viscosities.

That a run with the wrong temperature at an opening can also diverge is a further reason for the warning, which comes before: at step 25 with 900 K.

## Amendment 4, 2026-12-31: the second hosted run

Run 53012230384, on a branch with F-1682 and F-1696 as well. M3 (3.9e-9, 5.4e-9), M4 (1.3e-14, 2.6e-8), M5 (2.7e-9, 6.5e-11, 9.9e-10), M6 and M8 (3.0e-10, 4.1e-10) are met.

- **M1 is missed:** `mass_error` 6.795e-4, by hand 7.496e-4, limit 1e-10. M2 was not reached. Both have the same lost mass, but the solver counted what comes in face by face and the test takes the net flow of the opening. In the program the two agree to four digits up to the first steps that do not converge, and then part steadily by up to 7 percent, as with gas that goes out and in through one opening at once; this is inferred, the faces were not read. Counted face by face such gas makes the error look smaller. **D1 now says: the mass that has come in is the net flow of each patch, where that is inwards; the same for the enthalpy in D2.** The limits stay.
- **M5, `bdf2`:** the sum by hand gave 5.97e-4, because the test took the weights of implicit Euler. With those of BDF2 (Euler in the first step) the reports of the program give 2.700e-9, the number of the solver. The test now takes the weights of the scheme, and M5 asks for the same agreement as M1, 1e-10.

## Amendment 5, 2026-12-31: a false alarm with `linear_upwind`; before the run of the repair

The duct of tetrahedra with gas of 900 K, `linear_upwind` and a fixed temperature for gas that comes in ends with an `energy_error` of 1.7e-4 and is called not sound, with a mass error of 5e-9. With a tenth of the conductivity it is 2.5e-5, with no fixed temperature 9e-10. With a scheme above first order the energy equation has the slant of the cells at a boundary in its heat flow. The heat of the report, which the balance took, leaves it out. The balance now adds that part, taken from the operator of the equation. The report of the wall heat of a gas without species stays as it is: its numbers are in existing tests. It leaves this part out on slanted cells, and that is a question for the lead.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| M9 | M4 (closed box of tetrahedra, warm walls, one moving) with `linear_upwind`: `energy_error` | 1e-5, as M4 | M4 | 1e-7 | 100 | code verification |

## Addendum, 2026-12-31: the planted fault

Hosted run 53028404119: M3 fails, as it must (`mass_error` 0.15 where the sum by hand gives 3.9e-9).

## Addendum, 2026-12-31: the advice of `gas_steps_open`

The message named more `fluid.inner_iterations`. By hand on a port of tetrahedra that did nothing (309 of 600 steps at a limit of 300, 312 at 100), while half the time step ended every step (ADR 1782, addendum 3). The message now names the smaller `solver.dt` first and says when more iterations help. Row M9 has its number from hosted run 53031319438: energy 2.6e-8, met; M3 to M5 and M8 as in the runs before.
