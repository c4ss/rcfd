# ADR 1529: F-1226 registration: the pipe flow on wedges with oblique symmetry planes

REGISTERED 2026-12-24, before any code or run of F-1226. Brief: `docs/adr/briefs/f1226-oblique-fixed-flux.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-127.

## What is there already

The item was proposed by ADR 1193. Since then F-127 has built most of it in the library, as settings of the VOF solver that are off by default:

| Clause of the acceptance | State |
| --- | --- |
| fixed-flux whatever the normal, opt-in | built: `VofSettings::oblique_symmetry_flux`, `pressure_bc_with` (ADR 1194) |
| rotated quarter wedge finite, Courant `<= 1` | met with that setting alone (ADR 1194, 7.1e-2) |
| its rotation residual `<= 1e-8` | met with that setting alone (ADR 1194, 1.1e-9) |
| 2-degree wedge finite, Courant `<= 1` | missed with it alone; met with `per_component_rau` beside it (ADR 1196, 4.1e-2) |
| V2a order `>= 1.5` | **never measured**: nr 16 diverges with both settings (ADR 1196) |

Open are therefore V2a, and whether **one** configuration meets every clause: so far the two geometries were met with different ones. `per_component_rau` uses the Cartesian diagonals, which are not the same in a turned frame, so its rotation residual is in doubt.

F-1333 (ADR 1406, held for the maintainer) gives the steady, PISO, PIMPLE and variable-density solvers a case key for the same boundary condition. It leaves VOF as it is, because a case with `multiphase` takes no symmetry patch. So this item stays with the VOF solver of ADR 1192, adds no case key and does not touch `pressure_bc`, `VectorField` or another solver. F-1234 (pull request 87) is the per-component coupling of the other solvers; VOF is outside it.

## Can V2a be met at all?

Yes, by arithmetic done before this text. For developed flow the discrete problem is one-dimensional: each ring face carries the viscous force that balances the pressure on the area inside it, `u_i - u_(i+1)` is that slope times the distance of the centroids, and the flow rate is the inlet's. Solved in closed form for the wedge's trapezoids it gives `E(8)` = 8.1e-3 (measured in ADR 1196: 8.4e-3) and `E(16)` = 2.5e-3, order **1.69**. The largest error sits in the axis cell, where the centroid offset `h^2 / (12 r)` is not small, hence less than 2. At 10 degrees the arithmetic gives a negative order, as the chord error of the wedge, `1 - cos^2`, dominates; so V2a is measurable at 2 degrees only.

## Part A: why nr 16 diverges (no library change)

Set-up: ADR 1192's pipe flow on the 2-degree wedge as ADR 1196 built it, nr 16, 200 steps of 0.01 s, `oblique_symmetry_flux` and `per_component_rau` on, phase-fraction sub-steps inert (`courant_max` infinite; equal phases). "W" is the limit of the acceptance: every value finite and the Courant number of the new flux `<= 1` at each step. Each row changes one thing.

| Row | Switch | Candidate |
| --- | --- | --- |
| B | none | the base; ADR 1196: refused at Courant 716.5 |
| T | `full_viscous_stress = false` | the transposed stress, explicit from the last step. It is summed over internal faces only, so a closed plane's share is missing: for constant viscosity the sum over all faces is about zero, and what is left on a wedge is a force `+mu u_r / r^2` |
| C6, C12 | 6 and 12 correctors | too few correctors |
| O5 | 5 outer iterations without relaxation | terms lagged by one step |
| D | `dt` = 0.0025 s, 800 steps | the diffusion number of nr 8 |
| S | side planes hold the exact velocity | the planes themselves |
| M | `ddt_correction = false` | the old-flux term |
| T32 | T at nr 32 | how far T carries |

Printed for B and T: the largest radial velocity and its cell, steps 1 to 20. Also printed, for nr 8: the rotation residual Qr against Qa with both settings on, and with T beside them (**R**, **RT**); `E(8)` and `E(16)` of T.

Reading rule: B must miss W. A switch that alone meets W names the cause; if several do, all are named, and the one that acts on a single term (T, S, M) goes before those that only iterate more or step less (C, O, D). If none does, the cause is not located.

Part A decides which remedy is built. The remedy, with its formulas and mutations, is registered by an amendment before its code. If existing settings already meet every row below in one configuration, none is built.

## Part B: the checks of the item

One and the same set of switches, "the configuration", is used in every row. It is named in the amendment, before the run.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| P1 | fixed-flux and `(1, 0, 0, 0)`: every face of kind symmetry, shear and partial slip on a box turned about (1, 2, 3) by 40 degrees, no normal near an axis | all faces | roadmap | all | exact | code verification |
| P2 | after 5 steps of a lid-driven flow in that box: flux through those faces over lid speed times face area | `<= 1e-14` | ADR 1406 Z1 | 1e-16 | 100 | code verification |
| P3 | negative control: P2 with the setting off | `>= 1e-6` | negation of P2, eight decades off | 1e-3 | 1e3 | code verification |
| W | 2-degree wedge, nr 8, 200 steps: finite; Courant number at every step | finite; `<= 1` | roadmap | 4.1e-2 | 25 | code verification |
| Q | quarter wedge turned by 45 degrees: the same | finite; `<= 1` | roadmap | 7.1e-2 | 14 | code verification |
| R | rotation residual of Q against the aligned quarter wedge, `D_u` and `D_p` as ADR 1193 A2-d | each `<= 1e-8` | roadmap | 1e-9 | 10 | code verification |
| V | V2a: order between nr 8 and nr 16, `courant_max` at its default | `>= 1.5` | roadmap | 1.69 | 1.1 | solution verification |
| Va | `E(8)` and `E(16)` against the arithmetic above, 8.07e-3 and 2.50e-3, relative | `<= 0.1` | the closed form is exact for developed flow; ADR 1196 is 3.7 % off at nr 8 | 0.04 | 2.5 | solution verification |
| N | negative control: W with `oblique_symmetry_flux` alone | not finite within 200 steps | ADR 1194 (step 16) | step 16 | - | code verification |
| D | default: `git diff` shows only additions that the default does not reach; `baseline_hashes` unedited | passes | roadmap | equal | exact | unchanged default output |
| X | existing tests of `rcfd-fv` that run VOF, and the VOF tests of `rcfd-api` | no failure that the base does not have | rule 3 | 0 | exact | unchanged default output |

Mutations: at least one that removes the remedy (caught by V or W) and one that opens the planes again in the VOF step (caught by P2 or Q). They are named in the amendment; at least one is committed.

Tests: `crates/rcfd-fv/tests/oblique_fixed_flux_f1226.rs`. All runs are hosted, one job at a time; nothing is run on the maintainer's machine.

## Decision rule

**done** if P1 to P3, W, Q, R, V, N, D and X are met in one configuration and the mutations are caught. **partial** if a row of the roadmap (P1, W, Q, R, V, D) is met only in different configurations, or is missed. Va is recorded and does not change the verdict. A missed row stays as an ignored `*_known_miss` test with its limit. Limits are not changed after a run.

Size (agent): done; 0; 0; 1; 164473

## Not covered

A case key; the default of any setting; other solvers (F-1333, F-1234); the venturi and its cost; two phases on a wedge; planes that turn during a run.

## Amendment 1 (2026-12-24): part A measured; why is `E(16)` twice the arithmetic?

Hosted run 51633615814, `ubuntu-24.04`, commit b501e5578. Nothing above is changed.

| Row | First non-finite step | Largest Courant number | `E(16)` | W |
| --- | --- | --- | --- | --- |
| B base | 39 | 1.2e64 | - | missed |
| T no transposed stress | 36 | 2.9e41 | - | missed |
| C6, 6 correctors | none | 4.103e-2 | 5.099e-3 | **met** |
| C12, 12 correctors | none | 4.102e-2 | 5.099e-3 | **met** |
| O5, 5 outer iterations | 11 | 1.4e69 | - | missed |
| D, a quarter of the step | none | 1.026e-2 | 5.099e-3 | **met** |
| S, exact sides | none | 3.993e-2 | 6.96e-4 | **met** |
| M no old-flux term | 37 | 2.2e45 | - | missed |
| T32, T at nr 32 | 20 | 3.1e44 | - | missed |

**Read by the rule**: no term of the equations is the cause (T and M miss). Three correctors are too few at this step: 6 are enough, and so is a quarter of the step. S shows that the planes take part. The growth, a factor of 2.1 per step, starts in the first two columns at mid-radius, not at the axis. The remedy for nr 16 is an existing setting, `n_correctors = 6`.

**The rotation residual is missed** with `per_component_rau`: 3.2e-5 and 5.1e-5 (R), 4.1e-6 and 6.5e-6 (RT), against 1e-8. So no configuration at hand meets every clause.

**V2a is in doubt.** With `E(8)` = 8.37e-3 the order would be 0.71. `E(16)` = 5.099e-3 is the same with 6 and 12 correctors and with a quarter of the step, and ADR 1479 measured 5.1e-3 with another solver, so it is the discrete steady state and no iteration error. The arithmetic above gives 2.5e-3. One of the two misses something. Before any remedy this is measured:

### Part A2 (printed, no limit; no library change)

Both settings, 6 correctors, 2-degree wedge, 200 steps unless said otherwise. For each run: `E`, the cell where it sits, and beside it the arithmetic solution's `E` for the same mesh.

| Row | Change |
| --- | --- |
| E0 | nr 8 and 16, with the error of each ring in column 10 beside that of the arithmetic, the axis ring's error along the pipe, and the flow through each column by face fluxes and by cell velocities |
| E1 | nr 16, 40 columns |
| E2 | nr 16, 40 columns in a pipe twice as long, `E` over the middle 0.04 m |
| E3 | nr 16, 400 steps |
| E4 | nr 16, no transposed stress |
| E5 | nr 16, wedge of 1 degree and of 4 degrees |

Reading: if the ring errors in column 10 agree with the arithmetic, the excess comes from the ends (E1, E2 show which way); if they do not, the discrete equations differ from the arithmetic, and the ring where they part names the term.
