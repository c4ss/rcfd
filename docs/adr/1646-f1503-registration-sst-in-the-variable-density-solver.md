# ADR 1646: F-1503 registration: SST turbulence in the variable-density solver

Status: **REGISTERED 2026-12-27, written before any code of F-1503 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/vd-turbulence.md` ([the brief](briefs/vd-turbulence.md)). Rules: `docs/process/agent-rules.md`, version 10. Parent: item E9 of [ADR 1220](1220-engine-milestone-scoping-record.md). The solver is that of [ADR 0005](0005-variable-density-pressure-based.md) and [ADR 0009](0009-transient-variable-density.md).

Size (agent): done; 0; 2; 3; 410000

## In short

- One model first: Menter's k-omega SST in the 2003 form, the one ADR 1220 names. The later engine items need its k and omega (flame speed, droplet dispersion) and its walls (heat flux).
- The equations are those of density-weighted averages. Strong compression gets its own terms in k and omega, with a closed form to check them.
- Heat and species follow the eddy viscosity through a turbulent Prandtl and Schmidt number. Walls use the law rcfd has, extended to temperature with no new constant.
- Every other model stays refused.
- **One reading of the acceptance needs the lead's word** (question 1): rcfd has no incompressible turbulent run with a temperature, so "within 1 percent of the incompressible SST result" can only be judged on friction and velocity. Heat transfer is judged against published measurements instead.

## Equations

Overbars and tildes are left out: `rho`, `p` are plain averages; `u`, `T`, `h0`, `k`, `omega` are density-weighted ones. `m` is the mass flux and `D = div u`.

**Mass, state, momentum.** As in ADR 0005, with `mu` replaced by `mu + mu_t` on the faces. The term `2/3 rho k` of the Boussinesq stress is taken into the pressure.

**Energy.** As in ADR 0005 and 0009, with `mu/Pr` replaced by `mu/Pr + mu_t/Pr_t`. `Pr_t = 0.9` (S1: "around 0.9 for air"; S2: 0.90).

**k and omega:**

    d(rho k)/dt     + div(m k)     = P - 2/3 rho k D             - beta* rho k omega + div((mu + sigma_k mu_t) grad k)
    d(rho omega)/dt + div(m omega) = gamma rho P/mu_t
                                     - 2/3 c_D rho omega D       - beta rho omega^2  + div((mu + sigma_w mu_t) grad omega) + CD
    P    = min(mu_t S*^2, 10 beta* rho k omega),   S*^2 = max(2 S_ij S_ij - 2/3 D^2, 0),   c_D = 1
    mu_t = rho a1 k / max(a1 omega, S* F2)

`CD`, `F1`, `F2`, the blending and all constants are those of SST-2003 as S2 prints them and `sst.rs` has them.

What differs from the incompressible code, and why:

1. **The strain is the deviatoric one.** The stress of S1 is `2 mu_t (S_ij - 1/3 D delta_ij) - 2/3 rho k delta_ij`; its work is `mu_t S*^2 - 2/3 rho k D`. With the plain `2 S_ij S_ij` an even compression, which shears nothing, would make turbulence and cap the eddy viscosity.
2. **`D` is the balance of the volume fluxes `m_f/rho_f` of a cell**, not the trace of its gradient. It is then zero in a converged constant-density flow, and the numbers of the incompressible path can be met to rounding. For a linear velocity the two are the same.
3. **The volume part is not limited.** The limiter would cut it wherever `|D| > 1.35 omega`, which is where an engine compresses fast. Where the part is a loss (expansion) it goes into the matrix, so k and omega stay positive.
4. **`c_D = 1` in the omega equation.** Squeeze an eddy evenly: its size goes as `rho^(-1/3)`; its angular momentum `u' l` stays, so `u'` goes as `rho^(1/3)`, k as `rho^(2/3)` and `omega = u'/l` as `rho^(2/3)`. That is `c_D = 1`. Putting the whole production into `gamma P/nu_t`, as the general form of S2 reads, gives `c_D = gamma` (5/9 or 0.44). My arithmetic for a one-dimensional compression to a tenth, `omega0 t_c = 10`: k grows 1.85 times with `c_D = 1` and 2.26 times with 0.44. This is my derivation, a deviation from S2 that vanishes where `D = 0`. S3 (after its Eq. 27) says that the extra terms of the epsilon equation under compression are "a matter of much debate"; it does not settle this one.

## Left out, with the size

| Left out | Why, and how large |
|---|---|
| pressure dilatation, dilatation dissipation | grow with the turbulent Mach number; for `k = 30 m2/s2` at 700 K it is 0.015 |
| `2/3 rho k` in the equation of state (compressible mode) | S1: "sometimes ignored ... for non-supersonic speed flows"; `2k/(3RT)` = 1e-4 at the same state |
| k in the total enthalpy, and its diffusion in the energy equation | `k/(cp T)` = 4e-5; the diffusion is "sometimes neglected" (S1) |
| the heat that decaying turbulence gives back | same size; so energy is conserved without k, and D2 below is that balance |
| the transposed part of the stress and `-2/3 mu_eff D` in the momentum equation | left out today in both solvers by default. k is fed by the whole stress, the momentum equation by its Laplacian part. See question 2 |
| turbulence made by buoyancy or by a density gradient along a pressure gradient | matters in flames; belongs to the flame item |
| the change of viscosity during compression in the omega equation | no agreed form |

**Known weakness.** An eddy-viscosity model assumes that the stress follows the strain. Under a fast one-sided compression it does not (S3 says so of Boussinesq models). For a sudden one-dimensional compression by `r` the linear theory gives `k/k0 = 1/2 (1 + r^2 atan(q)/q)`, `q = sqrt(r^2 - 1)`: 2.46 at `r = 3`, 7.89 at 10. I derived it and an integral over all wave directions gives the same to 3e-7. Row B4 reports how far the model is from it.

## Walls

The automatic wall treatment of rcfd stays: Spalding's law for the velocity, the blended omega of the wall cell. It is evaluated with `rho` and `mu` of the wall face, first cell from y+ about 1 into the log layer.

**Heat.** In the layer of constant flux, with the eddy viscosity the velocity law implies (`mu_t/mu = dy+/du+ - 1`):

    T+(y+) = integral from 0 to u+(y+) of (dy+/du+) / (1/Pr + (dy+/du+ - 1)/Pr_t) du+

There is no new constant. It gives `Pr y+` at the wall and `u+` for `Pr = Pr_t = 1`. The wall-face value of the diffusivity is the one that returns this flux. Species use the same law with `Sc` and `Sc_t`.

I compared it before this registration with the channel simulations S6 (Pr 0.71): up to y+ 5 it is within 0.6 percent, up to y+ 200 it is at most 6.6 percent low. **This was known when the limits were written, so it is reported (H2) and decides nothing.**

Not included: density change across the wall cell. On a mesh that resolves the wall it plays no part; with a wall function and a large temperature ratio it does, and row C2 therefore has a small ratio.

## Species

Case files with `scalars` stay refused with this solver: that is F-1514. This item brings the library part only: a mass fraction carried by the mass flux with `mu/Sc + mu_t/Sc_t`, `Sc_t = 0.9` by default, and its conservation (D3, D4). No key is added for it.

## Keys, and what stays refused

New: `fluid.prandtl_turbulent`, default 0.9, only with a turbulence model and `fluid.density = "ideal_gas"`. `turbulence.model = "k_omega_sst"` is accepted with `ideal_gas`, both modes, with `simple`, `simplec` and `pimple`. `turbulence.kappa`, `e_wall`, `convection`, `relax`, `relax_nut`, the start values and the inlet specifications mean what they mean today. `physics.nu` is not read; the viscosity is that of `fluid`.

| Refused at | Words |
|---|---|
| `turbulence.model`, any other model | `turbulence.model = "<name>" is not supported with fluid.density = "ideal_gas": use "k_omega_sst" or "laminar"` |
| `turbulence.model`, with `real_gas` | `a turbulence model is not supported with fluid.density = "real_gas"` |
| `turbulence.sst_variant = "bsl"`, `wall_omega = "low_re"`, `roughness_height` | `<key> is not supported with fluid.density = "ideal_gas"` |
| `boundaries.<patch>.turbulence` other than `auto` | as today |
| `solver.viscous_stress = "full"` | as today |
| scalars, sources, periodic meshes, `heat_flux` walls, moving meshes, particles, radiation, statistics | as today |
| `energy.enabled` with turbulence at constant density | as today |

The registry rule `tu_energy` gets the condition "density is constant". The test that pins the refusal today (`variable_density.rs`, k_epsilon) stays valid. If another test, golden or patch has to change, I prepare the exact patch and do not apply it. The recorded key list grows by the one new key, a pure addition.

## Code

`varden.rs` gets one optional closure that is asked in every inner iteration for the face values of `mu_t` and of the turbulent diffusivity, and an optional source per cell for the manufactured solutions. Without them no operation changes. The model is a new file in `rcfd-turb` that reuses the public functions of `sst.rs`; `KOmegaSst` is not touched. Four pull requests, each on the one before: (1) k and omega with variable density, rows B1, B2, M1; (2) the closure, the walls, species, rows A1, B3, D, H, M2; (3) keys, refusals, pages; (4) the plate and the channel.

## Checks

`r` is the density ratio. Plate: the mesh and set-up of `flat_plate_sst.rs` (140 by 110 cells, first y+ 0.5, `U L/nu` = 1e7 at the end). Channel: the lower half between a wall and a symmetry plane, 200 by 60 cells, 50 hydraulic diameters long, inlet Reynolds number 4e4 on the hydraulic diameter, wall at one temperature. Both are plain boxes.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | constant density: uniform temperature, low_mach, developing channel 60 by 40: `u`, `k`, `omega`, `mu_t/rho` against today's incompressible SST, largest difference over the largest value | `<= 1e-8` | [tolerances.md](../process/tolerances.md), same discrete problem by two routes | 1e-10 | 100 | code verification |
| A2 | heated plate, compressible mode, Mach 0.2, wall 1 percent warmer than the stream: friction at every wall face from x = 0.2 to 1.99, and the velocity profile at x = 0.97, against today's incompressible SST on the same mesh | `<= 1 %` | the acceptance of E9, ADR 1220 | 0.5 % | 2 | code verification |
| M1 | manufactured k, omega, T with a density that varies by 2, `linear_upwind`, meshes 20 to 160: observed order, each field | `>= 1.5` | tolerances.md, observed order (formal 2) | 1.9 | 0.4 above | solution verification |
| M2 | the same with `u` and `p`, the whole solver | `>= 1.5` | as M1 | 1.9 | 0.4 above | solution verification |
| B1 | homogeneous turbulence, `r` from 1 to 10, from all sides and from one side, `omega0 t_c` 1, 10, 100, BDF2 with 800 steps: k and omega at the end against the closed form | `<= 1e-3` | tolerances.md, closed form of the continuum | 5.6e-5 | 18 | code verification |
| B2 | the order in time of B1, 100 to 800 steps, `omega0 t_c` 1 and 10: BDF2, and Euler | `>= 1.5`; `>= 0.5` | tolerances.md, observed order (formal 2 and 1) | 1.9; 0.95 | 0.4 above | solution verification |
| B3 | the whole solver, one-sided, `r` to 10, `omega0 t_c` = 10, 800 steps, gas pushed in at a uniform rate of strain: k, omega and pressure | `<= 1e-3` | as B1 | 1e-4 | 10 | code verification |
| B4 | k of B1, one-sided, `omega0 t_c` = 0.01, over the linear theory | reported | derived above | 0.5 to 1 | none (reported) | validation |
| C1 | heated plate, low_mach, wall 4 percent warmer, y+ 0.5: Stanton number at `Re_x` 1e6, 2e6, 3.5e6 against S4 Eq. 6.111 with 6.102, times `(T/Tw)^0.4` | `<= 11 %` | S4 p. 325: 95 percent interval of 328 measured points in air | 5 % | 2.2 | validation |
| C2 | as C1 with the first cell at y+ 30 | `<= 11 %` | as C1 | 7 % | 1.6 | validation |
| C3 | as C1: against `St Pr^0.4 = 0.0296 Re^-0.2` of the measurement itself, S5 Eq. 9; a wall 50 percent warmer; a mesh of half the cells each way | reported | S5 p. 17: standard deviation 4.5 percent | 5 %; 10 %; 2 % | none (reported) | validation |
| C4 | heated channel, low_mach, `Tw/T_in` 1.05 and 2: local Nusselt number at 20, 30, 40 hydraulic diameters against S4 Eq. 7.41, 7.42, 7.45 | `<= 20 %` | S4 p. 385: a hydraulic diameter in tube equations is "generally accurate to within 20 %" | 13 % | 1.5 | validation |
| C5 | friction of C4 against S4 Eq. 7.42, 7.47 | reported | S4 p. 371: "the data are much weaker" | 15 % | none (reported) | validation |
| D1 | mass: A1's channel with a hot wall, and B3: what enters less what leaves and stays, over what enters | `<= 1e-10` | tolerances.md, one sum by two routes, tightened | 1e-12 | 100 | code verification |
| D2 | energy, same runs: wall heat (B3: pressure work) against the change of the gas | `<= 1e-8` | tolerances.md, one sum by two routes | 1e-10 | 100 | code verification |
| D3 | species, same runs: as D1; and a uniform mass fraction stays uniform | `<= 1e-8`; `<= 1e-12` | tolerances.md, two routes; only rounding | 1e-10; 1e-14 | 100 | code verification |
| D4 | species with `Sc = Pr`, `Sc_t = Pr_t` against the scaled temperature of the same run | `<= 1e-8` | tolerances.md, same discrete problem | 1e-10 | 100 | code verification |
| H1 | thermal wall law: `T+ = u+` for `Pr = Pr_t = 1`, y+ 0.1 to 1000 | `<= 1e-9` | tolerances.md, closed form | 1e-12 | 1000 | code verification |
| H2 | thermal wall law against S6 | reported | known beforehand | 6.6 % | none (reported) | validation |
| F1 | planted fault, committed as a mutation: the full strain in place of the deviatoric one; B1 has to fail | caught | agent rules, rule 16 | caught | exact | code verification |
| F2 | on a scratch copy: `c_D = gamma` (B1); no volume part in k (B1); `mu_t/Pr_t` left out (C1 or D4); cell for wall-face properties at the wall (C4) | caught, or named as not caught | rule 16 | 4 of 4 | none (reported) | code verification |
| U | nothing asks for the new model: `baseline_hashes`, `varden_ideal_hash` and all other tests, unedited | equal bits | tolerances.md, bit identity | equal | exact | unchanged default output |
| R | every refusal of the table above, at its key and with its words | as written | the brief | as written | exact | code verification |

**The closed form of B1.** For uniform k and omega under a uniform `D = -(d rho/dt)/rho`, with F1 = 0:

    I = integral of r^(2/3) dt,   omega = omega0 r^(2/3) / (1 + beta omega0 I),   k = k0 r^(2/3) (1 + beta omega0 I)^(-beta*/beta)

From all sides `r = (t_c/(t_c - t))^3` and `I = t_c (r^(1/3) - 1)`; from one side, a piston at constant speed, `r = t_c/(t_c - t)` and `I = 3 t_c (1 - r^(-1/3))`. From one side the shear part `P` is not zero (`S*^2 = 4/3 D^2`). **B1, B2 and B3 therefore switch `P` off for the one-sided cases** by a setting of the library, not of the case file; from all sides it is on and must come out as zero. B4 has it on.

**How the estimates were made.** B1 and B2: the closed form against BDF2 in a script, at most 5.6e-5 and orders 1.91 to 2.00. C1: SST friction is 7 percent below Eq. 6.102 on this mesh (header of `flat_plate_sst.rs`), and the wall law gives about 5 percent more heat. C4: the simulations S6 lie 7 and 9 percent above Eq. 7.41 on the hydraulic diameter, and the entrance adds up to 5 percent (S4 Table 7.1). The others are judgement.

## Decision rule

**Done** if A1, A2, M1, M2, B1, B2, B3, C1, C2, C4, D1 to D4, H1, F1, U and R meet their limits. **Partial** if any misses; the miss stays in the tests with its limit. If A1, D1, D2 or U misses, the key is not opened: the refusal stays until it is understood. No limit is changed after a run, and no case is added to rescue one.

A run counts when its last ten changes of `u`, `k`, `omega` and `T` are below 1e-9 of their largest value (A1, D: 1e-11), within 20000 iterations. A run that does not get there is a miss of its rows.

## Not covered

Moving meshes, a round bore (E10); flames; other gases; separated flow with heat; walls much hotter than the gas with a wall function; Mach numbers above 0.3 with turbulence; roughness; Windows for the long runs.

## Cost of the hosted runs

From 4.5 microseconds per cell and iteration of the incompressible SST ([ADR 1220](1220-engine-milestone-scoping-record.md)) and an assumed factor 2 for this solver.

| Job, all on ubuntu-24.04 | What | Expected | Stop at |
|---|---|---|---|
| short | rows A1, M, B, D, H, F, R | 25 min | 60 min |
| plate | A2, C1, C2, C3: 1 incompressible and 5 variable-density runs of up to 8000 iterations | 75 min | 150 min |
| channel | C4, C5: 2 runs | 30 min | 60 min |

About 2.2 job hours for one pass; at most 6 for the item, repeats included. The checks of the pull requests come on top. The short rows also run on Windows there. Plate and channel start only on the lead's word.

## Sources read (2026-12-27)

All free to read, opened by me. S6 is not copied into the repository.

- **S1** NASA Langley, Turbulence Modeling Resource, "Implementing Turbulence Models into the Compressible RANS Equations", https://tmbwg.github.io/turbmodels/implementrans.html: averaged equations, Boussinesq stress, Reynolds analogy.
- **S2** The same, "The Menter Shear Stress Transport Turbulence Model", https://tmbwg.github.io/turbmodels/sst.html: SST-2003, its production terms and constants.
- **S3** Hamlington and Ihme, Flow, Turbulence and Combustion (2014), DOI 10.1007/s10494-014-9535-7, authors' copy at Stanford: Eq. 11 (piston strain), Eq. 24, 25, 27 and the text after them.
- **S4** Lienhard and Lienhard, A Heat Transfer Textbook, 6th edition, version 6.00, https://ahtt.mit.edu: p. 322 Eq. 6.102, p. 325 Eq. 6.111, p. 327 (gases: the factor with exponent 0.4), p. 365 Table 7.1, p. 369 Eq. 7.41 and 7.42, p. 371 Eq. 7.45 and 7.47, p. 383 Eq. 7.61c, p. 385.
- **S5** Reynolds, Kays and Kline, NASA Memorandum 12-1-58W (1958), https://ntrs.nasa.gov/citations/19980228020: p. 7 (property factor), p. 17 (precision), Eq. 9. Public domain.
- **S6** Kawamura laboratory, Tokyo University of Science, channel data at friction Reynolds numbers 395 and 1020, Pr 0.71, https://www.rs.tus.ac.jp/t2lab/db/: use with reference is allowed, all rights reserved. The reference for 1020 is Abe, Kawamura and Matsuo, Int. J. Heat Fluid Flow 25 (2004), pp. 404-419, not itself opened.

Looked for and not obtained: the simulations of evenly compressed turbulence by Coleman and Mansour, and a table of a strongly heated channel.

## Questions for the lead

1. **The 1 percent of E9.** Friction and velocity against the incompressible SST (A2), heat against S4 and S5 (C1, C4)? Recommended: yes. The other way, building a turbulent heat flux into the incompressible solver first, is a separate item and would compare two codes of ours.
2. **The full stress in the momentum equation.** Left out here, as in both solvers today. Recommended: a follow-up before E11, because swirl and tumble in a squeezed cylinder feel it, and it changes nothing in the checks above.

3. **The limits of C1, C2 and C4** are for agreement with measurements. The tolerance table has no number for that; it says the maintainer sets one per case. I took the uncertainty the source itself states, 11 and 20 percent. Recommended: let them stand.

## Amendment 1 (2026-12-27, before any code and before any run)

**The questions are answered.**

1. By the lead: yes. "The low-Mach heated case equals the incompressible SST result within 1 percent" is judged on friction and velocity. **Heat is not compared code to code, because the incompressible path has no turbulent temperature.**
2. By the lead: yes, as an item of its own, F-1547 with ADR 1653, for both solvers and before E11. It is a follow-up in `docs/roadmap/proposals/1646-F-1503.json`.
3. By the maintainer, 2026-12-27: "yes, set the heat transfer limits to 11% and 20%". The limits of C1 and C2 (11 percent) and of C4 (20 percent) stand as registered. Their runs wait for the lead's word.

**A new row, at the lead's request.** B1 and B3 switch the shear part off when the gas is squeezed from one side, so nothing with a limit checked what it makes there.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| B5 | B1 from one side with the shear part on, `omega0 t_c` 1, 10, 100, BDF2 with 1600 steps: k and omega at the end against the equations below, integrated in the test by the classical Runge-Kutta method, whose results with 40000 and 80000 steps agree to 1e-10 | `<= 1e-3` | tolerances.md, closed form of the continuum, as B1 | 2e-4 | 5 | code verification |

    d omega/dt = -2/3 D omega - beta omega^2 + gamma Q,   dk/dt = k (-2/3 D - beta* omega + Q/omega)
    D = -1/(t_c - t),   Q = min(4/3 D^2, 10 beta* omega^2),   beta = 0.0828, gamma = 0.44 (F1 = 0, F2 = 0)

It belongs to the decision rule beside B1, and to the first pull request.

**Corrected estimates of B1 and B2.** My script had integrated k and omega themselves. The solver differences `rho^n (q - q^n)`, the form of ADR 0009, and that has a larger error. Repeated in that form: at most 1.9e-4 for B1 (margin 5, not 18), orders 1.86 to 1.99 for BDF2 and 0.99 to 1.08 for Euler, 7.9e-4 for B5 with 800 steps. That last number is why B5 takes 1600: it was chosen before any run of the code. The limits stay.

**M1 and M2.** The order that is judged is that of the two finest meshes, 80 and 160, in the root mean square; the others are printed.

## Amendment 2 (2026-12-27, with the second pull request, before any run of its rows)

The table leaves some choices open. They are fixed here. No limit changes.

- **A1, D: the channel** is 20 long and 1 high, Reynolds number 25000 on the height, with a wall on both sides. The 40 cells grow by 60 from the lower to the upper wall, so that one run has a resolved wall and one with the first cell in the logarithmic layer. The inlet density is 1.5, not 1, so that a lost density shows. For D both walls are 1.5 times as hot as the inlet (absolute temperature).
- **B3** runs in both modes, `low_mach` and `compressible`. The gas that enters has the state of the gas inside.
- **D1 to D3 in B3**: "what stays" is the time difference of the scheme (Euler in the first step, then BDF2), summed over the steps. That is the sum the solver conserves; the content at the end less that at the start differs from it by the error of the scheme.
- **M2** is judged on `u`, `v`, `p`, `T`, k and omega. The gas leaves through a side of given pressure, and the density varies by 2 with the temperature.
- **H1** also compares the integral for Pr 0.71 with Simpson's rule on 20000 pieces, to 1e-9, and its wall end with `Pr y+`.
- **Viscous heating**, when it is switched on, uses the laminar and the eddy viscosity (S1, energy equation). It is off by default and no row has it on.
- In a time step the changes of k, omega and `mu_t` count for the inner stopping tolerance, beside those of pressure, temperature and velocity.

## Amendment 3 (2026-12-27, after two runs of the first pull request, before the run that judges M1)

**A mismatch between the test and this record.** The decision rule says when a run has settled: the last ten changes below 1e-9 of the largest value, within 20000 iterations. The test of M1 asked for something else: one change below 1e-10, `mu_t` included, within 2000 sweeps. In run 52132723899 the mesh of 160 by 160 did not get there, and the test stopped without printing an error. **That run did not meet M1.** The other rows of the first pull request met their limits in it, and the planted fault was caught.

**The cause**, from the diagnostic run 52139625913: slow, steady decay. On 160 by 160 the changes of k, omega and T fall by a constant factor per sweep, T slowest, by 0.22 percent, until they are exactly zero after 9930 sweeps. There is no stall and no cycle. The sweeps needed by the registered rule are 148, 482, 1692 and 6049 on the four meshes: under-relaxation by 0.9 acts like a time step, and it shrinks with the square of the cell size.

**What changes.** The test now uses the registered rule and prints the errors of every mesh before it can stop. No limit, no mesh and no registered number changes.

**Known before the judging run.** The diagnostic run printed the errors too, so M1 is no longer judged blind. Orders of the two finest meshes with everything settled: k 1.97, omega 1.96, T 1.98. At the point where the registered rule stops, T still lacks 5 percent of its error on the finest mesh (4.40e-6 against 4.64e-6), which makes its order 2.05 there. Both are far from the limit of 1.5.

**What this item is for.** Turbulence in a gas whose density varies is a general capability: heated and cooled flows, gas that is compressed or expands. Where this record speaks of an engine or of E9 to E11, that is an example of use, not the purpose.

## Results of the first pull request (2026-12-27)

Run 52144156990, `ubuntu-24.04`, release build, 6 of 6 tests pass; the first run was 52132723899, see amendment 3.

| Id | Measured | Limit | Met |
|---|---|---|---|
| B1 | 1.93e-4, the worst of six cases (one side, `omega0 t_c` = 1) | `<= 1e-3` | yes |
| B2 | BDF2 1.88 to 1.99, Euler 1.00 to 1.08 | `>= 1.5`; `>= 0.5` | yes |
| B5 | 2.00e-4, the worst of three cases | `<= 1e-3` | yes |
| M1 | order of the two finest meshes: k 1.97, omega 1.96, T 2.05 (1.98 with T fully settled); 148, 482, 1692 and 6049 sweeps | `>= 1.5` | yes, in the third run and not blind (amendment 3) |
| F1 | with the planted fault B1 is off by 2.25 | caught | yes |

These rows check the model on a given density and mass flux. They say nothing yet about the solver around it, walls, heat or real flows.

## Results of the second pull request (2026-12-27)

Run 52155320945, the first and only run of these rows, on the code of both pull requests merged with main (56ed41d39). `ubuntu-24.04`, release build; row U on Windows, where the hashes are judged. No registered limit was missed or changed.

| Id | Measured | Limit | Met |
|---|---|---|---|
| A1 | u 2.6e-10, k 2.3e-10, omega 1.5e-11, `mu_t/rho` 1.0e-9; y+ in the middle of the channel 1.05 on one wall and 66.7 on the other; settled after 660 (constant density) and 543 iterations | `<= 1e-8` | yes, margin 10 |
| B3 low_mach | k 1.25e-4, omega 1.31e-4, pressure 2.36e-4 | `<= 1e-3` | yes |
| B3 compressible | k 1.52e-4, omega 1.60e-4, pressure 4.99e-4 | `<= 1e-3` | yes; pressure with a margin of 2, not the 10 estimated |
| D1 | channel 2.2e-16; B3 3.6e-14 and 1.4e-14 | `<= 1e-10` | yes |
| D2 | channel 7.3e-12; B3 1.16e-10 in both modes | `<= 1e-8` | yes |
| D3 balance | channel 1.8e-14; B3 1.8e-14 and 9.6e-15 | `<= 1e-8` | yes |
| D3 uniform | channel 0; B3 4.4e-15 in both modes | `<= 1e-12` | yes |
| D4 | 1.2e-11 | `<= 1e-8` | yes |
| H1 | 1.0e-15 | `<= 1e-9` | yes |
| M2 | orders of the two finest meshes: u 1.99, v 2.01, p 1.69, T 1.98, k 2.06, omega 1.97 | `>= 1.5` | yes, see below |
| F2 | `c_D = gamma`: B1 off by 0.56; no volume part in k: B1 off by 0.79; no turbulent heat flux: D4 off by 0.23 | caught | 3 of 3; the fourth belongs to C4 and has not run |
| U | `baseline_hashes` 3 of 3, `varden_ideal_hash`, `varden_limits`, `varden_transient`, all unedited | equal bits | yes for these; the rest of the tests has not run |

**The order of the pressure in M2 falls** with the mesh: 1.81, 1.76, 1.69. It meets the limit on the registered meshes, but it is not settled at 2, and this run does not show where it ends. The cause is not known.

**Printed nowhere, only asserted by the test:** in H1 the comparison with Simpson's rule (below 1e-9) and the wall end `Pr y+` (below 1e-6). Neither is a registered limit.

**Not measured yet:** A2, C1 to C5, R, and B4, the reported ratio to the linear theory, which the plan gave to no pull request.

**Plan:** B4 goes to the third pull request (the lead, 2026-12-27).

## Open point: why the order of the pressure in M2 falls (2026-12-27, by reading and arithmetic, not a finding)

| Candidate | Order of the error in p it would give | Where | Judgement |
|---|---|---|---|
| viscous flux at a side of given velocity, two-point difference `(u_b - u_c)/(h/2)` | 1 in the cells beside the side, so 1.5 in the root mean square | side `x = 0`, where `u` is curved | likeliest |
| pressure at such a side taken from the cell | 2: the exact solution has no slope across it, the face value is off by order h^2 | beside those sides | does not explain it |
| source at the cell centre in place of the cell mean | 2 | everywhere | does not explain it |
| stopping rule | none; T showed about 5e-7 left over in M1 where the pressure is off by 2e-4 here | finest mesh | too small by far |
| time step | there is none; under-relaxation enters the converged state only through the face flux, at order 2 or higher | everywhere | does not explain it |

**The likeliest cause.** The two-point flux is off by `mu_eff u_xx h/4`, which the cell of width h feels as a force error that does not shrink. The velocity normal to the side cannot take it up, because the mass balance holds it; the pressure does, by about `2 h mu_eff u_xx/4` in the first cells. Over all cells of the 160 mesh that is 1.1e-4 of the largest pressure. The measured errors fit `1.84 h^2 + 0.289 h^1.5` within 5 percent on the two coarse meshes (two numbers fitted on the two fine ones), and its second part is 1.4e-4 there. If this is right, the order goes on falling towards 1.5 on finer meshes and not below it.

**What decides it.** M2 now also prints the error of the pressure in four parts of the square: the first cells at `x = 0`, the next three, four cells at the other sides, the rest. The cause holds if the first part has order 1 and the rest order 2. It is refuted if the rest falls too. These lines are reported; the limit of 1.5 and every registered row stay as they are.

## Amendment 4 (2026-12-31, with the case file, before any run of its rows)

The two parts above are now one pull request on main 7ac6dd579, together with the keys and refusals of "Keys, and what stays refused". Main has changed this solver since: moving meshes (ADR 1663), mass flow inlets and values over time (ADR 1671), the limited gradient of the energy equation (ADR 1730), uneven time steps (ADR 1736). So the rows of the solver run again, unedited, against their registered limits. No limit changes.

**New rows.** They are judged beside the others and belong to the decision rule.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K1 | A1 from a case file, uniform cells, 2000 iterations: `ux`, `k`, `omega`, `nut`, `y_plus`, `wall_distance` against the same case at constant density | `<= 1e-8` | tolerances.md, same discrete problem by two routes, as A1 | 1e-9 | 10 | code verification |
| K2 | K1 with both walls 1.5 times as hot, 3000 iterations: the `heat_flow` reports of all sides against the enthalpy the gas carries out | `<= 1e-8` | tolerances.md, one sum by two routes, as D2 | 1e-10 | 100 | code verification |
| K2 key | the same with `prandtl_turbulent` 0.9 written out, and 1.8 | equal bits; wall heat below 0.95 of it | the key reaches the solver | equal; 0.7 | exact; judgement | code verification |
| K3 | a short duct fed by a stagnation inlet (compressible) and by a mass flow inlet (low_mach), steady and in time: k and omega on the inlet are the given values, fields finite and positive, gas enters, reports and monitors exist | as written | this record | as written | exact | code verification |
| B4 | gets its test: `k/k0` at `r` = 10 over the linear theory `(1 + r^2 atan(q)/q)/2`, `q = sqrt(r^2 - 1)`, which is 7.89 | reported | derived above | 0.5 to 1 | none (reported) | validation |

**Inlets whose speed is a result.** This plan did not name `inlet = "stagnation"` and `"mass_flow"`. With SST they are turbulent inlets, and they need `turbulence_spec = "values"`: an intensity needs a speed that is not known at the start. The catalogue kind `total_pressure_inlet` has the same rule. Words at `boundaries.<patch>.turbulence_spec`: `the speed of a stagnation or mass_flow inlet is a result, so a turbulence model needs turbulence_spec = "values" here`.

**The viscosity behind a viscosity ratio** is `mu(T)/rho` at the pressure of the start, with the fixed temperature of the patch, or `initial.temperature` where it has none. It does not follow values that change over time.

**Options that are newer than this plan** are refused in the same way, because the model has no form of them that was checked: `turbulence.wall_omega_production = "bounded"`, `turbulence.time_fallback = "euler"`, `solver.time_scheme = "bdf2_bounded"`, a region with `turbulence = "laminar"`. `fluid.prandtl_turbulent` without the model is an error at that key. `solver.linear_upwind_limiter` acts on velocity and energy, not on k and omega, whose scheme is `turbulence.convection`.

**Moving meshes** stay refused, now at `turbulence.model` and in the solver itself. They are the next step, with a record of their own.

**R** covers every refusal above and of the table that is new with this item. Rows of the table that say "as today" are covered by the tests that exist, except the inlet role and `energy.enabled` at constant density, which R repeats.

**The registry** gets the condition "density is constant" on `tu_energy` as planned; `vd_turb` no longer speaks for SST in the ideal gas, and `tu_nu` (a positive `physics.nu`) no longer asks when the density varies. No count of conditions changes.

## Amendment 5 (2026-12-31, after the first run with the case file, before the second)

Run 52972489309, `ubuntu-24.04` and Windows. **It met every row of the library and the solver again, on main as it is now, and the hashes.** B4 is 0.60 (`k/k0` 4.70, linear theory 7.89), reported. The rows of the case file did not all run:

| Row | What happened | Cause | What changes |
|---|---|---|---|
| K1, K2 | did not start | my test wrote a tolerance of 1e-15, and the schema allows 1e-14 and more | the tolerance |
| R | every refusal as written, but the case at constant density with energy stopped at the same tolerance | as above | the tolerance |
| K3 | both stagnation inlets as written; the steady mass flow inlet diverged | two causes, below | the case and the solver |
| registry | `feature_registry_f1109_restore` failed: it needs the name `tu_nu` once in the file | my list named it a second time | the condition itself is widened, the list is gone |

**The mass flow inlet.** First, my value was wrong: 2 kg/s through a box 0.025 deep is 680 m/s, not 17. It is 0.05 kg/s now. Second, with the right value it still diverged in a steady run, laminar as well, while the same speed given as a velocity settled. ADR 1671 names this case as tested by no row. The flux at this inlet was zero in the first iteration. The cells beside it then had an outflow and no inflow, which leaves almost nothing on the diagonal of a steady momentum equation: 1.5e6 m/s after one iteration. A time step hides this, because it adds to the diagonal. The solver now starts a steady run with the given flux. Runs in time and all runs without such an inlet keep their operations.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K4 | short duct, low_mach, steady, 1000 iterations, laminar and with SST: `ux` with the mass flow given against `ux` with its speed given | `<= 1e-8` | tolerances.md, same discrete problem by two routes | 1e-10 | 100 | code verification |

Not blind: local trial runs of this duct settled with the repair, with equal residuals for both inlets; the difference of the fields was not looked at. No limit of a registered row changes.

**The open point on the pressure in M2 is decided for the side `x = 0`.** Orders of the pressure error in the four parts, from mesh to mesh:

| Part | 20 to 40 | 40 to 80 | 80 to 160 |
|---|---|---|---|
| first cells at `x = 0` | 1.33 | 1.23 | 1.14 |
| cells 2 to 4 at `x = 0` | 1.46 | 1.74 | 1.74 |
| four cells at the other sides | 1.50 | 1.42 | 1.32 |
| the rest | 1.37 | 1.68 | 1.82 |

The first part goes to 1 and the rest rises towards 2, so the cause holds as it was written beforehand: the two-point viscous flux at a side of given, curved velocity. The order over all cells therefore goes on falling towards 1.5 on finer meshes. **One thing was not foreseen:** the cells at the other sides fall too, to 1.32. The table before the run explained only the side `x = 0`, and this group leaves the four columns beside it out. Its cause is not known. The error there is a tenth of that in the first cells.

## Results with the case file (2026-12-31)

Run 52979257436, `ubuntu-24.04`, release build; hashes on Windows. The rows of the library and the solver are those of run 52972489309; between the two runs the solver changed only in the first flux of a steady mass flow inlet. No registered limit was missed or changed.

| Id | Measured | Limit | Met |
|---|---|---|---|
| A1, B1, B2, B3, B5, D1 to D4, H1, M1, M2, on main 7ac6dd579 | A1 1.0e-9; B1 1.93e-4; B3 4.99e-4; B5 2.00e-4; D2 1.2e-10; H1 1.0e-15; M2 orders u 1.99, v 2.01, p 1.69, T 1.98, k 2.06, omega 1.97 | as registered | yes |
| B4 | `k/k0` 4.70, 0.60 of the linear theory | reported | |
| K1 | `nut` 7.8e-11, `ux` 1.8e-11, the others below | `<= 1e-8` | yes |
| K2 | balance 5.0e-14 | `<= 1e-8` | yes |
| K2 key | equal bits; 0.79 of the wall heat with 1.8 | equal bits; `< 0.95` | yes |
| K3 | as written, in all four cases | as written | yes, in the second run with a repaired case (amendment 5) |
| K4 | 4.9e-12 laminar, 4.8e-12 with SST | `<= 1e-8` | yes, not blind |
| R | 17 of 17 refusals and the one at constant density | as written | yes |
| U | `baseline_hashes`, `varden_ideal_hash`, `varden_limits`, `varden_transient` and 24 test files of `rcfd-api` on the paths this item touches, all unedited | equal bits | yes for these; the full gate has not run |

**Still open:** A2 (friction and velocity of a heated plate), C1 to C5 (heat transfer against correlations), and the cause of the falling pressure order at the other sides in M2. So the item stays partial. **The heat transfer of this model in real flows is not proven yet.**

## Amendment 6 (2026-12-31, with the plate and the channel, before any run of A2 and C1 to C5)

The lead gave the word for these runs: two hosted runs at most. The table leaves some choices open, and they are fixed here. No limit changes. The tests are `varden_sst_heat_f1503.rs`.

- **All runs** stop by the rule of this record: ten changes below 1e-9 of the largest value, within 20000 iterations. A run that does not get there is a miss of its rows; its numbers are printed all the same. SIMPLEC, `linear_upwind`, velocity relaxed by 0.8, k and omega by 0.6.
- **Gas:** Pr 0.71 and Pr_t 0.9 everywhere. In C1 to C5 viscosity and conductivity follow Sutherland's law of air from 300 K. In A2 both are constant, so that only the density differs from the incompressible run.
- **Plate:** mesh, speed, length and free stream of `flat_plate_sst.rs`, heated from its leading edge. A2 judges the largest relative difference of the friction over the wall faces, and the largest difference of the velocity over the free stream speed in the column nearest to `x = 0.97`.
- **C2:** 140 by 60 cells, the first cell centre at y+ 30 at the end of the plate, 30 layers growing by 1.1. y+ is therefore higher at the three places that are judged, and it is printed.
- **C3, the coarse mesh:** 70 by 55 cells, first cell twice as high, 35 layers growing by 1.21.
- **C1 and C2** use Eq. 6.102 for the friction inside Eq. 6.111, not the friction of the run. The friction of the run is printed.
- **Channel:** height 1 from the wall to the symmetry plane, so the hydraulic diameter is 4 and the length 200. The first cell centre lies at y+ 0.5. The gas enters with a uniform speed, 4 percent turbulence and an eddy viscosity of 10 times the laminar one. The Nusselt and Reynolds numbers use the local mean temperature, weighted with the mass flow, and the mean mass flux of the section.
- **C5** takes the exponent 0.23 of Eq. 7.47 for heating and for cooling, as p. 371 prints it.
- **F2, fourth fault:** properties of the cell in place of those of the wall face, in friction and in heat, judged with C4. I expect that C4 does **not** catch it: the first cell lies at y+ 0.5, where the two temperatures are close, and the limit is 20 percent. It will be named either way.

**Known beforehand:** nothing of these rows has been run, not even on a coarse mesh. The estimates of the table stand.

## Results of hosted run 52985495594 (2026-12-31), Linux: A2 and C1 to C5, first run

| Row | Result | Limit | Holds |
|---|---|---|---|
| A2 | friction off by 0.37 percent, speed by 0.09 percent | 1 % | yes |
| C1 | Stanton number 6.8, 5.1 and 3.9 percent below Eq. 6.111 | 11 % | **miss**: inside the limit, but the run did not settle. The temperature kept changing by 6e-10 to 1.3e-9 per iteration, the rule asks for 1e-9 |
| C2 | 0.9, 0.5 and 0.9 percent above Eq. 6.111, y+ 34 to 30 | 11 % | yes |
| C3 | still running when this was written | reported | |
| C4 | Nusselt number 63 percent above the formula at Tw/T_in 1.05, 74 to 81 percent at 2 | 20 % | **miss** |
| C5 | friction factor 2.14 and 2.22 to 2.26 times Eq. 7.42 | reported | |
| F2, fourth fault | cannot be judged, because C4 fails without the fault too; the two runs print the same numbers to three digits, so C4 would very probably not see it | caught or named | **not caught** |

**Why C4 misses: a setting of the test.** The upper boundary of the channel is a symmetry plane. `VdSettings` averages the momentum diagonal of the three directions unless `component_diag_correction` is on, and beside such a plane that brakes the flow like a wall. [ADR 0074](0074-wave34c-symmetry-and-sst-convergence.md) (part A) and the case schema say so. A case file has the correction on by default (`solver.component_diagonal = "corrected"`); my test sets the solver up directly and leaves it off. I overlooked it.

**What supports that, and what does not yet.** The same model equations, solved on the same wall mesh in one dimension by a script of its own, give 1.05 times the friction factor and, with an even wall heat flux, 1.15 times the Nusselt number. Marched from the inlet of the test they give the same friction from 120 half heights on. So neither the model nor the entrance explains the factor of 2. **That the setting explains all of it is a conclusion from reading; no run has shown it.**

The plates have the same plane, far above the wall layer. A2 compares two solvers with the same setting. C1 and C2 may shift a little with the setting on.

**Why C1 does not settle** is not known.

**C3 of the same run, finished later** (reported, no limit), over Eq. 6.111, over the measurement (S5 Eq. 9), and friction over Eq. 6.102, at `Re_x` 1e6, 2e6, 3.5e6:

| Plate | Stanton over Eq. 6.111 | over the measurement | friction |
|---|---|---|---|
| wall 50 percent warmer | 0.970, 0.985, 0.995 | 0.959, 0.983, 1.005 | 0.805, 0.813, 0.817 |
| half the cells each way | 0.907, 0.925, 0.937 | 0.897, 0.922, 0.947 | 0.864, 0.877, 0.886 |

Neither settled within 20000 iterations.

## Amendment 7 (2026-12-31, before the second and last run of A2 and C1 to C5)

**The second run is not blind.** The first run stays as it is written above: C1 and C4 are misses of it. No limit on heat, friction or speed changes.

**1. Cause of C4, shown.** I ran the channel as a case file with the program, on the mesh of the test, 3000 iterations, once with `solver.component_diagonal = "averaged"` and once with `"corrected"`. Nusselt number and friction factor over their formulas at 20, 30 and 40 diameters:

| Tw/T_in | | averaged | corrected |
|---|---|---|---|
| 1.05 | Nusselt | 1.63, 1.63, 1.63 | 1.02, 1.08, 1.08 |
| 1.05 | friction | 2.14, 2.14, 2.13 | 1.00, 1.05, 1.05 |
| 2 | Nusselt | 1.81, 1.77, 1.74 | 1.04, 1.11, 1.12 |
| 2 | friction | 2.26, 2.24, 2.22 | 1.00, 1.04, 1.05 |

The averaged runs repeat the numbers of the first hosted run. At Tw/T_in 1.05 the gas beside the symmetry plane has 0.33 times the mean inlet speed with the averaged diagonal and 1.14 to 1.17 times with the corrected one. So the setting is the whole cause. **The outcome of C4 in the second run is therefore known beforehand, about 12 percent off at worst.**

The second run has the correction on in every row, in the incompressible solver of A2 too, as every case file has it by default.

**2. Why C1 does not settle.** Six runs of the plate as a case file, 3010 iterations each (four different set-ups, two of them run twice), averaged diagonal unless named. From iteration 3003 to 3010:

- k and omega stand still (at most 1e-10 and 3e-12). u moves by about 1e-10, or 1.4e-9 with the correction on. T moves by 6e-10 to 9e-10. It does so in the laminar layer just behind the leading edge, at x = 0.022 and y = 3e-4, and as a smooth wave along the plate.
- Density and viscosity 1e4 times larger (the same flow, but the absolute tolerances of the linear solvers become 1e4 times tighter): the same size, and the same wave with the opposite sign (correlation -0.99).
- Pressure and momentum solved to 1e-9 of the starting residual in place of 1e-3: the same size.
- **The wall heat at the three places of C1 moves by about 1e-11 of itself.**

So it is not the wall function, not a tolerance of the linear solvers, and it does not reach what C1 judges. No limiter is on. It is a standing cycle of the outer iteration; what keeps it going is not known. In the hosted run its size per iteration was up to ten times larger, on the same mesh with a depth of 0.014 in place of 1.

**3. How settling is judged in the second run**, in all rows and in both solvers of A2. The first rule stays: ten changes below 1e-9 within 20000 iterations. A run that does not meet it has also settled if **both** hold in iterations 19001 to 20000:

- friction and heat of every wall face from a tenth of the length on stay within 1e-6 of themselves (largest less smallest value over the larger);
- u, k, omega and T each change by less than 1e-7 of their largest value in every iteration.

1e-6 is 1e4 times smaller than the tightest limit, 1 percent. Every judged place lies behind the first tenth: x = 0.2 of 2 on the plate, 80 of 200 in the channel. Each run prints which rule held. If neither does, the rows are missed.

**4. The fourth fault** (cell for wall-face properties) runs again with C4. I still expect that C4 does not catch it.

**Case files were never affected by C4.** `solver.component_diagonal` is `"corrected"` by default in a case file, for the variable-density solver too. Only the library test had it off.

**Open.** C1 is judged in the second run by a rule written after its first miss, so F-1503 stays partial for that row whatever the run gives. What keeps the small cycle of the temperature behind the leading edge going is not explained.

## Amendment 8 (2026-12-31, before the first run of row F3): the fourth fault needs a row that can see it

**C4 is blind for the fourth fault.** In the second hosted run C4 has its correct setting and meets its limit, and with the fault planted it prints the same Nusselt numbers and friction factors to four digits. The fault is a real one, the row cannot show it: the first cell lies at y+ 0.23 to 0.49, so the gas there has almost the temperature of the wall, and its viscosity and density are almost those of the wall face. The fault acts where the first cell lies outside the sublayer and the wall is much hotter or colder than the gas. No row judged so far has that: C2 has y+ 30, but a wall only slightly warmer than the gas.

**New row F3.** The wall treatment alone, one call on a given state: a uniform flow along a wall, zero mass flux. The gas in the cells has half the absolute temperature of the wall, so twice the density and `0.5^0.7` times the viscosity of the wall face. For `u+` = 4, 12 and 18 the test picks the friction velocity, takes `y+` from Spalding's formula, written out in the test, and sets speed and viscosity to fit.

| Id | Check | Limit | Source | Estimate | Kind |
|---|---|---|---|---|---|
| F3 | wall shear from the eddy viscosity of the wall face against `rho_w u_tau^2`, and `y+` | 1e-9 | tol. closed form | 1e-12 | code verification |
| F3 | wall heat flux from the face diffusivity against `rho_w u_tau / T+`, `T+` integrated in the test by Simpson's rule with 20000 parts | 1e-6 | tol. closed form | 1e-9 | code verification |
| F3, fault | the fourth fault of F2, committed as a mutation patch: F3 has to fail | caught | rule 16 | shear 0.66, 1.27 and 1.52 times the right one, by the same formula | code verification |

F2 stays as it was judged: the fourth fault is **not caught by C4**.

**Result of F3** (2026-12-31, on the author's Windows machine only; it counts from a hosted run on):

| | Without the fault | With the fault | Limit |
|---|---|---|---|
| shear and y+ | 3.4e-15 | shear off by 0.039, 0.48 and 0.56, y+ by 0.87 to 1.84 | 1e-9 |
| heat | 5.1e-15 | 0.032, 0.46 and 0.55 | 1e-6 |

The row holds there and the fault is caught. My factors for the shear (0.66, 1.27, 1.52) were wrong: they left out that the momentum equation adds the viscosity of the wall face again to what the model returns. The measured ones are 1.04, 1.48 and 1.56.

## Results of hosted run 53007911782 (2026-12-31), Linux: A2 and C1 to C5, second and last run, not blind

Settled by the rules of amendment 7. "First rule" is the one registered before any run.

| Row | Result | Limit | Settled by | Holds |
|---|---|---|---|---|
| A2 | friction off by 0.37 percent, speed by 0.09 percent | 1 % | first rule | yes |
| C1 | Stanton number 6.8, 5.1 and 3.9 percent below Eq. 6.111 | 11 % | **second rule only**: wall values within 3.8e-10, fields at most 3.4e-9 per iteration in the last 1000 | yes, by the rule written after the first miss |
| C2 | 0.9, 0.5 and 0.9 percent above Eq. 6.111, y+ 34 to 30 | 11 % | first rule | yes |
| C3 | wall 50 percent warmer: 3.0, 1.5 and 0.5 percent below; half the cells: 9.3, 7.5 and 6.3 percent below | reported | first; second rule only | |
| C4 | Nusselt number 1.5, 7.9 and 8.0 percent above the formula at Tw/T_in 1.05; 4.2, 11.0 and 12.3 percent at 2 | 20 % | first rule | yes; the outcome was known beforehand |
| C5 | friction factor 0.4 to 4.8 percent above Eq. 7.42 at 1.05, 0.4 to 5.1 percent at 2 | reported | first rule | |
| F2, fourth fault | C4 passes with the fault as well | caught or named | | **not caught by C4**, see amendment 8 |

All six jobs of the run are green. That says nothing of the fault: its job prints the answer and does not fail on it.

**F-1503 stays partial.** C1 and C4 missed in the first, blind run, and those misses stand. C1 is met only by a rule written after its miss, and the cycle that keeps it from settling by the first rule is not explained.

## Note on the merge with F-1509 and F-1623 (2026-12-31)

**Inner loop.** ADR 1704 (D5a, D6a) judges velocity and temperature also by what `fluid.convective_diagonal = "kept"` holds back. k and omega need no such measure: their sweep always takes the whole mass balance out of the diagonal, with either value of the key, so that part is zero. Their production does stand on the right side with the value of the sweep before. A script without space (constant shear, loss by diffusion, one Euler step, F2 = 1) says what that costs: when the change of a sweep is below the tolerance, k and omega are at most one tolerance away from the end, for `omega dt` from 0.1 to 1000. What grows is the number of sweeps, about 25 at `omega dt` = 10 and 156 at 100 for a tolerance of 1e-8. The default allows 30, and such a step is then counted as not converged. This was not measured in a flow.

**Change of mesh.** `VarDensitySolver::change_mesh` refuses a solver with a turbulence model or given sources, because it would drop them without a word. A case file cannot get there: turbulence on a moving mesh is refused before. F-1585 lifts it.

## Amendment 9 (2026-12-31): a time step decides once which wall cells hold omega

**What was wrong.** The omega of a wall cell is held at the wall value where y+ is above 5. The model decided that anew in every sweep. In a transient run a cell near y+ 5 could go to and fro for ever: the step ended at the largest number of inner iterations, with a mass error of up to 1.7e-7, the same with 100, 200 and 400 iterations. It showed in a valve on a moving mesh (F-1585, ADR 1774 amendment 3).

**Change.** In a transient run the first sweep of a time step decides, and the step keeps it. This holds on a mesh that stands still too, so transient runs with walls near y+ 5 give slightly other numbers than before. Steady runs decide in every sweep as before and keep every bit.

**A cell that crosses y+ 5 within a step** is treated for the rest of that step as at its beginning; the next step sees the new y+. The decision is therefore up to one step old, however long the step is.

**How large that is.** The valve case, with `upwind`, compared over its whole run by the outflow over its peak:

| | rms | worst |
|---|---|---|
| decided per sweep against per step, steps of 20 us | 3.9e-5 | 2.2e-4 |
| the same, steps of 10 us | 3.1e-5 | 2.8e-4 |
| steps of 20 against 10 us, decided per step | 4.5e-3 | 5.5e-2 |

So it is about a hundredth of the error of the time step. It does **not** halve with the step. The comparison also holds what the steps that never settled add to the old numbers, so it is no clean measure of the delay alone. Stuck steps fell from 22 to 2 of 1358 (20 us) and from 10 to 0 of 2712 (10 us).

**Not run again with this change:** the transient rows of this record (D1 to D4, K1 to K4 where they are transient). They run in the checks of the pull request.

## Amendment 10 (2027-01-01): the production of omega in a wall cell is bounded

Written before the code and before any run of its checks. Small local previews with a trial switch came first; their numbers are given below and count as previews only.

**What is wrong.** In a wall cell the production of k comes from the law of the wall, and the production of omega is that value over the eddy viscosity of the cell, `gamma P / nu_t`. Above y+ 5 omega is held at its wall value and this does not matter. Below y+ 5 it does: in the cell that was looked at, `P` is about 80 times `nu_t S^2`. Omega of one pass then sets k of the next, which sets omega of the one after, and the two go to and fro. In a closed box at rest, compressible, first cell 1e-5 m, gas starting at 20 m/s, omega of a wall cell went between 1.56e7 and 1.62e7 1/s, and the step ended at 400 passes with a change of 3.2e-2, while the pressure had settled to 6e-8. The mesh stood still, so the fault belongs to this record and not to F-1585.

**Change.** In the cells that take their production from the law of the wall, the production of omega stays at or below `gamma S^2`, with the `S` of that law. This is decision D1 of [ADR 1616](1616-f1488-registration-sst-wall-omega-production-bounded.md) for the model at constant density, under the same name: the field `bounded_wall_production`. The k equation keeps its production. Here the bound is **on from the start**, by decision of the lead: this model is not on main yet, so no result there changes. At constant density the key `turbulence.wall_omega_production` stays off by default and every bit stays.

**The case file.** With `fluid.density = "ideal_gas"` the production is always bounded. `wall_omega_production = "bounded"` was refused by row R and is now accepted, since it says what is done. The default of the key reads `limited`, and a case file cannot tell a default from a value written out, so `limited` has no effect with a gas; `docs/case-schema.md` says so.

**Rows A1 and K1** compare with the SST model at constant density as "the same discrete problem by two routes". That needs the same form on both sides:

- A1 runs twice, with the bound on in both solvers and with it off in both. The second is A1 as it was registered.
- K1 sets `wall_omega_production = "bounded"` in the case at constant density.

Row A2 and every later comparison with the constant-density model need the same form on both sides too; that is written into those tests before their run.

**Every limit stays as registered,** D1 to D4 and K1 to K4 included. A row that misses with the bound on is a miss.

**New row, and its negative control:**

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| E1 | the box above at rest: 32 by 32 cells, 20 steps of at most 400 passes, inner tolerance 1e-11: steps that end without settling | 0 | every step has to settle | 0 | none | code verification |
| E1 off | the same with the bound off | at least 1 | negative control | 1 or more | none | negative control |

Not blind: in the previews 0 steps of 50 failed with the bound and several, from step 4 on, without it.

**Not cured by this.** With a first cell of 6e-3 m (y+ to about 110 at the start) step 4 of the same box ends at 4.1e-2 with the bound on. There k and omega change by less than 1e-3 and the eddy viscosity by 4.1e-2. The cause is not known yet.

## Amendment 11 (2027-01-01): results of amendment 10, and why the other step does not settle

Hosted run 53061364952 on `5e403e569`. Every row of the three test files that ran meets its limit: `varden_sst_f1503` 7 of 7, `varden_sst_solver_f1503` 6 of 6, `vd_sst_case_f1503` 6 of 6. The heat rows C1 to C5 and row A2 were not part of it.

| Row | Result | Limit |
|---|---|---|
| A1, bound on in both solvers | largest difference 9.8e-10 | 1e-8 |
| A1, bound off in both, as registered | 1.0e-9 | 1e-8 |
| K1, `wall_omega_production = "bounded"` at constant density | 7.8e-11 | 1e-8 |
| E1 | 0 steps end without settling | 0 |
| E1 off, negative control | 9 steps, the worst at 4.9e-1 | at least 1 |

**The step that ends at 4.1e-2** (amendment 10, last paragraph). The same run carried a study of it, with trial switches that are in no branch of this record. Box at rest, compressible, first cell 6e-3 m:

| Changed | Step 4 |
|---|---|
| nothing | 4.1e-2 after 400 passes |
| the side from which the face takes its pressure held to the flux | 4.1e-2, so it is not the cause; this was the guess before the run |
| laminar | settles |
| `barth_jespersen`, or upwind convection | settles |
| `low_mach` | no step above 4e-10, though some miss the tolerance of 1e-11 |

In passes 398 to 400 pressure, temperature and speed change by 5e-5 or less and the eddy viscosity by 4.1e-2. The largest change sits in one wall cell, which goes between two states:

| Eddy viscosity of the pass before | Strain rate it leads to | `a1 omega` | New eddy viscosity |
|---|---|---|---|
| 3.857e-2 | 17.65 | 16.04 | 3.652e-2 |
| 3.652e-2 | 16.71 | 15.87 | 3.857e-2 |

Both states lie on the branch `mu_t = rho a1 k / (S F2)`. More viscosity gives more strain there, and more strain gives less viscosity, with a gain near one. In a steady run the eddy viscosity moves only half the way in each pass (`relax_mu_t`); in time it moves the whole way. So the cause is in the coupling of this model and not in the flow solver. Going part of the way in time as well would not change the state in which a step settles. Whether it cures the step, at which factor, and what it costs in passes is being measured; a cure gets its own registration first.

**A step that becomes infinite** ends the run with exit code 6 and the message "variable-density solver diverged at time ... (non-finite inner iteration)". Seen in three cases made for it; before, this was only read in the code.

## Amendment 12 (2027-01-01): part steps of the eddy viscosity are no cure; a known limit

Hosted run 53071823485, trial switches in no branch of this record. In each pass of a step in time the eddy viscosity went only part of the way to its new value. Settling was judged by the whole way, as a part step would otherwise look more settled than it is. The box of amendment 11 at rest, and a second one:

| Part | First cell 6e-3 m, compressible, step 4 | First cell 5e-2 m, `low_mach`, step 13 |
|---|---|---|
| 1 | 4.1e-2 after 400 passes | 2.0e-1 |
| 0.8 | 3.3e-2 | 2.6e-2 |
| 0.6 | 9.6e-3 | 2.3e-2 |
| 0.4 | 1.1e-2 | settles; two others stop at 6.4e-10 and 4.2e-11 |

**So no part is taken, and the code stays as it is.** The step gets better and does not settle.

**Amendment 11 said too much.** What was seen there stands: the two states of one wall cell, and that the step settles in a laminar run, with `barth_jespersen` and with upwind convection. But if the eddy viscosity and the strain answered each other with a gain near one, as it says, part steps of 0.6 would have settled. They do not. Where the flip comes from is open. The cell lies beside a corner; the speed along its wall goes between 0.115 and 0.123 m/s, in a gas that moves at 7.6 m/s towards or away from that wall.

**Part steps do not move a settled answer.** Where the full step settles, friction and heat of every wall face after 50 steps, at rest and moving, against those of full steps:

| Box | 0.8 | 0.6 | 0.4 | Full steps, start disturbed by 1e-13 |
|---|---|---|---|---|
| first cell 6e-3 m, `barth_jespersen` | 1.6e-11 | 2.3e-11 | 2.4e-11 | 3.1e-12 |
| the same, upwind | 3.0e-12 | 9.2e-12 | 1.8e-11 | 2.7e-12 |
| first cell 1e-5 m | 8.6e-8 | 5.7e-7 | 1.6e-6 | 3.1e-9 |

The inner tolerance is 1e-11; one step with 0.8 stopped at 3.2e-11. In the third row the friction answers far more to what the tolerance leaves over.

**Known limit of this item.** With `linear_upwind` and no limiter, single steps of a run in time can use up their passes with the eddy viscosity of a wall cell still changing by some percent. Seen in step 4 and in step 13 of these boxes; the steps after them go on. What it does to the end of a run was not measured. `linear_upwind_limiter = "barth_jespersen"` or upwind convection avoided it in the box with 6e-3 m. Today a case file run does not say that it happened; only the monitor `inner_iterations` shows it. The message is item F-1756 (ADR 1812), which is not on main yet, and this item should not go in before it.

## Amendment 13 (2027-01-01): of two walls equally near a cell the faster one counts

Written before the code goes into this pull request and before any run of its row. Found in F-1585 (ADR 1774, on its own branch), with a trial by hand.

**What is wrong.** A cell in a corner touches two walls, and the nearer one gives it the law of the wall. In the corner of square cells both are equally near, and the last digit of the distance decides. By hand, 32 x 32 square cells, a box that moves through gas at rest against the same box at rest in moving gas: friction of a wall face apart by 0.204 of the largest, heat by 0.060.

**Change.** Walls whose distances agree to 1e-6 count as equally near, and of those the cell takes the one along which it moves faster; at equal speeds the first, which then gives the same numbers. This is the rule of ADR 1810 (F-1754, on its own branch) for the other models. There it is a key that is off by default. Here it holds from the start and without a key, by decision of the lead: this model is not on main yet, so no result there changes. It acts only in cells with two equally near walls.

**Row A1** compares with the model at constant density, and its channel has no such cell. K1 and every later comparison in a shape with square corners would need the same rule on both sides.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| N2 | closed box at rest, 32 by 32 square cells, first cell centre 2e-3 m from the wall, walls 60 K warmer, gas starting at 20 m/s, `low_mach`, 50 steps: friction and heat of every wall face with the box wider by 1e-12 of itself, narrower by as much, and with the walls named in the other order, over the largest value | 1e-6 | that of row G1 of ADR 1774 | 1e-10 | 10,000 | code verification |
| F5 | Planted: the tolerance for equally near walls set to 0 | N2 fails | this record | fails by 1e-2 or more | - | negative control |

Not blind: the trial by hand agreed to 2e-11 with another rule for the tie.

## Amendment 14 (2027-01-01): `fluid.convective_diagonal = "kept"` is no cure either

Hosted run 53092637806, on a trial branch. In shorter trials by hand the step of amendment 11 settled with `kept` after 6 steps, so it was measured over the full 50. Boxes as in amendments 11 and 12, `linear_upwind` without a limiter, at most 400 passes, tolerance 1e-11:

| Box at rest | Without `kept` | With `kept` |
|---|---|---|
| first cell 6e-3 m, compressible | step 4 ends at 4.1e-2 | step 4 settles; step 2 ends at 1.6e-10 |
| first cell 5e-2 m, `low_mach` | step 13 ends at 2.0e-1 | step 13 ends at 1.9e-1; steps 2 and 46 at 1.0e-9 and 5.4e-11 |

**It also changes the answer.** Friction and heat of every wall face after 50 steps, with `kept` against without, over the largest value. The box is at rest, its first cell 6e-3 m; the moving box gives the same to three digits:

| Case | Friction | Heat | Steps that did not settle |
|---|---|---|---|
| compressible, `barth_jespersen` | 0.106 | 0.035 | none in either run |
| compressible, upwind | 0.084 | 0.033 | none without; with `kept` two, at 7.2e-3 and 1.2e-7 |
| `low_mach`, `barth_jespersen` | 8.6e-4 | 4.1e-4 | several in the two runs together, the first five at 9.3e-10 or less |

In the first row every step settled in both runs, so the difference belongs to the key and is not left over from the passes. Which of the two answers is nearer to the truth was not measured; the boxes are coarse.

**Decision.** `kept` is not advised against steps that do not settle, and this model keeps the default `net`. No code changes. The known limit of amendment 12 stands, and its cause is still open.
