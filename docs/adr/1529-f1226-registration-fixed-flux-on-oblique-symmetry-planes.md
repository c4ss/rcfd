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

## Amendment 2 (2026-12-24, before any library code): part A2 measured, the remedies, the configuration

Hosted run 51634135661, `ubuntu-24.04`, commit c292ca1e4.

| Row | `E` | by hand | Column of the largest error |
| --- | --- | --- | --- |
| E0 nr 8 | 8.366e-3 | 8.070e-3 | 6 |
| E0 nr 16 | 5.099e-3 | 2.501e-3 | 6 |
| E1 nr 16, 40 columns | 2.505e-3 | 2.501e-3 | 12 |
| E2 nr 16, 40 columns, twice the length | 2.526e-3 | 2.501e-3 | 16 |
| E3 400 steps | 5.099e-3 | 2.501e-3 | 6 |
| E4 no transposed stress | 4.956e-3 | 2.501e-3 | 6 |
| E5 1 degree; 4 degrees | 5.324e-3; 4.202e-3 | 2.727e-3; 1.595e-3 | 6 |

**The arithmetic is right and the excess comes from the inlet.** In column 10 every ring agrees with it to 4e-6 at nr 8. At nr 16 the axis ring's error swings from column to column, -1.5e-2, +5.5e-2, -1.3e-2, +9.3e-3, -9.0e-3, +1.6e-3, -5.1e-3 ..., dying out by about a quarter per column (by half at nr 8), and column 6, the first of the measured stretch, still carries it. V2a's 20 columns are part of ADR 1192's set-up, so this is not repaired by a finer mesh; E1 is only the proof.

**Its source, by reading.** `VofSolver::reconstruct` builds the cell acceleration from the face values of force minus pressure gradient. A face whose velocity is given enters with the value **zero**. On a symmetry plane that is right. On an inlet it is not: nothing is known about the acceleration there, and in the first column the known value of the inner face is averaged with a zero, so that column gets about half the pressure gradient. The first column's flow by cell velocities is 8 % below the flow through its faces.

### Remedy 1: `VofSettings::plane_tensor_rau`, default `false`

`per_component_rau` divides by the Cartesian diagonals `a_kk`. A symmetry or slip face with coefficient `c_f = mu_f |S| / d_n` and tangential factor `kappa` (1, or the Navier factor) contributes `c_f [(1 - kappa) I + kappa n n^T]` to the momentum of its cell, a tensor. The present code takes its diagonal implicitly and its off-diagonal part `c_f kappa n_k n_j` from the last iterate; that part depends on the frame. With the option the whole block goes into the pressure coupling:

    A_c = diag(a_kk) + sum_f c_f kappa (n n^T, off the diagonal),    B_c = V A_c^-1,
    HbyA = A_c^-1 H',   H'_k = H_k + sum_(j != k) A_kj u_j^lagged   (the explicit part taken back),
    u = HbyA + B_c g,   face: gamma_f = n . interp(B) n,   old-flux term: n . interp(rho B) n.

It is ADR 1196's derivation with the cell's 3 x 3 block in place of its diagonal. `A_c` turns with the frame, so the coupling does. In a cell without off-diagonal part the formulas of `per_component_rau` are used as they are, so on planes along the axes both give the same bits; it subsumes `per_component_rau`. The momentum predictor stays segregated: a turned run and the aligned one may differ on the way, not in the steady state.

### Remedy 2: `VofSettings::inlet_force_one_sided`, default `false`

In a cell with a face whose velocity is given **and lets flow through** (`|u_b . S| > 1e-12 |u_b| |S|`), that face is left out of the reconstruction, of the sum (where it is zero already) and of the tensor `T`. The cell then takes the acceleration of its other faces, which is exact for a uniform pressure gradient. Walls, symmetry and slip planes keep their zero. Where `T` would become singular (inlets on both sides of a cell; determinant below 1e-3 of the full one) the cell keeps the present tensor.

Both are library settings of the VOF solver without a case key, as those of ADR 1194 and ADR 1196. With both off no existing expression changes.

### The configuration

`oblique_symmetry_flux`, `plane_tensor_rau`, `inlet_force_one_sided`, everything else at its default, and the number of correctors by this rule: 3 (the default) if the nr 16 run with 3 meets W, else 6 (C6 of part A). The choice is made once by the printed row A3 and then holds in **every** row of part B.

### Added checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| A3 | the configuration at nr 16 with 3 and with 6 correctors | chooses the number | rule above | open | - | code verification |
| G1 | lid flow of P2 in the box **not** turned: `plane_tensor_rau` against `per_component_rau`, 5 steps | equal bits | design | equal | exact | code verification |
| G2 | the same: `inlet_force_one_sided` on and off (no inlet) | equal bits | design | equal | exact | code verification |
| WT | 2-degree wedge turned by 45 degrees: W, and rotation residual against the one not turned | W; each `<= 1e-8` | as Q and R | 1e-9 | 10 | code verification |
| NR | negative control of R: `per_component_rau` in place of the tensor | `> 1e-8` | part A: 3.2e-5 | 3e-5 | 3e3 | code verification |
| NV | negative control of V: `inlet_force_one_sided` off, 6 correctors | order `< 1.5` | part A2: 0.71 | 0.71 | 2 | solution verification |

WT, like Va, is recorded and does not change the verdict: the roadmap does not ask for it.

### Mutations

K1 the off-diagonal part of `A_c` is dropped (R, WT). K2 `inlet_force_one_sided` is not read (V). K3 the VOF step takes `pressure_bc` with the planes open (P2, Q). K4 `plane_tensor_rau` is not read (W). K1, K2 and K3 are committed as patches, K4 is run only.

The decision rule stands, with G1, G2, NR and NV added to the rows that **done** needs.

### Row A3 (2026-12-24, hosted run 51634889753, commit d837288eb)

nr 16 with 3 correctors: finite, but Courant 154, W missed. With 6: Courant 4.18e-2, W met, `E(16)` 2.770e-3. By the rule above the configuration has **6 correctors**, in every row of part B. The tests of part B are written and run after this line.

## Addendum 1 (2026-12-24): the results

**In one configuration the pipe flow meets every clause of the acceptance.** The boundary condition itself was there already (ADR 1194). New are two opt-in settings of the VOF solver: `plane_tensor_rau`, a pressure coupling that does not depend on the direction of the plane, and `inlet_force_one_sided`, which stops the inlet from spoiling V2a.

Configuration: `oblique_symmetry_flux`, `plane_tensor_rau`, `inlet_force_one_sided`, `n_correctors = 6`, the rest at its default. Hosted runs: 51635363953 (`ubuntu-24.04`, commit cc38e97dc, tests and mutations) and 51636287988 (`gate.yml`, selected, `windows-latest`, commit 83f421ed9).

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| P1 faces closed at any angle | all | 112 of 112; without the setting 0 | yes |
| P2 flux through them | `<= 1e-14` | 4.3e-17 | yes |
| P3 the setting off | `>= 1e-6` | 3.4e-2 | yes |
| W 2-degree wedge, 200 steps | finite; Courant `<= 1` | finite; 4.12e-2 | yes |
| Q turned quarter wedge | finite; Courant `<= 1` | finite; 6.73e-2 | yes |
| R its rotation residual, `D_u`, `D_p` | each `<= 1e-8` | 3.2e-10, 1.0e-9 | yes |
| V order between nr 8 and 16 | `>= 1.5` | **1.553** (8.128e-3, 2.770e-3) | yes |
| Va against the closed form | `<= 0.1` | nr 8: 7.2e-3; nr 16: **0.1075** | **no** |
| N closed planes alone | not finite | step 16 | yes |
| NR `per_component_rau` for the tensor | `> 1e-8` | 3.3e-5, 5.2e-5 | yes |
| NV without the one-sided force | order `< 1.5` | 0.714 | yes |
| G1, G2 | equal bits | equal | yes |
| WT thin wedge turned by 45 degrees | W; each `<= 1e-8` | finite, 4.12e-2; 2.7e-9, 8.1e-9 | yes |
| D default | equal | by the diff, nothing that the default reaches computes differently; `baseline_hashes` passes, unedited | yes |
| X existing tests | no new failure | 222 passed, 0 failed, 99 ignored in 41 binaries: the VOF tests of `rcfd-fv` and `rcfd-api`, `baseline_hashes` and the new file | yes |

**Va** is missed at nr 16: the largest error lies 10.8 % above the closed form, limit 10 %. The closed form alone would give order 1.69. The rest was not traced; the ends of the pipe are the likely source, as in part A2, where 40 columns gave 2.505e-3. Kept as an ignored test. It does not change the verdict.

**V is met with little to spare**: 1.553 against 1.5. The estimate was 1.69.

### Mutations

| Mutation | Caught by |
| --- | --- |
| K1 the off-diagonal part dropped (`tensor`) | R (3.3e-5), WT |
| K2 the one-sided force not read (`inlet`) | V (0.714) |
| K3 the planes open in the step (`planes`) | P2 (3.4e-2), R, WT |
| K4 the tensor not read (run only) | W (not finite at step 18), V, NV, WT |

The mutated runs were made with Va not yet ignored; it fails without a mutation too and is not counted.

### Deviations

- Parts A and A2 asked two questions that the registration had not foreseen; both amendments were committed before the code and the runs they govern.
- No existing test, golden, mutation patch or hash was edited.

### What is not proven

- Two phases, turbulence, cavitation or the venturi with the new settings; a skewed mesh; a mesh with inlets on several sides.
- nr 16 with 3 correctors: finite, but Courant 154 (row A3). The two settings do not replace correctors where the diffusion number is large, here 26 across a ring.
- An observed order beyond nr 16. The closed form falls to 1.50 between nr 16 and 32 at 2 degrees, as the chord of the wedge takes over.
- The same condition in the other solvers: F-1333 (ADR 1406). A case cannot reach any of these settings; VOF cases take no symmetry patch.

**Decision: done** by the registered rule: P1 to P3, W, Q, R, V, N, D, X, G1, G2, NR and NV are met in one configuration and every mutation is caught.

Size (actual): done; 0; 0; 2; not measured

## Open questions for the maintainer

1. V2a is met with ADR 1192's mesh, step, length and measure, but with 6 correctors and three settings that are off by default. Does that satisfy the acceptance? Recommended: yes. The acceptance asks for an opt-in and names no solver settings.
2. Should the settings become defaults of the VOF solver? Recommended: not now. Decide `oblique_symmetry_flux` together with the default of F-1333's key, and the two new ones after a two-phase case has run with them.

### For the lead: roadmap entries

> ADR 1529, 2026-12-24, done: in one opt-in configuration of the VOF solver ADR 1192's pipe flow meets every clause. The 2-degree wedge and the quarter wedge turned by 45 degrees stay finite for 200 steps (Courant 0.041 and 0.067), the rotation residual is 1.0e-9, V2a's order between nr 8 and 16 is 1.553 (limit 1.5). The boundary condition is ADR 1194's oblique_symmetry_flux; new are plane_tensor_rau, a pressure coupling that does not depend on the direction of the plane, and inlet_force_one_sided, without which oscillations from the inlet hold the order at 0.71; 6 correctors are needed. Library only, no case key; defaults unchanged. One check outside the acceptance is missed: the error at nr 16 is 10.8 % off the closed form, limit 10 %.

No follow-up item. F-127 can take up its venturi (clause 2) with this configuration.
