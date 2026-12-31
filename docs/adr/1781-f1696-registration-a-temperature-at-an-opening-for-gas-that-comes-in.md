# ADR 1781: F-1696 registration: a temperature at an opening for gas that comes in only

Status: **REGISTERED 2026-12-31, before any code.**

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Branch `f1696-inflow-temperature`, on top of F-1695 (ADR 1780).

Size (agent): small to medium, one pull request

## Why

Through an open valve gas flows both ways within one cycle. The variable-density solver has two conditions for its temperature there. `fixed` holds also where gas leaves, and puts the density of the given temperature on a face that gas of another temperature goes through: a duct with gas of 900 K and 300 K fixed at the opening lost 1.4 percent of its mass in one cycle (ADR 1780). With `zero_gradient` the mass is kept, but gas that comes in has the temperature of the cell at the opening and not that of the port.

## Decision

- **D1, the key.** `boundaries.<name>.temperature_inflow_only` (false). With true, and `temperature = "fixed"`, the given temperature holds on the faces of the patch through which gas comes in; on the others the gradient is zero. Values over place and time stay possible. `fluid.density = "ideal_gas"` and `"real_gas"`, both modes, steady and in time, with a moving mesh. Refused at the key: other solvers, another `temperature`, a patch with `inlet`, and a patch of fixed velocity, whose direction is known. The key is left out of the content hash and of the written case while it is false.
- **D2, the switch.** Each face has a state. It is set at the start of every inner iteration from the mass flux of the one before. A face starts closed for the temperature (zero gradient) and changes only when the flux against its state is larger than 1e-9 of density times speed of sound times area. A face without flow so keeps its state and does not flicker. The convected enthalpy is continuous there, because the flux is zero where it changes sign.
- **D3, conduction.** A face with gas coming in conducts heat as a `fixed` one does.
- **D4, what is missing: other quantities on the same faces.** Species have no openings yet (ADR 1693); the item that brings them needs the same switch for each mass fraction. `k` and `omega` of F-1503 have fixed values at an inlet and zero gradient at an outlet, and no switch either. The states of the faces are therefore open to read in the solver (`comes_in`), so that both can use them. Until then a turbulent run with flow both ways has the wrong `k` and `omega` in the gas that comes in; the page says so.

## Registered checks

In a duct of 20 x 1 x 1 boxes, 0.1 m long, gas of 900 K, 1 bar. The closed end is given the velocity `u(t)`; the other end has the pressure 1 bar and 300 K for gas that comes in. Ideal gas, `gamma = 1.4`, no conduction, implicit Euler, unless the row says otherwise.

| Id | Quantity | Setting | Metric | Threshold | Source | Mesh | Expected | Rationale |
|---|---|---|---|---|---|---|---|---|
| O1 | the same run with `zero_gradient` | gas only leaves | largest difference of T, p, u | every bit | D2 | 20 boxes | equal | no effect where gas leaves |
| O2 | the same run with `fixed` | gas only comes in | T, p relative; u over the speed of sound | 1e-7 | D1 | 20 boxes | equal | the given value holds; the first iteration differs |
| O3 | mass at the end of one cycle | 30 percent of the length out and in again, 400 steps, at 5 m/s at most | against `M0 (0.7 + 0.3 x 900/300)` | 0.5 percent | volumes at one pressure add up | 20 boxes | 1.6 `M0` | cold gas has come in |
| O4 | mass and energy balance of O3 | `rest` of F-1695, summed | 1e-8 and 1e-7 | conservation | same | met | |
| O5 | switches of a face | O3; and gas at rest at the pressure of the opening, 100 steps | number for each face | 2 at most; 0 | D2 | same | met | no flicker |
| O6 | the duct of ADR 1780, from a case file | 900 K, moving end, tetrahedra | `mass_error`, `energy_error`; warnings; T of the cells at the opening at the end | 1e-6, 1e-5; none; below 330 K | trial | 1080 tetrahedra | met | the case that lost its mass |
| O7 | refusals of D1 | case files | diagnostic at the key | each | D1 | - | met | |
| O8 | every earlier case | existing tests, `baseline_hashes`, schema tests | unedited | pass | rule 3 | theirs | pass | default unchanged |

**Planted fault,** committed as a patch: the switch takes the wrong sign of the flux; O3 must fail.

## Afterwards

Two repairs of the mass flux that F-1555 has for a gas of several species (the limited density at the faces, and the flux without a lagged part) would also help a gas without species. Their use has been shown so far only in the case with the wrong temperature at the opening. They move results of today, so they come later behind a key, with the list of the tests that a new default would move.

## Amendment 1, 2026-12-31, after trials with the program and before the first hosted run

**Trials** (duct of O6, one cycle): gas of 900 K has a mass error of 1.7e-8 and an energy error of 1.5e-8, cold gas 4e-9 and 5e-9. Gas of 600 K has 6.4e-6 and 8.9e-6, all of it from one step at the reversal that used up its 100 inner iterations with a change of 2e-2 left. There a face changes its state back and forth within the step: each state gives a flux that calls for the other.

**D2 gets a hold within the step.** In a run in time a face that has changed twice in a step takes the zero gradient and keeps it until the next step. The flux of such a face is close to zero, so the temperature that it carries matters little.

**D1 is narrower:** the key needs `velocity = "zero_gradient"` on the patch, not only a velocity that is not fixed; the other choices are walls.

| Id | Quantity | Setting | Metric | Threshold | Source | Mesh | Expected | Rationale |
|---|---|---|---|---|---|---|---|---|
| O9 | the hold | O6 with gas of 600 K | `mass_error`, `energy_error`; steps that used up their inner iterations | 1e-6, 1e-5; 0 | trial | 1080 tetrahedra | met | the step that did not end |

The hot front of O6 uses `upwind`, as the duct of ADR 1780 does; `linear_upwind` on this duct is F-1697 (ADR 1782).

## Amendment 2, 2026-12-31: what the hold does when the flow really turns within a step

- **It turns once.** The face changes once. The hold needs two changes, so it does nothing, and the converged step has the state that fits its flux.
- **It overshoots.** The iterations carry the flux past zero and back, and the face changes twice. It then has the zero gradient until the step ends. If gas leaves at the end of the step, that is the right state. If gas comes in, it carries the temperature of the cell for this one step and not the given one. The next step starts from the flux that was found and gives the face the right state at its first iteration.
- **What that costs.** The flux and the enthalpy it carries are the same in the balance, so mass and energy are kept. The wrong part is the heat of the gas that came through that face in that one step, `dt * flux * cp * (T_cell - T_given)`. It gets smaller with the step, since the flux of a step in which the flow turns goes with `dt`. No warning says that a face was held; `inflow_changes` in the library counts the changes.
- **A long step** in which the flow turns and grows large gets the same treatment, with a larger error. The time step must resolve the turn, as for every implicit step.

**The mesh moves in O6 and O9:** the end of the duct goes in and out by 30 mm of its 100 mm, all inner points follow, and the flow at the opening turns with it. The opening itself does not move. An opening that moves is not checked.

## Amendment 3, 2026-12-31: the first hosted run

Run 53005596559. Every earlier test in it passes unedited, `baseline_hashes` among them (O8 for the ten files that ran). Met: O3 (1.6019 of the mass, wanted 1.6), O4 (1.9e-9, 2.1e-9), O5 (one change; none at rest), O6 (1.7e-8, 1.5e-8, 300.0 K at the opening), O9 (1.0e-8, 1.0e-8). **Not read:** O1, O2 and O7, by faults of the test. O1 and O2 stopped because a step used up its 200 inner iterations; the test asked for the tolerance of 1e-10 in every step. It now asks for a change below 1e-8 at the end of a step and prints it. O7 took the diagnostic of the case reader for a panic. The limits of the rows stay.

## Addendum, 2026-12-31: results

Hosted run 53012230384, on a branch with F-1682 and F-1695 as well.

| Row | Result | Limit |
|---|---|---|
| O1 gas only leaves | every bit | every bit |
| O2 gas only comes in | 4.1e-13 | 1e-7 |
| O3 mass after one cycle | 1.6019 | 1.6, 0.5 % |
| O4 mass; energy | 1.9e-9; 2.1e-9 | 1e-8; 1e-7 |
| O5 changes of a face | one; none at rest | 2; 0 |
| O6 mass; energy | 1.7e-8; 1.5e-8 | 1e-6; 1e-5 |
| O7 refusals | each | each |
| O8 earlier cases in the run | unedited, pass | pass |
| O9 mass | 1.0e-8 | 1e-6 |

All rows are met. **Planted fault** (the two states of a face exchanged), run 53028404119: O3 to O5 fail, as they must; O1 and O2 fail too.
