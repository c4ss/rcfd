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

## Addendum 1 (2026-12-23): steps 1 and 2, design point

Hosted run [51278715129](https://github.com/c4ss/rcfd/actions/runs/51278715129), harness `crates/rcfd-api/tests/fan_convection_scheme_f1324.rs`: the 8 runs of step 1, each made once. Steps 3 and 4 (y+, wall treatment, two lower flows) run as [51342676281](https://github.com/c4ss/rcfd/actions/runs/51342676281) and follow in addendum 2; the decision below does not depend on them.

**The answer first.** With either scheme the torque balance closes to better than 1 % where `upwind` leaves 11 to 21 %, and every run settles with the default relaxation. **The numbers of the fan are still not known to 3 %**: from mesh M to mesh F they move again, and the registered index misses its limit for the pressure rise and the efficiency.

### 1. Did the flow settle?

Yes, all eight, with the default relaxation, so step 2 (K1 to K3) did not run. F-1315's message is absent everywhere.

| Run | Iterations | End | Largest range of the four monitors over the last 1000 | Residuals u, p at the end |
|---|---|---|---|---|
| T on C, M, F | 4000, 4000, 3497 | count, count, time | 1.1e-5 | 6e-5, 1.1e-4; 3e-5, 1e-4; 1.7e-5, 8e-5 |
| L on C, M, F | 4000, 4000, 2908 | count, count, time | 3e-6 | 2e-7, 4e-7; 5e-7, 3e-6; 5e-12, 9e-12 |

T stands with the pressure residual at 1e-4, as limited schemes do. The criterion of ADR 1381 (both residuals at most 1e-4) would be met by L everywhere and by T on F, and missed by T on C (1.1e-4) and, by a hair, on M (1.0e-4).

**From rest** (R1): T0 and L0 on C agree with T and L to 2e-6 or better in torque, total rise and efficiency.

### 2. The numbers

Whole fan, 0.065025 m^3/s, 3000 rpm.

| Scheme | Mesh | Total rise [Pa] | Static rise [Pa] | Wall torque [N m] | Efficiency | False part [N m] | Share | y+ on the blade, largest and mean |
|---|---|---|---|---|---|---|---|---|
| T | C | 50.13 | 7.04 | 0.013243 | 0.784 | 1.380e-4 | 1.04 % | 6.4, 2.2 |
| | M | 49.73 | 7.30 | 0.012978 | 0.793 | 1.071e-4 | 0.83 % | 5.4, 1.6 |
| | F | **51.11** | **8.59** | **0.013085** | **0.808** | 0.923e-4 | 0.71 % | 4.2, 1.1 |
| L | C | 47.23 | 6.00 | 0.012515 | 0.781 | 0.838e-4 | 0.67 % | 6.5, 2.2 |
| | M | 49.63 | 7.90 | 0.012802 | 0.802 | 0.563e-4 | 0.44 % | 5.4, 1.6 |
| | F | 52.13 | 9.70 | 0.013175 | 0.819 | 0.693e-4 | 0.53 % | 4.2, 1.1 |
| upwind | C | 46.94 | 3.23 | 0.012401 | 0.783 | 25.76e-4 | 20.8 % | 6.1, 2.3 |
| | M | 47.79 | 4.08 | 0.012556 | 0.788 | 18.79e-4 | 15.0 % | 5.1, 1.6 |
| | F | 48.36 | 5.27 | 0.012630 | 0.792 | 13.65e-4 | 10.8 % | 4.0, 1.1 |

**A fault of the harness, without effect on T and L:** its line for the `upwind` start averages over the last 1000 iterations, and those starts had only 1000 in all, so on C and F the average holds the start-up. The table gives the last iteration instead, where residuals are 1e-10 and below; C and M then equal ADR 1381 in every digit. The harness is left as it ran.

**Order and index** by the registered rule (ratio 1.41, index on F):

| Quantity | T: order, index | L: order, index | upwind: order, index |
|---|---|---|---|
| Total rise | none (turns back), **8.2 %** | none (differences grow), **14.6 %** | 1.1, 3.1 % |
| Wall torque | none (turns back), 2.5 % | none (differences grow), **8.6 %** | 2.1, 0.7 % |
| Efficiency | none (differences grow), **5.7 %** | 0.7, **9.4 %** | none (differences grow), 1.8 % |
| Static rise | none (differences grow), 3.9 Pa, 7.6 % of the total | 0.2, 38 Pa (no use: order near zero) | none, 3.6 Pa |

The small index of `upwind` is no merit: its numbers change little from mesh to mesh, with 11 % of the torque still false on the finest. This index does not see that; the balance does.

**Why no order.** Not shown by a run. Three things change from M to F besides the size: the angle (67.4 to 70.8 degrees), the layers (4 to 5), and y+, whose mean falls from 1.6 to 1.1. Row Y1 separates the last one.

### 3. The false part

Parts in 1e-3 N m, from the budget of ADR 1381; "scheme and rest" is what is left after pressure and Coriolis source.

| Run | False part | Scheme and rest | Pressure | Coriolis source |
|---|---|---|---|---|
| T on C, M, F | 0.138, 0.107, 0.092 | 0.127, 0.077, 0.053 | 0.008, 0.003, 0.001 | 0.003, 0.027, 0.038 |
| L on C, M, F | 0.084, 0.056, 0.069 | -0.004, 0.024, 0.029 | 0.006, 0.003, 0.001 | 0.082, 0.029, 0.040 |

The order of the false part from C to F is 0.58 for T and 0.28 for L, limit 1.5: **missed**. What the scheme makes has become as small as what the Coriolis source at the cell centre leaves, and that part does not fall from M to F. For T, the scheme's own part falls with order 1.3. The way out of the row (at most 0.5 % on both M and F) fails too: L has 0.44 and 0.53 %, T 0.83 and 0.71 %.

### 4. The winner

By the rule both arms qualify (settled on C, M, F; B1 met), and the smaller largest index decides: **T, `tvd_minmod`** (8.2 against 14.6 %). It is not better in everything: L closes the balance more tightly and converges deeper. On F the two differ by 2.0 % in total rise, 1.1 Pa in static rise, 0.7 % in torque and 1.3 % in efficiency.

### 5. What a user of the default 120 mm fan should set

Set `solver.convection = "tvd_minmod"` and nothing else, on mesh M (`n_up` 14, `n_chord` 40, `n_down` 20, `n_side` 14, `n_nose` 4, `n_core` 2, `n_span` 30, `n_gap` 12, `n_bl` 4, `growth` 1.2, `first_cell_height` 5e-5, `topology` `c_grid`, `c_grid_construction` `offset_seam`), about 1.9 hours on four threads with the `upwind` start; mesh F for the best number, about 5.5 hours. The start from `upwind` is not needed: on C a start from rest gives the same answer (not tried on M and F).

| At 0.065 m^3/s | F-1312 (`upwind`, M) | Now: best number (T, F) | Numerical uncertainty (index, F) | T on M less T on F |
|---|---|---|---|---|
| Total rise | 47.8 Pa | **51.1 Pa** | +/- 4.2 Pa (8.2 %) | -2.7 % |
| Static rise, the "pressure" of a data sheet | 4.1 Pa | **8.6 Pa** | +/- 3.9 Pa (45 %) | -1.3 Pa |
| Shaft torque (walls) | 0.01256 N m | **0.01308 N m** | +/- 0.0003 (2.5 %) | -0.8 % |
| Efficiency, total | 0.79 | **0.81** | +/- 0.05 (5.7 %) | -1.9 % |
| Torque not from the walls | 15 % | 0.7 % | | |

The uncertainty is that of the mesh only. It holds neither the turbulence model nor transition, frame or inlet, and **no measurement of this fan exists**. Torque can be used at the 3 % level of this ADR; total rise and efficiency only as given; the static rise at this flow is not a number to design with. `upwind` should not be used for this fan: on F its torque is 3.5 % and its static rise 3.3 Pa below T, and its own index hardly warns of it.

ADR 1381 left open whether the numerics cause the 27 % by which the torque lies below the reduced-order model. Mostly not: the blade torque is now 0.756 of the model's (T on F) after 0.725.

### 6. Without a flow

| Scheme on mesh C, swirl-free inflow | False torque [N m] | of it at the seam |
|---|---|---|
| `upwind` (S2) | 3.34e-3 | 1.98e-4 |
| T (S1) | 1.4e-5 | 2e-6 |
| L (S1) | 3.4e-6 | 2e-6 |
| `linear_upwind` without limiter, `central`, `quick`, the other `tvd_*` (S3) | 2.7e-6 to 1.0e-5 | 2e-6 |
| `high_resolution`, `compressive`, `bounded_central` (S3) | 2.0e-4 to 2.1e-4 | 1.98e-4 |
| `blended`, factor 0.75 (S3) | 8.4e-4 | 5e-5 |

The three bounded names keep `upwind` at the seam and pay for it there. The unlimited value at the seam did no harm in the eight runs.

### 7. Checks and expectations

| Id | Result | Met |
|---|---|---|
| C1 | both arms settle on C, M, F | yes |
| B1 | T 0.83 %, L 0.44 %, limit 2 % | yes |
| B2 | T 0.58, L 0.28, limit 1.5; way out not open | **no** |
| G1 | T: torque 2.5 %, total rise 8.2 %, efficiency 5.7 %, limit 3 % | **no** (torque alone yes) |
| G2 | stated above | stated |
| R1 | 2e-6, limit 5e-3 | yes |
| Y1, Y2, Q1 | addendum 2 | open |
| K | not needed | - |
| A1 | mass at most 3.1e-11; efficiency 0.78 to 0.82 | yes |
| S1, S2, S3 | 1.4e-5 and 3.4e-6, limit 2.5e-4; 3.3e-3, limit 1e-3; stated | yes |
| P1 to P3; MU1 to MU3 | passed; all three caught | yes |

Expectations: T settles with standing residuals: right. L may cycle on F: **wrong**, it converges best there. Torque about 0.013, total rise 50 Pa: right. Efficiency 0.77 to 0.80: a little low. Static rise a few Pa: it doubled. Order of the false part 1.3 to 2: **wrong**. G1 the least certain: right.

**Decision by the rule: partial.** B2 and G1 are missed. No limit was moved and no run repeated.

### For the lead: roadmap entries

Proposed status: partial.

> ADR 1397, 2026-12-23, partial: with tvd_minmod, or with linear_upwind and the Barth-Jespersen limiter, the torque balance of ComputerFan::default() at 0.0650 m3/s closes to 0.4 to 1.0 % of the rotor torque on meshes of 36675, 102420 and 287438 cells, where upwind leaves 11 to 21 %. All runs settle with the default relaxation, and a start from rest gives the same answer on the coarse mesh. By the registered rule tvd_minmod is the scheme to use: total rise 51.1 Pa, static rise 8.6 Pa, wall torque 0.01308 N m, efficiency 0.81 on the finest mesh. The grid convergence index is 2.5 % for the torque but 8.2 % for the total rise and 5.7 % for the efficiency, limit 3 %, and the false part falls with order 0.6, not 1.5. No validation, no measured data exist.

> Gap: The total rise and the efficiency are not mesh-converged to 3 % (index 8.2 and 5.7 %), because the values do not run one way over the three meshes, and the false part of the torque does not fall with the registered order 1.5.

## Open questions for the maintainer

None. That `tvd_minmod` is the recommendation although `linear_upwind` with its limiter closes the balance better follows from the rule registered before the runs.

## Addendum 2 (2026-12-23): steps 3 and 4, wall cells and two lower flows

Hosted run [51342676281](https://github.com/c4ss/rcfd/actions/runs/51342676281), same harness: four runs with T, each made once, all four jobs succeeded. The decision of addendum 1 stands: **partial**.

### 1. Wall cells and wall treatment

| Run | y+ on the blade, largest and mean | Total rise [Pa] | Static rise [Pa] | Wall torque [N m] | Efficiency | False part | Settled |
|---|---|---|---|---|---|---|---|
| T on M (addendum 1) | 5.4, 1.6 | 49.73 | 7.30 | 0.012978 | 0.7931 | 0.83 % | yes |
| T on W | 3.5, 0.8 | 50.28 | 7.65 | 0.013084 | 0.7954 | 0.92 % | yes |
| T on W, `low_re` | 3.5, 0.8 | 50.27 | 7.66 | 0.013083 | 0.7954 | 0.93 % | yes |

| Id | Torque | Total rise | Efficiency | Limit | Met |
|---|---|---|---|---|---|
| Y1, W against M | +0.81 % | +1.10 % | +0.28 % | 3 % | **yes** |
| Y2, `low_re` against `automatic` on W | -0.012 % | -0.007 % | +0.005 % | 3 % | **yes** |

Y2 is a weak test: `automatic` fixes omega in the wall cell only above y+ 5 (`crates/rcfd-turb/src/sst.rs`), and no blade cell of W is above 3.5. It shows that the two agree where they should. It says nothing about M or C, where the largest y+ is above 5. My estimate, 2 to 6 %, was wrong.

### 2. What this says about the missing mesh convergence

| | M to F | M to W, wall cells alone | Share |
|---|---|---|---|
| Wall torque | +0.82 % | +0.81 % | all of it |
| Total rise | +1.38 Pa | +0.55 Pa | 40 % |
| Static rise | +1.28 Pa | +0.35 Pa | 27 % |
| Efficiency | +0.0153 | +0.0022 | 15 % |

W halves the first cell, F divides it by 1.43; W also has two more cells across the passage and four more in the gap. So the shares are upper bounds for the wall cell, not measurements of its part in F.

- **The torque** can be explained by the wall cells: thinner ones raise it as much as F does.
- **Total rise and efficiency cannot.** At least 60 and 85 % of their change comes from something else in F: the finer passage or the angle of the mesh. No run here separates the two.
- From C to M, T goes down in torque and total rise, from M to F up. Two effects with opposite signs fit that; they are not shown.

**The angle of F.** The registration names it: 70.8 degrees, above the 70 of SV101, and F was chosen knowing this. New since then is [ADR 1417](1417-f1319-registration-counts-for-the-offset-seam-fan-passage.md): the largest angle sits at the hub beside the suction node where the seam begins, it grows with refinement for this fan (66.4, 67.4, 70.8 on C, M, F), and a family with fewer cells along the chord (S1, S2, S3) stays below 70. C, M, F are therefore not equally good meshes, and the index of addendum 1 holds that difference too. The next study should use S1, S2, S3.

### 3. The outlet: an error that the index does not contain

All runs of this ADR hold one uniform pressure at the outlet. F-1338 ran the default fan on M at the same flow with `upwind` and `radial_equilibrium_outlet` (run `default/M` of [51326642646](https://github.com/c4ss/rcfd/actions/runs/51326642646), read from its log; its ADR 1412 is on branch `f1338-fan-radial-outlet` and does not hold the result yet):

| `upwind`, M | Uniform pressure (ADR 1381) | Radial equilibrium | Change |
|---|---|---|---|
| Static rise | 4.08 Pa | 7.73 Pa | **+3.65 Pa** |
| Total rise | 47.79 Pa | 48.24 Pa | +0.9 % |
| Wall torque | 0.012556 N m | 0.012544 N m | -0.1 % |
| Efficiency | 0.788 | 0.796 | +1.0 % |

**The static rise of 8.6 Pa in addendum 1 has therefore a second error, of about the same size as the 3.9 Pa from the mesh and not contained in it.** The sign seen with `upwind` is upwards. How large it is with `tvd_minmod` was not run, so 3.65 Pa must not be added to 8.6. Torque, total rise and efficiency hardly feel the outlet, and the choice of the scheme does not hang on it. Why one pressure is wrong behind a rotor is in [ADR 1402](1402-f1326-registration-the-cycle-of-the-small-fan-outlet-or-blade.md), for the small fan.

### 4. Three flows (Q1)

T on M, uniform outlet pressure, 3000 rpm.

| Flow [m^3/s] | Static rise, the "pressure" of a data sheet [Pa] | Total rise [Pa] | Wall torque [N m] | Efficiency, total and static | False part | Backflow | Settled |
|---|---|---|---|---|---|---|---|
| 0.065025 | 7.3 | 49.7 | 0.01298 | 0.793, 0.116 | 0.83 % | 0.7 % | yes |
| 0.0554625 | 16.6 | 58.4 | 0.01360 | 0.759, 0.216 | 0.63 % | 2.1 % | yes |
| 0.0459 | *11.9 to 22.9* | *56.2 to 63.1* | *0.01267 to 0.01271* | - | *cycles* | *8.9 % at the end* | **no** |

At 0.0459 the run repeats itself every 33 iterations, with the same smallest and largest values in each of the last three thousand: more iterations will not settle it. No growth is reported. The mean of a cycle is no result (ADR 1402), so none is given and no efficiency. **The curve has two points, not three.** The cycle looks like that of the small fan, which its outlet caused; for this fan and flow that is not shown.

The two points carry the mesh and the outlet error of the design point at least; neither was measured at 0.0555.

### 5. Checks and decision

| Id | Result | Met |
|---|---|---|
| Y1 | at most 1.10 %, limit 3 % | yes |
| Y2 | at most 0.012 %, limit 3 % | yes |
| Q1 | stated; the lowest flow does not settle | stated |
| A1 | mass at most 2.0e-10; efficiency 0.76 to 0.80, settled runs | yes |

Expectation for Q1 was 4, 10 and 17 Pa: too low at the first two flows.

**Decision by the rule: partial**, as in addendum 1: B2 and G1 are missed, everything else is met or stated.

**What a user should set** is unchanged, `solver.convection = "tvd_minmod"`, with one addition for the static rise: an outlet with one pressure falsifies it, see [the page on fan flow](../fan-flow.md).

Size (actual): partial; 0 further registrations; 12 heavy runs, hosted; 0 questions; the bytes read were not measured.

### For the lead: roadmap entries

These replace the entries of addendum 1.

> ADR 1397, 2026-12-23, partial: with tvd_minmod, or with linear_upwind and the Barth-Jespersen limiter, the torque balance of ComputerFan::default() at 0.0650 m3/s closes to 0.4 to 1.0 % of the rotor torque on meshes of 36675, 102420 and 287438 cells, where upwind leaves 11 to 21 %. All these runs settle with the default relaxation. By the registered rule tvd_minmod is the scheme to use: total rise 51.1 Pa, static rise 8.6 Pa, wall torque 0.01308 N m, efficiency 0.81 on the finest mesh. The grid convergence index is 2.5 % for the torque but 8.2 % for the total rise and 5.7 % for the efficiency, limit 3 %. Halving the wall cell moves these three by at most 1.1 %, low_re by 0.01 %. The uniform outlet pressure is a further error of the static rise, 3.7 Pa with upwind. At 0.0555 m3/s the static rise is 16.6 Pa on 102420 cells; at 0.0459 m3/s the run cycles. No validation, no measured data exist.

> Gap: The total rise and the efficiency are not mesh-converged to 3 % (index 8.2 and 5.7 %), because the values do not run one way over the three meshes, the finest of which has 70.8 degrees; wall cells explain at most 40 % of the change. The false part of the torque does not fall with the registered order 1.5.
