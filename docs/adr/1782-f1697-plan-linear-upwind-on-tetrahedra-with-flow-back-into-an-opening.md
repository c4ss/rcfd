# ADR 1782: F-1697 scope: `linear_upwind` diverges on tetrahedra when gas flows back in at an opening

Status: **REGISTERED 2026-12-31, before the code** (scope first, then the cause in addendum 1).

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead.

## What was seen

The duct of ADR 1780 (0.1 x 0.015 x 0.015 m), `ideal_gas`, `pimple`, one end moving in and out by 30 mm in 0.1 s, gas of 300 K everywhere, the other end with `velocity = "zero_gradient"`, a fixed pressure and `temperature = "zero_gradient"`. All settings but the convection scheme are the same.

| `solver.convection` | Mesh (bricks of six tetrahedra) | Steps | Result |
|---|---|---|---|
| `linear_upwind` | 20 x 3 x 3 | 400 | **diverges at 0.0945 s**, while gas comes in and the end slows down |
| `linear_upwind` | 20 x 3 x 3 | 800 | **diverges at 0.0928 s** |
| `linear_upwind` | 10 x 1 x 1, 10 x 2 x 2, 20 x 1 x 1 | 400 | mass error below 1e-8 |
| `linear_upwind` with `linear_upwind_limiter = "barth_jespersen"` | 20 x 3 x 3 | 400 | 1e-9 |
| `tvd_van_leer` | 20 x 3 x 3 | 400 | 4e-10 |
| `upwind` | 20 x 3 x 3 | 400 | 1e-9 |

A smaller step does not help. The smallest case that shows it is the first row. **Until this is solved, a user with tetrahedra and flow both ways takes `linear_upwind_limiter = "barth_jespersen"` or `tvd_van_leer`.**

A former note named `tvd_van_leer` as the scheme that diverges. That was with a fixed temperature at the opening, whose own fault (ADR 1780) was in the run as well.

## What the item asks

1. Find where it starts: the cells at the opening, or the inside. Two suspects: the velocity of gas that comes in is that of the cell behind the face (`zero_gradient`), so nothing holds a disturbance that is carried in; and the unlimited gradient of a cell with boundary faces. ADR 1730 found the second kind on flat tetrahedra; these are not flat.
2. If it is the opening: a condition for gas that comes in, such as a total pressure with the direction along the normal, as `pressure_outlet` has with `backflow_direction` and `backflow_pressure` in the solver of constant density. The states of the faces from F-1696 fit.
3. If it is the gradient: whether the check can name the danger before the run, as SV323 does for flat cells.
4. A steady port on tetrahedra with `linear_upwind`, since port flow is where it will be used.

Size: not known before step 1.

## Addendum 1, 2026-12-31: the cause

Trial builds with a switch for each suspect; none of that code stays. Limited means `linear_upwind_limiter = "barth_jespersen"`.

**First cause: the momentum taken to the faces without a limiter in cells at a boundary.** In the duct above the growth sits in the cells at the opening and starts when gas comes in (sideways speed 0.5, 3.1 and 9.8 m/s at 0.07, 0.09 and 0.0925 s, 0.1 to 0.3 m/s inside).

| Change in the duct, all else `linear_upwind` | 400 steps |
|---|---|
| none; `density_scheme = "upwind"` | diverges at 0.0945 s; no change in the growth |
| gas that comes in has a velocity along the normal in place of that of the cell | runs |
| no slope, or a limited one, in the cells at faces with inflow only | runs |
| a limited slope in the cells at walls only | diverges at 0.0903 s |
| the limiter in all cells | runs |

A gap between a closing plate and its seat (2D, 800 to 880 cells, by the agent of F-1585) diverges by the same scheme without any gas coming in at an opening: there a limited slope for the momentum in the cells at walls is enough, a change at the opening is not, nor is `upwind` for energy or density. Before it ends the speed in the gap is 104 m/s, where the pressure across it can give 66. **The limiter of F-1649 cures both cases, and nothing needs to be built for this cause.**

**Second cause: gas that comes in at a fixed static pressure.** A bent port of tetrahedra, 500 Pa of total pressure across it, the opening two diameters behind the bend, so that the eddy lies in the opening:

| 2116 cells, 300 steps | static pressure for gas that comes in | total pressure |
|---|---|---|
| `linear_upwind` | diverges at 5.5 ms | diverges at 5.6 ms |
| limited | diverges at 5.2 ms | **runs** |

In the limited run a jet comes in at the opening and grows to 57 m/s, while the pressure across the port can give 29. With a fixed static pressure the gas gets its speed for nothing, and the faster it comes the more follows. With the total pressure fixed its static pressure falls as it speeds up. No limiter can see this. `tvd_van_leer` and `upwind` had no gas coming in on this mesh. On 5573 cells the limited run holds both ways.

On a port of bricks of six tetrahedra (1632 cells, 600 steps) nothing diverges, but the flow through the port swings by 40 percent over the last 100 steps with the static pressure and by 0.4 percent with the total. **So the second cause also gives wrong flows without any sign.**

A `stagnation` inlet at the opening is no way out: it takes the total pressure where gas leaves as well, and all five runs with it diverged.

## Registration, 2026-12-31, before the code and before its runs

**D1.** `boundaries.<name>.backflow_pressure = "total"`, a key that exists for `pressure_outlet`, works in the variable-density solver on a patch with `velocity = "zero_gradient"`, a fixed pressure and no `inlet`, compressible mode, `ideal_gas`. Where gas comes in, the given pressure is its total pressure: `p = p0 (T / (T + v^2 / 2 cp))^(cp / R)` with the temperature `T` of the face and `v` the mass flux over density and area, and it comes in along the normal. Where gas leaves, all is as before. At rest the two meet, so a face that turns has no jump in the pressure.

**D2.** Default `static`, as today, no bit moves. `backflow_direction` stays `normal`; `zero_gradient` together with `total` is refused, and so are `real_gas`, `low_mach` and every other condition on the patch, at the key.

**D3.** The text of a divergence in which gas came in through such an opening names the key and the limiter.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| I1 | duct of 20 boxes, no friction, gas drawn in at 50 m/s, `T` 300 K at the opening, steady state of a run in time: `p` and `u` in the cells against the isentropic formula | 1e-6 | closed form | 1e-8 | 100 | code verification |
| I2 | the same with gas leaving: fields with and without the key | same bits | D1 | same | | code verification |
| I3 | the port of bricks, 1632 tetrahedra, limited, 600 steps of 0.04 ms, `total`: spread of the inflow over the last 100 steps | 2 percent | trial | 0.4 percent | 5 | solution verification |
| I3c | control: the same with `static` | at least 10 percent | trial | 40 percent | 4 | solution verification |
| I4 | I3: steps that use up their inner iterations | at most 5 percent | trial of the round port, 0 of 600 | 0 | | what a user gets |
| I5 | the duct above with the end that moves, limited, `total`, 400 steps: `mass_error`, `energy_error` | 1e-6 | ADR 1781 | 1e-8 | 100 | code verification |
| I6 | D2: each refusal at the key | all | D2 | met | | code verification |
| I7 | earlier tests, `baseline_hashes`, case hashes unedited | pass | D2 | pass | | no regression |

**Planted fault:** the total pressure taken where gas leaves in place of where it comes in. I1 must fail.

**Not claimed:** a measured port flow, turbulence, a real gas, an opening that moves, whether two diameters behind a bend is a good place for an opening (it is not).

## Amendment 1, 2026-12-31, before the code and the runs of rows I8 and I9

**Fault in the test of I1.** In hosted run 53028404119, with the planted fault in, I1 passed. Its measure took the largest deviation with a function that skips not-a-number, so a run that diverged would count as exact. That the faulty run diverged is an inference until the next hosted run. The test now fails when the change of a step is not finite. The limit stays. The fault made I2 fail in that run, which I2 was not meant to show. Until I1 fails with the fault, the fault counts as not caught.

**D4. Two hints before a run**, severity `info`, shown where the rules are shown and never as a warning. Both need `density = "ideal_gas"`, `mode = "compressible"`, `algorithm = "pimple"` and an opening: `velocity = "zero_gradient"`, `pressure = "fixed"`, no `inlet`.

- **SV324**, at `boundaries.<name>.backflow_pressure`: it is `static`, so nothing bounds the speed of gas that may come in there. Fix `total`. It cannot know whether gas will come in, and says so.
- **SV325**, at `boundaries.<name>.temperature_inflow_only`: `temperature = "fixed"` at a value more than 5 percent away from `initial.temperature` and the key is off, so gas that leaves is held at that temperature too. Fix `true`. Not with a temperature given by an expression or a table, whose value the rule does not know.

| Row | Check | Limit | Kind |
|---|---|---|---|
| I8 | the duct of ADR 1780 with cold gas outside and hot inside: both hints, as `info`, with their fixes; each goes away when its fix is set; none for a steady run, `low_mach`, `real_gas`, a wall, an inlet, or (SV325) a temperature 1 percent away | all | code verification |
| I9 | with the hints the list of warnings of the same case is the one without them, and earlier tests of the rules pass unedited | same | no regression |

**Planted fault:** SV324 also with `total`. I8 must fail.

## Addendum 2, 2026-12-31: by hand with a turbulence model and with meshes that change

The solver of this branch has no turbulence model. A local merge with the branches of F-1503 and F-1585 (k-omega SST, a mesh in motion, `[dynamic_mesh.meshes]`) was run by hand, `linear_upwind` limited, one run each. Not tests, and no limits were set before.

| Case | `backflow_pressure` | Result |
|---|---|---|
| round port, 2116 tetrahedra, SST, 300 steps | `total` | runs; mass 3e-8, energy 5e-8 |
| the same | `static` | diverges at 8.2 ms; the message names the opening and the key |
| port of bricks, 1632 tetrahedra, SST, 600 steps: spread of the flow over the last 100 steps | `total` | 1.5 percent |
| the same | `static` | 13.7 percent |
| a plate that closes on its seat and opens again, twice open, 22 mesh changes, both ends open, a pressure that swings by 2500 Pa, 1358 steps, laminar | `total` | runs; mass 8e-10, energy 2e-7 |
| the same with SST | `total` | runs; mass 1e-9, energy 2e-7 |
| the same, laminar and SST | `static` | runs; energy 2e-7 |

So the key works with SST and on a mesh in motion, as long as the opening itself is at rest. Gas that comes in brings `k` and `omega` of the cell behind the opening, since an opening has a zero gradient for both; no value for the outside can be given. When the mesh changes, the conditions as given go to the new mesh and the state of the faces follows from the flux there; that part belongs to the merge and has no test yet.

**A miss to expect in I4.** On the port of bricks, 312 of 600 steps used up their 100 inner iterations with `total`, laminar (limit 30). The estimate of 0 came from the round port. The mass was still kept to 4e-7. The row stays as registered.

Two more runs of the plate, both with gas of 900 K at the start, 300 K given for gas that comes in (`temperature_inflow_only`) and `total`: laminar mass 3.7e-6, energy 4.5e-5; SST 3.0e-6 and 5.5e-5. They run to the end and stay below the 1e-4 from which a run is called not sound, but by a factor of 2 only; 32 and 25 of 1358 steps used up their inner iterations.

## Amendment 2, 2026-12-31, before the code and the runs of rows I1 and I10

**I1 has never held.** Hosted run 53031319438 printed for the program as it stood `p 0.00e0, u 0.00e0, T 9.97e-1`: the run had diverged in its first step and the measure had skipped every value that is no number. So the sentence of amendment 1, that a diverged run would count as exact, describes what had happened to the correct program too. Two causes, found by hand:

1. **The start of the test.** The end of the duct goes from 0 to 50 m/s within the first step of 1 ms. That run diverges with `static` as well, so the key is not the reason; with steps of 0.1 ms, or with 20 m/s, it runs. The test now lets the speed grow over 50 steps of 1 ms and runs 300 steps. The steady state, the measure and the limit of 1e-6 stay. I2 has the same start and 60 steps in place of 20.
2. **A fault in the code.** With such a start the run settles at 98601.2 Pa where the formula gives 98561.6 Pa. The speed `v` of D1 was made from the mass flux with the density at the *total* pressure, not at the pressure of the face, so it was 1.4 percent too low and the drop of the pressure 2.8 percent too small at 50 m/s. The error of the drop grows with the square of the speed.

**D1, made exact.** `p` and `v` hold together: `p = p0 (T / (T + v^2 / 2 cp))^(cp / R)` and `v = G R T / p` with the mass flux per area `G` of the face. The largest `G` that this pair allows lies at `v^2 = 2 cp T (gamma - 1) / (gamma + 1)`, just below the speed of sound; an iteration that asks for more gets the pressure of that point.

| Row | Check | Limit | Source of the limit | Estimate | Kind |
|---|---|---|---|---|---|
| I10 | I1 at 200 m/s, where the old density would leave the drop of the pressure about a third too small | 1e-6 | closed form | 1e-8 | code verification |

The planted fault stays; I1 must fail with it, now with a start that the program without the fault survives.

**What it touches.** The spreads and balances of the addenda were made with the fault in. The ports there have about 30 m/s at the opening, so the drop was about 1 percent off; the rows I3 to I5 are run again with the repair.

## Addendum 3, 2026-12-31: what I4 means and what helps, by hand

Port of bricks, `total`, limited, 24 ms, the program with the fault of amendment 2 in. "Full" counts the steps that used up their inner iterations; the spread is that over the last 4 ms.

| Change against the row | Full, laminar | Spread | Full, SST | Spread | Inner iterations a step, laminar |
|---|---|---|---|---|---|
| none: 0.04 ms, at most 100 | 312 of 600 | 0.3 percent | 256 of 600 | 1.5 percent | 59 |
| `inner_iterations` 300 | 309 of 600 | 0.3 | 250 of 600 | 1.5 | 163 |
| `alpha_u` 0.7 | 213 of 600 | 1.0 | 238 of 600 | 0.6 | 46 |
| `dt` 0.02 ms | **0 of 1200** | 0.3 | **0 of 1200** | 1.7 | 7 |
| `dt` 0.01 ms | 0 of 2400 | 1.9 | 0 of 2400 | 1.7 | 5 |
| `convection = "upwind"` | 0 of 600 | 0.1 | 0 of 600 | 0.0 | 5 |

- **All of the last 100 steps, from which the 0.3 and 1.5 percent were read, are steps at the limit**, so those figures came from steps that do not solve their equations (largest changes left 1e-4 in speed, 5e-4 in pressure, 3e-3 in temperature). With 0.02 ms every step ends, and the spread is 0.3 and 1.7 percent, the mean flow 0.1 percent (laminar) and 1.2 percent (SST) from the earlier one. So the statement of I3, below 2 percent, does not rest on the unsolved steps. With 0.01 ms the laminar spread is 1.9 percent, close to the limit: the flow behind this bend is not quite steady.
- More inner iterations do not help here: the change stops falling and stays. Half the time step helps and costs less, 7 iterations a step in place of 59.
- `inner_tolerance` 1e-4 also takes the number down, to 7, but only by calling a step ended that is not; the check of ADR 1725 then says that the values in time are wrong by 7 percent.

The row I4 stays missed in hosted run 53031319438 with 312 (limit 30); I3 has 0.26 percent, I3c 28 percent, I5 2.4e-9 and 3.0e-9 there. The page now says what a user sees and does; the message `gas_steps_open` names the time step first.
