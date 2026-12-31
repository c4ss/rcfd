# ADR 1786: F-1729 scope: the wall heat of a flame that reaches a cold wall

Status: **SCOPE 2026-12-31. No limits registered, no code.**

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead.

## The question

A ball of flame that burns out in an eighth of a sphere with walls of 300 K loses 2.8, 3.7 and 4.4 J on cells of 5, 3.3 and 2.5 mm. The energy balance closes on each mesh, so the heat is booked rightly, but it is not settled. What does it take to call it right?

## The published case

W. M. Huang, S. R. Vosen, R. Greif, *Heat transfer during laminar flow flame quenching: effect of fuels*, Lawrence Berkeley Laboratory, LBL-20863, 1985, open at <https://escholarship.org/uc/item/8gs632vq>. A flat laminar flame runs into a cold wall in a closed chamber near 1 atm. The report gives measured wall heat and a computation in one direction with two-step chemistry. Two scales order all of it:

- heat flow `q_c = rho_u S cp (T_b - T_u)`,
- time `t_c = alpha / S^2`, and with it the length `l = alpha / S`.

`alpha` is the diffusivity of the gas at the wall, `S` the flame speed, `u` fresh, `b` burnt. From its Table II, read from the picture of the page:

| Mixture | `T_u`, `T_b` (K) | `S` (cm/s) | `t_c` (ms) | `q_c` (MW/m2) | peak / `q_c` measured | computed there |
|---|---|---|---|---|---|---|
| propane, equivalence ratio 1.0 | 307, 2250 | 42.1 | 0.108 | 1.590 | 0.350 | 0.350 |
| propane, 0.9 to 1.2 | | | | | 0.325 to 0.354 | 0.307 to 0.382 |
| ethylene, 0.8 to 1.2 | | | | | 0.308 to 0.351 | 0.294 to 0.347 |

The time from half the peak to the peak is 1.67 to 2.17 `t_c` measured. The report gives 5 % scatter of the heat flow from run to run. **The case to check against: the peak is about one third of `q_c`.** It says nothing of the heat after the peak in numbers, nothing at high pressure and nothing with turbulence.

## Measured: the equations in one direction

A script of its own (not the solver) at constant pressure, mass as the coordinate, Lewis number 1.

| Flame | Law of the conductivity | peak / `q_c` | heat in 10 `t_c` | heat in 30 `t_c` |
|---|---|---|---|---|
| burns only above an ignition temperature (30 % of the rise), so it goes out near the wall | `T^0.7` | 0.38 to 0.39 | 2.4 | 5.0 |
| the same | constant | 0.33 | not run | not run |
| speed given up to the wall, front of 5 cells, cell 1 `l` | `T^0.7` | 0.49 | 3.0 | 5.6 |
| the same, cell 0.2 `l` | `T^0.7` | 1.03 | 3.1 | 5.3 |
| the same, cell 0.1 `l` | `T^0.7` | 1.32 | 3.1 | 5.3 |

Heat is in units of `q_c t_c`. The first row stands for the published case; its 0.39 is 10 % above it.

**The flame with a given speed has no peak that settles.** Its front is a number of cells thick, it burns up to the wall and does not go out, so finer cells bring hot gas ever closer to the wall. The total heat does settle, at cells of about 1 `l`.

With a front of a fixed thickness `d` in place of a number of cells, and the wall resolved:

| `d / l` | 5 | 7 | 10 | 14 | 20 |
|---|---|---|---|---|---|
| peak / `q_c`, `T^0.7` | 0.49 | 0.41 | **0.34** | 0.28 | 0.23 |
| peak / `q_c`, constant conductivity of the fresh gas | 0.33 | 0.28 | 0.23 | 0.19 | 0.16 |
| heat in 30 `t_c`, `T^0.7` | 5.5 | 5.5 | 5.4 | 5.3 | 5.0 |
| heat in 30 `t_c`, constant | 4.0 | 3.9 | 3.9 | 3.8 | 3.6 |

At `d = 10 l` the peak is 0.34 for cells of 0.1, 1 and 3 `l` alike.

## Measured: the program of today

A tube of one cell across, the flame starts 2.4 mm before a wall of 300 K, a long rest of the tube keeps the pressure within 9 %. `S` 0.42 m/s, one conductivity of 0.03 W/m/K, `l` = 61 um, front of 5 cells.

| Cells near the wall | cell / `l` | peak / `q_c` | heat in 10 `t_c` |
|---|---|---|---|
| 0.4 mm | 6.5 | 0.19 | 0.71 |
| 0.2 mm | 3.3 | 0.32 | 1.51 |
| 0.1 mm | 1.6 | 0.52 | 2.13 |
| 0.05 mm | 0.8 | 0.84 | 2.44 |
| 0.4 mm, thin layers from 0.02 mm at the wall | 6.5 | 0.33 | 0.70 |
| 0.2 mm, layers from 0.02 mm | 3.3 | 0.47 | 1.84 |
| 0.2 mm, layers from 0.01 mm | 3.3 | 0.48 | 1.85 |
| 0.1 mm, layers from 0.02 mm | 1.6 | 0.67 | 2.28 |
| 0.05 mm, front of 10 cells in place of 5 | 0.8 | 0.67 | 2.31 |

Half the time step changes none of the two 0.2 mm rows by more than 0.002. The run with cells of 0.025 mm did not finish: its steps did not converge.

Tetrahedra on the same stations, with a shorter rest of the tube and so a pressure that rises by 28 to 34 %, which raises the numbers by itself. They are not to be compared to better than that.

| Stations | peak / `q_c` | heat in 10 `t_c` |
|---|---|---|
| 0.4 mm | 0.32 | 1.68 |
| 0.2 mm | 0.54 | 2.21 |
| 0.1 mm | 0.85 | 2.48 |
| 0.2 mm, thin at the wall from 0.02 mm | 0.77 | 2.37 |

## What follows

1. **Thin layers alone do not make it right.** They settle the conduction, but the peak then hangs on how thick the front is.
2. **A mesh cannot carry it in a real vessel.** `l` is 60 um at 1 bar and falls about as one over the pressure. Cells of 1 to 3 `l` in the whole volume are out of reach, and today's cells of millimetres are 20 to 100 `l` or more.
3. **One conductivity is the smaller error today and the larger one later.** Taken at the fresh gas it lowers the peak by about 30 % and the heat by about 28 %. The cells of today change the heat by a factor of 2 to 3. Once the mesh error is gone, the conductivity is what is left.
4. A total that agrees on two meshes is not enough to call it right: with a front in cells the peak may still be wrong.

## Proposed order

1. **Conductivity that follows the temperature** for gases of species, as a key, default as now. It is useful beside flames as well.
2. **A wall law for a flame that has reached a wall**: in a cell at the wall that is larger than the layer of cooled gas, the heat flow comes from the known answer of a hot gas beside a cold wall since the flame arrived, capped at one third of `q_c`. It needs one number per wall face, the time since the flame came. To be checked against the tube on cells of 1, 5, 20 and 100 `l`: peak and heat in 10 and 30 `t_c`.
3. Say in the run when the cells at a cold wall are larger than 3 `l` and no law is on: the wall heat is then not settled.

The law is laminar. With a moving charge the flow sets the wall heat, and that belongs to a separate item with a source of its own.

## Not shown

The published heat after the peak (only as a curve in the report); any pressure but 1 bar; walls that warm up; Lewis numbers other than 1; the runs with the program use a gas of invented heat capacities, so only the ratios count.

## Step 1, registration 2026-12-31, before its code and its runs: a conductivity that follows the temperature

The branch now stands on F-1682 (ADR 1766).

A gas without species has it already, through `fluid.viscosity_model = "sutherland"` and `fluid.prandtl`. A gas of several species must be given `fluid.conductivity`, and that is one number for every temperature.

**D1.** Two keys: `fluid.conductivity_exponent` (0) and `fluid.conductivity_t_ref` (300 K). `k = conductivity (T / conductivity_t_ref)^conductivity_exponent`. With 0 the conductivity is the constant of today, in the same bits.

**D2.** The law holds for a gas with species and without. An exponent without `fluid.conductivity` is refused at the key, since the conductivity then comes from the viscosity; so are `real_gas` and a gas of constant density.

**D3.** The exponent is the user's. For air the page names 0.7, with which the scope above was measured; Sutherland's law for the viscosity of air at a constant Prandtl number rises between 300 and 2250 K as `T^0.63` on average (by a factor of 3.57 over a temperature ratio of 7.5). Viscosity and the diffusion of species do not follow it: they have keys of their own.

| Row | Check | Limit | Source of the limit | Estimate | Kind |
|---|---|---|---|---|---|
| K1 | gas at rest between walls of 300 and 900 K, exponent 0.7, steady heat flow against `k0 (T2^1.7 - T1^1.7) / (1.7 T0^0.7 L)`, 40 cells | 1e-3 | closed form; second order on 40 cells | 1e-4 | code verification |
| K2 | the order of that error over 10, 20 and 40 cells | at least 1.8 | the scheme | 2.0 | code verification |
| K3 | exponent 0 with any `conductivity_t_ref`: fields of a run against those without the keys; earlier hash tables | same bits | D1 | same | no regression |
| K4 | a closed box of a gas of two species at 900 K with walls of 300 K, exponent 0.7, 20 steps: `energy_error` | 1e-6 | ADR 1693 has 1e-9 to 1e-6 for such boxes | 1e-8 | code verification |
| K5 | the tube of the scope, front of 5 cells: heat in 10 `t_c` with 0.7 over that with 0, cells of 0.1 and of 0.05 mm, against the script in one direction (1.22 and 1.34) | 0.08 each | the script has constant pressure, the tube 9 % more | 0.04 | by hand, two programs against each other |
| K6 | D2: each refusal at its key | all | D2 | met | code verification |

**Planted fault:** the exponent taken from the temperature of the owner cell alone in place of the face. K1 or K2 must fail.

**Not claimed:** that the wall heat of a flame becomes right with it. Point 2 of "What follows" stands: a real vessel cannot be meshed for it.

## Addendum 1, 2026-12-31: a second source, with higher pressure

J. Sotton, B. Boust, S. A. Labuda, M. Bellenoue, *Head-on quenching of transient laminar flame: heat flux and quenching distance measurements*, Combustion Science and Technology 177 (2005) 1305-1322, doi 10.1080/00102200590950485. A stoichiometric methane-air flame runs into a wall in a closed chamber. **Only its abstract was read, and that through a search page: the publisher refused the text.** From there:

| Pressure | 0.05 MPa | 1.7 MPa |
|---|---|---|
| largest wall heat flow | 0.35 MW/m2 | 2.3 MW/m2 |
| the same over the power of the flame | about 0.3 | about 0.2 |
| distance from the wall at which the flame goes out | 0.43 mm | 0.016 mm |

So the share of one third in LBL-20863 near 1 atm falls only a little over a factor of 34 in pressure. A cap of the wall law at one third is right at 1 bar and up to half too high at 17 bar.

The same group: B. Boust et al., Combustion and Flame 149 (2007) 286-294, doi 10.1016/j.combustflame.2006.12.019, a formula for that distance from the heat flow, checked at 0.05 to 0.35 MPa within about 20 percent; also known here only from its abstract. W. M. Huang, R. Greif and S. R. Vosen, *The effects of pressure and temperature on heat transfer during flame quenching*, SAE, 1987, measured the largest heat flow of propane-air against pressure; no open text was found.

**Before the wall law is registered**, the text of Sotton et al. has to be read, for the values between the two ends and the state of the fresh gas at each. If it cannot be had, the two ends above are the check, with the 5 to 20 percent of the measurements, and the law says so.

## Addendum 2, 2026-12-31: first results of step 1, with the program by hand

K1 and K2 in advance of their hosted run: the heat between plates of 300 and 900 K is off by 2.2e-3, 5.6e-4 and 1.4e-4 on 10, 20 and 40 cells, order 2.0. The mesh of the test is one cell thick, whatever its number of cells, so the test divides by the heat with a constant conductivity, which these cells have exactly. The limits stay.

**K5,** heat in units of `q_c t_c`:

| Cells | constant | exponent 0.7 | ratio | script | limit | |
|---|---|---|---|---|---|---|
| 0.1 mm, heat in 10 `t_c` | 2.13 | 2.91 | 1.37 | 1.22 | 0.08 | **missed** |
| 0.05 mm, heat in 10 `t_c` | 2.45 | 3.40 | 1.39 | 1.34 | 0.08 | met |
| 0.1 mm, peak | 0.52 | 0.74 | 1.41 | 1.30 | none | |
| 0.05 mm, peak | 0.85 | 1.18 | 1.38 | 1.36 | none | |

The two agree on the finer mesh. On the coarser one the script has cells of equal mass and the tube cells of equal size, which are not the same mesh in hot gas; that this makes the difference is a guess and was not tested. The other burnt temperature of the tube (2011 K for 2250 K) does not: it moves the ratio of the script by 0.01. At 0.05 mm the time step had to be 0.3 of the rule used before; with the larger step both runs diverged when the flame reached the wall, the one with the constant conductivity too.

So the constant conductivity takes 27 to 28 percent off the heat, as the scope said. The peak still does not settle with the mesh, with either law.
