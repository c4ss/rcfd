# ADR 1852: F-1796 registration: heat in steady turbulent runs of constant density

- Status: registered 2027-01-01, before any code of F-1796
- Item: F-1796
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1796-heat-in-sst-runs`, from `origin/main` 3544a8f66

Size (agent): small, one pull request

Brief: [docs/adr/briefs/f1796-heat-in-sst-runs.md](briefs/f1796-heat-in-sst-runs.md)

## What is missing

`energy.enabled` with a turbulence model and constant density is refused ("no turbulent heat flux model"). A user who wants the heat transfer of a turbulent duct has to carry a scalar and to scale it by hand, without a law of the wall for heat.

## What exists already

Item F-1503 (ADR 1646, a draft request, not in main) puts k-omega SST into the solver of variable density. Of it this item uses two things, word for word:

- the law of the wall for heat, `SpaldingLaw::t_plus` in `crates/rcfd-turb/src/wall.rs`: `T+` from the eddy viscosity that the velocity law implies. It is a function of `u+` and the two Prandtl numbers and knows nothing of a gas;
- the key `fluid.prandtl_turbulent`, default 0.9.

So there is one law and one key for both solvers. The rest of F-1503 (equations with density, its own model state) is not needed. Its branch is not taken in.

## Design

- **D1.** Temperature is carried by the flow with the face diffusivity `k/(rho cp) + nu_t/Pr_t`. On a wall face it is `nu y+/T+`, which returns the heat flux of the law of the wall. At y+ 1 that is the plain conduction; with a wall function it is the wall function. With `turbulence.wall_omega = "low_re"` there is no law of the wall for the flow, so there is none for heat.
- **D2.** Temperature does not act on the flow. `energy.buoyancy = false` has to be written; with the default `true` the run stays refused.
- **D3.** Taken: `turbulence.model = "k_omega_sst"` with `simple` or `simplec`. Refused, as before: other models (their wall laws differ and need a heat law of their own), runs in time, and together with solids, `temperature = "convection"`, `solver.frozen_flow`, radiation, phase change, `properties`, a conductivity from a user function, and rough walls.
- **D4.** A wall of given heat flux gets that flux: its gradient is `q` over the diffusivity of D1, not over the molecular conductivity.
- **D5.** The scheme of the energy equation is that of the flow, as today. With `linear_upwind` the limiter of the flow (`solver.linear_upwind_limiter`) then also acts on the temperature, as in the solver of variable density. In laminar runs it does not, as today.
- **D6.** Two result fields. `wall_heat_flux` in W/m2, positive out of the fluid, the sign of the report `heat_flow`. `film_coefficient` in W/(m2 K), `wall_heat_flux / (T_ref - T_wall)`, with `T_ref` from the new key `energy.film_reference_temperature`, which has no default: without it there is no such field. Both as face values for reports, as values of the wall cells in the VTK files (as `y_plus`), and per face in `wall_<patch>.vtp` on request (`postprocessing.derived`). Files of laminar runs get them only when the key is set.
- **D7.** `[reports.<n>.region]` (box, cylinder, zone) is also taken by `area_average`, `area_integral`, `area_min`, `area_max` and `heat_flow`. A face on the edge counts with the part of its area inside, as a cell does with its volume (ADR 1690).

## Checks

Pipe: Reynolds number 50,000 on the diameter, a wedge of bricks, uniform inlet, wall of given heat flux, 40 diameters; the Nusselt number at 38 diameters with the mean temperature from the heat balance. `dT` is the difference between wall and inlet.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | laminar runs with temperature, program of main against this one: reports and VTK files | equal bytes | the order | equal | exact | unchanged default output |
| A2 | the new keys written with their defaults: results and case hash | equal bits | default unchanged | equal | exact | unchanged default output |
| B1 | pipe: conduction through all sides plus what the flow carries out, over the heat of the wall | 1e-8 | tolerances.md, one sum by two routes | 1e-10 | 100 | code verification |
| B2 | wall of given heat flux, y+ 1 and wall function: `heat_flow` against flux times area | 1e-10 | tolerances.md, closed form | 1e-13 | 1000 | code verification |
| C1 | pipe, Pr 0.71, y+ 1: Nusselt number against S1 Eq. 7.41 with 7.42 | 10 % | S1 p. 368: Petukhov's form is accurate to 6 to 10 %, Gnielinski's is "even more accurate for gases" than 20 % | 5 % | 2 | validation |
| C2 | as C1, first cell at y+ 30 | 20 % | S1 p. 368: 90 % of the data within 20 % | 8 % | 2.5 | validation |
| C3 | as C1, Pr 5 | 20 % | as C2 | 10 % | 2 | validation |
| C4 | as C2, Pr 5 | 20 % | as C2 | 12 % | 1.7 | validation |
| C5 | pipe of 15 diameters, a quarter, tetrahedra with prism layers from y+ 1, Pr 0.71, wall of given temperature, `linear_upwind` with `point_neighbours` and `barth_jespersen`: Nusselt number at 14 diameters | 15 % | C1 plus the 5 % that an entrance may still add there (S1 Table 7.1) | 8 % | 1.9 | validation |
| C6 | C5: temperature beyond those of wall and inlet, over `dT` | 1e-3 | judgement: not visible in a picture | 1e-5 | 100 | code verification |
| C7 | C6 without a limiter | reported | nothing bounds `linear_upwind` then | 1e-2 | none (reported) | code verification |
| D1 | temperature against a carried scalar with the same sides, `Sc = Pr = Pr_t = 0.9`, y+ 1 and wall function: largest difference over `dT`; and the flow with and without the energy equation | 1e-10; equal bits | the order; the two equations are then the same | 1e-12; equal | 100; exact | code verification |
| E1 | strip: a pipe wall with another temperature between 20 and 22 diameters. `heat_flow` of the strip plus that of the two other parts, over the whole | 1e-12 | tolerances.md, one sum by two routes | 1e-15 | 1000 | code verification |
| E2 | strip: temperature field against the sum of the fields of the strip alone and of the rest alone, over `dT` | 1e-10 | the equation is linear in the temperature | 1e-12 | 100 | code verification |
| E3 | strip: ratio of the mean film coefficient on the strip to that on the two diameters before it, mesh of half the cells each way against the fine one | 5 % | judgement: half of C1, since common errors cancel in a ratio | 2 % | 2.5 | solution verification |
| E4 | as E3, wall function against y+ 1 | 15 % | judgement: C2 less the common part | 8 % | 1.9 | solution verification |
| G1 | `area_integral` of `wall_heat_flux` against `heat_flow`; `film_coefficient` times temperature difference against `wall_heat_flux` | 1e-12 | tolerances.md, one sum by two routes | 1e-15 | 1000 | code verification |
| G2 | both fields in `solution.vtu` and in `wall_<patch>.vtp`, equal to the values of the reports | equal at the digits written | the order | equal | exact | code verification (behaviour) |
| G3 | area of a box, a cylinder and a zone on a wall against geometry, a cut through faces included; two parts add up | 1e-12; cylinder 1e-6 | tolerances.md, closed form; the prism of ADR 1690 | 1e-15; 1e-7 | 1000; 10 | code verification |
| H1 | `T+`: `Pr u+` for `Pr = Pr_t`, and `Pr y+` at the wall | 1e-9 | ADR 1646 H1 | 1e-12 | 1000 | code verification |
| K1 | `prandtl_turbulent = 1.8` lowers the heat of C2 | below 0.95 | the key reaches the solver (ADR 1646, K2 key) | 0.7 | judgement | code verification (behaviour) |
| R1 | everything D3 refuses, `heat_flow` with a conductivity of its own, `film_coefficient` without the key, a region on a report without one | an error that names the key | D2, D3, D6, D7 | | not stated | code verification (behaviour) |
| S1 | a run stopped, saved and continued against one in one piece | equal bits | ADR 1383, which could not make this case | equal | exact | code verification |
| U1 | all tests and `baseline_hashes` that exist | unedited, green | | green | not stated | unchanged default output |

**Strip against measurements.** The published case is a step in wall temperature on a plate (Reynolds, Kays and Kline, NASA Memorandum 12-2-58W, 1958). The server that holds it did not answer on 2027-01-01, so there is no row with it. The ratio is checked between meshes and wall treatments only.

**Planted faults.** (1) `nu_t/Pr_t` left out: C1 or D1 must fail. (2) the wall face takes `k/(rho cp) + nu_t/Pr_t` of the flow's wall function in place of the law for heat: C4 must fail. (3) the film coefficient with `T_wall - T_ref`: G1 must fail.

**Decision rule.** Done when every row with a limit holds. A miss of A1, A2, B1, B2, D1, S1 or U1 leaves the refusal in place. Any other miss makes the item partial and stays in the tests with its limit. No limit changes after a run.

**Not covered:** heat transfer behind separation and in strongly curved flow, where SST is known to be less reliable; rough walls; other models; runs in time; solids together with a turbulent flow. Switching temperature on for a saved flow that is then held still is a separate step: a saved state today needs the same equations as the run that reads it.

## Sources

- **S1** J. H. Lienhard IV and J. H. Lienhard V, A Heat Transfer Textbook, 6th edition, version 6.00, https://ahtt.mit.edu: p. 365 Table 7.1, pp. 368 and 369 with Eqs. 7.41 and 7.42.
- Law of the wall for heat: ADR 1646 (F-1503), derived there from Spalding's velocity law without a new constant.

## Amendment 1, 2027-01-01: one more use and one more refusal, before the first run

Writing the code showed two things.

- A restart file of a turbulent run can take the temperature with it at no cost, and a file without temperature can start a run that has it, since temperature does not act on the flow. So a settled flow need not be computed again. The temperature then starts from its initial value, and the run says so, as [ADR 1701](1701-f1620-registration-a-run-in-time-that-starts-from-a-steady-run.md) has it. The flow is still iterated along; holding it still stays a separate step.
- `chemistry.model` is refused too, because the flame models read the turbulence and heat the flow, and no row covers that.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| S2 | a settled flow saved without temperature, continued with it, against the run that had it from the start: temperature over `dT` | 1e-6 | both have the same settled state; judgement, two orders above the tolerance of the runs | 1e-8 | 100 | code verification |

`[reports.<n>.region]` counts a face that lies in a side of the box as inside, so two boxes that share such a side both count it.

## Amendment 2, 2027-01-01: steep faces, before the first run

A user's run showed it for a carried scalar with the same equation: where the line between two cells is about 82 degrees off the normal of their face, the non-orthogonal part of the diffusion, taken from the last sweep, can grow from sweep to sweep, and nothing said so. F-1797 (ADR 1853) looks for the cause. Layers at a wall are where this equation is used, so two rows are added.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| L1 | pipe of C1, 20 diameters, layers sheared along the wall so that the steepest face is at 80 degrees or more, wall of given heat flux, default `energy.relax`: residual of the temperature at the end; `heat_flow` against the given heat | 1e-8; 1e-10 | settled, and B2 | may miss until F-1797 is done | not stated | code verification (robustness) |
| L2 | a run of that kind whose temperature grows (steeper, `energy.relax = 1`) | ends as failed, with a message that names the temperature and `energy.relax`, while all values are finite | the order | ends within 200 iterations | not stated | code verification (behaviour) |
| L3 | the rule of L2 on every other run of this record | never trips | | never | not stated | code verification (control) |

**Design, D8.** In a turbulent run with temperature, the largest change of the temperature in a sweep is compared with the largest of the first ten sweeps, or with a thousandth of the range of the temperature if that is more. Above a hundred times that, the run ends with the message. A settled start therefore does not trip it. Laminar runs keep their behaviour; whether they should have the rule is for F-1797.

If no case of L2 grows, L2 has no case and says so; the rule is then shown on a made-up series only. A miss of L1 makes the item partial unless F-1797 supplies the cure. A miss of L2 or L3 leaves the refusal in place.

## Amendment 3, 2027-01-01: flat tetrahedra, before the first run

F-1797 found the cause: the slanted part of the diffusion is taken from the last sweep, and its weight against the rest sets the growth. By its measurements prisms sheared along the wall stay below growth even at 82 degrees. Flat tetrahedra across a jump of the diffusivity do not, and `nu_t` gives such a jump beside a wall. So L1 as written may be too easy and L2 may find no case on sheared layers. Both stay. Two cases are added, on a half channel (height 0.5, otherwise as the pipe) whose bricks are split into six tetrahedra each:

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| L4 | first cell near y+ 30, steepest face at 80 degrees or more, given heat flux, default `energy.relax`: as L1 | as L1; or it ends with the message of L2 and the item is partial | as L1 | on the edge | not stated | code verification (robustness) |
| L2b | first cell near y+ 1, so flatter still, `energy.relax = 1`: as L2 | as L2 | as L2 | grows | not stated | code verification (behaviour) |

L2 is met if L2 or L2b grows and ends with the message, and neither grows without one.

## Amendment 4, 2027-01-01: the mass error of the flow, before the first judged run

**Why.** The shared sweep solves `div(phi T) - div(D grad T) = S`. Where the fluxes of a cell do not add up to zero, `T div(phi)` is a source. With absolute temperatures of hundreds of kelvin a small mass error is then a large error of the temperature. A user's run that hovered showed a carried scalar above its largest inlet value, which fits. F-1803 asks for the cure; nothing exists yet for the turbulent temperature, so it starts with the cure.

**Design, D9.** The turbulent temperature is solved as `div(phi T) - T div(phi)`, implicitly: with the upwind part the diagonal becomes the sum of the inflows. It is the only form here and has no key. Carried scalars and laminar temperature keep `div(phi s)`; their key is F-1803. The price: the balance over the domain closes to the mass error only. The monitor `mass_error_heat` (W) gives that heat, counted from the mean temperature.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| M1 | 300 K at the inlet, at the start and no heat through the walls, flow stopped after 12 iterations with a continuity residual above 1e-6: largest departure from 300 K over 300 K; the same of a carried scalar is reported | 1e-10 | a uniform field solves the equation exactly; tolerance of the linear solver | 1e-13 | 1000 | code verification |
| B3 | `mass_error_heat` over the heat of the wall, on the settled pipes of B1 | 1e-8 | as B1 | 1e-10 | 100 | code verification |

A miss of M1 or B3 leaves the refusal in place. Planted fault (4): D9 switched off; M1 must fail.

**Looked at before this amendment.** Runs by hand with the program without D9, to see whether the cases work at all. A wedge of 5 degrees, near the 0.1 rad of the tests, diverges in the flow itself or trips the rule of D8 while the flow diverges. At 0.5 rad it settles; why was not studied, and the sides, symmetry planes oblique to the axes, are the likely cause. The tests therefore use 0.5 rad. Nusselt number over that of the correlation in these runs, for a pipe of 40 diameters with 3000 iterations: 1.098 (C2), 1.071 (C4), 0.965 (C1), 0.946 (C3). No limit was changed, and no check is judged by these runs.

In L2, a case that does not end may be at most 1000 inlet temperatures away from the inlet; before, the test printed this number only.

## Amendment 5, 2027-01-01: what diverges in the thin wedge

A pipe wedge of one cell in angle, with `velocity = "symmetry"` on its two sides, diverges within 15 to 120 iterations at angles of 0.05 to 0.35 rad and settles at 0.5 and 0.8 rad; this is the flow alone, without temperature, in a steady `k_omega_sst` run with the first cell at y+ 30, whether with `simplec` or `simple`, `linear_upwind` or `upwind`, `alpha_u` 0.8 or 0.5. The sides oblique to the axes are needed for it: a slab of the same thickness and the same cells across, with both sides along an axis, settles to a continuity residual of 2e-13, while a wedge with only one side along an axis still diverges.

Laminar runs of the 0.0873 rad wedge did not diverge in 600 iterations but did not settle either. This is the wedge that users draw for a pipe, so it gets an item of its own; nothing here changes it.

## Amendment 6, 2027-01-01: slow growth, before the first judged run

F-1797 found a gap in the rule of D8. A thousandth of the range of the temperature grows with the temperature, so growth of less than about 10 % to a sweep is never seen; in one of its cases 1.9 % to a sweep reached values of 5e18 without a stop. Its rule for slow growth (ADR 1853, amendment 1) is taken with the same numbers: the run also ends when the largest change has been above 100 times the measure without the present range for 50 sweeps in a row, the last of them at least 1.1 times the first, and the range is above 10,000 times that measure. The measure is at least a millionth of the largest value.

L2 and L3 hold for this rule too, with their limits as they are. The made-up series get one that grows by 1.9 % to a sweep, which must be seen, and one of the same size that does not rise, which must not. Hosted run 53161453144 was queued before this and tests the rule without it; L2 and L3 are judged on a run with it.

Row M1, set-up only: with the default pressure solve the flow of the 0.5 rad wedge has a continuity residual of 3e-8 after 12 iterations, below the 1e-6 that the row asks for. The case therefore solves the pressure to 0.2 of its residual in every iteration. Seen by hand with and without D9, not judged: without it 300 K drifts by 4e-4 of its value (0.13 K), with it every cell stays at 300 K to rounding.

## Amendment 7, 2027-01-01: tetrahedra on the wall itself, before the first judged run

For laminar runs F-1806 found that the report `heat_flow` leaves out the slanted part of the diffusion at walls of given temperature, the part that appears where the line from the cell to its wall face is not along the normal. In turbulent runs it never did: `heat_flow`, `wall_heat_flux` and `film_coefficient` are all taken from the flux over each face that the equation itself has, slanted part included (read in `wall_heat_flux_faces`, which calls `conductive_face_flows_opt`). The law of the wall does not make this moot. It sets the diffusivity of the wall face, and the slanted part is multiplied by that diffusivity. None of the rows so far has slanted cells at a wall of given temperature together with a balance, so one is added.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| W1 | half a channel, 6 long and 0.5 high, of tetrahedra that stand on the wall without layers, wall of given temperature, `linear_upwind`, settled: heat through all sides (`heat_flow`) plus what the flow carries out, less `mass_error_heat`, over the heat of the wall | 1e-8 | as B1 | 1e-11 | 1000 | code verification |

A miss leaves the refusal in place. Planted fault (5): the slanted part left out of the reported flux; W1 must fail.

## Amendment 8, 2027-01-01: a check by hand of the lead, and what a wall function can be trusted with

Not judged and no row. The lead ran the program of this branch on a case of their own: a quarter of a round pipe, 20 diameters long, 24,195 tetrahedra in the core and 17,904 prisms in four layers, largest y+ 41, Reynolds number 50,000, Prandtl number 0.71, gas at 900 K against a wall at 450 K, `simplec`, `linear_upwind` with `barth_jespersen` and `point_neighbours`, 1200 iterations.

- Nusselt number between 16 and 19 diameters: 96.8 from the heat of the wall, 97.8 from the cooling of the gas between two sections, 104.9 by the correlation.
- Friction: 1.03 of the formula for a smooth pipe.
- `film_coefficient` times temperature difference times area is the heat of the wall within 0.14 %, on a faceted wall.
- The flow did not settle (`res_u` stayed at 2.6e-4), but the heat of the wall moved by 1e-8 over the last 200 iterations, and `mass_error_heat` was 1.7e-8 of it. The highest temperature was 900.05 K.

The wedge of C2 had read 1.10 of the correlation, this pipe 0.92. Runs by hand to find out why, all with a wall function, as the ratio to the correlation:

| Case | Ratio |
|---|---|
| wedge, given heat flux, at 37.5 diameters | 1.10 |
| the same at 17.5 diameters | 1.06 |
| wedge, given wall temperature, at 17.5 diameters | 1.02 |
| the same, mean y+ from 21 to 58; 6 to 40 cells in the core; `upwind` | 1.01 to 1.02 |
| quarter pipe of bricks with the four layers of the lead, with and without limiter | 1.01 |
| the lead's mesh, `linear_upwind` with the limiter | 0.92 |
| the lead's mesh, `linear_upwind` without the limiter, 450 iterations | 0.91 |
| the lead's mesh, `upwind`, 450 iterations | 1.02 |
| the lead's mesh with seven layers in place of four, the core squeezed into what is left, 450 iterations | 0.96 |

A wedge at y+ 1 with a wall of given temperature reads 0.89 at 17.5 diameters.

So the place and the kind of wall make about half of the difference. The other half appears only where `linear_upwind` meets tetrahedra in the core, and more layers halve it. Why was not studied. That `upwind` comes close is no reason to use it: it is first order, and its own error can hide another one.

## Amendment 9, 2027-01-01: fine layers with tetrahedra read up to a quarter low

Checks by hand, not judged and no row. The lead ran the quarter pipe of amendment 8 with twelve layers from y+ 1 (first cell 0.0008 of the diameter, growth 1.35) and tetrahedra in the core, at Reynolds numbers of 50,000 and 22,000, Prandtl number 0.73. Both runs settled. The heat of the wall is 0.76 of the correlation, the cooling of the gas gives 0.78, the friction is 0.92 of the formula.

The same layers on a quarter pipe of bricks, at 50,000 and a Prandtl number of 0.71, between 16 and 19 diameters: heat 0.87, friction 0.89. So about half of what is missing is there on bricks too, at this place in the pipe; the rest comes with the tetrahedra.

The heat of the wall and the cooling of the gas agree, so the equation is solved as written and the report is the flux of the equation. What is wrong lies in the turbulence or the convection on such meshes, and F-1808 looks for it. The sentence "about 10 % either way" in the docs, from amendment 8, does not hold there and is replaced. C5, tetrahedra with layers from y+ 1 within 15 %, was registered before this and keeps its limit; it may well miss, and the item is then partial.

## Amendment 10, 2027-01-01: the first judged run, and four rows beside L1, L2 and L4

Hosted run 53183435919 (91f429d4f, Ubuntu): 13 of 16 tests passed, among them C1 to C5, D1, E, M1, S1, S2, W1 and L2. Three failed.

- **L1 missed.** The run ends with the message of D8 at iteration 48, with a continuity residual of 14.7. By hand the same mesh without temperature diverges in the same way, at iteration 39, with the same pressure swing of two iterations; also with `upwind`, and with `alpha_u = 0.5`. So what fails there is the flow, by the known mode of `solver.velocity_correction = "gradient"` on steep faces (ADR 0084), and rcfd says so and names `"face_flux"`. L1 is neither changed nor repeated: with the default correction such a pipe does not run.
- **L2 says less than it seems.** It passed, but its steep pipe has the same correction. Its temperature may have grown because the flow did.
- **L4 was not judged.** Its steepest face is at 79.9 degrees and the row asks for 80. The channel gets 78 cells along its length instead of 80, which makes the tetrahedra flatter. Nothing of its temperature had been seen. L2b keeps its mesh.
- **R1 stopped in its set-up:** the case for `[solids.<name>]` named a zone kind that does not exist. It is written with one that does. What was to be refused stays the same.

New rows, each with `solver.velocity_correction = "face_flux"`, registered before any run with it:

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| L1b | L1 with `face_flux` | as L1: 1e-8; 1e-10 | as L1 | settles | not stated | code verification (robustness) |
| L2c | the steep pipe of L2 with `face_flux`, `energy.relax = 1`: as L2 | ends with the message of D8, or keeps within 1e3 K of the inlet, all values finite | as L2 | not known | not stated | code verification (behaviour) |
| L4b | L4 with `face_flux` | as L4 | as L4 | settles | not stated | code verification (robustness) |

These are beside L1, L2 and L4, not instead of them. A miss of L1b or L4b: partial. A miss of L2c counts as one of L2: the refusal stays.

## Amendment 11, 2027-01-01: results

Hosted run 53191933841 (the code of 6212d956f, Ubuntu), 16 of 18 tests passed; A1 by hand on Windows with the programs of 3544a8f66 and 75b5f55a4.

| Row | Result | Limit | |
|---|---|---|---|
| A1 | four laminar runs with temperature (`simplec`, `pimple`, `coupled`, heated cavity), 21 files | equal bytes | met |
| A2 | equal | equal bits | met |
| C1 | 0.972 of the correlation | within 10 % | met |
| C2 | 1.106 | within 20 % | met |
| C3 | 0.951 | within 20 % | met |
| C4 | 1.076 | within 20 % | met |
| C5, C6 | 0.852; beyond the ends by 9.8e-7 | within 15 %; 1e-3 | met, C5 by 0.2 % only |
| C7 | without a limiter beyond the ends by 4.8e-3 | reported | |
| B1, B2, B3 | 2.1e-13; 3.3e-16; 6.1e-13 at most | 1e-8; 1e-10; 1e-8 | met |
| D1 | 7.6e-13 | 1e-10 | met |
| E1, E2 | 4.4e-16; 1.3e-13 | 1e-12; 1e-10 | met |
| E3, E4 | -1.3 %; -1.8 % | 5 %; 15 % | met |
| G1 | 2.2e-16 | 1e-12 | met |
| K1 | 0.675 | below 0.95 | met |
| S1, S2 | equal bits; 4.1e-12 | equal bits; 1e-6 | met |
| M1 | 0; the carried scalar, in the old form, 3.4e-4 | 1e-10 | met |
| W1 | 4.5e-13 | 1e-8 | met |
| R1 | each refusal names its key | as said | met |
| L1 | ends with the message at iteration 48 | settles | **missed** |
| L1b | residual 3.1e-11, given flux 2.2e-16 | 1e-8; 1e-10 | met |
| L2, L2b, L2c | message at iteration 22; message at iteration 83; no growth in 1000 iterations | as said | met |
| L4 | ends with the message at iteration 291 | settles | **missed** |
| L4b | residual 4.6e-13, given flux 7.8e-16 | 1e-8; 1e-10 | met |
| L3 | tripped in L1 and L4, where the temperature did grow; in no other run | never trips | met as read below |

- **C5 is no comfort for tetrahedra with fine layers.** It is met with nothing to spare, and the check by hand of amendment 9 reads 0.76 on finer layers. F-1808 goes on.
- **L1 and L4** have one cause: the flow diverges with the default velocity correction. `solver.velocity_correction = "face_flux"` cures both. The steep pipe of L2 does not grow either with it, so L2 showed a growing flow; only L2b, whose correction is the default too, is left as a case that grows, and it has not been tried with `"face_flux"`. That the message comes before a number stops being finite is shown all the same.
- **L3** says "every other run of this record", and by the letter L1 and L4 are among them. Lead's decision of 2027-01-01: the row guards against false alarms, and a run that truly grows is not one, so L3 is met. This reads the row and changes no limit; L1 and L4 stay missed. The condition was that the growth is shown, which the next table does.
- The message now says what to try, in this order and only where it holds: `"face_flux"` on a mesh with steep faces, `linear_upwind_gradient = "point_neighbours"` on tetrahedra, a lower `energy.relax`. The function `field_growth::advice` is meant for the rule of F-1797 as well. Both tests hold the message in place of the missed limits, which stay as registered.
- On the wedge `res_u` stays near 1 although the flow has settled, because the component across it is zero. That is older than this item and has its own (F-1819).

**L1 and L4 followed by hand** (program of 75b5f55a4, Windows, `solver.steady_divergence_guard = "off"`, smallest and largest temperature of all cells in K). The inlet has 1 K and the walls only heat. These are rebuilt meshes, so the iterations differ from the hosted run: L1 from other layers, L4 from the same sizes and another order of the faces.

| L1, iteration | 5 | 10 | 20 | 30 | 40 | 45 | 50 | 55 | 60 | 64, end |
|---|---|---|---|---|---|---|---|---|---|---|
| largest T | 2.68 | 3.46 | 4.43 | 4.34 | 3.22 | 10.1 | 2.32 | 1.74 | 5.68 | 171 |
| smallest T | 1.00 | 1.00 | 1.00 | 1.00 | 0.93 | 1.06 | 0.15 | -9.73 | -1.76 | -0.29 |
| continuity | 7.8e-6 | 1.1e-4 | 6.0e-3 | 0.18 | 1.6 | 6.2 | 17 | 83 | 247 | 1040 |

| L4, iteration | 10 | 50 | 100 | 142 | 147 | 149 | 150 | 151 | 152, end |
|---|---|---|---|---|---|---|---|---|---|
| largest T | 3.61 | 5.65 | 5.60 | 5.31 | 5.34 | 9.40 | 15.3 | 57.1 | 150 |
| smallest T | 0.85 | 0.85 | 0.85 | 0.85 | 0.85 | 0.85 | 0.85 | 0.85 | -1.5 |
| continuity | 2.4e-6 | 8.0e-5 | 2.3e-5 | 2.0e-4 | 1.8e-4 | 1.0e-4 | 1.4e-4 | 1.1e-4 | 8.5e-5 |

**The same flows without a temperature diverge too.** L1: continuity 1.6 at iteration 40, 3.3e6 at 99, stopped at 197 by the check of omega. L4: continuity 2.6e28 at iteration 601, not a number at 1200. In L1 the temperature follows the flow. In L4 it is the first to show it, within five iterations, while the continuity error still looks harmless. L4 is also close to the edge: with the same layers at the wall and even cells above them, the steepest face again at 80.1 degrees, the run settles.

**Periodic ends.** A body force, periodic ends and a heat source over the volume work together with this temperature. By hand, a pipe 1 m long with the source in step with an estimate of the speed: the wall gives off 50.0680 W, the sum of the source over the cells to 3e-12. The case page has the example. No row was registered for it.

**Decision.** No row that would leave the refusal has missed. L1 and L4 have: F-1796 is partial.

Still open: the join with the growth rule of F-1797, and `heat_flow` and the temperature with the smoother limiter of F-1766, once those are on main.

## Amendment 12, 2027-01-02: joined with the gas solver of F-1503

F-1503 (ADR 1646) is on main, so "its branch is not taken in" no longer describes this one. What the join means:

- **Each solver keeps its own heat.** `fluid.density = "ideal_gas"` goes to the checks and the model of ADR 1646, constant density to those of this record. The law `SpaldingLaw::t_plus` exists once and both call it.
- **The key `fluid.prandtl_turbulent` has one meaning.** ADR 1646 refused it at constant density, as a setting of the gas. It is now refused there only without `k_omega_sst` or without temperature. For a gas its refusal is unchanged.
- **The refusal at constant density** that ADR 1646 R holds in place, "RANS turbulence together with the energy equation is not supported", now has the words "in this set-up" and the reason. The case of that test leaves `energy.buoyancy` at `true` and so is still refused. That test is not changed.
- **New refusal:** `heat_flow` over a region with a variable-density fluid. The face values of D6 do not exist there, and the run would have failed only when the report was read. One more row in R1 holds this and the two lines above for a gas.

No limit changes. This join was not run by hand; the tests of both records run in the checks of the pull request.

## Amendment 13, 2027-01-02: joined with the growth guard of F-1797

F-1797 (ADR 1853) is on main, with `solver.growth_guard` at `relax`. Both records watch for growth, and no run has both watches on the same quantity:

- **The temperature of a turbulent run keeps the rule of D8.** The guard of ADR 1853 is switched off for it, as that record and the docs of its key say. So the run ends with the message of D8 and `energy.relax` is not lowered by itself, whatever the key says.
- **Scalars and species of the same run have the guard**, as they had before.
- **Shared code:** the numbers 10 and 100 and the search for the largest change exist once, in `field_growth.rs`. No number changes.
- **Not merged:** the two messages. Both name `solver.velocity_correction` and `solver.linear_upwind_gradient`, in their own words. One text for both would change a planted fault of ADR 1853.

Giving the turbulent temperature the guard of ADR 1853 would change how L1, L2 and L4 end. It is not done here and would need rows of its own.

Left open, for a later item:

- **One advice text for both messages**, in this order: `solver.velocity_correction = "face_flux"` on steep faces, `solver.linear_upwind_gradient = "point_neighbours"` where SV320 holds, a lower relaxation; the first two only for a quantity that a flow carries.
- **A row with a carried scalar and a temperature in one `k_omega_sst` run.** No test has both. That the two watches do not touch each other is read from the code only.

No limit changes. This join was not run by hand; the tests of both records run in the checks of the pull request.

Size (actual): partial; 13 amendments; 0 heavy runs; 1 question; the bytes read were not measured.
