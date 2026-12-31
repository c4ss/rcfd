# ADR 1766: F-1682 registration: a flame started by a spark burns through a closed vessel on a fixed mesh

Status: **REGISTERED 2026-12-31, written before any code of F-1682 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. There is no brief file: the lead gave the task as a message. Rules: `docs/process/agent-rules.md`, version 10. The gas is that of [ADR 1693](1693-f1555-registration-a-gas-of-several-species-in-the-variable-density-solver.md) (F-1555). F-1682 is the part of F-1515 on a fixed mesh; the moving mesh stays with F-1515.

Size (agent): partial; 1; 0; 0; 300000

## In short

- The fresh gas and the burnt gas are two gases of fixed composition. The mass share of burnt gas, `c`, is the progress variable. It is carried like a species of F-1555, with a source.
- The heat needs no source: it is the difference of the enthalpies of formation, which F-1555 already carries.
- The source has a fixed shape and is scaled so that the whole flame burns `rho_u S` for each square metre of its area. The front is as thick as the mesh needs; its speed does not depend on that thickness.
- Laminar, with a speed that is a constant or a power law in pressure and fresh-gas temperature. Turbulence and the table of F-1556 follow by amendment.

## Does it need finite-rate chemistry or the moving mesh?

No. The burnt composition is the equilibrium that `rcfd-reactor` gives for the same elements (`equil.rs`), at constant volume and energy. No rate is read. Mass, elements and energy are kept because `c` only exchanges one composition for another with the same elements. So F-1555 is the only item needed. F-1514 is needed for gas that burns without a front, and F-1504 for moving walls.

What this leaves out: the burnt composition is one for the whole run. Gas burnt early at low pressure is slightly less dissociated than the composition says. The end pressure is right by construction, the way to it nearly so. A burnt state that follows pressure and temperature comes with the table of F-1556.

## Equations

`c` mass share of burnt gas; `Y_k = (1-c) Y_k,u + c Y_k,b`; `S` speed of the front relative to the fresh gas; `p` the local pressure.

**Fresh gas in front of the flame.** Its temperature `T_u(p)` lies on the isentrope of the fresh composition through the start state: `cp dT/T = R dp/p`. `rho_u = p/(R_u T_u)`. `T_b(p)` is the root of `h_b(T_b) = h_u(T_u)`, and `sigma = rho_u/rho_b`. So the start state must be uniform; heat that the fresh gas loses to a wall is not in `T_u` but is in the energy equation.

**Volume share of burnt gas:** `b = sigma c/(1 + (sigma-1) c)`, for two gases side by side at one pressure.

**Carried:**

    d(rho c)/dt + div(m c) = div(G grad c) + f W,    G = rho_u S L,    W = (2 rho_u S/L) c^2 (1-c)

*Plane flame, `f = 1`.* Insert `c = 1/(1 + exp(-x/L))`, so `c' = c(1-c)/L` and `c'' = c(1-c)(1-2c)/L^2`. Then `M c' - G c'' = c(1-c)/L [M - G/L + 2 G c/L]`. With `M = G/L` this is `2 M c^2 (1-c)/L`, which is `W` with `M = rho_u S`. The front moves at `S` exactly, whatever the density does inside it, and its thickness by the largest gradient is `4 L`. `rcfd_reactor::progress::front_speed` solves the same problem by another route (check A2).

*Curved flame.* The burnt mass grows by the integral of `f W`. For a thin flame it must grow by `rho_u S A`, with `A` the area. The surface where `b = 1/2` encloses the volume of the burnt gas, and by the coarea formula the integral of `|grad b|` over the volume is the mean area of the surfaces of constant `b`. So

    f = sum(rho_u S |grad b| V) / sum(W V),    0.8 <= f <= 20.

`f` is one number for the vessel. Without it a front of finite thickness burns too slowly while it is curved: the source sits on the burnt side, at a smaller radius, and the expanding gas thins the front. The lower bound lets the last gas at a wall burn, where `grad b` goes to zero before `c` reaches 1.

**Enthalpy.** `G` spreads the front numerically. It carries no enthalpy: the flux of energy has the conductivity of the gas only. In a plane flame the enthalpy is then uniform across the front, and no burnt gas is smeared.

**Thickness.** `L = n h/4`, with `h` the cube root of the cell volume (in 2D the root of the area), smoothed over the neighbours, and `n = flame.cells` cells across the front; or `L = flame.thickness/4`.

**Spark.** Over a stated time the ball `b = 1/(1 + exp((r-R)/L))` is formed, with the `c` that belongs to it, and a source leads `c` up to a share of it that rises linearly from 0 to 1. The enthalpy is not touched, so a spark adds no energy; it only decides where burning begins.

**Without a spark** `c = 0` everywhere, `W = 0` and `grad b = 0`: nothing burns, exactly.

## A trial before the registration

A calculation of my own in Python (shells of fixed mass, one pressure, equal constant heat capacities, `sigma = 7` at the start, constant `S`), against the integration for a thin front. Time at which the pressure rise reaches 40, 70 and 95 percent, relative error:

| Radius/L | cells per L | 40 % | 70 % | 95 % |
|---|---|---|---|---|
| 50 | 4 | 0.1 % | 1.6 % | 2.2 % |
| 50 | 1 | 0.2 % | 1.8 % | 2.4 % |
| 100 | 1 | 0.1 % | 0.3 % | 0.9 % |

With `f = 1` the time to half the rise is 8 to 14 percent too long. What is left with `f` comes from the wall: the front arrives there as a layer, not as a surface, and the error falls with `L`. The limits below use these numbers as estimates; the solver itself has not run.

## Keys

| Key | Meaning |
|---|---|
| `flame.model` | `off` (default), `progress_variable`. The gas is that of `species.<name>` with `fluid.density = "ideal_gas"`; `species.<name>.initial` is the fresh gas |
| `flame.speed` | speed of the front relative to the fresh gas, m/s, at the reference state |
| `flame.pressure_exponent`, `flame.temperature_exponent` | `S = speed (p/p_ref)^a (T_u/T_ref)^b`; 0 by default |
| `flame.reference_pressure`, `flame.reference_temperature` | 0: the start state |
| `flame.burnt` | `equilibrium_volume` (default), `equilibrium_pressure`, `given` |
| `species.<name>.burnt` | mass share in the burnt gas, with `given` |
| `flame.cells`, `flame.thickness` | cells across the front (5); a thickness in m that replaces it when above 0 |
| `flame.sparks.<name>.position`, `.radius`, `.time`, `.duration` | the ball; duration 0: the time the flame needs for the radius, `R/(sigma S)` |

Later, without a break: `flame.closure` and `flame.turbulence.*` (turbulence), `flame.table` (F-1556, file of its form 1), `species.<name>.initial_expression` beside a flame (F-1558), `dynamic_mesh.enabled` beside a flame (F-1515). Until then each is refused at its key or does not exist.

**Written out:** the field `burnt` (this is `c`) and the species as `Y_k`; in every step the monitors `flame_pressure` (volume mean, Pa), `flame_burnt_share` (of the mass), `flame_area` (m^2) and `flame_speed` (mean over the area, m/s).

**Warnings, once each:** a front with fewer than 3 cells across it, with the share of such cells; a spark whose radius is below `2 L`; a front that passes more than one cell in a step.

**Refused:** what F-1555 refuses; `initial.temperature_expression` and `species.<name>.initial_expression` beside a flame; `diffusivity` and `schmidt` of a species beside a flame (the two gases do not mix by diffusion); a flame without species, without a spark, with a speed not above 0, with a spark outside the mesh; a given burnt gas whose elements differ from the fresh ones by more than 1e-6.

## Checks

Gas for the checks with chemistry: methane and air with CO2, CO, H2O, H2, O2, N2, OH, O, H, NO in the list; 1 bar and 300 K unless said. Vessels are adiabatic unless said.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | states | two gases of fixed composition: `h`, `cp`, `R` of `rcfd-fv` against `rcfd-reactor` at 200 temperatures; `T_u` on the isentrope against its entropy; elements fresh and burnt | 1e-12; 1e-6; 1e-10 relative | tolerance table, two routes; item (elements) | 1e-15; 1e-8; 1e-12 | 100 | code verification |
| A2 | source | `front_speed` of `rcfd-reactor` with `W` and `G` gives `rho_u S` | 1e-4 relative | closed form above | 1e-6 | 100 | code verification |
| V1 | end pressure | closed box 0.1 x 0.05 m, 40 x 20 cells, a spark off the middle, burnt out: mean pressure against the constant-volume equilibrium of `rcfd-reactor` | 1 percent | item | 0.3 percent | 3 | code verification |
| V2 | kept | V1, all steps: total mass; each element; energy `sum V (rho h0 - p)` over `sum m cv T` of the start | 1e-10; 1e-10; 1e-8 | item | 1e-12; 1e-12; 1e-10 | 100 | code verification |
| V3 | heat | V1: heat set free, from the change of the thermal enthalpy and pressure, against burnt mass times heat per mass | 1e-8 relative | item (F-1515) | 1e-10 | 100 | code verification |
| P1 | plane flame | closed duct, flat spark layer at one end, boxes with 100 and 200 cells, window from 20 to 70 percent of the length: burnt mass gained over the integral of `rho_u A dt`, against `S`; and the place of `c = 1/2` against the integration of a thin front | 2 percent; 2 percent of the way | item | 0.5 percent | 4 | code verification |
| P2 | plane flame | the same on tetrahedra, two sizes | the same | item | 1 percent | 2 | code verification |
| P3 | too coarse | P1 with `flame.thickness` of 1, 2, 3, 5 and 8 cells: the speed is printed; below 3 cells there is the warning, from 3 cells on the 2 percent hold and there is none | as said | item | | | code verification |
| B1 | ball, constant speed | slender cone of a sphere of radius 0.05 m, slip sides, 200 cells along the radius, against the integration of a thin front from the same burnt mass: time at half the rise; pressure up to 90 percent of the rise, over the end pressure | 1 percent; 2 percent | trial above; item asks for the comparison and leaves the limit | 0.3; 1.0 percent | 3; 2 | code verification |
| B2 | ball, power law | the same with `S = S0 (p/p0)^-0.3 (T_u/T0)^1.8` | the same | the same | the same | | code verification |
| B3 | ball in space | a whole sphere of tetrahedra, spark in the middle, at least 20 cells along the radius: time at half the rise; end pressure | 5 percent; 1 percent | first order in `L/R` from the trial | 3; 0.3 percent | 1.7; 3 | code verification |
| N1 | no spark | the spark comes after the end of the run: `c` is 0 in every bit, `T` and `p` keep 1e-12 | as said | item; F-1555, G5 | 0; 1e-14 | 100 | code verification |
| W1 | walls | V1 with walls of 400 K: energy lost against the sum over the steps of the heat through the walls; end pressure below that of V1 | 1e-8 of the start energy | item (energy) | 1e-10 | 100 | code verification |
| K1 | every bit | G7 of ADR 1693 on `main` and on this branch; the checks of F-1555 | equal | rule 3 | equal | none | unchanged default output |
| C1 | case file | V1 from a case file with the monitors and fields; against the library | 1e-8 relative | tolerance table, two routes | 1e-10 | 100 | code verification |
| C2 | refusals, warnings | each row above, at its key | all | rule 3 | all | none | code verification |

Two sizes of mesh are in P1, P2 and B1 (also at 100 cells, printed; the error at 200 must be the smaller one).

**Planted fault,** committed as a patch: `rho_u` in the source and in `f` is replaced by the local density; P1 must fail. Run once on a gate branch: `f = 1`; B1 must fail.

**Meaning of the outcomes.** P1 or P2 missed: the front does not have the speed asked for, and the item stays open. B1 missed with P1 met: the area is wrong, and the time to the peak is not to be trusted. V1 missed with V2 met: gas stays unburnt, or the burnt composition is wrong.

## Decision

All rows met: `partial`, because the lead's task also asks for turbulence and for the table of F-1556, which is not in `main`. With both, by amendment and with their own rows, `done`. A missed row stays as an ignored test named `known_miss` with its limit unchanged.

## Sources

- F-1515 and [ADR 1664](1664-f1524-plan-fuel-flame-and-emissions.md): the acceptance. `rcfd-reactor`: `equil.rs`, `progress.rs` (ADR 0053), read.
- The plane flame, the isentrope, `b(c)` and the scaling with the area are derived above. That a flame surface per volume is the gradient of a progress variable is common in the literature on turbulent flames; no source for it was read, and none is needed for the derivation.

## Not covered

- Flames in uneven mixtures (F-1558), self-ignition (F-1559), quenching at walls (F-1565), moving walls (F-1515), measured flames (F-1557).
- Whether a real spark lights the gas. The ball is stated by the user.
- Stretch, instabilities and wrinkles of a laminar flame. A smooth front burns with `S`.
- One `f` for the vessel: with two flames of very different curvature each gets the mean correction.
- Early in a run a ball is only a few cells wide; there the pressure is still that of the start, and the time error is the one the warning on the radius speaks of.

Existing tests, goldens and mutation patches edited: none.

## Amendment 1, 2026-12-31, before any run

- **Size of a cell.** `h` is the larger of the cube root of the volume (in 2D the root of the area) and the volume over the smallest face. The second is the longest side of a brick. A flat cell at a wall has a small volume, and a front that travels along the wall crosses its long side.
- **Gas of the checks.** The invented burnt gas of ADR 1674 (`rcfd_reactor::toy::burnt_gas`): the ten species CO2, H2O, CO, H2, O2, N2, OH, H, O, NO with constant heat capacities near the real ones; the fresh gas is CO, H2 and air in the ratio of complete burning (`burnt_gas_mix`, air ratio 1). No data of a published mechanism is needed, and a thin flame in a closed vessel then has a pressure in closed form: the energy of the burnt gas is `cv_b p V_b/R_b`, however its temperature is spread. Methane is not in the list. A1 keeps the real polynomials of nitrogen, oxygen, water, carbon dioxide and hydrogen.
- **Way in.** Every check runs from a case file, and its sums are formed in the test from the written fields with the functions of `rcfd-reactor`, not with those of the solver. So the comparison of case and library in C1 falls away. C1 now holds, to 1e-8: each species against `(1-c) Y_u + c Y_b`, the monitor of the pressure against the field, the monitor of the burnt share against the fields.
- **Details that the table left open.** P1 has 2 cells across, P2 bricks of six tetrahedra with 50 and 100 bricks along the duct. The place of the front is the integral of `c` over the length. The time step is 0.025 s/m times the cell size, about 0.4 cells for each step at the start. The cone begins at 0.5 percent of the radius. The comparison of a ball begins when 1 percent of the mass is burnt.
- **The plane flame** is lit by a ball of 100 m radius over 0.8 ms, the time that the front needs for the lit part; the default, radius over speed, is meant for a whole ball.
- **`f = 1` in place of the area** is the second fault, run once; the patch is `rho_u` replaced by the local density.
- **Hash and text.** The table `flame` and `species.<name>.burnt` are left out of the content hash and of the written case text while they hold their defaults, so that every earlier case keeps both.

## Amendment 2, 2026-12-31, before any test run: refusals by name, and what comes next

**Refused by name.** A flame beside a turbulence model, a moving or sliding mesh, a mixing plane, an inlet or an outlet is refused at the key with a text that names the flame, also when the gas without a flame comes to accept it (F-1503, F-1504). Each would give a pressure that is wrong without a word. C2 has a row for each.

**Next, no code yet. Step A: a moving piston** (the rest of F-1515, with F-1504).

- The solver without species takes steps on a stretching mesh in `main`. Species and flame need: the accumulation of each mass fraction, of the energy and of the elements with the old and the new volume, with the flux through the moving faces; the size of the cells and so the thickness of the front anew in every step; the balls of the sparks anew where the mesh has moved; the work of the wall in the energy balance.
- The fresh gas keeps to its isentrope from the start state, so `T_u(p)` and the burnt composition serve as they are while walls are adiabatic. With heat loss before the spark the fresh gas is colder than that; then `T_u` has to come from the cells ahead of the front. The composition is an equilibrium at the start state; for a spark after a compression it should be the one at the state of the spark. Both belong to step A, since a compression before the spark is the usual case.
- Checks: gas pressed without a flame keeps `p V^gamma` and each species; a flame in a cylinder whose volume is a given function of time against an integration of two gases, with a constant speed; mass and elements 1e-10, energy with the work of the wall 1e-8; a wall that stands still gives the run on the fixed mesh.
- Size: two pull requests, species on a moving mesh first.

**Step B: the speed of a turbulent flame** (toward F-1557).

- A factor on `S`: `S_T/S = 1 + 0.62 (u'/S)^0.75 (l/d)^0.25` after Guelder, with `d` the thermal diffusivity of the fresh gas over `S`, or the form of Peters, `1 - 0.195 l/d + sqrt((0.195 l/d)^2 + 0.78 u' l/(S d))`. Both are read in Energies 2023, 16(6), 2590 (doi 10.3390/en16062590), equations 8 and 9, which holds them against direct simulations of Bunsen flames: at a Lewis number of 1 the first agreed best together with two others, the second gave too fast a flame. For Lewis numbers well below 1 all were too slow.
- First with one `u'` and one `l` for the vessel (`flame.turbulence.velocity`, `flame.turbulence.length`), then with the local `k` and `omega` of F-1503. How `l` follows from `k` and `omega`, and how a small flame grows into the turbulent speed, need a source that has still to be read.
- Checks: without turbulence every bit of the laminar flame; a plane flame in given turbulence at the value of the formula within 2 percent; the measured flames stay with F-1557.
- Size: one pull request with given values, one with local ones after F-1503.

Keys kept free for both: `flame.turbulence`, `flame.table` (F-1556), `flame.fuel` (F-1558). The present keys keep their meaning: `flame.speed` stays the speed without turbulence.

## Amendment 3, 2026-12-31, after the first run: the time a ball takes

**The first run missed five rows.** Hosted run 52973860972, branch at d8b80bc7a. No limit changes.

| Row | First run | Limit |
|---|---|---|
| A1 | entropy of the fresh gas 1.21e-6 | 1e-6 |
| P2 | speed on tetrahedra +10 percent, way +8.5 percent (50 bricks; the finer one did not run) | 2 percent |
| V2 | energy 1.03e-8 (mass 6.7e-14, elements 7.2e-14 are within) | 1e-8 |
| W1 | balance of the energy 1.84e-8 | 1e-8 |
| B1, B2 | no numbers: the runs on the slender cones stopped in the first steps | 1 and 2 percent |

V1 (-2.6e-7 of the end pressure), V3, C1, C2, N1, P1 and P3 are within.

**A trial of the time to burn.** A user compared a ball in a closed sphere with a calculation of a thin flame: right end pressure, wrong time. No row holds that time on a mesh of usual fineness. A case of my own with the program: a cone of a sphere of 0.05 m (sides of 0.2 of the radius), 1 m/s, a spark ball of 5 mm, the gas of the checks, the closed form of B1 for a thin flame from a point. In brackets the thin flame.

| Cells along R | across the front | front/R | burnt gas at the end of the spark, over a ball of 5 mm | 10 % of the rise (ms) | 90 % (ms) | 10 to 90 % |
|---|---|---|---|---|---|---|
| 20 | 5 | 0.25 | 5.0 | 6.25 (6.71) | 14.36 (13.06) | +28 % |
| 20 | 3 | 0.15 | 2.3 | 6.51 | 13.86 | +16 % |
| 40 | 5 | 0.125 | 1.9 | 6.57 | 13.63 | +11 % |
| 40 | 3 | 0.075 | 1.3 | 6.67 | 13.42 | +6 % |
| 80 | 5 | 0.062 | 1.2 | 6.70 | 13.34 | +5 % |
| 80 | 3 | 0.037 | 1.1 | 6.73 | 13.25 | +3 % |

**Three faults, one hiding another.**

1. *The spark ball is too heavy.* The profile `1/(1 + exp((r-R)/L))` holds `1 + (pi L/R)^2` times the volume of the ball. With `L = 0.6 R` that is five times as much burnt gas, and the flame is ahead by the time it takes to burn that. Repair: the middle of the front is placed so that the smooth ball holds the volume of the sharp one.
2. *The end at a wall is too slow.* At 75 percent of the rise a thin flame is 2 percent of the radius away from the wall. A front of 5 cells has met the wall long before; the part of `b` that has not passed the wall is missing in the sum of `|grad b|`, and the rate falls. Repair: a boundary face that the front meets head on counts with `b` times its area, until 98 percent of the volume there is burnt. A front that travels along a wall adds nothing.
3. *On tetrahedra the flame is too fast* (P2). The gradient of a cell scatters, and the sum of its sizes counts the scatter as surface. Repair: the sum takes the part of the gradient along a normal that is smoothed twice over the neighbours. In a plane front of regular cells this sum is the section exactly. On tetrahedra the smoothing alone leaves 3.5 percent in the duct of P2 with a given profile, 9 before, because the value at a wall face and the one at a skew inner face are off in the same way in all cells of a row. So the gradient takes the value at a wall face along the wall from the cell, and one correction for skew faces; then 0.7 percent are left in the duct and 0.6 at most in one eighth of a sphere. This fault makes up for the second one on tetrahedra, so a right total time there proves nothing.

The upper bound of `f` becomes 100 in place of 20. With the right mass a spark ball of `L = 0.6 R` has no burnt core, the source `c^2 (1-c)` is weak in it, and the bound of 20 held it back.

*A trial of the first two repairs* in Python (shells as in the trial before the registration, `sigma = 7`, a ball of `0.1 R`), errors against the thin flame from a point:

| Cells along R, across the front | as before: 10 %, 90 %, 10 to 90 % | repaired |
|---|---|---|
| 20, 5 | -3, +12, +29 % | +8, +5, +1.2 % |
| 40, 5 | 0, +6, +13 % | +3, +2, +0.4 % |
| 40, 3 | +2, +4, +7 % | +3, +2, +0.4 % |
| 80, 5 | +1, +3, +6 % | +2, +1, +0.1 % |

With the bound of 20 the first row is late by 45 percent.

**The other rows.** A1: the table of the isentrope has 4000 steps in place of 2000; its error falls with the square. B1, B2: the size of a cell was the volume over its smallest face; at the tip of a cone that is 0.6 m, and the front was as thick. It is now twice the largest distance from the centre of a cell to one of its faces, or the cube root of the volume if that is larger; for a brick this is the longest side as before. The cones become 0.2 of the radius wide and begin at 1 percent of it. V2, W1: the inner iterations end at 1e-11 in place of 1e-10; the error of the energy is their sum over 400 steps.

**New rows**, registered before their first run:

| Check | Quantity | Setting | Limit |
|---|---|---|---|
| B4 | time from the spark to 10 percent of the rise; time from 10 to 90 percent; burnt gas at the end of the spark over that of a sharp ball | the cone of the trial with 40 cells along the radius and 5 across the front (front/R = 0.125), against the thin flame from a point | 3 percent; 5 percent; 10 percent |
| B5 | the same two times | the same with 160 cells (front/R = 0.031) | 1 percent; 2 percent |
| B3, added | time from 10 to 90 percent | the sphere of tetrahedra | 5 percent |

The page of the case file gets a table of the front's thickness over the size of the vessel against the error, measured with the repaired solver.

**Time of a calculation.** The flame carries one equation for the composition, not one for each species: `c` is solved, the fresh gas is the rest, and the species are formed for output. So there is nothing to win there. What a user can choose is written on the page: the trial needs 12.4 inner iterations for each step at `fluid.inner_tolerance = 1e-7`, 8.0 at 1e-5 and 6.1 at 1e-4, with 10 to 90 percent times that differ by 0.1 percent; the end pressure is off by 2e-4 at 1e-5 and by 1.4e-3 at 1e-4. Later item, not begun: a mesh that is fine only where the front is (F-1682 on an adaptive mesh), which would make the front thin without a fine mesh everywhere.

**The error of mass and energy** of ADR 1693, amendment 6, goes with a flame too: monitors `mass_error` and `energy_error`, the entry `gas_balance` of the status, and "not sound" in the reason and the report above 1e-4. With a flame the mass is the sum of both gases.

## Amendment 4, 2026-12-31: what the inner iterations leave of the energy goes into the next step

**Finding.** The page advised `fluid.inner_tolerance = 1e-5`. In a user's large case the run was then marked "not sound", with a burning time that was right all the same. Our own eighth of a sphere (tetrahedra of 5 mm, radius 50 mm, 5 cells across the front) shows why:

| `inner_tolerance` | steps | energy error at 1/2 of the run | at the end | per step over the tolerance |
|---|---|---|---|---|
| 1e-4 | 144 | 5.5e-4 | 6.4e-3 | 0.45 |
| 1e-5 | 144 | 1.1e-4 | 7.3e-4 | 0.50 |
| 1e-5 | 288 | 1.8e-4 | 2.0e-3 | 0.70 |
| 1e-6 | 144 | 4.4e-6 | 6.7e-5 | 0.47 |
| 1e-6 | 288 | 1.8e-5 | 2.1e-4 | 0.71 |
| 1e-7 | 144 | 6.6e-7 | 6.9e-6 | 0.48 |

A flame raises the pressure in every step, and the inner iterations come up to it from below. What they leave has the same sign in every step, so it adds up: about half the tolerance times the number of steps. A smaller step makes it worse, although the message advised one. Also 1e-6 is not enough for 288 steps.

**D1, the remainder is handed on.** At the end of a step whose inner iterations ended by the tolerance, the energy equation is formed once more at the final values. What is left of it in a cell, `R_c`, is energy that the step has given to the cell too much. The next step takes `R_c dt_old/dt` off its right-hand side. The sum over the steps then holds the remainder of the last step only. The equations are solved with the error of continuity `C_c` taken out (`h_c C_c`), so `R_c` holds `h_m C_c` in its place, with `h_m` the mean enthalpy: in a closed vessel the sum of `C_c` is zero and the sum over the cells is then the whole error, while a uniform gas stays uniform. A step that ends at the largest number of inner iterations hands on nothing: its remainder can be large, and the run says so. Only a gas with a mixture has this term; the gas without species keeps every bit.

**D2, the message** gives the error, the limit and the likely cause. The growth of the error is summed apart for steps that ended by the tolerance and for steps that ended at `fluid.inner_iterations`. If the first is larger, the advice is a smaller `fluid.inner_tolerance`; otherwise a smaller `solver.dt`, `solver.alpha_u = 0.7` or more inner iterations.

**New rows**, registered before the code:

| Check | Quantity | Setting | Limit |
|---|---|---|---|
| E1 | largest energy error of the run | a spark in a closed box, `inner_tolerance` 1e-5, two step sizes with a ratio of 2 | 2e-5 for both |
| E2 | end pressure against the same run with 1e-9 | the coarser of the two | 1e-4 |
| E3 | the advice of the message | errors of steps ended by the tolerance; of steps ended at the largest number; both, each in turn larger | names `fluid.inner_tolerance`; `solver.dt`; the larger one. The text holds the error and 1.0e-4 |

Planted fault: without the term, E1 fails. All rows of F-1555 and F-1682 stay as registered.

## Amendment 5, 2026-12-31: the second hosted run, and a slenderer cone

Run 52987441481 (the repairs of amendment 3, before amendment 4). Met: A1, A2, V1 (-3.5e-7), V2 (1.0e-9), V3, C1, C2, N1, W1 (1.6e-9), P1, P3, B4 (+1.7 %, +1.3 %, -2.6 %). **Missed:**

| Check | Result | Limit |
|---|---|---|
| B1, B2 time at half the rise, 200 cells | +1.37 %, +1.25 % | 1 % |
| B1 pressure, 200 cells; the finer mesh the better one | 4.2 %; no | 2 %; yes |
| B5 time to 10 percent | +1.56 % | 1 % |
| P2, 50 bricks, the way of the front (its speed is met: +1.1 %) | +2.36 % | 2 % |

**The cone.** The errors do not fall with the mesh, so they belong to its shape. The cone is one cell wide with a width of 0.2 of the radius. Its flat cells stand for a curved front, and what that costs goes with the square of the width. The program shows it (from the spark, 80 cells along the radius, 5 across the front):

| Width over the radius | to 10 % | 10 to 90 % |
|---|---|---|
| 0.2 | +2.4 % | +1.6 % |
| 0.1 | +1.1 % | +0.2 % |
| 0.05 | +0.8 % | -0.2 % |

B1, B2, B4 and B5 therefore get a cone 0.05 of the radius wide. The limits stay.

**P2.** The place of the front is the integral of the mass share of burnt gas over the length. Through the front that share is not the share of the volume, which gives 1 percent on boxes too (P1). On the 50 bricks it comes on top of the 1.1 percent of the speed. The row stays missed there; the test holds that value to 2.5 percent so that it cannot grow unseen. The speed keeps its 2 percent on both meshes, and so does the way on 100 bricks.

**Amendment 4 on the eighth of a sphere** (program, same cases as its table): the energy error at the end is 3.1e-5 with 144 steps and 3.5e-5 with 288 at a tolerance of 1e-5 (before: 7.3e-4 and 2.0e-3), 4.2e-6 and 5.9e-6 at 1e-6, 2.2e-4 and 3.7e-4 at 1e-4. The inner iterations are as many as before.

## Amendment 6, 2026-12-31, before the next run: what is left at 1e-5, and cold walls

**The advice is 1e-6.** In a trial on a closed vessel of tetrahedra the energy error was 1.1e-4 at a tolerance of 1e-5, above the limit, and 2.5e-5 at 3e-6, 1.1e-5 at 1e-6. It is not the sum over the steps: on the eighth of a sphere the error stops growing when the gas is burnt, and half the step does not raise it (amendment 5). What is left is the rest of a single step, which goes into the next. The tolerance stops at the change of one inner iteration; with a slow last part of the iterations the gas is still several times that change away from the end. So the error is a multiple of the tolerance that depends on the case, 3.5 here and 11 there. The page now advises 1e-6.

**Cold walls.** The same sphere with walls of 300 K gave an energy error of 2.9e-2 at 1e-5 and at 1e-6 alike. The cause was the count of the wall heat, not the flame: ADR 1693, amendment 8. The branch has that repair now.

| Id | Quantity | Setting | Metric | Threshold |
|---|---|---|---|---|
| E4 | energy error of the run | the eighth of a sphere, walls of 300 K, tolerance 1e-6, from the program, not in a hosted test | largest `energy_error` | 1e-4 |

## Amendment 7, 2026-12-31: the third hosted run; the remainder of the energy had a wrong part

Run 52994476460 (amendments 4 and 5; numbers only). **Met now:** B1 (time -0.57 % and -0.42 %, pressure 1.2 % and 0.8 %), B2 (-0.65 % and -0.46 %, 1.9 % and 1.3 %), B4 and B5 (to 10 percent +0.002 % and -0.10 %), V1 to V3, C1, P1, P3, W1 (3.6e-11). **Missed:**

| Check | Result | Limit |
|---|---|---|
| E1 energy error with 200 and 400 steps | 3.66e-5 and 6.04e-5 | 2e-5 |
| N1 no spark: T, p | 1.1e-10, 3.6e-11 | 1e-12 |
| G5, G6 of F-1555, met without amendment 4 | 9e-12; 2.5e-8 | see ADR 1693 |
| P2, 50 bricks, way (known, amendment 5) | +2.36 % | 2 % |

E1 grows with the number of steps, so amendment 6 is wrong where it says that only the rest of a single step is left.

**Cause.** A step also leaves an error of continuity `e` in each cell (kg/s; its sum over the vessel is zero, since the mass of the vessel is held). The energy equation takes it out with the enthalpy `h` of the cell. The energy that the vessel gains by it is `sum h e`. The remainder of amendment 4 had `H e` in each cell instead, `H` the mean of `h`. That is wrong twice: its sum is zero, so `sum (h - H) e` was lost in every step; and in a uniform gas, where nothing is left over, it moves heat between the cells.

**Repair.** The remainder of a cell is that of its equation, plus its share by mass of `sum (h - H) e`. In a uniform gas both are zero. No limit changes. Planted fault: without the second part E1 fails.

## Amendment 8, 2026-12-31: amendment 7 in the program, before the next hosted run

Eighth of a sphere, 5 mm, largest energy error of the run:

| Walls | tolerance 1e-5, 144 / 288 steps | 1e-6, 144 / 288 steps |
|---|---|---|
| no heat flow, slip | 3.1e-5 / 4.3e-5 | 3.7e-6 / 4.2e-6 |
| no heat flow, no slip (288 steps to twice the time) | 3.1e-5 | 3.7e-6 |
| 300 K (the same) | 2.4e-5 | 3.8e-6 |
| 450 K (the same) | 2.7e-5 | 3.7e-6 |

The error stops growing when the gas is burnt. Without a spark the uniform gas now keeps its pressure to 2e-15 at both tolerances tried, 1e-6 and 1e-10; before it was 5e-13 at 1e-6. The limit of 1e-4 is held at 1e-5 on this sphere, by a factor of 2 to 4; the trial of amendment 6 had 1.1e-4. The advice stays 1e-6: it costs a third more inner iterations than 1e-5.

At 1e-5 the smaller step has the larger error. E1 asks for 2e-5 with two step sizes, and these numbers make a miss likely. If so it is recorded as missed.

**E4 is met** (3.8e-6). It says that the wall heat is counted. How large it is depends on the mesh: 2.84 J on 5 mm and 3.72 J on 3.3 mm in the same 30 ms.

The brief, filed on 2026-12-31: `docs/adr/briefs/f1682-spark-flame.md`.

**Wall heat on a third mesh** (added the same day): 4.43 J with cells of 2.5 mm. The steps between the meshes do not get small, so none of these numbers is the answer.
