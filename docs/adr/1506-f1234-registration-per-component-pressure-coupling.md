# ADR 1506: F-1234 registration: per-component pressure coupling in the three single-phase kernels

REGISTERED 2026-12-24, before any code or run of F-1234. Brief: `docs/adr/briefs/f1234-per-component-coupling.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-127.

## What is known

A plane that fixes one velocity component raises that component's momentum diagonal. The segregated kernels put the mean of the three diagonals in place of each one, so in a layer that is thin between two such planes the pressure acts too weakly on the flow along it. ADR 1196 cured this in VOF and ADR 1479 in the variable-density kernel, with `per_component_rau`. ADR 1233 probe 2 measured it in PISO: a torque of `2.69 c` on its annulus, `1.69 c` too much.

`solver.component_diagonal = "corrected"` (ADR 0010) repairs the steady state of `H`, but the pressure still acts through the mean: ADR 1479 A3 diverged with it, and F-1333 measured that `simplec` with `corrected` runs away on an annulus 0.1 high between symmetry planes.

How the option relates to its neighbours:

- **F-127** (partial): venturi, bubble column, Euler-Euler and the VOF wedge at nr 16. VOF has its own option; nothing here touches it.
- **F-1333** (held for the maintainer) and **F-1226** (todo): a symmetry plane that is oblique to the axes lets flow through, because its pressure condition is not fixed-flux. That is a fault of a boundary condition; this is one of a coefficient. Neither cures the other. An oblique thin layer needs both, and even then this option helps less: the diagonals are those of the Cartesian components, and in a layer at 45 degrees the two components across it have the same diagonal. Row O measures it in the variable-density kernel, which closes oblique planes already.

## Design

**Name.** Library: `per_component_rau: bool` in `PimpleSettings` and `SimpleSettings`, as in `VdSettings`; default `false`. Case: a third value of the existing key, `solver.component_diagonal = "per_component"`. The key already chooses how the kernels treat unequal diagonals, its values exclude each other, and a separate key would allow `corrected` beside it, which would do nothing.

**Meaning**, the same in all kernels. Per active component `rAU_k = V/a_kk` and, in `simplec`, `rAtU_k = V/max(a_kk - H1_k, 1e-3 a_kk)`; `HbyA_k = H_k/a_kk`; `u_k` is corrected with component `k`'s own coefficient; on a face with unit normal `n` each `interp(rAU)` or `interp(rAtU)` becomes `sum_k n_k^2 interp(rAU_k)` or `sum_k n_k^2 interp(rAtU_k)`: the pressure coefficient, the `simplec` flux terms, the old-flux term of a time step, the body-force flux. With equal diagonals these are the present formulas. In MRF zones, which always use `corrected`, the option takes its place.

**Body forces** are supported in SIMPLE and PISO/PIMPLE: cell `rAU_k f_k`, face `sum_k n_k^2 interp(rAU_k)` times the face force, so that a balanced pressure gradient cancels it exactly. In `simplec` the wall pressure takes the ratio `rAU/rAtU` of the last iteration; with the option it is kept per wall face and not written to a restart file, so a continued `simplec` run with a body force starts with ratio 1: other bits, the same converged state.

**The pressure-lag estimate** of PISO (ADR 0073) uses the same coefficients as the step.

**Refused at `solver.component_diagonal`**, by name: `coupled`, `compressible`, `time_advance = "fractional_step"`, VOF, `[mesh.overset]`, `[mesh.adapt]`, `[cosim]`, `[components]`, immersed solids, `consistent_correctors.enabled`, `rhie_chow.step_consistent`, and variable density with gravity (ADR 1479). Moving and sliding meshes are supported in PISO/PIMPLE.

**Files.** A small new module of `rcfd-fv` holds the shared formulas; `pimple.rs`, `simple.rs` and `varden.rs` call it. In `pimple.rs` the lines of F-1397 (the flux of coupled faces) are not changed; they read `gamma_p`, which the option sets before them.

## Set-ups

- **T**: ADR 1233's T0 (`crates/rcfd-api/tests/solved_rotation_f1066.rs`), copied, with `dt = 0.01`: annulus and 60-degree sector, 200 steps at `Omega = 1` from the Couette field, `c_h` the mean over the last 100.
- **S**: steady Couette flow, `annulus_3d`, 96 x 24 x 1 cells, radii 1 and 2, height 0.1 (and 0.01), `nu` 1, inner wall at speed 1, symmetry at both ends, from rest, `tolerance_u` and `tolerance_p` 1e-8, at most 5000 iterations; `simple` and `simplec`, default relaxation.
- **V**: a layer between symmetry planes in the variable-density kernel through a case file: `box_3d` 20 x 8 x 1 with the size, fluid and step of ADR 1479's flat layer at 2 degrees, `pimple`, 200 steps.
- **H**: the closed box 8 x 8 x 1, 1 x 1 x 0.01, symmetry in z, constant body force along y, from rest and `p = 0`; `simple` and `simplec` 300 iterations, PISO 20 steps.
- **Q**: lid cavity 12 x 12, walls all round: `simple`, `simplec`, `piso`, `pimple` (3 outer iterations), 50 iterations or steps, each also with a constant body force; library level.
- **X**: lid-driven box 12 x 12 x 6 of size 1 x 1 x 0.5, `nu` 0.01, `dt` 0.02, 50 steps, `piso`: all walls (Xa), and symmetry in z (Xb).
- **F**: the shipped `cases/axial_fan_sector/axial_fan_sector.toml` (steady, `simplec`, rotating frame, rotational seams) as it is and with the option.
- **O**: ADR 1479's flat layer at 2 degrees, plain and turned by 45 degrees about its axis.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| B | ADR 1479's tests of B2 and B10, unedited: 200 steps of 0.01 s | finite, Courant `<= 1` | roadmap | 0.040 | 25 | code verification |
| T | the option: `abs(c_h/c - 1)`, annulus and sector | `<= 2.35e-2` | ADR 1233 T0 | 1.6e-2 | 1.5 | code verification |
| Tc | the default, annulus: the same measure | `> 0.5` | ADR 1233 probe 2 | 1.69 | 3 | code verification |
| S1 | the option, height 0.1, `simple` and `simplec`: converged | both tolerances met within 5000 | F-1333: `corrected` runs away in `simplec` | 500 | 10 | code verification |
| S2 | the same: largest error of the velocity over the wall speed | `<= 1e-2` | second-order scheme, 24 cells | 1e-3 | 10 | solution verification |
| S3 | the option at height 0.01; default and `corrected` at both heights: S1's and S2's measures printed | - | comparison | - | - | code verification |
| V | the option through the case key: finite, Courant number | `<= 1` | ADR 1479 F | 0.03 | 30 | code verification |
| Vc | the default in the same case | non-finite, or stopped with an error, before step 200 | ADR 1479 A9 | step 7 | - | code verification |
| H | the option: largest speed over `sqrt(g L)` | `<= 1e-8` | balanced forces | 1e-12 | 1e4 | code verification |
| Q | the option against the default: velocity, pressure, flux, relative | `<= 1e-10` | the formulas coincide | 1e-15 | 1e5 | code verification |
| Xa | the option against the default: velocity over the lid speed | `<= 1e-10` | no unequal diagonal | 1e-15 | 1e5 | code verification |
| Xb | the option against `corrected`: velocity over the lid speed | `<= 1e-2` | both consistent; they differ in the coupling | 1e-3 | 10 | code verification |
| Xc | sum of the pressure iterations, Xa over default and Xb over `corrected` | `<= 1.25` | no cost elsewhere | 1.0 | 1.25 | code verification |
| F1 | the option: the fan case converges to its own tolerances | within its 6000 iterations | the shipped case | as the default | - | code verification |
| F2 | iterations, option over default | `<= 1.25` | no cost elsewhere | 1.0 | 1.25 | code verification |
| F3 | option against default: mean inlet pressure and largest velocity, relative | `<= 1e-2` | only the seams can give unequal diagonals | 1e-4 | 100 | code verification |
| O | plain and turned layer with the option: first non-finite step, Courant number, printed | - | relation to F-1333 | open | - | code verification |
| R | each refusal of the design | located at `solver.component_diagonal`, naming the cause | design | as said | exact | code verification |
| D | default: `baseline_hashes`, `varden_ideal_hash`, `motion_mesh_bits_f1065` | pass, unedited | the lead's rule | equal | exact | unchanged default output |
| Dq | default bits of the cavities of Q | equal to those of the base commit, taken before the library is changed | the lead's rule | equal | exact | unchanged default output |
| E | suites of `rcfd-fv` and `rcfd-api` | no failure that the base does not have | the lead's rule | 0 | exact | unchanged default output |

Mutations, each to be caught by a row above: M1 the key does not reach PISO; M2 SIMPLE keeps the averaged face coefficients; M3 PISO keeps `HbyA_k = H_k/a_p`; M4 the refusals are not made. M1 and M2 are committed as patches.

Tests: `crates/rcfd-fv/tests/per_component_f1234.rs`, `crates/rcfd-api/tests/per_component_f1234.rs`.

## Decision rule

**done** if every row that has a limit is met and every mutation is caught. **partial** in every other case. Rows with "-" as limit do not count. A run that shows a set-up to be defective may be repeated with a corrected set-up only after an amendment; both runs are reported.

Size (agent): done; 0; 0; 0; 250000

## Not covered

The default of `solver.component_diagonal`; a formula for layers oblique to the axes; turbulence; `[dynamic_mesh]` beyond the sliding join; VOF.

## Amendment 1 (2026-12-24, after the first run of rows H, Q, Dq and O, before the repeat of H)

Row H missed for `simplec`: largest speed 0.88 `sqrt(g L)` against 1e-8 (`simple` 6.2e-12). The set-up is defective, not the option: `simplec` with a body force does not come to rest without `wall_pressure_trapezoid`, whatever the diagonals. A comparison that was not registered shows it (8 x 8 x 1 closed box, body force, 300 iterations, largest speed over `sqrt(g L)`):

| Box | Option | without trapezoid | with |
| --- | --- | --- | --- |
| height 1, walls all round (equal diagonals) | off | 0.73 | 1.2e-14 |
| the same | on | 0.73 | 6.3e-14 |
| height 0.01, symmetry in z | off | 1.9e2 | 5.0e2 |
| the same | on | 0.88 | 4.7e-12 |

Row H for `simplec` is repeated with `wall_pressure_trapezoid = true`, as the case layer sets it for a rotating frame; limit unchanged, `<= 1e-8`. The first run stays recorded as missed on a defective set-up. By the decision rule the repeat counts.

## Amendment 2 (2026-12-24, after the first run of every row, before the repeats of S and of H for PISO)

Two rows missed. Comparisons that were not registered show for each that the set-up is at fault.

**S1, S2, `simple`**: non-finite within 5000 iterations with every value of the key, at both heights. "Default relaxation" meant the case defaults `alpha_u` 0.9, `alpha_p` 1.0, which are those of `simplec` (the schema says about 0.3 for `simple`). At height 1, where the layer is not thin, `simple` with the option runs away with them too; with 0.7 and 0.3 it is finite at heights 0.1 and 1, with the same largest cell speed 0.964. S is repeated for `simple` with `alpha_u` 0.7, `alpha_p` 0.3, the library's own defaults; limits, tolerances and the cap of 5000 unchanged. `simplec` is not changed.

**H, `piso`**: 2.4e-6 against 1e-8. From `p = 0` the first step accelerates the fluid before the pressure is known, and that error decays with the viscous time, which is long against 20 steps of 0.02 s. The default gives the same 2.4e-6 at height 1, with symmetry planes and with walls, and tighter pressure solves change nothing. (In the thin layer the default gives 7.8e-12, because its false sink brakes the flow.) So the row measured the start, not the balance. It is repeated for PISO from the balanced pressure `p = -y`; limit unchanged, `<= 1e-8`.

Both first runs stay recorded as missed on defective set-ups; by the decision rule the repeats count. S3 becomes an ignored record, because it has no limit and takes minutes.

## Amendment 3 (2026-12-24, after the first repeat of S, before the second)

With amendment 2 `simple` with the option meets S2 (1.97e-3) at height 0.1 and misses S1: 5000 iterations without `tolerance_u`. At height 0.01 it converges in 1339. A comparison that was not registered (2000 iterations, library level): the velocity stands still, its change per iteration is 3e-10 at iteration 1000 and 1e-14 at 2000, and the pressure residual is 3e-10, while `res_u` stays between 1e-1 and 4e-3. `res_u` is the largest of three residuals, each over its own component's scale, and the axial velocity of this flow is zero: its residual is rounding error over rounding error. `corrected` at height 1, where the layer is not thin, shows the same (8e-3 at iteration 2000). So the row measured noise.

S1 is repeated for `simple` with `solver.residual_norm = "scaled"`, which exists for this and takes one scale for all components. `simplec`, the tolerances, the cap and the limits are unchanged. The run under amendment 2 stays recorded as missed. This is the last repeat of S: if it misses, S1 is missed.
