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
