# ADR 1886: F-1830 registration: the gradient over point neighbours for gases of variable density

- Status: registered 2027-01-02, before the code and before any run of it
- Item: F-1830
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Brief: `docs/adr/briefs/f1830-point-gradient-gas.md` ([the brief](briefs/f1830-point-gradient-gas.md))
- Branch `f1830-point-gradient-gas`

Size (agent): medium; one place in the gas solver for each gradient, one for the velocity, two checks of the case, tests

## The gap

A user checked a mesh of tetrahedra at constant density with `linear_upwind`, its limiter, `linear_upwind_gradient = "point_neighbours"` ([ADR 1670](1670-f1570-registration-why-steady-flow-on-tetrahedra-does-not-settle.md)) and `velocity_correction = "face_flux"` ([ADR 0084](0084-wave37a-sheared-mesh-simplec-linearisation.md)). For a gas of variable density both keys are refused, so the checked set-up cannot be taken over. No new key and no changed default.

## Part 1: `point_neighbours`

One key means one scheme. Every value that the gas solver carries to a face with `linear_upwind` takes the gradient over the point neighbours: the velocity, the energy (total enthalpy or temperature), the density at the faces, and k and omega with `turbulence.convection = "linear_upwind"`. As at constant density, the diffusion, the pressure gradient, the sources of the model and the slopes for the wall heat keep their gradient, and the limiter keeps its bounds and only takes the other gradient.

| Case | Answer |
|---|---|
| ideal gas and real gas, `compressible` and `low_mach`, `simple`, `simplec`, `pimple` | served |
| `solver.convection = "upwind"` and `fluid.density_scheme = "linear_upwind"` (its default) | served: the density takes it |
| no scheme of the case is `linear_upwind` | refused, as before |
| moving mesh, list of meshes | served; the fit is formed again from the moved or new cells; a mesh without the fit is an error |
| periodic sides, turned ones too, sectors, scalars and species | refused by the gas solver itself, as before |
| `solver.algorithm = "compressible"`, VOF, overset, solids | refused, as before |

SV320 speaks for gases as well.

## Part 2: `face_flux`

`u = HbyA - rAtU grad(p_old) + (1/V) sum_f (x_f - x_c) dq_f`, where `dq_f` is the change of the volume flux by the pressure change of this pass, without the part by the change of density. In a settled state `dq_f = 0`, and the velocity is that of `gradient`. Served: steady `simple` and `simplec`. Refused with a message: runs in time, and gravity, with which the gas solver already forms the velocity from the faces in another way.

## Rows

| Row | Measured | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| G1 | a linear density, velocity and temperature on tetrahedra: the slope, and the density at the inner faces | 1e-10 of the size | K1 of ADR 1670 | 1e-14 | 10000 | code verification |
| G2 | with one scheme at a time on `linear_upwind` (velocity, energy, density, k and omega): the key changes the result | above 1e-7 of the size, each | far above round-off | 1e-3 | 10000 | code verification |
| G3 | gas of almost one temperature and low Mach number against constant density, same mesh of tetrahedra, both settled, both with the key: distance of the velocities | 1e-3 of the largest speed, and a tenth of what the key changes at constant density | the two solvers share the scheme, the density differs by 3e-5 | 1e-4 | 10 | code verification |
| G4 | the key left out against `face_neighbours`; a mesh without the fit | same bits | defaults stay | 0 | exact | unchanged default output |
| G5 | a run stopped, written and read again against one without the stop, with the key | the same difference as without the key allows: same bits if the run without the key has them, else 1e-9 | as for other runs | 0 | exact | code verification |
| G6 | moving mesh: uniform gas stays uniform; the fit equals one formed from the moved mesh | 1e-9; 1e-10 | U2 of ADR 1663, K6 of ADR 1670 | 1e-12 | 1000 | code verification |
| G7 | SV320 for a gas on tetrahedra; the refusals above | as written | this record | as written | exact | code verification |
| G8 | a small gas flow on tetrahedra with the limiter and both keys settles | residuals below 1e-6 | the residual of a usual run | settles | exact | code verification |
| F1 | `face_flux` against `gradient`, both settled, on a mesh where both settle | 1e-6 of the largest speed, pressure and temperature range | one fixed point | 1e-8 | 100 | code verification |
| F2 | sheared channel, `simplec`, `alpha_p = 1`: an angle at which `gradient` runs away and `face_flux` settles | as at constant density, looked for at 60 and 70 degrees | A2 of ADR 0084 | as written | exact | code verification |
| F3 | `face_flux` in time and with gravity | located errors | this record | as written | exact | code verification |

Planted faults: the old gradient put back at the velocity, at the energy, at the density and at k and omega, each found by G2; `dq_f` with the wrong sign, found by F1 or F2.

G8 and F2 may be tried on a small case of one's own before the hosted run; the limits stay. Only hosted runs count.

Not covered: that a user's large case settles. The key takes one cause away (ADR 1670), not every cause. The set-up rule SV306 for steep faces stays with constant density, where it was fitted.

## Recommendations

Put to the lead.

## Amendment 1, 2027-01-02: before the hosted run, after trials of my own

No limit changed.

1. **G5 falls away.** The gas solver writes no restart file (`the restart is written by simple, simplec, piso and pimple` of constant density), so there is nothing to go on from. This part of the acceptance is not covered.
2. **The rows are no longer blind.** With the release program of commit 300b81991, two threads, tolerance 1e-8 (1e-9 in the channel), largest difference of any cell:

| Trial | Seen |
|---|---|
| 6000 tetrahedra, compressible, laminar, 20 m/s: iterations with the old keys, `point_neighbours`, `face_flux`, both, both with the limiter | 95, 94, 121, 99, 99 |
| the same with SST: `point_neighbours`, `face_flux`, both | 101, 146, 112 |
| the same with SST, both and the limiter | stops near 4e-5 in 1500 iterations |
| `face_flux` against `gradient`, speed | 3.3e-8 laminar, 1e-9 SST |
| `point_neighbours` against `face_neighbours`, speed | 7.3 % laminar, 28 % SST |
| gas of 300 to 300.01 K against constant density, both with the key, speed | 5.7e-6; the key changes constant density by 7.3 % |
| channel of ADR 0084, 60 and 70 degrees, `alpha_p = 1`: `gradient` | runs away after 23 and 22 iterations |
| the same with `face_flux` | settles after 310 and 721 iterations |

3. **F2 uses the channel of ADR 0084** (Reynolds number 100, from rest). A first channel of mine at Reynolds number 10, started with the flow moving, did not settle with either correction, at constant density neither. It is no row.
4. With `turbulence.convection = "linear_upwind"` omega ran away on the box of tetrahedra at the third iteration, with and without the limiter of the velocity. F-1617 describes the same at constant density. G2 looks at k and omega after two iterations, before that happens.
5. A case of `mode = "compressible"` needs the absolute pressure in `initial.pressure` and at the outlet. Left at 0, as at constant density, the run ends in its first iterations.
6. The columns for source, expectation and margin of the table of rows were added with this amendment, after the trials; rows and limits are as registered.

## Amendment 2, 2027-01-02: a row for the gain at a heated wall, and the two forms of the limiter

Written before any run of the new row. Known from the lead's trial of a turbulent pipe of about 11,000 tetrahedra with a hot wall: heat 0.319 with both keys, 0.167 with the old ones, by hand 0.35 to 0.4. So the direction is not blind.

| Row | Measured | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| G9 | turbulent gas (`low_mach`, SST, Reynolds number 50000) between a wall half as warm again and a symmetry plane, a box 4 long and 0.5 high: heat through the wall on tetrahedra with both keys and with neither, each against bricks of a quarter of the cell size | the distance from the bricks with the keys at most half of that without | this record: less would not be a gain worth the keys | a quarter | 2 | solution verification |

The word `barth_jespersen` of `solver.linear_upwind_limiter` takes its range around points for a gas and across faces at constant density. The lead's pipe shows it: with `none` the pressure drop of a gas of one temperature equals that of constant density to 1e-8, with `barth_jespersen` the two are 0.6 percent apart (laminar 0.2). Request 1843 (F-1766) brings `barth_jespersen_points`, which means the range around points in both. So one recipe for both reads `barth_jespersen_points`. The docs of the limiter say so with that request; here the docs of the gradient key name the difference.

**A trial of G9** after the lines above were committed: both runs on 1536 tetrahedra and the fine bricks (128 by 16) settle; heat 39 percent too low with the old keys, 18 percent with the new, a ratio of 0.45. Limit unchanged. The margin is 1.1, not the 2 expected: a coarse mesh stays coarse.

## Amendment 3, 2027-01-02 10:10 UTC: hosted results, first part

Code of 7edcd644c, joined with main. Windows, run 53237770092 of the pull request check, which had not ended when this was written: one of three shards of tests is through, no planted fault yet. Run 53237769898 (format, clippy, licences, the Studio, unit tests on Linux) is green. No limit changed.

| Row | Hosted | Result |
|---|---|---|
| G2, velocity, energy, density | shard 2 | **met** |
| G2, k and omega | shard 2 | **met** |
| G7 and F3, what is served and refused | shard 2 | **met** |
| G9, heat at a wall against fine bricks | shard 2 | **met** |
| G1, G3, G4, G6, the warning of G7, G8, F1, F2 | shards 1 and 3 | not through |
| G5 | none | **not covered**, fell away with amendment 1 |
| five planted faults, and the older one for the density (F-1649) | shards of the mutations | not through |

- A test that passes prints no values in the log. So the hosted run says that a limit holds, and not by how much; the sizes are those of the trials in amendments 1 and 2.
- For G9 the trial had a ratio of 0.45 against the limit of 0.5. That is a small margin on a coarse mesh, and not a general gain of a half.
- **The item stays partial** whatever the rest gives, because G5 is not covered.

## Amendment 4, 2027-01-02 11:06 UTC: F1 did not settle in the hosted run; how its new box is chosen, before any run of it

All three shards of tests are through, 1 failure. G1, G2, G3, G4, G6, G7, G8, G9, F2 and F3 are **met**. The planted faults are still running.

**F1 failed, and is not decided.** In the box of the test (384 tetrahedra, compressible) neither correction reaches the residual of 1e-9 that the test asks for:

| Correction | Iterations | Residuals: velocity, pressure, energy |
|---|---|---|
| `gradient`, as before | 3000 | 2.3e-5, 1.5e-6, 1.1e-6 |
| `face_flux`, the new one | 3000 | 1.6e-5, 1.0e-6, 3.4e-7 |

So the two were never compared, and the limit of 1e-6 is neither met nor missed. The row was registered for "a mesh where both settle", and this is none. The test had not run anywhere before; the trial of amendment 1 had another set-up: symmetry planes, `alpha_u` 0.8, a smaller viscosity, 6000 tetrahedra. In the test the two z sides have no condition of their own. Why this box stands still is looked for apart from the rule below.

**The rule for the new box**, agreed with the lead before its comparison is known:

- The set-up is that of the trial: a box of 0.2 by 0.1 by 0.1 m, 20 m/s, 300 K, walls at `ymin` (310 K) and `zmin` (300 K), symmetry planes at `ymax` and `zmax`, `alpha_u` 0.8, `point_neighbours`.
- The cells are n by n by n bricks, each cut into six tetrahedra. n is the **smallest of 4, 6, 8 and 10 with which the old correction alone** settles to 1e-10 in both modes within 3000 iterations.
- `face_flux` is not run on these boxes before the hosted run. Known is only the trial with n = 10 in the compressible mode: 3.3e-8 in speed.
- The limits stay: 1e-6 for the comparison, 1e-9 for the residuals. If `face_flux` does not settle there, or differs by more, F1 is a miss and stays one.

## Amendment 5, 2027-01-02 13:03 UTC: the new box of F1, and why the old one stood still

**The box.** The rule of amendment 4 picks the smallest, n = 4, 384 tetrahedra: the old correction settles there to 1e-10 after 106 iterations in both modes. It also settles with 6, 8 and 10. `face_flux` was not run on any of them, apart from the trial with 10 that amendment 4 names. The test now has this set-up; its limits are unchanged.

**The old box** was run again with the release program of 7bfd2f8b9, one thread, at most 3000 iterations, target 1e-10. It gives the residuals of the hosted run. Compressible mode; both corrections do the same in every row:

| Sides without walls | `alpha_u` | `face_neighbours` | `point_neighbours` |
|---|---|---|---|
| no condition, as in the test | 0.9 | **runs away**, 74 and 80 iterations | **stands still** near 2e-5 |
| no condition | 0.8 | **runs away**, 48 and 73 | settles, 109 and 111 |
| symmetry | 0.9 | settles, 263 and 256 | settles, 218 and 223 |
| symmetry | 0.8 | settles, 139 and 133 | **stands still** near 2e-6 |

With `low_mach` and `alpha_u` 0.9 `point_neighbours` behaves the same: it stands still with open sides and settles with symmetry. With `upwind` the box with open sides settles, after 225 iterations.

- **Two causes, not one.** The open sides are one: the old gradient runs away with them and settles without them.
- **The other is the key itself on this coarse box.** With symmetry and `alpha_u` 0.8 `point_neighbours` stands still where the old gradient settles. So the key does not always help a run to settle, not even on a closed box without a limiter. What holds it up was not looked for.
- `face_flux` is the cause of none of this.
- These are trials on one mesh of 384 cells. They say nothing about how often this happens on larger ones.
