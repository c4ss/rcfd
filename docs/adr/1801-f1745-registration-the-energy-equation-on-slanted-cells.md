# ADR 1801: F-1745 registration: the energy equation keeps its diffusion on slanted cells with every convection scheme

Status: **REGISTERED 2026-12-31, before the code and its runs.** The diagnosis below was made by hand with the program as it stands.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Branch `f1745-heat-on-slanted-cells`, on top of F-1741 (ADR 1797).

Size (agent): small to medium, one pull request

## Diagnosis

**What is wrong.** Where the line between two cell centres is not normal to the face between them, the diffusive flux has a part that follows from the gradient of the cells. The solvers form that gradient only when the *convection* scheme needs one (`ConvScheme::needs_gradient`). With `solver.convection = "upwind"`, `"central"` or `"blended"` it is never formed and the part is left out. The run converges, keeps its energy and gives no message. **The error does not become smaller with a finer mesh.**

**Since when.** From the first import (`f71f6e2cb`, 2026-10-13) for constant density, and from the first commit of the solver for a gas of variable density (`a0b12b675`, 2026-10-14). ADR 0190 (2026-11-05) describes it as the way the options work and refuses its keys with these schemes; how large the error is was not measured there.

**Where, in the energy equation.**

| Code | Used for |
|---|---|
| `varden.rs`, `solve_energy` | `ideal_gas` and `real_gas`, steady and in time |
| `scalar.rs`, `sweep_ext`, through `EnergySolver` | constant density, prescribed flow, conjugate heat |
| `radiation.rs`, `iterate_with_implicit` | the same with P1 radiation |

A gas of several species (`varden/species.rs`) and the enthalpy method (`solidification.rs`) always have the part.

**Which defaults.** `solver.convection` is `linear_upwind`, which has the part, so a case that does not write the key is right. It is wrong where someone writes one of the three schemes. Divergence messages recommend `upwind`, so users are sent there.

**How large, by hand.** Unit cube, conduction between 300 and 400 K, closed form `k dT / L`; and gas at 1 m/s between two walls, `Pe = 20`, inlet `sin(pi y)`, closed form by separation of variables. Heat through the walls against the closed form, percent. "bricks" are bricks cut into six tetrahedra with the inner points moved, "free" is a mesh of a free mesher; 8, 16 and 24 cells over the height.

| Case | `upwind` | `central` | `blended` | `linear_upwind` | `tvd_van_leer` |
|---|---|---|---|---|---|
| conduction, bricks 8 / 16 / 24 | +8.2 / +8.1 / +9.5 | the same | the same | -0.6 / -0.2 / -0.1 | the same |
| conduction, free 8 / 16 / 24 | +5.7 / +6.6 / +6.5 | the same | the same | -1.4 / -0.8 / -0.5 | the same |
| flow, bricks 8 / 16 / 24 | +10.0 / +8.6 / +8.2 | +6.4 / +6.2 / +6.4 | +7.5 / +6.8 / +6.9 | -0.8 / -0.7 / -0.5 | -0.1 / -0.4 / -0.4 |
| flow, free 8 / 16 / 24 | +17.5 / +12.9 / +9.2 | +9.7 / +7.2 / +5.3 | +11.9 / +8.7 / +6.3 | 0.0 / -0.4 / -0.4 | +1.3 / +0.1 / -0.2 |

The mean temperature of the flow is off by 3 to 11 percent with the three schemes and by at most 1.8 percent with the other two. `upwind` holds its own first-order error of convection as well, which does go away with the mesh; `central` shows the part of this fault alone.

The small error of `linear_upwind` in the conduction row is of another kind: the *report* `heat_flow` of the constant-density solver sums the straight part only, as the gas did before ADR 1797. The temperatures there are right.

**Against the slant.** Conduction with `central` on 12 x 12 x 12 bricks whose inner points are shaken: mean angle between the normal of a face and the line of the centres, over the inner faces of the cells at the two walls, against the error: 1.9 degrees 0.1 percent, 3.7 0.4, 5.6 0.9, 7.5 1.6, 9.3 2.6, 11.1 3.8; the tetrahedra above have 12 to 21 degrees. The error follows the square of the angle and passes 1 percent at 6 degrees.

**The same pattern outside the energy equation, not repaired here:** scalars and species of `scalar.rs`; momentum of the variable-density and the coupled solver, and of the others with `non_orthogonal_correctors = 0`; `k`, `omega`, `epsilon` and `nuTilda`, whose default `turbulence.convection` **is** `upwind`, so on slanted cells they lack the part by default. Not measured.

## Would earlier results move?

Yes, by reading, so the repair needs a key. Tests that run the energy equation with one of the three schemes on slanted cells, or fix that the part is absent: `gradient_equations_f291.rs` and the tests of ADR 0190 (they hold that the keys are refused because nothing is there), `wall_velocity_consumers_f1271.rs` and `symmetry_sink_f1223.rs` (rings), `vd_moving_mesh_f1504.rs` and `vd_limiter_f1649.rs` (cylinders). On boxes the part is zero up to round-off, which may still move last digits under a hash. The numbers were not run: with the key off nothing can move.

## Decision

**D1.** New key `energy.slanted_diffusion`, `"by_scheme"` (default, as today) or `"always"`: the diffusion of the energy equation has its slanted part whatever `solver.convection` is. The convection keeps its scheme.

**D2.** It works at the three places above, with conjugate heat and P1 radiation. The part is treated as `linear_upwind` treats it: from the last iteration, and in a run in time with constant density from the last step.

**D3.** With `"always"` the report `heat_flow` is the heat of the equation, with the slanted part, for constant density too. With `"by_scheme"` the reports stay as they are.

**D4.** The key is refused, at the key, where nothing reads it: `energy.enabled = false`, the compressible density-based solver, free surfaces and the enthalpy method. A gas of several species accepts it, as it has the part already.

**D5. Warning SV326**, category `solver`, at `energy.slanted_diffusion`, fix `"always"`: the energy equation runs with one of the three schemes and `"by_scheme"`, and the inner faces of the cells at walls of given temperature have a mean angle, weighted with the area, of at least 6 degrees. A wall here is a patch whose temperature is given on its faces and through which nothing flows. The text names the angle and the patch, and says that cells which all lean the same way give no such error.

**D6.** Hash as before when the key has its default. No existing test, golden or stored value is edited. The question whether `"always"` should become the default goes to the maintainer by way of the lead.

## Rows

| Row | Check | Limit | Source of the limit | Estimate | Kind |
|---|---|---|---|---|---|
| S1 | conduction, unit cube of 384 tetrahedra (bricks 4), constant density, `central`, `"always"`: largest error of a cell temperature over the 100 K, and of the heat through both walls | 1e-7 | least squares is exact for a linear field | 1e-9 | code verification |
| S1c | the same with `"by_scheme"`: error of the heat | at least 3 percent | diagnosis, 8 percent | 8 percent | control |
| S2 | S1 with a gas at rest, `low_mach`, `upwind`, heat and temperatures | 1e-6 | as S1 | 1e-8 | code verification |
| S3 | the flow of the diagnosis through a unit cube of 3072 and of 24576 tetrahedra (bricks 8 and 16), `central`, `"always"`: heat through the walls | 2 percent and 1 percent | closed form; `linear_upwind` has 0.8 and 0.7 | 0.7, 0.3 percent | code verification |
| S4 | one step in time and P1 radiation: with `"always"` and `upwind` the temperatures differ from `"by_scheme"`; with `linear_upwind` the two values of the key give the same bits | all | D1, D2 | met | code verification |
| S5 | D4: each refusal at the key | all | D4 | met | code verification |
| S6 | SV326: comes on the cube of tetrahedra with `upwind`, `central` and `blended`; goes with its fix, with `linear_upwind`, on a box of bricks and with adiabatic walls | all | D5 | met | code verification |
| S7 | earlier tests, `baseline_hashes`, case hashes unedited | pass | D6 | pass | no regression |

**Planted fault:** `"always"` forms the gradient with the boundary values left out of the diffusion of the wall faces (the wall faces keep the straight part only). S1 must fail.

**Not claimed:** the other equations of the list, stability on very flat cells (there the explicit part is the known limit of `linear_upwind` as well), an order of convergence, the default.

## Amendment 1, 2026-12-31, before any run of the rows

- **S1, S1c and S2** give the exact linear temperature on all six sides, not on two with four adiabatic ones. On an adiabatic side the gradient of a cell takes the value of the cell for that of the face, which is not exact where the two lie at different places along the wall. So a linear field is not exact there with any scheme. That is a second reason for the small error of `linear_upwind` in the conduction row of the diagnosis; how it divides between this and the report was not measured, and the sentence "the temperatures there are right" is withdrawn.
- **S3** keeps its adiabatic sides, as its limits allow for them.

## Results, first hosted run, 2027-01-01

Run 53082902344 (Windows, the rows alone); clippy of `rcfd-fv` and `rcfd-api` was clean in run 53080362740.

| Row | Result | Limit | Verdict |
|---|---|---|---|
| S1 | temperatures 2.7e-15, heat 3.0e-15, with `upwind`, `central` and `blended` | 1e-7 | passed |
| S1c | without the key the heat is off by 18 percent | at least 3 percent | passed |
| S2 | 1.0e-12 and 9.7e-13 | 1e-6 | passed |
| S3 | 1.73 percent with 8 cells, 0.72 percent with 16 | 2 and 1 percent | passed |
| S4 | in time and with P1 radiation the key acts; with `linear_upwind` no bit moves | all | passed |
| S5 | the test stopped at "no energy equation" | all | **open, see below** |
| S6 | SV326 comes and goes as registered | all | passed |
| S7 | not run yet | pass | open |

The planted fault is caught: S1 reads 3.0e-2.

**S5.** The cases of the test had no boundary conditions, so they were refused for that before the key was looked at. Its first check, that the key is not refused where it belongs, could therefore not fail. The cases are now complete, and each one has to start without the key. The refusals themselves and the limit are unchanged. Written before the corrected test ran.

## Amendment, 2027-01-01: on main, on top of F-1741 alone

The commits of this item were carried to the branch `f1745-gas-and-liquid-slanted`, which stands on `f1741-gas-wall-heat` and not on F-1555, F-1695 to F-1697 any more. The sentences above about a gas of several species (D4) and the balance of ADR 1780 apply once those are on `main`. Rows, limits and the planted fault are unchanged, and everything runs again on this branch.

## Results on main, 2027-01-01

[Run 53093896051](https://github.com/c4ss/rcfd/actions/runs/53093896051) (Windows, this branch on top of F-1741): 90 test files, 517 tests passed, 0 failed, 77 ignored as before.

| Row | Result | Verdict |
|---|---|---|
| S1 to S4, S6 | as in the first run | passed |
| S5 | each refusal comes at the key, and each case starts without it | passed |
| S7 | every test named under "Would earlier results move?", `baseline_hashes` and the case hashes, unedited | passed |

No stored value moved. The planted fault was caught in run 53082902344 on the older branch and runs again in the pull request.

After that run three texts were changed and nothing else: the warning SV326 and the case schema said 5 to 10 percent on tetrahedra, while row S1c and the table of the diagnosis reach 18. They now say 5 to 18 percent in the cases measured, which is no upper bound. `tests/slanted_cells_f1745.rs` is run again for that.

**Limits.** The key is off by default, so a case with `upwind`, `central` or `blended` on tetrahedra keeps the error and gets the warning. Not repaired: scalars and species, momentum of the variable-density and the coupled solver, and the turbulence equations, which lack the same part (see the diagnosis; not measured here).

## Amendment, 2027-01-01, before the run: a warm turbulent gas on slanted cells

#1572 (F-1503, ADR 1646: k-omega SST in the variable-density solver) changes the same heat step. Joined with F-1741 it left the reported wall heat of a turbulent gas wrong on slanted cells; that repair, and rows S8 and S9 with `linear_upwind`, are in ADR 1797. Here are the same two rows with `upwind` and `energy.slanted_diffusion = "always"`, where the part along the wall comes from the gradient of this item alone.

The channel of row K2 of ADR 1646: 20 by 1, 60 by 40 cells, Reynolds 25,000, gas at 2, walls at 3, SST with the law of the wall, 3000 iterations. Once with straight cells, once with every inner point moved along the channel by `0.6 y (1 - y) sin(pi x / 20)`. Walls and ends stay where they are, and the cells at the walls lean by up to 31 degrees.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S8 | slanted cells: heat of the two walls and the two ends against what the gas carries away, over the heat of the walls | 1e-6 | K2 of ADR 1646 holds 1e-8 on straight cells; the gradient here is iterated | 1e-8 | 100 | code verification |
| S9 | heat of the walls, slanted against straight cells | 5 percent | the least that the missing part cost on tetrahedra (5 to 18 percent, above) | 2 percent | 2.5 | solution verification |

k, omega and momentum keep their own missing part on slanted cells, so S9 holds their share as well.

**Planted fault:** the part along the wall with no more than the laminar conductivity, as the plain join had it. S8 must fail.
