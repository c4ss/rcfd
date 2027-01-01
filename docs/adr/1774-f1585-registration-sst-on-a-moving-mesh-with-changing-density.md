# ADR 1774: F-1504 and F-1585 registration: k-omega SST on a moving mesh with changing density

Status: **REGISTERED 2026-12-31, before any code of it and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [vd-turbulence-moving.md](briefs/vd-turbulence-moving.md). It joins the turbulence of [ADR 1646](1646-f1503-registration-sst-in-the-variable-density-solver.md) with the moving mesh of [ADR 1663](1663-f1504-registration-the-variable-density-solver-on-a-mesh-that-stretches.md). The equations are derived here from those two records; no other source was used.

Size (agent): partial; 0; 1; 0; 600000

## In short

- A gas run with `turbulence.model = "k_omega_sst"` may move its mesh: a wall that pushes gas together, a valve that opens. It may also change to another mesh on the way.
- The first check for a user is a poppet valve that opens slowly. Its mass flow is compared with the same valve held still at three lifts.
- **No comparison with a measured valve is registered yet.** Measured reports exist, but I could not open one (see "Measured data"). Until that is done, the discharge coefficient of this check is consistent with itself and not proven against nature.

## Equations

`V0`, `V1` are the volumes of a cell before and after the step, `m_f` the mesh flux and `phi_f` the mass flux through the moving face (ADR 1663). For `q` = k or omega the old amount `rho0 V0 q0` replaces `rho0 V1 q0`. With the discrete mass balance taken out, as in ADR 1646:

    rho0 V0 (q1 - q0)/dt + sum_f phi_f (q_f - q1) = V1 (sources) + diffusion

**Volume change.** The dilatation is that of the gas, not that of the flux relative to the mesh:

    D = (1/V1) sum_f (phi_f/rho_f + m_f)

If the mesh moves with the gas, all `phi_f` are zero and `D = (V1 - V0)/(dt V1)`. Without `m_f` the compression of a closed cylinder would leave k and omega unchanged.

**Walls.** The wall law takes the gas velocity relative to the wall, tangential part, so a wall and the gas moving together make no friction. Properties at the wall face, thermal wall law and omega at the wall stay those of ADR 1646.

**Wall distance.** It is computed afresh after every step in which points moved and after every change of mesh, with the function that a new run uses. No update from the old one: a wrong distance gives no error message.

**Change of mesh (F-1509).** `rho k` and `rho omega` are carried like the density, bounded and with their totals kept, and divided by the carried density. The eddy viscosity is computed from them.

**Unmoved mesh.** Every formula falls back to that of ADR 1646.

## What becomes possible, and what stays refused

| Combination, all with `density = "ideal_gas"` | After this item |
|---|---|
| `k_omega_sst` with `deformation = "smoothing"`, implicit Euler | runs |
| `k_omega_sst` with `[dynamic_mesh.meshes]` | runs |
| any other turbulence model on a moving mesh | refused at `turbulence.model`, same words |
| turbulence with species | refused as today |
| all other refusals of ADR 1646 and ADR 1663 | as today |

**Existing tests that must change** (not done here; the maintainer decides):

1. `crates/rcfd-api/tests/vd_moving_mesh_f1504.rs`, row for turbulence in `r1_what_stays_refused_says_so`: `k_omega_sst` becomes `k_epsilon`. One word; key and message stay, and the row also holds on today's code.
2. `crates/rcfd-api/tests/vd_sst_case_f1503.rs`, last row of `r_what_is_refused_says_so`: removed, because that combination then runs. Item 1 keeps the refusal of the other models.

## The valve

A round port of 12 mm radius opens into a chamber of 35 mm radius and 40 mm depth. A flat disc of 15 mm radius and 3 mm thickness on a stem of 3 mm radius stands below the port. The shape is general and belongs to no product. A quarter of it is computed, with two symmetry planes: tetrahedra, about 1 mm in the gap, 5 mm far away, one mesh file for all runs.

- Air at 300 K. Inlet: total pressure 102.5 kPa, 300 K, k and omega for 5 percent turbulence at 40 m/s and a length of 1.7 mm. Outlet: static pressure 100 kPa. Compressible mode, wall function, adiabatic walls.
- The lift is the distance from the port's edge to the disc, `L(t) = 3 mm + 3 mm (1 - cos(pi t/80 ms))`, so 3 to 9 mm. `dt` = 0.1 ms. Smoothing by `inverse_distance` with `exponent = 1.0`.
- **Before opening** the valve stands at 3 mm for 30 ms so that the flow develops.
- **Held still:** three runs move the disc from 3 mm to 4, 6 and 8 mm in 5 ms and hold it for 40 ms. Mean over the last 10 ms.
- **Discharge coefficient:** `Cd = m / (A G)`, with `G` the ideal mass flux of a nozzle between the total pressure at the inlet and the pressure at the outlet, `G = p0/sqrt(R T0) sqrt(2 g/(g-1) (x^(2/g) - x^((g+1)/g)))`, `x = p/p0`, `g` = 1.4. `A` is the curtain area `2 pi r L` with r = 12 mm; the value on the port area `pi r^2` is printed beside it.

**What "slowly" means.** A column of gas 42 mm long in the port and the gap, with inertia and with the pressure loss of `Cd` = 0.65, lags behind the opening valve. My own integration at 6 mm: 6.2 percent less flow than at rest if the valve opens in 10 ms, 3.2 percent in 20 ms, 1.6 in 40 ms and 0.8 in 80 ms. The lag is physics, not an error, so the check needs the 80 ms.

## Checks

"acc." is the acceptance of F-1504 or F-1585, "tol." a row of [tolerances.md](../process/tolerances.md).

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| Q1 | Gas box squeezed to one fifth and let out again by its slip walls, from all sides, shear part off, `omega0 t_c` 1, 10, 100, 16000 Euler steps: k and omega at both ends of the stroke against the closed form of ADR 1646 | 1e-3 | acc. F-1504 | 2.3e-4: 9.0e-4 with 4000 steps and 4.5e-4 with 8000 in a script, first order | 4 | code verification |
| Q2 | The same from one side with the shear part on, against the equations of B5 of ADR 1646 integrated in the test by the Runge-Kutta method | 1e-3 | acc. F-1504 | 4.6e-4: 1.8e-3 and 9.2e-4 in the script | 2 | code verification |
| G1 | Closed box, hot walls. Run a: box and mesh move at constant speed through gas at rest. Run b: box at rest, gas starts at the opposite speed. low_mach, 50 steps, first cell at y+ below 1 and at y+ above 30: friction and heat of every wall face, difference over the largest value | 1e-6 | acc. F-1585 | 1e-9: inner tolerance 1e-11 | 1000 | code verification |
| G2 | G1 in compressible mode | reported | see question 1 | friction power left out of the energy equation: about `Pr M^2` of the heat | - | code verification |
| W1 | Wall distance after every step of a stretching mesh of tetrahedra and after every change of mesh, against one computed afresh | equal bits | acc. F-1585 | 0 | none | code verification |
| T1 | Turbulent box squeezed to one fifth and let out, cold walls, one run on one stretching mesh and one with at least 4 changes of mesh: mean pressure at every step, total wall heat at the end | 1 % | acc. F-1585 | none: depends on the meshes, not computed | unknown | code verification |
| T2 | Totals of `rho k` and `rho omega` at every change of mesh of T1 | 1e-10 | acc. F-1509 | 1e-14 | 1e4 | code verification |
| V1 | Valve: mass flow while opening, when it passes 4, 6 and 8 mm, against the valve held still there | 3 % | proposed here, see question 2 | 0.8 % of real lag | 4 | code verification |
| V2 | Valve: change of the mass in the volume in each step against the reported inflow and outflow, over the mass | 1e-10 | acc. F-1509, mass | 1e-12 | 100 | code verification |
| V3 | Valve: Cd at 4, 6, 8 mm on two mesh files made at that lift, cells as above and smaller by the factor 1.5, mesh at rest, 45 ms | reported | the error of the mesh, given to the user beside Cd | not known | - | solution verification |
| V4 | Valve: y+ on port and valve at the three lifts: smallest, mean, largest, share of the area below 30 and above 300; at most 5 % of the area above 300 | 5 % | range of the wall law | y+ about 100 at 60 m/s and 0.4 mm | none above 300 expected | code verification |
| V5 | Valve: Cd against measured values | open | a measured report, limit by amendment **before** the run | - | - | validation |
| Z1 | A moving step with SST in which no point moves, against the fixed step: k, omega, p, T, u, rho, phi, both modes | 0 differing bits | tol. bit identity | 0 | none | unchanged default output |
| Z2 | `baseline_hashes` | unchanged | tol. bit identity | 0 | none | unchanged default output |
| R1 | Each other turbulence model on a moving mesh, and turbulence with species: message at its key | all | this record | all | none | code verification |
| F1 | Planted: the wall distance of the first mesh is kept | W1 fails | acc. F-1585 | fails | - | negative control |
| F2 | Planted: `m_f` left out of `D` | Q1 fails | this record | fails: k stays at its decay | - | negative control |
| F3 | Planted: `V0/V1` left out of the old level of k and omega | Q1 fails | this record | fails | - | negative control |

A run that does not finish, or a valve held still whose mass flow still changes by more than 0.5 percent over the last 10 ms, is a miss of its rows. If the flow behind the disc swings by itself, that is written down and the row stays missed; no other lift, mesh or time is chosen afterwards.

**What a user of a valve may conclude if all rows but V5 pass:** the moving valve passes the same mass as the resting one, the mass is kept, and the size of the mesh error is known. **What not:** that the coefficient equals that of a real valve. k-omega SST computes flow that separates at a sharp edge only roughly, and by how much is what V5 would show.

## Measured data

Three reports of the NACA list measured flow coefficients of poppet valves, by their catalogue entries:

- Report 24 (1920), "Air Flow Through Poppet Valves".
- Technical Note 701 (1939), "Intermittent-flow coefficients of a poppet valve". The entry names lifts of 0.1 to 0.6 inch.
- Technical Note 1035 (1946), "Steady- and intermittent-flow coefficients of poppet intake valves". This would fit best: resting and moving valve.

**I opened none of them.** The server ntrs.nasa.gov did not answer on 2026-12-31. No number of theirs is used here. V5 needs the shape of the measured valve and its port, so it is a case of its own and not the disc above. If the drawings leave the shape open, V5 is dropped and named as not done.

## Not covered

A valve that closes fully, engine speeds, choked gaps, valves with a conical seat, wall heat in the valve, noise of the flow, `real_gas`, BDF2 on moving meshes, large-eddy models.

## Cost

Valve about 40,000 cells. Opening: 1100 steps, held still: 450 steps each; at an assumed 20 passes per step and 9 microseconds per cell and pass (ADR 1646) about 2.2 hours and 3 times 0.9 hours. The finer mesh of V3 has 3.4 times the cells and keeps the step: about 3 hours per lift, inside the 6 hours of a hosted job. The others: below 1 hour together.

## Questions to the lead

1. **G1 in low_mach only?** The energy equation of this solver has no friction power (ADR 1663). In compressible mode a wall that moves through gas and gas that passes a wall therefore differ by about the square of the Mach number, whatever the turbulence model does. Recommended: judge low_mach, report compressible.
2. **3 percent for V1?** The table of tolerances has no row for it. The lag is 0.8 percent by the estimate, and the pattern of separated flow may differ between opening and rest. Recommended: 3 percent.
3. **V5:** a separate case after V1 to V4, once a report can be opened? Recommended: yes, with the limit registered before the run.

## Amendment 1 (2026-12-31, answers of the lead and a correction, before any code and any run)

**A correction of mine first.** Question 1 and row G2 say that the energy equation has no friction power. **That is wrong.** It has one: `energy.viscous_heating` ([ADR 0009](0009-transient-variable-density.md)), off by default. The lead's first answer was given on the wrong statement. The table above stays as written; this holds instead:

- With the key off, the wall temperature of a fast flow misses the friction heat, about `0.18 M^2` of the gas temperature in air ([ADR 1778](1778-f1693-proposal-friction-heat-with-turbulence-and-moving-walls.md)): 0.2 percent at Mach 0.1, 1.6 at Mach 0.3, 18 at Mach 1.
- With the key on, three things are open: a wall function on a moving wall takes the stress of the cell and not the friction of the wall, the thermal wall law leaves the friction heat out, and no check runs the key with turbulence. That is scoped as F-1693 (ADR 1778).

**Answers of the lead:**

1. G1 is judged in `low_mach`, key off. G2, compressible, is reported, and now twice: key off and key on.
2. V1 keeps 3 percent. **No row of the tolerance table gives this number; it is the choice of the author of this record,** agreed by the lead before any run. The 0.8 percent by which the flow lags when the valve opens in 80 ms is part of the difference that V1 measures. About 2 percent are left for the code and the flow pattern.
3. V5 is a case of its own, its limit registered before its run.
4. The two edits of existing tests go to the maintainer together, when the code is ready.

**The valve's mode.** V1 to V4 run in `compressible`, as registered, with `energy.viscous_heating` off: the gas in the gap reaches about Mach 0.2, where the key changes a wall temperature by less than 1 percent.

## Amendment 2 (2026-12-31, with the code, before any run of its checks)

The code is written; **no test of it has run.** Choices that the record above leaves open:

- **Where two round walls differ (ADR 1673, amendment 2)** the density gets what is lacking of its total as an even addition. For `rho k` and `rho omega` it is made up in proportion to the value of each cell. The total of omega sits in the wall cells; an even share of it would be a multiple of the value in the core. T2 judges the totals either way.
- **Eddy viscosity after a change of mesh.** The next pass computes it from k and omega, as registered. Until then a result file shows the carried mean of the old one.
- **Given wall distances.** A model of the library that was built with wall distances but without the names of its walls refuses to follow a mesh, because nothing could renew them. A case file always names them.
- **Q1 and Q2, "slip walls".** The walls that move have the velocity of the gas beside them, the others are symmetry planes. A symmetry plane cannot push gas in this solver (ADR 1663, R2). Nothing sticks to either, so the closed form is the same. 16,000 steps are one stroke; there are two.
- **W1 and T2** share one run in `varden_sst_moving_f1585.rs`: a box of tetrahedra, 12 moving steps, 3 changes of mesh. T1, with its own totals for T2, and the valve are not written yet.
- **G1** runs with a first cell centre at 1e-5 m and at 2e-3 m; the y+ of both is printed. If it is not below 1 and above 30, the row has not been checked as registered and that is written down.

The refusal of the other models on a moving mesh keeps its words. The registry condition `dm_meshes_turbulence` lets `k_omega_sst` with `ideal_gas` through.

## Amendment 3 (2026-12-31, before the first run of V1 to V4 and T1)

**1. A step that never settled, and its cause.** A flat valve of my own, a case file run by the program, showed single time steps that end at the largest number of inner iterations with a mass error of up to 1.7e-7. With 100, 200 and 400 iterations the error is the same, so it is not slow convergence. Without turbulence 1 to 2 steps do so, with it 22 (`upwind`) and 74 (`linear_upwind` with the limiter). The model holds omega of a wall cell at the wall value where y+ is above 5, and decided that anew in every sweep: a cell near y+ 5 goes to and fro.

**D1.** In a transient run the first sweep of a time step decides which wall cells hold omega, and the step keeps that. A steady run decides in every sweep, as before.

| Largest number of iterations reached, of 1358 steps | before | with D1 |
|---|---|---|
| `upwind` | 22 steps, mass error up to 8.8e-8 | 2 steps, 4.5e-11 |
| `linear_upwind`, `barth_jespersen` | 74 steps, 1.7e-7 | 8 steps, 6.5e-9, three of them above 1e-10 |

The 8 steps left are not explained. The same solver without turbulence has 2 such steps with the limiter.

**2. Convection scheme of V1 to V4.** Not named so far. Momentum and energy take `solver.convection = "linear_upwind"` with `solver.linear_upwind_limiter = "barth_jespersen"`. The default has no limiter and diverges in a closing gap, with and without turbulence (F-1697). `upwind` runs beside it and is **reported, without a limit**: at full lift of the flat valve it passes about 10 percent more. **V2 keeps its limit of 1e-10. From the table above I expect that it may miss.**

**3. New row O1**, the flat valve: open, shut and open again in one run, from a case file. Two chambers in two dimensions, a plate over a seat 5 mm wide; gap 0.4 to 4.4 mm and back in 12 ms, shut for 3 ms, the same again; total pressure 102.5 kPa below, 100 kPa above; steps of 0.02 ms; later meshes from a list. **Not blind:** the case has run, and the results are the last column.

| Id | Check | Limit | Kind | Known result |
|---|---|---|---|---|
| O1a | `upwind`: change of the mass in a step less what the ends pass, over the mass | 1e-10 | code verification | 4.5e-11 |
| O1b | `upwind`: energy inside at the end less at the start, with enthalpy through the ends, heat through the inlet and the work of the plate, over the sum of the work | 1 percent | code verification | 0.05 percent |
| O1c | the gas is in two spaces while the valve is shut and in one before and after | exact | code verification | as said |
| O1d | O1a to O1c with `barth_jespersen` | reported | | mass 6.5e-9 |

## Amendment 4 (2026-12-31, before the hosted run of step 2)

All limits stay. What changes is the set-up of the round valve, and what was open is named. **Not blind in part:** short runs on the author's machine led to this set-up. They count for nothing else.

**1. The round valve, changed:**

| | registered | now | why |
|---|---|---|---|
| Cells | tetrahedra, about 40,000 | hexahedra, prisms at the axis, 22,344, 12 cells over the quarter turn; 0.21 mm in the gap at 3 mm | the test builds the mesh itself, at any lift |
| Stem | 3 mm radius | none | it stands on the outlet; when it moves it pushes the outlet plane out, and the next mesh no longer fills the same space |
| Meshes | one file | one more for every 0.6 mm on the way of the disc | one mesh folds beside the edge of the port after 0.9 to 1.5 mm, with each of the three smoothing methods |
| Smoothing | `inverse_distance` | `laplacian` | it carried the disc furthest of the methods tried |

So V1 and V2 now also run through changes of mesh, 9 in the opening. The runs of V3 stay on one mesh. The port is 20 mm long.

**V3 starts gently and is shorter.** These valves start at their full lift. On the finer mesh (factor 1.5) the full pressure at once ends the first step at 4, 6 and 8 mm without a finite result; `convective_diagonal = "kept"` (4 and 8 mm) and `upwind` (8 mm) do not help. So the inlet pressure rises from 100 to 102.5 kPa in 5 ms, on both meshes. The runs end at 25 ms and not at 45, because the finer mesh would not end within the 6 hours of a hosted job; the mean is still that of the last 10 ms, and by how much the flow still changes is printed. V3 stays reported, without a limit. Tried on the author's machine: the finer mesh at 8 mm passes the first 2.5 ms, halfway up the ramp, and every step there ends at the largest number of passes, 100.

**2. New row V0:** the meshes carry the disc from 3 to 9 mm; no cell falls below a tenth of its first size (limit 0.1; the program stops at 0.01). Code verification, **not blind**: 0.543 on the author's machine.

**3. V2 will probably miss.** The first 5 ms of the four runs of V1, with the limiter, show steps with a mass error of up to 2.2e-9 and about 80 of at most 100 passes per step. The limit of 1e-10 stays and a miss is reported. V1 was not seen: no run came near a lift that is judged.

**4. T1.** Box of 100 by 50 mm, 80 by 40 cells, in two dimensions, pushed to one fifth of its length and let out in 20 ms, 800 steps. Gas at 600 K, walls at 300 K, a slow vortex of 10 m/s at the start, k 10, omega 2000. Compressible mode, `upwind`. The second run changes its mesh at steps 160, 240, 330, 561 and 641, to 72 by 42, 60 by 38, 48 by 41, 60 by 39 and 76 by 40 cells. T1 has not run anywhere.

**5. R1.** Each of the eight other models is refused at `turbulence.model`, and a species at `scalars`. For `plugin` and `k_omega_wilcox` the first message there is another one, that they need a steady algorithm.

**6. Row F3 of F-1503** ([ADR 1646](1646-f1503-registration-sst-in-the-variable-density-solver.md), amendment 8) joins this run and counts from it on.

**7. Long runs.** The valve runs take hours. They run side by side, store what they give, and the rows are judged from the stored numbers. They are ignored in an ordinary run of the tests and are called by name. A run that does not end within the 6 hours of a hosted job is a miss of its rows.

## Amendment 5 (2027-01-01): results of the first hosted run, what was wrong, and the cures

Written after hosted run 53040516347 on `d11637861` and the studies below, before the code of the cures. **No limit changes.**

### Results

| Row | Result | Limit | |
|---|---|---|---|
| Q1, Q2 | 1.84e-4; 4.61e-4 | 1e-3 | met |
| Z1 | 0 bits | 0 | met |
| R1, V0 (0.543), O1 upwind (mass 4.5e-11, energy 0.37 %) | | | met |
| V1 | 0.25, 0.16, 0.16 % at 4, 6, 8 mm | 3 % | met |
| V4 | 0 % above y+ 300 | 5 % | met |
| V3 | the two meshes differ by 0.05, 0.43, 0.35 % | reported | |
| **V2** | 4.8e-9 | 1e-10 | **missed** |
| **G1, W1, T1** | no result: steps did not settle | 1e-6, equal bits, 1 % | **missed** |
| T2 | not judged, it is part of T1 | 1e-10 | open |
| G2 | no finite result | reported | |
| F2 `dilatation` | caught | | |
| F1 `distance` | the test failed, but it fails without the fault too | | does not count |
| F3 `volume` | **not caught** | | open |

V1 was judged from runs in which some steps had not settled (V2). With upwind convection, V1 is 0.32, 0.44 and 0.29 %.

### Fault 1: two walls equally near a cell

In the corner of square cells two walls are equally near, and rounding decided which one gives the law of the wall in that cell. On a moving mesh it decides afresh in every step. By hand, the box of G1 against the same box at rest: friction apart by 0.204 and heat by 0.060; with a choice that does not depend on rounding 1.7e-11 and 1.1e-11.

**Cure,** the rule of ADR 1810 (F-1754, on its own branch) for the other models: walls whose distances agree to 1e-6 count as equally near, and of those the cell takes the one along which it moves faster. The trial above took the first in the list, which is repeatable but depends on the numbering. The rule holds from the start and without a key, since this model is not on main. It also acts on a mesh at rest, so the numbers of F-1503 in boxes and ducts with such corners can change.

### Fault 2: the flux of the first pass

The model takes its first pass of a moving step with the mass flux of the step before, which is relative to the motion the mesh had *then*. When the speed of the mesh changes, this flux does not fit. By hand, compressible, first cell 1e-5 m, 50 steps: with the choice of the wall cured and the production of omega bounded (ADR 1646, amendment 10), a step of the moving box still became infinite; with the flux corrected as well every step settled and moving and resting box differ by 1.6e-3 and 5.1e-5 (compressible, reported as G2).

**Cure:** before the first pass, the flux through each face becomes the one relative to the new motion, `m + rho_f (m_old - m_new)` with the volume fluxes of the mesh; on a closed wall it is zero. Only with a turbulence model: a laminar run on a moving mesh keeps its bits. It changes where the passes start, not the equations. k-omega SST is the only turbulence model of this solver, so no other one is concerned.

### V2: the steps that use up their passes

The first 5 ms with the disc on its way, and with the disc at rest, error of the mass in each step (run 53083305740, upwind and limited):

| Run | Steps that settled: number, worst | Steps that used up their passes: number, worst |
|---|---|---|
| moving, limited | 33, **2.0e-12** | 22, 6.2e-10 |
| moving, upwind | 47, **2.0e-12** | 8, 8.2e-10 |
| the same, 400 passes and inner tolerance 1e-10 | 47, **1.1e-12** | 8, 8.1e-10 |
| at rest, upwind | 48, **2.4e-12** | 2, 4.7e-10 |

So the moving mesh keeps the mass. **Every settled step is forty times below the limit and every miss is a step that did not settle.** A tighter tolerance and more passes do not help, and neither does a tighter pressure solution (run 53071823485: 6.0e-10 against 6.2e-10). V2 and the known limit of ADR 1646, amendment 12, may have the same cause; that is not shown.

### T1: the meshes, not the change of mesh

With the pass limit reached in some steps, T1 gave 0.39 % in the pressure (limit 1) and 3.0 % in the heat (limit 1). One mesh all the way, density upwind:

| Cells | Heat, J | Against 80 x 40 |
|---|---|---|
| 160 x 80 | 0.24540 | +8.9 % |
| 80 x 40 | 0.22529 | |
| 76 x 40 | 0.22430 | -0.4 % |
| 72 x 42 | 0.22399 | -0.6 % |
| 60 x 39 | 0.21919 | -2.7 % |
| 60 x 38 | 0.21876 | -2.9 % |
| 48 x 41 | 0.21534 | -4.4 % |
| 80 x 40, replaced five times by itself | 0.22529 | 1e-6 |
| 48 x 41, replaced five times by itself | 0.21534 | 7e-6 |

Putting a new mesh in moves the heat by less than 1e-5. The 3 % are the meshes of the test, which differ by more than the limit on their own. The heat itself is not converged on any of them: this row says that a change of mesh does no harm, and nothing on how right the heat is. The fault of ADR 1797 and 1801, heat on slanted cells, has no part: these cells are rectangles and stay so.

### What was wrong in the tests

They are not on main. Changed before their next run, limits as registered, **no longer blind**:

- **W1** found its patch by comparing coordinates with `==`, which a moving mesh breaks. Now within 1e-9.
- **W1 and T1** took `linear_upwind` without a limiter for the density. That keeps steps from settling even in a laminar gas on a mesh at rest (T1 without turbulence: 5e-7 against the tolerance of 1e-8). Now upwind for density, speed and energy. The docs say so where the scheme is described.
- **T1** had slabs as thick as a cell is wide, another thickness on every mesh. Now 1e-3 m on all.
- **T1's meshes** have to agree with the first one on their own by 0.6 % in the heat. They are named by amendment before the run.
- **G1** asks for a first cell above y+ 30. In a closed box without drive the gas slows down and y+ falls below 24. And a closed box always has places where the gas stands at the wall, so no box can hold every face above 30. The second case is named by amendment before the run, with the share of its faces above 30.

### New row for the blind fault

F3 left `V0/V1` out of the old level of k and omega, and Q1 passed with the very same numbers. In a closed box squeezed evenly, the first guess of the density is the old one times the same ratio, so the fault has no effect.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| N1 | Gas at rest in a closed box with slip walls, 8 by 8 cells, whose inner points move to and fro while the walls stand, 20 steps, no cell's volume changing by more than a fifth, shear part off, both modes: k and omega of every cell against the same gas on the mesh at rest | 1e-9 | tol. same problem by two routes, tightened | 1e-11: inner tolerance | 100 | code verification |
| F3 | Planted: `V0/V1` left out, now judged by N1 | N1 fails | this record | fails by percents | - | negative control |

### What is being measured

Six steps of one box settle with `fluid.convective_diagonal = "kept"` where step 4 otherwise ends at 4.1e-2. Run 53092637806 takes that to the whole length of the boxes, to T1 and to the valve, and compares the settled answers with and without it.

## Amendment 6 (2027-01-01, before the next hosted run): N3 for N1, the second case of G1, the meshes of T1, and no help from `kept`

Limits as registered. **Not blind:** the cases below were chosen with the numbers of runs 53083305740 and 53092637806.

### N1 was the wrong check and is withdrawn

A local preview gave 5.0e-5 for k and 4.6e-5 for omega, in both modes, against the limit of 1e-9. This is a miss, and the row was wrong, not the code. In one implicit Euler step of a uniform k,

    V0 rho0 (k1 - k0) / dt = -V1 rho1 beta* omega k1,

the sink has the new volume and the old mass the old one. So k that decays on a moving mesh differs from k on a mesh at rest by an error of first order in time. With the planted fault the left side gets `V1 rho0`, and for gas at rest with a uniform k the two meshes then agree: N1 would have passed the fault and failed the right code.

What the fault does break is the total. N3 takes N1's place:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| N3 | Box, motion and modes of N1, k starting at `1 + 0.5 cos(pi x) cos(pi y)`: in every step, the change of the total of `rho k` plus `dt` times the total of the sink `beta* rho omega k`, over the first total | 1e-9 | tol. balance, tightened | 1e-11: inner tolerance | 100 | code verification |
| F3 | Planted: `V0/V1` left out, now judged by N3 | N3 fails | this record | fails by 1e-6 or more | - | negative control |

### The second case of G1

First cell centre 5e-2 m. The gas starts, seen from the box, as the vortex `20 (sin a cos b, -cos a sin b)` m/s, with `a` and `b` running from 0 to pi over the box. Measured in run 53092637806 at rest: y+ from 7.5 to 2158, a tenth of the faces below 31.2. So about nine tenths lie above 30; the rest are faces where the gas stands at the wall. The test prints the share. Every step settled; moving and resting box were apart by 1.2e-12 in friction and 6.8e-12 in heat. The first case stays as it is.

### The meshes of T1

Each alone, density upwind, heat against 80 x 40:

| Cells | Heat, J | Against 80 x 40 |
|---|---|---|
| 78 x 42 | 0.22552 | +0.1 % |
| 76 x 40 | 0.22430 | -0.4 % |
| 72 x 42 | 0.22399 | -0.6 % |
| 80 x 44 | 0.22667 | +0.6 % |
| 84 x 42 | 0.22692 | +0.7 % |

Taken: 78 x 42, 76 x 40, 72 x 42, 76 x 40, 78 x 42, at the steps of before. Meshes this close to each other make T1 an easier check than the one registered, and that is part of its result.

**Known limit: the wall heat of this case is not converged.** 160 x 80 cells give 8.9 % more than 80 x 40. T1 judges what a change of mesh does, not how right the heat is.

### `fluid.convective_diagonal = "kept"` does not help

Run 53092637806, steps that used up their passes:

| Case | Without `kept` | With it |
|---|---|---|
| T1 on 80 x 40, density upwind | 24 | 25; the heat is the same to seven digits |
| valve, moving, limited | 22 of 55 | 28 of 55, with 100 and with 400 passes |
| valve, moving, upwind | 8 of 55 | 7 of 55 |

The moving, limited run without `kept` had another inner tolerance (1e-8). The mass error with `kept` was up to 1.9e-9 (limited) and 2.2e-9 (upwind) against the limit of 1e-10. Steps that settled stay within 2.6e-12. **V2 stays missed, and every miss is a step that did not settle.** In boxes at rest the key also changes the answer (ADR 1646, amendment 14); why is item F-1778. It is not used here.

## Amendment 7 (2027-01-01): results of the second hosted run

Hosted run 53103896380. The status is **partial**: V2 and T1 missed, N1 was withdrawn with its miss. No limit changed.

| Row | Result | Limit | |
|---|---|---|---|
| Q1, Q2 | 1.84e-4; 4.61e-4 | 1e-3 | met |
| G1, first cell below y+ 1 and above 30 (91 % of its faces) | 5.9e-8; 3.8e-12 | 1e-6 | met |
| G2 | up to 1.6e-3 | reported | |
| N3 | 3.2e-15 | 1e-9 | met |
| W1, Z1 | 0 | equal bits; 0 | met |
| T2 | 1.1e-15 | 1e-10 | met |
| **T1** | a step did not settle, 2.4e-5 left after 400 passes | 1 % | **missed** |
| V0, R1, O1 upwind (mass 4.5e-11, energy 0.37 %) | | | met |
| O1 `barth_jespersen` | mass 6.5e-9 | reported | |
| V1 `barth_jespersen`, at 4, 6, 8 mm | +0.25, +0.16, +0.16 % | 3 % | met, **from steps of which most did not settle** |
| V1 upwind | +0.32, +0.44, +0.29 % | reported | the same, about half |
| **V2** | 6.0e-9; 4.8e-9 opening with `barth_jespersen`; the best run 1.4e-10 | 1e-10 | **missed in every run** |
| V3, mesh finer by 1.5, at 4, 6, 8 mm | Cd +0.05, -0.43, -0.35 % | reported | steps did not settle here either |
| V4 | 0 % | 5 % | met |

The five planted faults were caught. The edits that wait for the maintainer pass: 4 of 4, 4 of 4 and 6 of 6 tests.

**Most steps of the valve do not settle.** Amendment 5 counted the first 5 ms only and found 22 of 55. Over the whole opening the run prints the mean passes of each 25 steps. Of 44 such blocks 39 average 100 passes with `barth_jespersen`, the most a step may take, and 24 with upwind. So nearly every step there ends before it has settled, and the limit of V1 is met by flows of such steps. The valve held still has the same: 41 of 54 blocks in its three runs with `barth_jespersen`. An error that both sides of V1 share does not show in V1.

Whether V1 can be trusted is measured in ADR 1849 (F-1793, on its own branch), which compares 100 and 300 passes and looks for the reason. Until then V1 says that the opening valve and the valve held still agree, and not that either is right.

**All valve runs used `alpha_u` 0.9.** A step in time of this solver depends on that value; how much here is also measured in ADR 1849.

**The two red jobs of the run.** All 15 jobs have ended. `rows (t1_)` is red because of T1. `judge` is red because of one assertion, the mass limit of V2 (4.8e-9 against 1e-10). The assertions before it in the same test held: the valve at rest still changes by at most 0.12 % (limit 0.5), V1 is at most 0.25 % off (limit 3), and no part of the wall lies above y+ 300 (limit 5 %). The four other tests of `judge` report only, and passed. They gave the numbers of V1 upwind and V3 in the table. The worst mass error of all, 6.0e-9, is from the runs with upwind, which report it and do not fail on it.

## Amendment 8 (2027-01-01): what goes to main, and what stays open

- The three edits of existing tests are in this branch. They were approved by the maintainer, as the lead reported it.
- Nothing in the solver changed for V2 or for the steps that do not settle. [Dynamic mesh](../dynamic-mesh.md) tells the user of both, and a run with such steps says so by `unsettled_steps` (ADR 1812).
- The tests of T1 and of V1 with V2 stay in the files as known misses. V1 with V2 fails on the mass alone. T2 stays checked in every run, by the test of W1.
- The heated plate and channel (rows A2 and C1 to C5 of ADR 1646) are not in this branch, and neither are its row F3 and amendments 6 to 8. A2 and C1 to C5 have to run again, and all of it comes with a request of its own. F3 ran and passed in the hosted run of amendment 7.

## Amendment 9 (2027-01-01, before any run of its rows): a run with mostly unsettled steps says so at its end

Asked by the lead: a count alone is easy to overlook, and with a moving valve it is most of the steps. `unsettled_steps` (ADR 1812) gives a sentence only where the case sets the tolerance or the last change is large.

- **When:** k-omega SST, an ideal gas and a moving mesh, and more than half of the steps used up all their passes. No other run changes.
- **What:** one warning at the end. It has the number of such steps, the largest last change, and the advice to compare a result such as a discharge coefficient with a run of three times the passes. The same sentence stands in the reason of the end, the `finish` event, the status and the report page, under the key `unsettled_steps`.
- **What it is not:** a proof. Two runs that agree can still share an error.
- Where the case sets the tolerance itself, the warning of ADR 1812 at the first such step stays; this one comes at the end besides.

| Row | Check | Limit | Kind |
|---|---|---|---|
| S1 | a turbulent gas pushed by a wall, 3 passes a step: one warning at the end, the same sentence in all four places | exact | code verification |
| S2 | the same with settled steps, with the mesh at rest, and laminar: no such sentence | exact | code verification |
| S3 | two of four steps: nothing; three of five: said; number, last change and advice in the first 250 characters | exact | code verification |

Planted fault: the rule never holds. S1 has to fail.

## Amendment 10 (2027-01-01, before any run of its rows): the printed wall heat while the mesh moves

Asked by the lead. Users will read the wall heat of a moving valve, and the fault that #1757 and #1572 had together was missed by reading alone. Rows S8 and S9 of [ADR 1797](1797-f1741-registration-the-printed-heat-flow-of-the-gas-solver-on-slanted-cells.md) are for a mesh at rest.

**Case.** A closed box, 100 by 50 mm, 12 by 8 cells, with turbulent gas at 420 to 780 K, a vortex of 20 m/s, and walls at 300 K. The inner points lean by 4 mm at the start and by 8 mm at the end, so that the cells at the walls are slanted, and one wall is pushed in by a tenth. Ten steps of 0.3 ms, each settled to 1e-10; a step that does not settle fails the row. Energy by `linear_upwind`, everything else upwind.

**Balance of one step.** Change of the energy in the box + work given to the moving wall + heat that the report `heat_flow` prints for the four walls = 0, over that heat. The work of the wall is exact in the discrete equations (row E1 of ADR 1663), so it does not blur the balance.

| Row | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| L1 | the balance in every step, `low_mach` | 1e-6 | S8 of ADR 1797 | 1e-7: 1e-10 of the energy left over, over a heat of 1e-3 of it | 10 | code verification |
| L2 | the same, `compressible`, the mode of a valve | 1e-3 | see below | 1e-4 | 10 | code verification |
| L1, L2 | heat of every step over the energy of the gas | at least 1e-4 | the row must have heat to judge | 1e-3 | 10 | code verification |

L2 is wider for a reason known before the run: the compressible energy equation takes the part along the wall from the slope of the total enthalpy, and the report from the temperature. They differ by the kinetic energy, about 3e-4 of the heat content here.

**Planted fault:** the part along the wall with no more than the laminar conductivity, as in ADR 1797. L1 has to fail; I expect about 1e-2.

The set-up has not run, not even for a step.
