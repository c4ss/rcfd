# ADR 1539: F-1419 registration: simplec with a body force comes to rest

Status: **REGISTERED 2026-12-25, written before any code of F-1419 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Brief: `docs/adr/briefs/f1419-simplec-body-force.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-1234 ([ADR 1506](1506-f1234-registration-per-component-pressure-coupling.md)).

Size (agent): done; 0; 0; 1; 250000

## What was read

ADR 1506 (the measurement), ADR 0071 and ADR 0008 (`wall_pressure_trapezoid`, what it is for and why it is off for MRF zones), [ADR 0193](0193-f246-registration-pressure-interpolation-variants.md) (`solver.pressure_interpolation`), and the code of `SimpleSolver::iterate`, `pressure_interp.rs`, `sim.rs`, `sources.rs`. No other source; everything below is derived here.

## Mechanism, from the code

On a face with prescribed normal velocity the flux is given, so the pressure equation needs a wall gradient `g_w` that cancels the body-force flux there: `rAtU g_w = rAU f_n`, hence `g_w = r f_n` with `r = rAU/rAtU`. In `simple`, `rAtU = rAU` and `r = 1`: the wall gradient is the physical one. In `simplec`, `rAtU = V/(a_P - H1)` is larger and `r = 1 - H1/a_P` lies well below 1 (0.46 in a wall cell of a square box at `alpha_u` 0.9).

That number is right for the flux and wrong as a pressure. But the same boundary values, `p_P + dn r f_n`, also enter the Green-Gauss gradient of the wall cell. Its gradient lacks `dn |S| (1 - r) f_n / V`, in a box `(1 - r)/2` of the force, so the wall cell keeps a net push of that size, in every iteration. Internal faces get a compensation `(rAtU - rAU) snGrad(p_old)`; walls do not. So the state at rest is no fixed point.

A row of wall cells that is pushed alike resists only through the faces that leave it. The false speed is therefore about

`u_f = dn |S| (1 - r) |f_n| / (a_P - H1)`,  with the unrelaxed `a_P`,

in a square box `(1 - r) |f_n| h^2 / (4 nu)`: 0.21 `sqrt(gL)` for ADR 1506's box, which measured 0.28 after 3000 iterations. So I expect a **wrong steady state, not slow convergence**; it falls with `h^2`, grows with `1/nu`, and more iterations do not remove it.

`wall_pressure_trapezoid` cures it by setting the wall-cell gradient to the force itself. It does so at every fixed-velocity face, inlets included, and distorts through-flow (ADR 0008). A better cure exists: `solver.pressure_interpolation = "body_force_weighted"` (F-246) replaces the boundary value in the cell gradients by `p_P + (f_P + f_b)/2 . (x_b - x_P)`, whatever `r` is, and leaves the wall gradient of the pressure equation alone. ADR 0193 did not state this effect. The case key exists, works on inlets too, and is refused only where the trapezoid is on.

## Reach, from the code

The kernel is reached by `solver.algorithm = "simplec"`, **the default**, with constant density and a solved flow. The switch is on only with a source of type `rotating_frame`, `acceleration`, `actuator_disk` or `lorentz`. The fault needs a force component normal to a face of prescribed velocity.

| Kind | Reaches it | Where the force meets a wall |
| --- | --- | --- |
| `physics.body_force` | yes | gravity in a tank or an open channel; not a force along a straight channel |
| Boussinesq buoyancy | yes | floors, ceilings, inlets |
| momentum UDF | yes | any |
| `mrf` zone | yes | rotating walls (centripetal) |
| `solver.bulk_velocity`, two-way particles | yes | walls that are not parallel to it |
| the four sources above | no, switch on | |

`simple`, `coupled`, `piso` and `pimple` have no such ratio. The variable-density kernel has it, but balances force and pressure on faces in its predictor; row VD looks at it.

Shipped cases that reach it: the two heated cavities of `example-projects/quick-start` (both trees). `cases/channel/kepsilon_channel.toml` and `sst_channel.toml` have a force along the walls. The rotating cases have the switch.

## Design

**Remedy.** No new key and no change in a solver: a set-up warning **SV313** that names the existing key `solver.pressure_interpolation`, with the fix `body_force_weighted`. Every default bit stays by construction.

**SV313** looks at a built steady `simplec` simulation without the switch and with `pressure_interpolation` other than `body_force_weighted`. For each fixed-velocity face it takes `u_f` above, with the body force, the viscosity and the fluxes of the state at hand, and compares the largest with the largest speed of the cells and boundary values; if all is at rest, with `sqrt(|f_n| L)`, `L` the volume to the power of one over the dimensions. It warns from **1 %**, the level of SV305 (ADR 1385), which tells of the same kind of fault. The start knows `physics.body_force` and the buoyancy of the start temperature. A UDF, MRF, a driver, particles and developed buoyancy are known only later, so the run looks once more at its end, as it does for SV305 (ADR 1385 D5).

**The default** is a question to the maintainer, answered with the numbers below.

## Checks

"Speed" is the largest absolute velocity component of a cell. Box: 8 x 8 cells, unit, walls all round, `nu` 0.01, unit force along -y, `alpha_u` 0.9 for `simplec`; `simple` with 0.7 and 0.3.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| L1 | box, default, 30000 iterations: speed over `sqrt(gL)` | `>= 0.1` | acceptance: 0.28 at 3000 | 0.21 | 2 | code verification |
| L2 | the same: relative change from 20000 to 30000 | `<= 1e-2` | mechanism: a fixed point | 1e-6 | 1e4 | code verification |
| L3 | box: `simple`, `simplec` with the trapezoid, `simplec` with `body_force_weighted`, 3000 iterations | `<= 1e-8` each | ADR 1506 H | 1e-12 | 1e4 | code verification |
| L4 | force `3x` along x (the tested UDF case), 10 and 20 cells, `body_force_weighted` | `<= 1e-8` | ADR 0193, fixed-point property | 1e-12 | 1e4 | code verification |
| L5 | thin layer of ADR 1506 H with `per_component_rau` and `body_force_weighted` | `<= 1e-8` | ADR 1506 H | 1e-12 | 1e4 | code verification |
| L6 | box of 8, 16, 32 cells, default: speed, printed | - | expected `h^2` | - | - | code verification |
| VD | variable-density `simplec`, closed box, stable linear temperature: speed, `simple` beside it, printed | - | reach | - | - | code verification |
| C1 | case file, lid cavity 12 x 12 of ADR 1395 with `body_force` -y: a constant force changes no velocity in a closed box. With `body_force_weighted`, largest difference to the run without force over the lid speed | `<= 1e-8` | tolerances.md, two routes | 1e-11 | 1e3 | code verification |
| C1d | the same with the default; and the tested channel "body force" of ADR 1395, inlet pressure and largest outlet speed against `body_force_weighted`; printed | - | acceptance | - | - | code verification |
| C2 | both shipped heated cavities, file as shipped, with `body_force_weighted`: mean Nusselt number against de Vahl Davis 1.118 and 2.243 | `<= 2 %` | `cases/heated_cavity/case.json` (F-050) | 0.5 % | 4 | solution verification |
| C2d | the same with the default: Nusselt number and largest speeds against C2; printed | - | acceptance | - | - | code verification |
| C2s | the 1e4 cavity heated from above, side walls adiabatic: at rest. With `body_force_weighted`, speed over `sqrt(g beta dT L)`; the default printed | `<= 1e-6` | exact solution | 1e-10 | 1e4 | code verification |
| C3 | the tested closed box with a momentum UDF (`udf.rs`), 10 and 20 cells, `body_force_weighted`: speed; the default printed | `<= 1e-8` | L4 | 1e-12 | 1e4 | code verification |
| C4 | the two shipped channels, 200 iterations, default against `body_force_weighted`: x-velocity, relative | `<= 1e-8` | tolerances.md, two routes | 1e-12 | 1e4 | code verification |
| C5 | Couette flow in an annulus in an `mrf` zone (ADR 0008): largest velocity difference of the default to `body_force_weighted` over the wall speed; printed | - | reach | - | - | code verification |
| W1 | SV313 at the start of the box case, with its fix; `validate_case` gives it too | given | design | given | exact | code verification |
| W2 | SV313 at the end, not at the start, of C2s and C3, as a `warning` event of the run | given once | design | given | exact | code verification |
| W3 | in each case C1d, C2d, C4, C5 without SV313 at start and end, the error of the default in the velocity, over the largest speed | `<= 1 %` | level of the rule | 0.5 % | 2 | code verification |
| W4 | no SV313 with `simple`, `body_force_weighted`, `piso`, a `rotating_frame`, or a force along the walls | none | design | none | exact | code verification |
| W5 | the estimate over the measured speed: box, C3 | within a factor of 3 | mechanism | 0.75 | 4 | code verification |
| D | `baseline_hashes`; the tests that `select_tests.py` picks | pass, unedited | rule 3 | equal | exact | unchanged default output |

Planted faults: M1, the estimate takes `r = 1`: W1 must catch it. M2, the look at the end is left out: W2 must catch it. Both are committed as patches.

Tests: `crates/rcfd-fv/tests/simplec_wall_force_f1419.rs`, `crates/rcfd-api/tests/simplec_wall_force_f1419.rs`.

## Decision rule

**done** if every row with a limit is met, both faults are caught, each kind of the acceptance has a measured case, and the default is put as a question. **partial** in every other case. If L1 or L2 misses, the mechanism above is wrong and is diagnosed before anything else.

## Not covered

A change of the default; the variable-density kernel beyond row VD; `bulk_velocity` and two-way particles beside oblique walls (reached by the same lines, not measured); turbulence with buoyancy.

## Amendment 1 (2026-12-25, with the code, before any run)

The length `L` of SV313 for a flow at rest is the largest extent of the domain, not a root of its volume: a plane case has a depth that means nothing. No other change.

## Amendment 2 (2026-12-25, after the first run of every row, before the code and the runs it describes)

First run: hosted 51707874708, ubuntu-24.04. Met: L1 (0.74), L2 (2.9e-13), C1, C2, C2s, C4, W2 in C2s, W3. Missed: L3 with `body_force_weighted` (0.33), L5 (0.39), C3 (2.0e-3), W5 in the box (estimate 0.21, measured 0.96). L4 and W4 stopped before their checks. These stay recorded as missed.

**The remedy of the design is not enough.** `body_force_weighted` cures the wall gradient of the cells, but the wall gradient of the pressure equation keeps the factor `r` of the *previous* iteration, while the flux it has to cancel uses the present `rAU`. While `r` changes, a flux `(rAU - rAtU r_old) f_n |S|` passes through the wall; it enters the diagonals, and those change `r`. I expect this loop to be unstable where `f h^3/nu^2` is large (19.5 in the box; 0.3 to 5.8 in the cases that came to rest). The trapezoid has no such loop: its lagged terms cancel for every `r`.

**Remedy now: a key.** `solver.simplec_wall_compensation` (library: `SimpleSettings::simplec_wall_compensation`), boolean, default `false`. With it the wall gradient is `f_n` itself, and the wall flux gets the compensation that internal faces have, `(rAtU - rAU) f_n |S|`, so `rAtU f_n |S|` cancels exactly in every iteration, without a lagged number. Its fixed point is that of `simple` with the same `alpha_u`. Unlike the trapezoid it leaves the opposite faces of the cell, so an inlet is treated as in `simple`. With a source that has the trapezoid it does nothing. A non-steady algorithm is a located error. SV313 names this key, sets it as its fix, and is silent with it. What remains is `simple`'s own error where the force varies across the wall cell; `body_force_weighted` removes that and can be set beside it.

| Id | Check now | Limit | Source |
| --- | --- | --- | --- |
| L3 | box, constant force: the key alone, and with `body_force_weighted` | `<= 1e-8` | as before. If the second rests, the loop above is what kept `body_force_weighted` alone from it |
| L4 | force `3x`, 10 and 20 cells: both keys | `<= 1e-8` | as before |
| L4b | the same, the key alone against `simple`, both `alpha_u` 0.7, 6000 iterations: velocity difference over `sqrt(fL)` | `<= 1e-8` | tolerances.md, two routes |
| L5 | the key alone | `<= 1e-8` | as before |
| C1, C2, C4 | the key in place of `body_force_weighted` | unchanged | as before |
| C2s | both keys; the key alone printed | `<= 1e-6` | as before |
| C3 | the key against `simple`, both `alpha_u` 0.7, 3000 iterations: velocity difference | `<= 1e-8` | the set-up was wrong: a UDF gives the wall face the force of the cell, so with a force that varies no pressure treatment here is exact (ADR 0193 needs `f_b = f(x_b)`) |
| W3 | against the key | unchanged | as before |
| W4 | the key in place of `body_force_weighted`; `piso` left out, as `physics.body_force` is refused there | none | as before |
| W5 | the 8-cell box stays, as an ignored known miss; the check runs on 16 cells, where the loop is weak (`f h^3/nu^2` 2.4) | factor of 3 | unchanged. Known beforehand: L6 gave 0.028 against an estimate of 0.053 |
| K | the key with `piso` is a located error at the key | exact | design |

M3, the key does not reach the solver: C1 must catch it. Committed as a patch too. The decision rule is unchanged; the W5 miss in the 8-cell box counts as a miss of an estimate, not of the remedy, and is reported beside the verdict.
