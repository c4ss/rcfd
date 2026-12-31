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
