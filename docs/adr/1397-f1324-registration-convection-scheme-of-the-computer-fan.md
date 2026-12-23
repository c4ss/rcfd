# ADR 1397: F-1324 registration: a convection scheme with which the torque balance of the 120 mm fan closes

Status: **REGISTERED 2026-12-23, written before any code of F-1324 and before any flow run with another scheme than `upwind`.** Meshes were probed beforehand with `rcfd run --check-only`; that is disclosed below. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1324-fan-convection-scheme.md` ([the brief](briefs/f1324-fan-convection-scheme.md)) under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1324-fan-convection-scheme` at 16a18f351. Scratch folder `E:/projects/cfd/w49i-work/f1324-fan-convection-scheme-scratch`.

Size (agent): done; 0; 2; 1; 300000

**The question behind it:** which number for the pressure rise, the torque and the efficiency of `ComputerFan::default()` can be trusted. **No validation:** no measured data of this fan exist. What can be shown here is how far the numbers depend on the scheme, the mesh and the wall cells.

This item changes no solver code, no default, no shipped case and no recorded number.

## What is known

From [ADR 1381](1381-f1312-registration-first-flow-of-the-computer-fan.md), `upwind`, design flow 0.065025 m^3/s, 3000 rpm, whole fan:

| Mesh | total rise [Pa] | static rise [Pa] | wall torque of the rotor [N m] | efficiency | not from the walls [N m] | as a share |
|---|---|---|---|---|---|---|
| C | 46.94 | 3.23 | 0.012401 | 0.783 | 2.576e-3 | 20.8 % |
| M | 47.79 | 4.08 | 0.012556 | 0.788 | 1.879e-3 | 15.0 % |

97 to 98 % of the part that no wall supplies is the difference between the `upwind` face value and the linear one; the linear face values, the pressure and the Coriolis source together leave 2e-5 to 4e-5 N m, 0.2 to 0.4 %. Half of it arises ahead of the blade. It fell by 1.37 from C to M, that is with order 0.9.

From [ADR 0077](0077-wave35b-solver-robustness-under-automation.md), [ADR 0078](0078-wave35c-fan01-deficit-diagnosis.md), [ADR 0081](0081-wave36b-solver-robustness-follow-ups.md) and [the milestone](../milestone-fan.md), all on the FAN-01 sector with another topology: `linear_upwind` and `tvd_van_leer` diverged, `tvd_minmod` did not; `tvd_minmod` took the net angular momentum away and left 20 Pa of false swirl energy; second-order runs stalled in cycles at the blade root and the hub; `linear_upwind` with the Barth-Jespersen limiter was stable and kept second order on a smooth flow.

## The schemes in the source

`solver.convection` has 14 names (`crates/rcfd-api/src/schema.rs`), and `solver.linear_upwind_limiter` one limiter. The matrix is always `upwind`; the rest is a deferred correction, so a converged run has the pure scheme (`crates/rcfd-fv/src/convection.rs`). **At the seam** the source treats them in three ways:

| At the pairs of the seam | Names |
|---|---|
| `upwind` stays | `upwind`, `high_resolution`, `compressive`, `bounded_central` |
| the linear value, weighted by the factor | `blended` |
| the full linear value, **without a limiter** | `central`, `linear_upwind`, `quick`, and the six `tvd_*` |

So the limiter of `tvd_minmod` and of `linear_upwind` does not act at the seam, and the three bounded names that stay `upwind` there keep a first-order part. No flow was run with any of them on the offset seam before. Row S1 below measures all of them there without a flow.

**Arms.** **T**: `convection = "tvd_minmod"`. **L**: `convection = "linear_upwind"` with `linear_upwind_limiter = "barth_jespersen"`. L is taken as the second arm because it is the only other limited scheme that has been stable on a fan passage here (ADR 0081), and because its limiter is of another kind: it limits the gradient of a cell, not the value of a face. Both are of second order where the flow is smooth. `tvd_van_leer` diverged on FAN-01. `blended` has a factor to tune and is not used.

## Meshes

All `c_grid` with `c_grid_construction = "offset_seam"`, growth 1.2. Counts: `n_up`, `n_chord`, `n_down`, `n_side`, `n_nose`, `n_core`, `n_span`, `n_gap`, `n_bl`.

| Mesh | Counts | First cell [m] | Cells | Angle | Skewness | Ratio in length to the one before (from the cells) |
|---|---|---|---|---|---|---|
| C | 10, 28, 14, 10, 3, 2, 21, 9, 3 | 7e-5 | 36675 | 66.4 | 1.55 | |
| M | 14, 40, 20, 14, 4, 2, 30, 12, 4 | 5e-5 | 102420 | 67.4 | 1.41 | 1.408 |
| F | 20, 56, 28, 20, 6, 3, 42, 17, 5 | 3.5e-5 | 287438 | **70.8** | 1.93 | 1.411 |
| W | 14, 40, 20, 16, 4, 2, 30, 16, 6 | 2.5e-5 | 123440 | 67.3 | 1.41 | (for y+) |

**F is above the 70 degrees of the warning SV101.** Thirteen sets near these counts were probed and all lie between 70.6 and 71.2; none was found below 70. It is used as it is: a warning asks for care, and the angle is part of what the three meshes test. The next finer mesh of the same ratio would have 0.81 million cells and need about 14 s per iteration, 8 hours for 2000 iterations; it does not fit. F at 4 to 5.5 s per iteration on a hosted runner (F-1312: 1.4 s for M) gives 1000 iterations with `upwind` and 2500 to 3000 with the arm in the 5.5 hours of a job. Memory: about 2 GB of 16.

W halves the first cell of M and has six layers in place of four, so that the stack of layers is as high as in M (0.248 against 0.268 mm). `n_side` 16 is not wanted but needed: with 14 the angle is 71.3.

## The case

That of ADR 1381, setting G, unchanged but for the scheme: `simplec` with its defaults, k-omega SST with `upwind` for k and omega, 30 mm ahead and 40 mm behind, uniform axial inflow in the absolute frame, fixed outlet pressure.

**Start.** Every run starts from the `upwind` solution of its own mesh and flow: `upwind` until both residuals are below 1e-9 or for 1000 iterations, the restart file of [ADR 1383](1383-f1314-registration-checkpoint-and-restart-of-the-two-equation-turbulence-state.md), then a new run of the case with the arm. The end of the first part is recorded as run U, so `upwind` on F comes with it. On C each arm is also started from the uniform inflow (runs T0, L0).

**Length** of the second part: until both residuals are below 1e-9, or 4000 iterations, or 330 minutes of the job. A run cut by the time before 2000 iterations is continued once from its restart file, and the iterations are added.

## The runs

| Step | Runs | When |
|---|---|---|
| 1 | T and L on C, M, F; T0 and L0 on C: 8 runs | always |
| 2 | relaxation, one change each, on the coarsest mesh on which the arm did not settle, from the same start: K1 `velocity_correction = "face_flux"`; K2 `alpha_p = 0.5`; K3 `alpha_u = 0.7` | only for an arm that does not settle on one of C, M, F |
| 2b | the first of K1, K2, K3 that settles, on the finer meshes; the arm is then named with its change | as above |
| 3 | the winner on W; on W with `turbulence.wall_omega = "low_re"` | if there is a winner |
| 4 | the winner on M at 0.0554625 and 0.0459 m^3/s | if there is a winner |

K1 and K2 change the way and not the solution (ADRs 0084 and 1377); K3 changes the dissipation of the face fluxes and so, slightly, the solution.

**The winner** is the arm that settles on C, M and F and meets B1. If both do, the one with the smaller largest grid convergence index of G1. If neither meets all of it, the arm that settles on M with the smaller share in B1 is used for steps 3 and 4 and is called the better arm, not the winner. If none settles on M even with step 2, steps 3 and 4 do not run and C1 is reported missed, with the cause.

**Cause, if none settles** (the method of [ADR 1377](1377-f1310-registration-the-growing-flow-on-the-default-fan-passage.md)): from the record of every iteration the alternation of successive pressure changes, the class (grows or stands), the period, and the cell of the largest change of velocity with its place; with K1 to K3 as the single changes. No factor is tuned.

The runs are hosted, at most four jobs at a time, `ubuntu-24.04`, four threads, on `gate/f1324-fan-scheme`, deleted afterwards.

## Definitions

As in ADR 1381, for the whole fan: rotor torque `T` from the walls of blade and hub; total rise, static rise `rho (p_out - p_in - c_z^2/2)`; efficiency `Q * total rise / (T omega)`. **Balance torque** `T_b`: the angular momentum flux out less in, less the torque of the shroud. **False part** `e = T_b - T`. All are now recorded in every iteration, and the value of a run is the **mean over its last 1000 iterations** (the last value if the residuals fell below 1e-9).

**Settled** here, in the words of the task: the message of F-1315 ([ADR 1387](1387-f1315-registration-a-steady-run-says-that-its-residuals-have-grown.md)) is absent at the end, no guard has tripped, and over the last 1000 of at least 2000 iterations the largest less the smallest value is at most 5e-3 of the mean for `T`, `T_b` and total rise, and at most 5e-3 of 69.32 Pa (the total rise of the reduced-order model, as in ADR 1381) for the static rise. A run below 1e-9 is settled. The residuals are given beside it but have no limit: limiters keep residuals from falling, and ADR 1381 asked for 1e-4 in addition; whether that would be met is said.

**Grid convergence index** from C, M and F with the ratio `r` = 1.41 between neighbours: with `d1 = f_M - f_F`, `d2 = f_C - f_M`, order `p = ln(d2/d1)/ln r`, at most 2, and `GCI = 1.25 abs(d1/f_F) / (r^p - 1)`. If the values do not run one way (`d2/d1 <= 0`) or the differences grow (`d2/d1 <= 1`), there is no order, and the rule for two meshes is used with the formal order 2: `GCI = 3 abs(d1/f_F) / (r^2 - 1)`. Source of formula and factors: NASA Glenn, "Examining Spatial (Grid) Convergence", NPARC tutorial (read 2026-12-23), after Roache. A cap at 2 makes the band wider, not narrower.

**What a data sheet calls pressure.** ANSI/AMCA 210-99, "Laboratory Methods of Testing Fans for Aerodynamic Performance Rating" (the scan that public.resource.org publishes as incorporated in United States law; read 2026-12-23), section 3.4: *fan total pressure* is total at the outlet less total at the inlet (3.4.3); *fan static pressure* is that less the velocity pressure of the mean outlet speed, "therefore" **static at the outlet less total at the inlet** (3.4.5); *free delivery* is the point where the fan static pressure is zero (3.5.2); *fan static efficiency* is the total efficiency times static over total pressure (3.4.11). M. R. Duckitt (thesis, Stellenbosch University, 2026) uses the same: the "fan static pressure curve" from an ISO 5801 rig is the total-to-static rise over flow. So the curve of a data sheet, "static pressure" over flow with zero at free delivery, is the **static rise (total to static)** of this ADR, and it is what the table of the three flows gives first. That a given manufacturer follows the standard is not shown here.

## Checks

`crates/rcfd-api/tests/fan_convection_scheme_f1324.rs`. "Row n" is the row of [the tolerance table](../process/tolerances.md).

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| C1 at least one arm settles on C, M and F with the default relaxation | as defined | acceptance ("the flow settles") | T yes; L on C and M | none | solution verification |
| B1 the winner on M: `abs(e) / T` | `<= 2 %` | acceptance | 0.5 to 1.5 % | 1.3 | solution verification |
| B2 the winner: order with which `e` falls from C to F, `ln(abs(e_C)/abs(e_F)) / ln(r^2)`; if `abs(e)/T` is at most 0.5 % on both M and F the order is noise and the row is met by that | `>= 1.5` | acceptance ("at the order registered"); row 4, within 0.5 of the formal order 2; 0.5 % is the range in which a settled run may move | 1.3 to 2 | none | solution verification |
| G1 the winner: grid convergence index on F of total rise, `T` and efficiency, each | `<= 3 %` | acceptance | 2 to 5 % | none | solution verification |
| G2 the same of the static rise, in Pa and as a share of the total rise, and of `U` | stated | the static rise is a small difference of large numbers | 1 to 3 Pa | none | solution verification |
| R1 T0 against T, and L0 against L, on C: relative difference of `T`, total rise and efficiency, where both settle | `<= 5e-3` | acceptance ("the same answer"); the range in which a settled run may move | 1e-3 | 5 | code verification |
| Y1 the winner on W against M: relative change of `T`, total rise and efficiency; y+ of both | `<= 3 %` | the band of G1: a wall cell that moves the numbers by more than the mesh does would have to be part of it | 1 to 4 % | none | solution verification |
| Y2 on W, `wall_omega = "low_re"` against `"automatic"`: the same three | `<= 3 %` | as Y1 | 2 to 6 % | none | solution verification |
| K relaxation runs of step 2, one change each | class and range for each | acceptance ("a row with one change at a time") | not needed for T | none | solution verification |
| Q1 three flows on M: static rise, total rise, `T`, both efficiencies, `e`, settled or not | stated | acceptance | static rise 4, 10, 17 Pa | none | solution verification |
| A1 mass balance and efficiency of every settled run | `<= 1e-3`; `> 0` and `<= 1` | ADR 1381, A2 and A3 | 1e-6; 0.8 | 1000; 0.2 | solution verification |
| S1 without a flow: uniform axial flow seen from the rotor, `u = c_z e_z - omega x r`, on mesh C; the convection operator of each scheme against exact face values, summed with the arm of its cell; whole fan, split into seam and inside. T and L | `<= 2.5e-4` N m | 2 % of the wall torque of M, as B1 | 5e-5 | 5 | code verification |
| S2 the same with `upwind`: the control that S1 can see the fault | `>= 1e-3` N m | negative control of S1; half of 2.6e-3 N m arises ahead of the blade | 2e-3 | 2 | code verification |
| S3 the same for the other 11 names, given as a table | stated | the task ("which hold on the offset seam") | those with `upwind` at the seam keep a seam part | none | code verification |
| P1 every case is accepted, survives a round trip through its text and carries scheme, limiter, relaxation, wall option and flow of its run | as said | acceptance; "not a silent setting" | as said | exact | code verification |
| P2 the grid convergence index on the example of the NASA page (0.97050, 0.96854, 0.96178, ratio 2) | order 1.786170, index 0.103083 %, to the digits given | row 7, the published digits | equal | exact | code verification |
| P3 the criterion on made-up series: settled; drifting by 1 %; swinging by 1 % in one of the four monitors at a time; with the message of F-1315 | settled; the others not | negative control of C1 | as said | exact | code verification |

S1 to S3 and P1 to P3 stay in the suite. The flow runs are one ignored test, chosen by the environment.

**Mutations**, on a copy: MU1 the limiter key of arm L is not passed on (P1; committed); MU2 the index leaves out the factor 1.25 (P2); MU3 S1 is evaluated with `upwind` in place of the scheme (S1).

## What I expect

T settles on all three meshes with residuals that stand between 1e-6 and 1e-4. L settles on C, perhaps not on F, with a cycle at the blade root or in the tip gap. `T` rises to about 0.013 N m and the total rise to 50 Pa, since less false swirl reaches the blade; efficiency 0.77 to 0.80 with either torque. The static rise stays a few Pa. The least certain rows are G1 and Y2: a blade with y+ of 3 to 6 lies in the buffer layer, where the wall law is weakest.

## Decision rule

**Done** if C1, B1, B2, G1, R1, Y1, Y2, A1, S1, S2 and P1 to P3 are met and G2, K, Q1 and S3 are given. **Partial** otherwise, with the missed rows named. A miss is not repaired by another setting, mesh or limit. The answer to the question of the maintainer is given either way: a number with its band where G1, Y1 and Y2 hold, and the largest known spread where they do not.

## Not covered

Validation; transition (the chord Reynolds number is 2e4 to 4.5e4); frame, struts, bell mouth and the finite hub; another scheme for k and omega; the length of the domain; `rom_reference` (F-1326); unsteady flow; a change of a default.
