# ADR 1822: F-1766 registration: a limiter for linear_upwind that leaves a smooth curved profile alone

- Status: registered 2027-01-01, before any code of F-1766
- Item: F-1766
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1766-limiter-around-the-points`, on `f1760-omega-times-distance` ([ADR 1816](1816-f1760-registration-the-convection-of-omega-near-walls.md)), because the channel rows need that key

Size (agent): small, one pull request

Brief: [docs/adr/briefs/f1766-limiter-around-the-points.md](briefs/f1766-limiter-around-the-points.md)

## The error

Turbulent channel driven by a given force, free mesh of tetrahedra without layers, wall functions, half-height Reynolds number 1000, periodic both ways, `simplec`, `linear_upwind`, `linear_upwind_gradient = "point_neighbours"`, `turbulence.omega_face_value = "omega_times_distance"`. Mean speed against bricks at the same mean y+:

| Cells across | no limiter | `barth_jespersen` |
|---|---|---|
| 8 | -3.4 % | not run |
| 16 | -1.1 % | -3.5 % |
| 24 | not settled | -3.8 %, still rising by 0.06 % in 1000 iterations |

Without a limiter the error falls with the cells. With it the error stays. Some meshes need the limiter, because the run diverges without it.

These figures were made before this record. They are its cause and no test of it.

## The cause, as known from another solver

`barth_jespersen` keeps a face value within the range of the cell and its neighbours **across faces**. A tetrahedron has four of them, and they need not lie on both sides of the cell along the gradient. So even a linear field is cut. [ADR 1730](1730-f1649-registration-a-limiter-for-linear-upwind-in-the-variable-density-solver.md), amendment 2, found this on triangles: 8 to 12 percent of the cells cut in a profile without an extremum, a share that does not fall with the mesh, and first order. The cure there was the range over all cells that share a **point** with the cell, `Limiter::BarthJespersenPoints`. The solver for a gas of variable density uses it; the one for constant density does not.

Not checked for this case: that the cut cells are the whole of the 2.4 percent.

## Design

- **D1.** A new value `solver.linear_upwind_limiter = "barth_jespersen_points"`: the factor of Barth and Jespersen with the range around the points. For constant density with `simple`, `simplec`, `piso` and `pimple`, where `barth_jespersen` is allowed today. It has no constant and depends on no unit.
- **D2.** `none` stays the default, and `barth_jespersen` stays as it is, bit for bit.
- **D3.** For a gas of variable density `barth_jespersen` already means the range around the points. The new value is accepted there and does the same.
- **D4.** Refused wherever `barth_jespersen` is refused.
- **D5.** The docs say that `barth_jespersen` means two things: the range across faces at constant density, the range around the points for a gas of variable density.

**Not taken: `venkatakrishnan`.** Its constant `eps^2 = (k V^(1/3))^3` is a volume and is compared with the square of a speed, so the same flow in millimetres would get another limiter. The variant without that (ADR 0115) did not converge the passage it was made for.

## Checks

Channel rows count as in ADR 1816. The residual may stop falling with a limiter; such a run is judged by the mean over its last 1000 iterations and its swing, and counts if the swing is below 0.5 percent.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| K1 | the channel above, 8 and 16 cells: mean speed with the new value against none, same mesh | 1 % | less than half of what `barth_jespersen` costs at 16 cells | 0.3 % | not stated | solution verification |
| K2 | the channel, 16 and 24 cells, against bricks | not further off at 24 than at 16 by more than 0.5 % | the error must not stay as with `barth_jespersen` | -1.2 and -0.8 % | not stated | solution verification |
| K3 | two parallel streams of speed 1 and 2 side by side, free mesh of tetrahedra, hardly any viscosity: largest speed above 2 and smallest below 1, over the jump of 1 | 0.15 | ADR 1730 measured 0.14 for a step of the temperature on triangles | 0.05 to 0.14 | not stated | code verification |
| K3c | the same without a limiter | at least 0.20 | shows that K3 can fail; ADR 1730 measured 0.45 | 0.3 | not stated | code verification (control) |
| K4 | a case that diverges without a limiter: two plates with an inlet, mesh of K3 squeezed across the gap by 5, 10, 20 and 40. At the first factor at which the run without a limiter ends early while `barth_jespersen` goes through, and at every smaller one | goes through 3000 iterations | what the limiter is for | goes through | not stated | code verification (robustness) |
| K5 | the new value on bricks along the channel, against none | 1e-6 | the profile has no cell that is cut except beside its maximum, where nothing changes along the flow | 1e-9 | not stated | solution verification (no harm) |
| K6 | refusals: another scheme, another algorithm, `fractional_step`, sliding and overset meshes | an error at the key, as for `barth_jespersen` | D4 | | not stated | code verification (behaviour) |
| K7 | variable density: the new value against `barth_jespersen` | same bits | D3 | same | not stated | code verification |
| K8 | `baseline_hashes`, the tests of the limiter that exist | unedited, green | D2 | green | not stated | unchanged default output |

If no factor of K4 separates the two, K4 has no case and says so.

**Planted fault:** the new value takes the range across faces. K1 must fail at 16 cells, or a test of the factor itself on a linear field.

**Decision rule.** Done when every row holds. A miss of K4, K6, K7 or K8 leaves the item todo; any other miss makes it partial.

**Not covered:** `barth_jespersen` and the default stay as they are, also where they are worse. A wider range is a weaker bound, so a mesh may exist that needs `barth_jespersen`.

## Amendment 1, 2027-01-01: where the rows are tested, before the first run

`crates/rcfd-api/tests/limiter_around_points_f1766.rs` holds K3, K3c, K5, K6 and K7, and K1 at 8 cells on the mesh of ADR 1816 with two symmetry planes. K1 at 16 cells, K2 and K4 are runs of the program. K6 also asks that the new value gives another result than each of the other two, steady and in time. The planted fault must fail that one, since how much `barth_jespersen` costs at 8 cells is not known.

Known since the registration: without a limiter the channel with 24 cells settles at 19.065, 1.1 % below bricks, the same distance as at 16 cells.

## Amendment 2, 2027-01-01: a row for settling, before its run; first rows of K1 and K2

**First rows**, free mesh, periodic in x and z, half-height Reynolds number 1000, key of F-1760, `velocity_correction = "face_flux"`, `alpha_u = 0.8`, 8000 iterations. "None" ran at the default `alpha_u`; the bricks are those of the same mean y+.

| Cells | none | `barth_jespersen` | `barth_jespersen_points` | against bricks |
|---|---|---|---|---|
| 8 | 18.975 | not run | 18.936 (-0.2 % against none), settled | -3.6 % |
| 16 | 19.234 | 18.751 | 19.147 (-0.5 %), not settled | -1.5 % |
| 24 | 19.065 | 18.540 | 18.910 (-0.8 %), not settled | -1.9 % |

At 16 and 24 cells the speed still rises, and the friction is 0.4 and 1.0 percent below the force. **K1 and K2 are judged on runs of 20000 iterations**, with the limiter as the only difference, so "none" runs again with the same `alpha_u` and `face_flux`. Limits stay. This was decided after seeing the rows above.

**Settling.** A trial on a user's large case suggested that the new value also lets the residual fall further than `barth_jespersen`, but more than one setting differed there. So it gets a row in which only the limiter differs.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| K9 | channel with layers of prisms from y+ 1 and tetrahedra inside, mirrored bricks, 8 cells, half-height Reynolds number 395, `face_flux`, `alpha_u = 0.8`, without the key of F-1760, 12000 iterations: velocity residual at the end with the new value, over that with `barth_jespersen` | 0.1 | one decade, so that it is not chance | 0.01 to 0.1 | not stated | code verification (robustness) |
| K9b | the same with the key of F-1760 | 0.1 | as K9 | as K9 | not stated | code verification (robustness) |

Known before: with `barth_jespersen` the residual stays at 2.8e-4 (K9) and 1.0e-4 (K9b), without a limiter it reaches 1e-8. In both the mean speed is steady, so K9 is about the residual and not about a wrong result. Mean speed and its swing are printed with the rows. A miss of K9 or K9b does not stop the item: the docs then say nothing about settling.

## Amendment 3, 2027-01-01, before the first run of K9: an error at periodic faces

Another agent (F-1773) found that the velocity gradient in cells at a periodic face is wrong on tetrahedra; the channel of K9 is periodic both ways. K9 therefore runs once more with `solver.periodic_gradient = "partner_cell"`, which is exact for the momentum of `simple` and `simplec`, for both limiters. K9 is judged on the registered pair; the second pair is a report.

## Amendment 4, 2027-01-01, before the first run of K4: its case

K4 runs with the program: box 2 x 1 x 0.5 of `f1760_inlet_box.msh`, `y` divided by 5, 10, 20 and 40, walls at both sides of the gap, symmetry at the sides, uniform inlet of speed 1, outlet with fixed pressure. Laminar, Reynolds number 1000 with the gap, `simplec`, `linear_upwind`, `point_neighbours`, 3000 iterations, started from speed 1. Each factor runs without a limiter, with `barth_jespersen` and with `barth_jespersen_points`. The rule of the row stays.

## Amendment 5, 2027-01-01, after the first hosted run: K5 and K3c missed

Run 53096621847 (ubuntu). K1 at 8 cells, K3, K6, K7 and `baseline_hashes` hold. The limits stay, and both misses count: the item can be `partial` at best.

| Row | Limit | Result |
|---|---|---|
| K3 | 0.15 | 0.120 (`barth_jespersen` 0.085) |
| K3c | at least 0.20 | 0.164, missed |
| K5 | 1e-6 | 5.5e-3, missed |

**K3c.** Without a limiter the overshoot is only a little above the limit of K3. So K3 holds, but it says little about what the limiter prevents.

**K5: the run without a limiter is the wrong one.** Nothing changes along this channel, so convection does nothing in the exact solution and `upwind` gives the right mean speed of the mesh. Converged to 1e-9, `periodic_seam.diffusivity = "pair"`:

| Scheme | Gradient | Limiter | Mean speed |
|---|---|---|---|
| `upwind` | | | 19.7928 |
| `linear_upwind` | `face_neighbours` | any of the three | 19.7928 |
| `linear_upwind` | `point_neighbours` | none | 19.8991 |
| `linear_upwind` | `point_neighbours` | `barth_jespersen` | 19.7966 |
| `linear_upwind` | `point_neighbours` | `barth_jespersen_points` | 19.7968 |

`periodic_gradient = "partner_cell"` gives the same values. In the cells beside the wall the speed without a limiter is 17.15 in the middle of the period and 18.16 and 16.59 in the two columns at the periodic sides.

Cause: `neighbours` in `crates/rcfd-fv/src/point_fit.rs` goes through internal faces only. A cell at a periodic side gets its partner across the face, but not the cells it touches across an edge or a point. With such a one-sided set a profile that is curved across the flow gives a gradient along the flow: for `u = y^2/2` on bricks of size 1 it is 0.219 in place of 0. This is an error of F-1570, not of the limiter, and needs its own item. K5 as registered belongs to the acceptance of that repair.

**What this means for the other rows.** K1 and K2 run on tetrahedra with periodic sides and `point_neighbours`, so they contain this error too. How large it is there was not measured.

**Test.** `k5_bricks_stay_near_the_flow_without_convection` compares the new value with `upwind` (2e-4 by hand) and allows 1e-3. K3 also asks for less overshoot than without a limiter. Both bounds were set after these runs; they guard the state and are no evidence for the rows.

## Amendment 6, 2027-01-01, before its run: one more control

The error at periodic sides of amendment 5 is F-1777 (ADR 1833). The case of K3 and K3c has an inlet, an outlet and symmetry, no periodic side, so that error does not explain the miss of K3c.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| K3d | as K3, but speed 2 only in a quarter of the inlet (`y > 0.5` and `z > 0.25`), 1 elsewhere, with the new value, 2000 iterations | 0.15 | as K3 | 0.10 to 0.15 | not stated | code verification |
| K3e | the same without a limiter | at least 0.20 | as K3c | 0.2 to 0.3, since two steps meet in the corner | not stated | code verification (control) |

K3d and K3e do not replace K3c, whose miss stays.

## Addendum 1, 2027-01-01: K3d is missed, its control holds

By hand, 2000 iterations. The overshoot over the jump of 1; the first line repeats the case of the hosted test and gives the same numbers:

| Inlet | none | `barth_jespersen` | `barth_jespersen_points` |
|---|---|---|---|
| half, K3 and K3c | 0.164 | 0.085 | 0.120 |
| quarter, K3d and K3e | 0.230 | 0.133 | **0.188** |

**K3e holds** (at least 0.20). **K3d is missed** (limit 0.15). The new value takes away 18 to 27 percent of the overshoot, `barth_jespersen` 42 to 48. So the new value is the weaker bound, as the registration expected, and by more than it expected. Without a limiter both cases settle in under 170 iterations; with either limiter the velocity residual stays at 1e-4 to 6e-4. So K9, where the new value settles, does not hold for every flow.

## Addendum 2, 2027-01-01: K5 with the repair of F-1777, K1 at 16 cells, and the second hosted run

- **K5** with the repair, converged to 1e-9: 19.79279692 with the new value, without a limiter and with `upwind`, the same in every printed digit. So the explanation in amendment 5 is right. On the code of this branch K5 stays missed.
- **K1 at 16 cells**, 20000 iterations, settled: 19.189 with the new value, 19.190 without a limiter, 0.01 percent apart. **Holds** (limit 1 percent).
- **Hosted run 53102604696** (ubuntu): the tests of this item, `baseline_hashes`, the gradient of F-1570 and the page of the case schema are green.

## Amendment 7, 2027-01-01: K4 has no case; a finer search, before its run

**K4:** at factor 5 all three runs end early, after 62 (no limiter), 64 and 64 iterations. Factors 10, 20 and 40 are refused by the check of the mesh (86 to 89 degrees between a face and the line of its cells, 85 allowed). So no factor separates "none" from `barth_jespersen`, and **K4 has no case**.

That leaves open whether the new value protects where the old one does. One further search, same box, settings and 3000 iterations:

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| K4b | factors 1, 1.5, 2, 2.5, 3, 3.5, 4 and 4.5 at the Reynolds numbers 1000, 10000 and 100000 with the gap: every combination in which the run without a limiter ends early and `barth_jespersen` goes through | the new value goes through as well | as K4 | goes through in most | not stated | code verification (robustness) |

All 24 combinations are reported. If none separates the two, K4b has no case either, and the item says that protection was not shown. No third search follows.

## Addendum 3, 2027-01-01: K4b has no case either; K1 at 8 cells

**K4b:** none of the 24 combinations separates a run without a limiter from one with `barth_jespersen`. All three settings go through or all three end early:

| Reynolds number | all go through | all end early |
|---|---|---|
| 1000 | factors 1 to 3 | 3.5, 4 and 4.5 |
| 10000 | 1 to 4 | 4.5 |
| 100000 | 1 to 4.5 | none |

So on these flat cells it is not the slope of the speed that ends a run, and **it was not shown that the new value protects a steady run of constant density, nor that `barth_jespersen` does**. ADR 1730 shows the protection for a gas of variable density, where both are the same limiter.

Settling in the 20 combinations that go through: without a limiter all meet the tolerance, with `barth_jespersen` none, with the new value 2. The residual at the end is lower with the new value than with `barth_jespersen` in 18 of the 20.

**K1 at 8 cells**, 20000 iterations, settled: 18.937 with the new value, 18.940 without a limiter, 0.01 percent apart. **Holds.**

## Amendment 8, 2027-01-01: a correction, and the case of ADR 0081, before its run

**Addendum 3 is wrong in one point.** It says that `barth_jespersen` was not shown to protect a steady run of constant density. [ADR 0081](0081-wave36b-solver-robustness-follow-ups.md) did show that: on the sector mesh of its fan case (L1a laminar, L1b with a turbulence model) the run without a limiter ends at iteration 7 and the limited one is stable. I had not looked there when I wrote K4. Addendum 3 holds for the box of tetrahedra only.

Amendment 7 said that no third search follows. This is no search: it is the one case on record in which the old value is known to be needed, and the new one has to be tried on it.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| K4c | the set-ups L1a and L1b of ADR 0081 (`w35b_common::laminar` and `sst`), unchanged but for the limiter, 300 iterations | stable by the criterion of ADR 0081: no early end; largest cell speed from iteration 10 to 300 at most 3 times the largest speed on a boundary face (40.03); continuity from 200 to 300 not above its value at 10 | ADR 0081 | stable: the cells are hexahedra, where the wider range is a weaker bound, but still a bound | not stated | code verification (robustness) |

`none` and `barth_jespersen` run beside it. If `none` does not end early or `barth_jespersen` is not stable, the set-up is not that of ADR 0081 and the row has no answer. K4c takes the place of K4 in the decision rule: if it is missed, the item stays todo.

## Addendum 4, 2027-01-01: K4c is missed in laminar flow

By hand, 300 iterations. The set-up is that of ADR 0081: with `barth_jespersen` the laminar row gives its recorded numbers (51.0, 2.93e-4, 2.74e-4, 9.7e-3).

| Flow | Limiter | Ends | Largest speed from 10 on | Continuity at 10 | Largest from 200 on | |
|---|---|---|---|---|---|---|
| laminar | `none` | iteration 7 | | | | unstable |
| laminar | `barth_jespersen` | 300 | 51.0 | 2.93e-4 | 2.74e-4 | stable |
| laminar | `barth_jespersen_points` | 300 | 49.6 | 6.69e-4 | **1.25e-3** | **unstable by the criterion** |
| k-omega SST | `none` | iteration 8 | | | | unstable |
| k-omega SST | `barth_jespersen` | 300 | 49.9 | 1.56e-4 | 5.4e-5 | stable |
| k-omega SST | `barth_jespersen_points` | 300 | 49.8 | 1.81e-4 | 1.51e-4 | stable |

**K4c is missed.** The new value does protect, since neither run ends early where the one without a limiter does, but in laminar flow its error of continuity grows. By the decision rule **the item stays todo**.

Report, no verdict, registered here before its run: the laminar rows with both limiters over 3000 iterations, to see whether the one with the new value ends.

## Addendum 5, 2027-01-01: the laminar fan case over 3000 iterations

| Limiter | Ends | Largest speed from 10 on | Continuity at 10 | Largest from 300 on | Mean of the last 1000 |
|---|---|---|---|---|---|
| `barth_jespersen` | 3000 | 51.0 | 2.93e-4 | 6.9e-4 | 1.7e-4 |
| `barth_jespersen_points` | 3000 | 49.6 | 6.69e-4 | 1.9e-3 | 2.1e-4 |

Addendum 4 says that the error of continuity grows with the new value. **That was wrong:** it has single peaks and no trend. Both limiters carry this flow through 3000 iterations, neither settles (velocity residual 7e-3 and 9e-3), and over this longer window `barth_jespersen` breaks the criterion as well. The peaks with the new value are about 2.7 times as high. The verdict on K4c was registered for 300 iterations and stays: missed, item todo.

## Addendum 6, 2027-01-01: K2 holds; the state of the item

Free mesh, half-height Reynolds number 1000, 20000 iterations or settled before, limiter the only difference. Mean over the last 1000 iterations, in brackets against bricks at the same y+:

| Cells | none | `barth_jespersen_points` |
|---|---|---|
| 8 | 18.940 (-3.59 %) | 18.937 (-3.60 %) |
| 16 | 19.190 (-1.29 %) | 19.189 (-1.30 %) |
| 24 | 19.018 (-1.27 %) | 19.017 (-1.27 %) |

**K2 holds:** at 24 cells it is 0.03 points nearer to bricks than at 16, and 0.5 further was allowed. The error between 16 and 24 cells hardly falls, with and without a limiter alike, so that is not the limiter. At 24 cells the speed swings by 0.007 percent over the last 1000 iterations and so counts, but it still rises, by 0.07 percent over the last quarter of the run. The first rows, after 8000 iterations, made the limiter look worse (-0.5 and -0.8 percent against none), because those runs had not settled and "none" had another `alpha_u`. All these rows contain the error of F-1777, both columns alike.

| Row | Result | Limit | |
|---|---|---|---|
| K1 | 0.01 % at 8 and 16 cells | 1 % | holds |
| K2 | 0.03 points nearer | 0.5 further | holds |
| K3 | 0.120 | 0.15 | holds |
| K3c | 0.164 | at least 0.20 | **missed** |
| K3d | 0.188 | 0.15 | **missed** |
| K3e | 0.230 | at least 0.20 | holds |
| K4, K4b | no case | | no answer |
| K4c | SST stable; laminar 1.25e-3 | 6.7e-4 | **missed** |
| K5 | 5.5e-3 | 1e-6 | **missed**, holds with the repair of F-1777 |
| K6, K7, K8 | | | hold |
| K9, K9b | 4e-5 and 1e-4 of the residual | 0.1 | hold |

**State: todo**, because K4c is missed. The lead decided on 2027-01-01, knowing this, that the value lands switched off and that no default is proposed.

## Addendum 7, 2027-01-01: Windows and the planted fault

- **Windows**, run 53109783337: the 5 tests of this item, `baseline_hashes`, the tests of the gradient of F-1570 and the page of the case schema hold. Commit 19f988d0c, before the last merges of main.
- **Planted fault**, run 53109780442 on a run-only branch, since deleted: with the range taken across faces K6 fails ("the value does nothing of its own"), and K1 fails too, 2.4 percent against the limit of 1. K3, K5 and K7 do not notice.
