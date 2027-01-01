# ADR 1668: F-1556 registration: a flat premixed flame with full chemistry, and a table of flame speeds

Status: **REGISTERED 2026-12-27, written before any code of F-1556 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under version 10 of the [agent rules](../process/agent-rules.md). F-1556 is planned in ADR 1664, which is not on main yet, so its text is repeated here.

Size (agent): partial; 1; 0; 1; 600000

## The brief

F-1556: `rcfd-reactor` computes the steady flat flame that travels freely into a premixed gas, with a mechanism file and transport data read from a file. It gives speed, thickness and burnt state, and a table of
them over pressure, unburnt temperature, equivalence ratio and share of burnt gas in the fresh mixture. The later flame models read that table. No new crate, no new tool, no edit of an existing test, golden or mutation patch.
Every limit against a measurement comes from a source that was read and may be used, with the uncertainty it states.

## What is built

- `transport.rs`: reads a transport file in the CHEMKIN layout (name, shape, well depth, diameter, dipole, polarizability, collision number). Viscosity and pair diffusion by Chapman and Enskog, conductivity by the
  split into translation, rotation and vibration, mixture conductivity by the mean of the two averages, mixture-averaged diffusion. The temperature dependence is fitted once by polynomials in `ln T`.
- `flame.rs`: with mass flux `m`, for each species `d/dx (m Y_k + J_k) = W_k wdot_k`, and for the energy `d/dx (m h + sum h_k J_k - lambda dT/dx) = 0`. `J_k = -rho D_k (W_k/W) dX_k/dx` with a correction that makes
  the `J_k` sum to zero. Finite volumes on nodes, face values as means, so species, elements and enthalpy leave one cell as they enter the next. Inlet: the flux is that of the fresh gas. Outlet: no gradient.
  `m` is unknown; one temperature is held at one node to fix the place of the flame. Damped Newton with block elimination as in `flamelet.rs`, with implicit time steps when Newton fails, and a grid refined by differences of value and slope.
- `flame_table.rs`: the table, its lookup by cubic interpolation in the logarithm of speed and thickness, a text file for it.
- `rcfd reactor`: a new `reactor.type`, `flame`, and a key `mechanism.transport`. Nothing else in the case file changes.

Sources of the formulas, read by me: Danciu and others, arXiv:2411.02640v2, appendix A.3 (viscosity A.35, pair diffusion A.38 to A.50, conductivity A.51 to A.67, averages A.73 and A.74); arXiv:1808.05463, Eqs. 7 to 9 (flux with the
gradient of the mole fraction, correction); collision integral for viscosity, NISTIR 6650, Eq. 7, valid from 0.3 to 100 in reduced temperature, after Neufeld and others (1972), doi 10.1063/1.1678363; the one for diffusion, from the same
paper as shown on a page of the Wolfram Demonstrations authors (Binous and Bellagi). I did not read the paper of 1972 itself.

Two deviations, both known now. The dipole's effect on the collision integral is left out, since I found no source I could read; it touches water most. In A.56 the source prints `5/3 - (C_rot/R)(rho D/eta)`, which can become negative for
bent molecules; this code uses `5/3 (C_rot/R) + rho D/eta`, the form I know, **not confirmed in a second source**. With a collision number of 4 the two differ by a few percent of a molecule's own conductivity.

## The measured flame

Han, Lubrano Lavadera, Brackmann and others, Combust. Flame 223 (2021) 349, doi 10.1016/j.combustflame.2020.10.010, CC BY 4.0: methane with 21 percent oxygen in nitrogen, 1 atm, 298 K, burner with known heat flux. Read: the text and the figures. The
tables are in a supplement that I could not fetch, so the values are read off the picture of Fig. 3 by the row of the error bar, checked by eye against Fig. 2; the two agree within 0.2 cm/s.

The paper states less than 0.6 cm/s for the speed (p. 351). It states the uncertainty of the equivalence ratio only as error bars; I read them off Fig. 2. Its effect is the bar times the slope between the neighbouring points
(at 0.7 and 1.3 the values are 17.0 and 26.5). The limit is the root of the sum of squares of the three.

| Equivalence ratio | Speed, cm/s | Bar of the ratio | Slope, cm/s per 1 | Limit, cm/s |
|---|---|---|---|---|
| 0.8 | 25.3 | 0.014 | 75 | 1.23 |
| 0.9 | 32.0 | 0.015 | 57 | 1.06 |
| 1.0 | 36.7 | 0.0165 | 30 | 0.80 |
| 1.1 | 38.0 | 0.018 | 10 | 0.66 |
| 1.2 | 34.7 | 0.019 | 57 | 1.25 |

**A miss is expected, and not from the solver.** The page of GRI-Mech 3.0 says that newer, lower measured speeds "remain overpredicted by the optimized mechanism", and its own target F1 gives 37.92 cm/s at 0.98 and 300 K where the measurement gave 35.55.
So C5 judges solver and mechanism together, and C6 separates them.

C6: Mitu, Movileanu, Giurcan, Energies 15 (2022) 5058, doi 10.3390/en15145058, CC BY, Table 3 lists speeds that different groups computed with GRI-Mech 3.0 for the stoichiometric mixture at 1 bar and 298 K:
37.8, 37.0, 38.5, 36.8, 38.0, 37.7, 37.8, 37.6, 41.5, 37.9, 37.5, 38.0 cm/s. The authors themselves set 41.5 apart. The rest runs from 36.8 to 38.5.

## Checks

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C1 | `A + 2 B => 3 B` with rate `k T^3`, equal molar masses, constant `rho D` and Lewis number 1. Then the source is exactly `K c^2 (1 - c)` with `K = k W (p/R)^3`, and the travelling front `c' = s c (1 - c)` gives `m = sqrt(rho D K/2)` although the density falls fourfold | relative 1e-3 | item; tolerance table, closed form of the continuum | 2e-4 | 5 | code verification |
| C2 | the same on four uniform grids, each halved | order within 0.5 of 2 | tolerance table | 2.0 | 0.5 | solution verification |
| C3 | mass flux at every node equal; flux of each element and of enthalpy at every face against the fresh gas: two one-step flames with file transport, and C5's flame at 1.0 | 1e-10; 1e-8 relative | item | 1e-12; 1e-10 | 100 | code verification |
| C4 | every interval of the finished grid halved: change of speed, same flames | below 1 percent | item | 0.4 percent | 2.5 | solution verification |
| C5 | methane and air with GRI-Mech 3.0 against the table above | the table above | Han and others, as derived above | 27.5, 34, 38, 38.5, 34 cm/s | misses expected at 0.8, 0.9 and 1.0 | validation |
| C6 | GRI-Mech 3.0, ratio 1, 1 bar, 298 K | 36.8 to 38.5 cm/s | Mitu and others, Table 3 | 37.9 | 0.6 | solution verification |
| C7 | table over the four quantities with a one-step methane flame; ten points between the nodes, spread by a fixed rule, against direct solutions | speed within 2 percent | item; tolerance table, known front | 0.7 percent | 3 | solution verification |
| C8 | the table's file, written and read | equal bits; a damaged file is refused with its line | rule 3 | equal | none | code verification |
| C9 | fitted viscosity, conductivity and diffusion against the formulas at temperatures between the fitted ones, 300 to 3000 K | relative 1e-3 | tolerance table, closed form of the continuum | 1e-5 | 100 | code verification |
| C10 | `rcfd reactor` with type `flame`: speed as from the library; a missing transport file, a missing species and a mixture that does not burn are each refused by name | equal; three refusals | rule 3 | equal | none | code verification |
| C11 | existing tests of the crate, no file of them edited; `process_report.py --check` | pass | rules 3 and 7 | pass | none | unchanged default output |

**Negative control and planted fault.** Without the correction of the diffusion fluxes the elements no longer balance. The committed mutation takes it out; C3 must fail.

**Where they run.** Hosted, Ubuntu. The pull request's checks do not fetch the mechanism, so there C5, C6 and the GRI part of C3 and C4 skip, as the other tests on this data do. They run on a branch of mine with a workflow that fetches it; the addendum
names the run or says that there was none.

## Decision

`done` if C1 to C11 are met. A miss in C5 with C1 to C4 and C6 met has the mechanism as its likely cause: the rows missed stay as ignored tests named `known_miss` with their limits unchanged, and `partial` is proposed. A miss in C6 or in C1 to C4 is a fault of the
solver until shown otherwise. No limit, reaction rate or transport number is changed after a run.

## Not covered

- Thermal diffusion, radiation, stretch and curvature. Han and others extrapolate to a flat flame without heat loss.
- Other fuels and pressures against measurements. GRI-Mech 3.0 covers hydrogen and methane; a petrol mechanism is an open question of ADR 1664.
- Real-gas effects, and flames that ignite by themselves in the hot fresh gas: the speed then depends on the length of the domain.
- The table's use in a flow (F-1515, F-1557, F-1558).

## Addendum 1 (2026-12-27): built, not run

**No check of this registration has been run.** The code compiles and clippy gives no warning; no test was started on the maintainer's machine. Run 52145349558 on the branch `flame-speed-1d-gate`, which fetches GRI-Mech 3.0 and
runs all of C1 to C10, was still waiting for a machine when this was written. Whether Newton's method and the steps in time converge for 53 species is therefore open.

- The rate of the toy of C1 is 1.8e5 cm6/mol2/s/K3, chosen for a flux of about 0.4 kg/m2/s, near that of methane.
- C5's rows are ordinary tests for now. Where the run shows a miss they become ignored tests named `known_miss`, as the decision says.
- The table can be built from the library only; there is no command for it.
- F-1556 is not on main's roadmap, so there is no proposal file.

For the lead: roadmap entries. None until the run has been read; then `done` or `partial` by the decision above.

Existing tests, goldens and mutation patches edited: none.

## Amendment 1 (2026-12-27): two finds of the lead, before any run

Written before any check has run: the lead read the pull request and cancelled the waiting run 52145349558. No limit changes.

**Rich mixtures.** `first_guess` and the burnt share of `fresh_mixture` call `equilibrium` at constant enthalpy, which fails for rich gas on main (found in F-1591). C5 at 1.1 and 1.2 and the rich nodes of C7 need the repair, pull request 1528.
**Pull request 1530 lands after 1528.** Until then its own C7 is expected to fail. The gate branch contains 1528 (2a9e0b911), this branch does not.

**A polar with a non-polar molecule.** The dipole `mu` of one induces a dipole in the other, of polarizability `alpha`. Averaged over the directions the energy is `-alpha mu^2 / r^6`. Added to `4 eps ((s/r)^12 - (s/r)^6)`, the attraction becomes
`-4 eps s^6 xi / r^6` with `xi = 1 + alpha mu^2 / (4 eps s^6)`. The same form with a new depth and diameter needs `s'^6 = s^6/xi` and `eps' = eps xi^2`. With `eps = sqrt(eps_n eps_p)`, `alpha* = alpha/s_n^3`, `mu*^2 = mu^2/(eps_p s_p^3)` and
`s^2 = s_n s_p`: `xi = 1 + 1/4 alpha* mu*^2 sqrt(eps_p/eps_n)`. The square is right; the first power of the first version was wrong. The source prints the first power (A.48 with A.50), so this is a third deviation from it. For water and nitrogen
`xi` goes from 1.035 to 1.055 and the diffusivity falls by 1.1 percent.

**The term B of the conductivity** stays "not confirmed". SAND86-8246 at osti.gov answered 404. Another copy found is a vendor's manual and was not read.

**Numbers against values from elsewhere**, no limit. The formulas were evaluated by a separate short script with the data of GRI-Mech 3.0, not by the crate.

| Quantity | Formula | Reference | Difference |
|---|---|---|---|
| Viscosity of N2, 300 K | 18.08 uPa s | 17.89, NIST WebBook | +1.0 % |
| the same, 1000 K | 41.47 uPa s | 41.54 | -0.2 % |
| Conductivity of N2, 300 K | 0.02633 W/m/K | 0.02597, NIST WebBook | +1.4 % (+0.2 % with B as printed) |
| the same, 1000 K | 0.06877 W/m/K | 0.06536 | +5.2 % (+4.9 % with B as printed) |
| Diffusion of H2O in N2, 300 K, 1 atm | 2.27e-5 m2/s | 2.54e-5, for water in **air** (Marrero and Mason, as given by Hudson and others) | -11 % |

The equation for water in air was seen in a search result that quotes Hudson and others, not in their text. Signs and sizes are right. Nitrogen does not decide between the two forms of B. For water the reference is air: Marrero's thesis (NASA 19700033758) takes the equation of nitrogen for air at low temperature, because the direct data for nitrogen scatter too much.
The 11 percent is not explained here.

## Addendum 2 (2026-12-27): results of the first run

Run 52147999721, Ubuntu, commit ce1842f5e of the gate branch (this branch at c84c74165 with pull request 1528). It ran C1 to C10 with GRI-Mech 3.0 in 24 s: 10 tests passed, 3 failed. No limit is moved.

| Check | Measured | Limit | Met |
|---|---|---|---|
| C1 | -7.8e-5, density falling fourfold | 1e-3 | yes |
| C2 | orders 2.0016, 2.0004, 2.0001 | 2 within 0.5 | yes |
| C3 | mass 0; elements at most 6.2e-11; energy at most 3.9e-11 | 1e-10; 1e-8 | yes |
| C4 | -0.065 and -0.035 percent (one step), -0.017 percent (GRI-Mech 3.0) | 1 percent | yes |
| C5, ratio 0.8 | 26.86 cm/s, +1.56 from the measured speed | 1.23 | **no**, by 0.33 |
| C5, ratio 0.9 | 33.27, +1.27 | 1.06 | **no**, by 0.21 |
| C5, ratio 1.0 | 37.23, +0.53 | 0.80 | yes |
| C5, ratio 1.1 | 37.56, -0.44 | 0.66 | yes |
| C5, ratio 1.2 | 32.97, -1.73 | 1.25 | **no**, by 0.48 |
| C6 | 37.39 cm/s | 36.8 to 38.5 | yes |
| C7 | at most 0.51 percent, at ratio 1.018 | 2 percent | yes |
| C8 | equal bits; damaged files refused | equal | yes |
| C9 | 5.4e-4 | 1e-3 | yes |
| C10 | equal bits; three refusals | equal | yes |
| C11 | `process_report.py --check` passes; the existing tests and the mutation wait in the checks of the pull request | pass | open |

**What the misses are.** No fault in the code or the test was found, and none is excluded. The closed form, the balances and the grid are met by wide margins, so the equations as written are solved well: a grid error of 0.02 percent cannot make a miss of 4 or 5 percent.
What remains is the input: the reaction rates, the molecule data, the simplifications of the transport and the reading of the figure (about 0.2 cm/s, already in the limit).

By the registered decision the mechanism is the likely cause. That is well supported at 0.8 and 0.9, where its authors say that it computes too much. **At 1.2 it is not:** there the speed is too low, which their sentence does not explain.
C6 compares with other solutions at ratio 1 only, so at 1.2 an error of this code's transport is not separated from one of the mechanism. The three deviations from the source (dipole in the collision integral, term B, induced dipole) and the
missing thermal diffusion are the candidates on our side.

**Estimates against results.** Expected were 27.5, 34, 38, 38.5 and 34 cm/s: all five came out 0.6 to 1.0 lower. Misses were expected at 0.8, 0.9 and 1.0 and came at 0.8, 0.9 and 1.2. C9 was estimated at 1e-5 and is 54 times that, still within its limit.

**Done with it.** The three rows are now ignored tests named `known_miss`, with their limits unchanged. Proposed: `partial`.

For the lead: the next step is a check of the solver away from ratio 1, registered before its run. The page of GRI-Mech 3.0 gives its authors' own computed speed at ratio 1.43, 1 atm and 300 K, 12.46 cm/s (target F2), and 37.92 at 0.98 (target F1).
Agreement at 1.43 would point to the mechanism for 1.2 as well; disagreement would point to our transport. The page states no uncertainty for the computed values, so the limit needs a source first.

Size, actual: partial; 1; 0; 1; about 600000 (not measured).

## Addendum 3 (2026-12-27): how far the cause is known

Correction to addendum 2, which calls the mechanism as the cause at 0.8 and 0.9 "well supported". It is **a likely explanation and not shown**: no run here separates the reaction rates from the transport at these ratios.
At 1.2 no cause is named. A separate proposal compares this code with speeds that others computed with the same mechanism. The results, the limits and the state `partial` stay as they are.

## Addendum 4 (2026-12-27): two tests fail on main without pull request 1528

Hosted run 52155178696 of pull request 1530 (Windows): `c3_c4_mass_elements_...` at ratio 0.8 and `c7_c8_...` at ratio 0.7 stop with "burnt state: singular equilibrium matrix"; the ten others pass. The branch does not hold pull request 1528 (F-1591, ADR 1674), which the gate run of addendum 2 did.

**Cause:** the fault that 1528 repairs, not a new one. The search at constant enthalpy starts at 250 K. From its fixed start the iteration of the equilibrium solver of main diverges there: after 18 steps the logarithm of the amount of O2 is 6462 at ratio 0.7 and 2441 at 0.8, the amount overflows and the matrix is no longer finite.
No element is dependent and no species is at zero; the message "singular" is misleading.

One local program with the one-step mechanism solved 24 states at constant enthalpy (ratios 0.7 to 1.3, 300 and 500 K, 1 to 5 atm) with both solvers:

| Solver | Lean (0.7 to 0.9), 10 states | Ratio 1 and rich, 14 states |
|---|---|---|
| main | all fail | all found |
| with 1528 | all found, 1855 K at 0.7 and 2045 K at 0.8 (300 K, 1 atm) | all found, every printed digit as on main |

**Correction to amendment 1:** it says that only rich gas fails. With this mechanism, which has neither CO nor H2, it is the lean gas. C3, C4 and C7 of the one-step flame need 1528 as well, and so does the committed mutation: without 1528 its test fails with and without the planted fault, so it shows nothing.

**What is done:** no second repair and no change of a test or limit. Pull request 1530 waits until 1528 is on main through batch 41 (pull request 1534). The checks test this branch merged into main, so a new run then holds the repair; main is merged into the branch only if there is a conflict.
