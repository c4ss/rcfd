# ADR 1785: F-1730 registration: chemistry with hundreds of species is integrated in minutes

Status: **REGISTERED 2026-12-31, before any code or run.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under version 10 of the [agent rules](../process/agent-rules.md).
Parents: ADR 1768 (F-1684: one ignition delay with 878 species does not end within 90 minutes) and [ADR 1767](1767-f1683-registration-the-mechanism-reader-takes-rates-tabulated-over-pressure.md).

Size (agent): done; 1; 0; 0; 400000

## Question

The integrator factorises a dense matrix with three rows for each species, because its method has three stages. With 878 species one factorisation takes 13 s. How is that brought to milliseconds without another method and without changing a run of today?

## Method

1. **One real and one complex system.** The inverse of the coefficient matrix of the three-stage Radau IIA method has one real eigenvalue and one complex pair. A change of variables splits the system of `3n` rows into a real and a complex one of `n` rows each.
   (Van der Houwen and de Swart 1996, CWI report NM-R9616, section 1.1, read; they name RADAU5 of Hairer and Wanner as the code that does it. Brugnano, Iavernaro and Magherini, arXiv 1302.1037, read in part. The preprint of Hairer and Wanner refuses automated access and was not read.)
   Eigenvalues and eigenvectors are calculated from the coefficients in the code; no table is copied.
2. **Derivatives from the rate laws**, instead of one evaluation of all rates for each species.
3. **Total concentration as an extra unknown.** A third body couples a reaction to all species and would fill its rows.
   Written with the total amount `s = sum(Y/W)` as an unknown of its own, only the species with an efficiency other than one remain. Temperature and `s` are then the only full rows and columns, and they come last. The derivatives stay exact; nothing is left out.
   (Curtis, Niemeyer and Sung, arXiv 1809.01029, section 3.4, read: the same pattern of entries, with full rows and columns for the temperature and one thermodynamic variable, after Schwer and others, not read. The extra unknown is my own way to it.)
4. **Sparse factors with a fixed order.** The order is found once for each mechanism by minimum degree on the pattern of the matrix and its transpose, which is what a diagonal Markowitz order is for such a pattern. There is no pivoting, so the pattern of the factors is known beforehand.
   (Davis, Rajamanickam and Sid-Lakhdar, "A survey of direct methods for sparse linear systems", 2016, section 8.4 and the part on static pivoting, read in part; Damian and others 2002, the KPP paper, section 3.3.2, read in part: a diagonal Markowitz order for chemistry.)
   A pivot that is zero or not finite ends the step, which is then tried again with half the length. The iteration also checks every step by its own convergence.

Not copied and not read: the source of any other program.

## Operation counts, before any code

Counted with a script from the mechanism files alone (minimum degree, two full rows and columns).

| | GRI-Mech 3.0 | C3MechCore 4.2.0 | Livermore iso-octane |
|---|---|---|---|
| Species, reactions | 53, 325 | 118, 1020 | 878, 3796 |
| Filled entries of the derivatives | 45 % | 25 % | 2.4 % |
| Entries of the factors | 1745 | 5064 | 38792 |
| Operations, three stages dense (today) | 3.0e6 | 3.1e7 | 1.2e10 |
| Operations, real and complex dense | 5.5e5 | 5.8e6 | 2.3e9 |
| Operations, real and complex sparse | 1.6e5 | 6.6e5 | 8.9e6 |
| Fewer operations than today | 19 times | 47 times | 1400 times |

**Time limit for one ignition delay with 878 species: 120 s**, on the maintainer's computer, one thread, low priority. Derived: 1500 steps, each with a new factorisation (8.9e6 operations at a slow 5e8 per second, 18 ms), 15 evaluations of the rates (0.18 ms each) and the solves (0.3 ms each) make about 35 s; three times that, and some, for a busy computer.
Memory: the factors need 1.2 MB, the kept states about 10 MB. Limit 0.2 GB.

## Which runs use it

`run_batch` uses the new way for **more than 200 species**, and the case key `reactor.matrix` (`"auto"`, `"dense"`, `"sparse"`; only for `constant_pressure` and `constant_volume`) chooses either way.
The largest mechanism that any test, case or data manifest of the repository uses has 118 species, so none of today's runs changes. The threshold is there for that proof, not because the new way begins to pay there; where it does is measured and reported.
The stirred reactor, the plug flow and the reduction during a run stay dense in this item.

## Checks

| Row | Check | Limit |
|---|---|---|
| S1 | derivatives against central differences of the whole right-hand side, for a small mechanism with every rate form (three-body, fall-off with and without Troe, one named partner, pressure table, forward orders, own reverse rate), at constant volume and constant pressure | 1e-5 of the largest entry of the row |
| S2 | the split solution put back into the full system of three stages | 1e-10 relative |
| S3 | synthetic mechanism of 602 species, exact by construction (below), `auto`: mole fractions and temperature against the closed form, relative tolerance 1e-9 | 1e-6 of the largest mole fraction; 1e-6 of the temperature |
| S4 | GRI-Mech 3.0, methane and hydrogen, and C3MechCore, propane: ignition delay new against dense, default tolerances | 1e-4 relative |
| S5 | the same runs: internal energy over the heat released, and the elements | 1e-5; 1e-9; neither more than ten times that of the dense way |
| S6 | GRI-Mech 3.0 and C3MechCore: time of both ways, and of GRI-Mech cut down to hydrogen; the crossover | reported |
| S7 | runs of today (batch, stirred reactor, flame with GRI-Mech 3.0; propane batch) before and after | equal bits |
| S8 | Livermore mechanism, iso-octane and air, ratio 1.0, 900 K, 40 atm, constant volume, as in ADR 1768: time, memory | 120 s, 0.2 GB |
| S9 | S8 again with a relative tolerance ten times smaller: delay; energy and elements of S8 as in S5 | 1 percent; 1e-5; 1e-9 |
| S10 | flat flame, see below | reported |

**Synthetic mechanism:** a chain `S0 -> S1 -> ... -> S599` of species with equal molar mass and heat capacity, every link with the same rate, alternately through any third body and through a catalyst, and an inert gas with its own efficiency. The amounts are then those of a Poisson distribution, and the temperature follows the mean number of links passed.
It was chosen over a real mechanism for the hosted test because its answer is known, it has no licence, and it needs no download. The real chemistry is tested on the two open mechanisms, and once by hand on the Livermore one.
The Livermore files are a local input only: neither they nor parts of them are added, since the mechanism file names no licence of its own.

**Planted fault:** the derivative to the total concentration is left out for three-body reactions. S1 must fail.

## The flat flame, counted

For each node the solver takes `n + 1` evaluations of the rates for the derivatives, and eliminates a full block of `n + 2` rows: about `4.7 (n + 2)^3` operations. Diffusion couples each species to its neighbours, so the blocks fill whatever the chemistry looks like.

| | GRI-Mech 3.0 | Livermore |
|---|---|---|
| Elimination for one node | 7.8e5 | 3.2e9 |
| 150 nodes, one factorisation | 1.2e8 | 4.8e11 |

So the derivatives from the rate laws can save the first part, and the sparse factors save nothing by themselves. S10 measures on GRI-Mech 3.0 the time of both parts for one node and the time of the new derivatives. The flame solver itself is not changed here.

## Addendum 1 (2026-12-31): first runs, two faults of mine, and what the second run adds

This record was first written under the number F-1700, which another item already had. Only the number was changed.

Hosted runs 53010270550 and 53013538342 (Ubuntu 24.04), and runs of the Livermore mechanism on the maintainer's computer (one thread, low priority). No limit is changed.

**A wrong derivative that S1 did not find.** Livermore's file writes `A + A`, and the reader keeps that as two entries of `A`. My derivative then took out both factors `[A]` of the rate at once, so it lost a factor of the concentration. GRI-Mech 3.0 writes `2A`, and S1 had no such reaction, so every check on it passed.
With the fault the ignition delay did not end: after 100 s and 6239 steps the calculation was at 0.27 ms of 4.65 ms, and 8406 steps had failed. Every entry now has its own derivative. The delay then took 815 steps.
A first repair, rates that take concentrations below zero as they are, did not help and was taken out again.
S1 gets a second mechanism in which every reaction lists a species twice. Adding one such reaction to the first mechanism was tried and is not enough: beside faster reactions the fault stays below the limit.

**S2 missed at first: 1.1e-8, limit 1e-10.** (In the first run it showed 1. That was the test: one of its right-hand sides was zero for an inert species, so rounding was divided by itself. They are now never zero.)
The cause was narrowed down with a script outside rcfd, on 200 made-up systems of six unknowns with rates up to 1e11 and a step of 1e-4 s:

| Way | Largest residual |
|---|---|
| Split into modes, no pivots, without the unknown `s` | 1.7e-12 |
| The same with the unknown `s` | 4.4e-11 |
| The same, corrected once with its residual | 7.1e-14 |

So the split itself is exact enough, and the elimination without pivots loses digits once `s` is an unknown. Correcting a solution with its residual is the usual repair where pivots are given up. It is built in and costs one more solve and one product with the matrix each time.

| # | Second run | Limit |
|---|---|---|
| S1 | also for the mechanism with species listed twice; the derivatives before the correction must fail there | 1e-5 |
| S2 | as registered | 1e-10 |
| S3 to S7, S10, planted fault | again, since the solver changed | as registered |

## Addendum 2 (2026-12-31): second run and decision

Hosted run 53016744290 (Ubuntu 24.04, every step green) for S1 to S7 and S10. S8 and S9 ran on the maintainer's computer with the same code: one thread, low priority, other programs running.

| # | Result | |
|---|---|---|
| S1 | 3.6e-10; species listed twice 7.5e-11 (limit 1e-5) | met |
| S2 | 2.0e-15 (limit 1e-10) | met, after the miss of addendum 1 |
| S3 | mole fractions 1.6e-12 of the largest, temperature 6e-14; 3.0 s for 3635 steps with 602 species | met |
| S4 | delay new against dense: methane 6e-13, hydrogen 1.2e-7, propane 2.5e-9 (limit 1e-4) | met |
| S5 | energy at most 3.0e-11, elements at most 1.7e-15; at most 2.6 times those of the dense way | met |
| S7 | six runs of today, among them a stirred reactor and a flame: equal bits | met |
| S8 | 9.5 s (limit 120 s), 815 steps, 0.03 GB (limit 0.2 GB); the delay is 4.651 ms | met |
| S9 | delay with ten times smaller tolerances: 2e-9 away; energy of S8 3.2e-6, elements 2e-15 | met |
| Planted fault | S1 fails, 2.3e-3 | caught |
| The derivatives before the correction | S1 with species listed twice fails, 0.97 | caught |

S8 took 3.6 s before solutions were corrected with their residual. How much of the difference is the correction and how much the busy computer was not separated.
The energy of S8 is the same with smaller tolerances, so it does not come from the integration. Its cause was not looked for; it is within the limit.
The delay itself is not compared with a measurement here. That is a part of F-1684.

**S6, time for one ignition delay, seconds:**

| Mechanism | Species | Dense | Sparse | Dense over sparse |
|---|---|---|---|---|
| GRI-Mech 3.0 cut down to hydrogen | 10 | 0.009 | 0.007 | 1.3 |
| GRI-Mech 3.0 without nitrogen chemistry, methane | 36 | 0.275 | 0.086 | 3.2 |
| GRI-Mech 3.0, hydrogen | 53 | 0.320 | 0.061 | 5.2 |
| GRI-Mech 3.0, methane | 53 | 0.547 | 0.121 | 4.5 |
| C3MechCore 4.2.0, propane | 118 | 4.338 | 0.438 | 9.9 |

**The crossover** lies at or below about 10 species: there both ways take nearly the same time, and no smaller mechanism was measured. `"auto"` stays at more than 200 species all the same, because that is what keeps the digits of today's runs.

**S10, the flat flame, GRI-Mech 3.0, 150 nodes, microseconds for one node:**

| Part | Time |
|---|---|
| All derivatives of a node, as today | 736 |
| of it the chemistry, by `n + 1` evaluations of the rates | 536 |
| Elimination of its block | 79 |
| Derivatives of the chemistry from the rate laws (new, not used by the flame) | 67 |

A factorisation of the flame would go from 815 to about 346 microseconds for each node, 2.4 times faster, if the flame took its derivatives from the rate laws. This is derived from the parts and not measured as a whole. For 878 species the count above says that the elimination of full blocks is then the obstacle, 4.8e11 operations for one factorisation; the sparse factors do not help there.

**Decision:** `done`. Every registered limit is met, S2 after a repair, and today's runs keep their bits.
Not covered: the stirred reactor, the plug flow, the reduction during a run and the flame still use full matrices.

Size, actual: done; 1 registration; 0 heavy runs beyond S8 and S9; 0 questions; bytes read not counted.
