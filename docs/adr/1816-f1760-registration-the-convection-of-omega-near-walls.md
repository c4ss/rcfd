# ADR 1816: F-1760 registration: the convection of omega near walls

- Status: registered 2027-01-01, before any code of F-1760
- Item: F-1760
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1760-convection-of-omega`, on `f1746-diffusion-of-turbulence` (ADR 1802), on `f1752-change-along-the-wall` (ADR 1808)

Size (agent): medium, one pull request

Brief: [docs/adr/briefs/f1760-convection-of-omega.md](briefs/f1760-convection-of-omega.md)

## The error

Near a wall `omega` falls like 1/y. On tetrahedra a flow along the wall crosses slanted faces. The value of `omega` at such a face, taken from the cell upstream or rebuilt with its gradient, is far off, and what flows in and out of a cell no longer cancels. In a channel, where the convection is zero, it reaches 11 to 24 times the destruction in single cells. `omega` comes out 1.4 to 1.75 times too high, the eddy viscosity too low, and the channel up to 10 percent too fast. ADR 1808, amendments 5 to 8, has the search and the numbers.

## Two ways, compared without the solver

Only the face value of the convection changes, not the equation.

- **(a)** rebuilt from `1/omega`, a straight line in the log layer. Needs a guard, as `1/omega` has no upper bound far from walls.
- **(b)** rebuilt from `omega d`, with the distance `d` to the wall: constant in the log layer. The face value is that of `omega d` over the distance of the face centre. Far from walls the distances of neighbouring cells are nearly equal and it turns into the usual rebuild. An idea of the lead.

The `omega` equation alone, `u`, `k` and `nu_t` of the log layer held, 8 cells; `omega` over the exact value in cells that touch the wall with an edge, and in those above up to 300 wall units:

| | free mesh | split bricks |
|---|---|---|
| today, `linear_upwind` | 1.65, 1.70 | 1.33, 1.41 |
| (a), `linear_upwind` | 1.06, 1.06 | 1.06, 1.11 |
| (b), `linear_upwind` | **1.03, 1.04** | **1.03, 1.10** |
| today, `upwind` | 1.86, 2.04 | 1.45, 1.46 |
| (a), `upwind` | the same as today | the same as today |
| (b), `upwind` | **1.02, 1.01** | **1.02, 1.08** |

`upwind` here has the slanted part of the diffusion. The false convection over the destruction, rms over the cells without a wall face, with the whole profile of a channel of fine bricks held, and with a profile whose first cells lie at y+ 6:

| Distance over the channel height | 0 to 0.075 | to 0.15 | to 0.3 | to 0.5 |
|---|---|---|---|---|
| fine bricks, free mesh: today | 14.2 | 11.3 | 21.6 | 10.2 |
| (a) | 7.7 | 5.1 | 2.7 | 5.2 |
| (b) | **5.0** | **3.5** | **1.8** | 8.5 |
| y+ 6, free mesh: today | 12.5 | 12.7 | 20.1 | 8.3 |
| (a) | **2.8** | **3.1** | **1.1** | 6.6 |
| (b) | 5.4 | 4.1 | 1.8 | **1.9** |

**Chosen: (b).** It is the better one where a wall function is used, it needs no guard, and it cures `upwind`, the default scheme, which (a) cannot. It is weaker than (a) in two places, and both are better than today: in the layer next to the wall on slanted cells, where `omega` goes like 1/y², and where two walls are equally near, because the distance has a kink there.

## Design

- **D1.** Key `turbulence.omega_face_value` = `"omega"` (default, as today) or `"omega_times_distance"`. It enters the hash and the written case only when set. Without it no operation is added.
- **D2.** The convection of `omega` is assembled for `z = omega d` with the flux divided by the distance of the face centre, in the scheme of `turbulence.convection`. Then each column of the matrix is multiplied by the distance of its cell, so that `omega` stays the unknown. What leaves one cell enters the next, as before; with `upwind` no value can fall below zero.
- **D3.** The distance at the face centre comes from the same search over the wall triangles as the one at the cell centres.
- **D4.** In the gradient of `z` a wall face takes the value of its cell, since `omega d` has no wall value in the log layer. Other boundary faces take their `omega` times their distance. On a boundary with a given `omega` the face value stays the given one. Periodic faces take the partner cell with its own distance.
- **D5.** Served: `k_omega_sst`, steady, constant density, `simple` and `simplec`. Refused at the key elsewhere, as untried: other models, `piso`, `pimple`, `coupled`, gas of variable density, `compressible`, VOF, sliding, moving and adapted meshes, and the periodic faces as internal ones. `k` is left alone: it is nearly constant in the log layer.
- **D6.** Independent of `turbulence.slanted_diffusion` (F-1746): that part is formed with `omega` itself and its own gradient and must go in exactly once.

## Checks

"All keys" means `solver.face_velocity = "face_centre"`, `solver.change_along_wall = "wall"`, `linear_upwind_gradient = "point_neighbours"`, seam `pair`, and this key. Channel rows are driven by a given force and count only when friction and force agree within 1 percent and the value has stopped moving. The reference is bricks at the same mean y+, between two brick meshes by a straight line in the logarithm of y+.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| W1 | the held log layer, solved with the code: `omega` over the exact value, 8 cells, free mesh and split bricks, `upwind`, `linear_upwind` and `tvd_van_leer` | 1.15 in both classes | the script, rounded up | 1.01 to 1.10 | not stated | code verification |
| W1c | the same without the key, free mesh | at least 1.3 | shows that W1 can fail | 1.65 | not stated | code verification (control) |
| W2 | turbulent channel, all keys, free mesh and split bricks, 8 and 16 cells, half-height Reynolds numbers 1000 and 5000, `linear_upwind` and `upwind` with `slanted_diffusion = "always"`: mean speed against bricks | 5 %; at 16 no more than 1 % further off than at 8 | half of the error without keys at 8 cells | too slow by 0 to 5 %: the shear (F-1761) gives too much `k` and is no longer hidden | not stated | solution verification |
| W3 | layers from y+ 1 and tetrahedra, half-height Reynolds number 1000: distance of the mean speed from bricks with the same layers, with the key against without | not larger by more than 0.5 % | "must not get worse" | 0.1 % | not stated | solution verification (no harm) |
| W4 | channel of bricks: mean speed with the key against without | 1e-6 | along the wall nothing changes from cell to cell, so the convection is zero both ways | 1e-9 | not stated | solution verification (no harm) |
| W5 | backward-facing step of ADR 1802: reattachment length against the measured 6.26, with the key against without | not further off by more than 0.2 step heights | the limit of ADR 1802 | 0.1 | not stated | validation (no harm) |
| W6 | a stream with a given `omega` at the inlet that decays between slip walls, one wall far below: error against the exact decay, with the key over without | 1.5 | "does not harm" | 1.0 | not stated | solution verification |
| W7 | kinked duct of ADR 1801 and 1803 with wall functions, tetrahedra: pressure loss against fine bricks, with the key against without | not further off by more than 1 % | "does not harm" | nearer | not stated | solution verification (no harm) |
| W8 | free mesh, 8 cells, each of the three schemes, with and without `slanted_diffusion`: no run ends early, `omega` above zero everywhere | none | | | not stated | code verification (robustness) |
| W9 | default against the written default: hash, text, fields; `baseline_hashes` unedited | same bits | D1 | same | not stated | unchanged default output |
| W10 | every refusal of D5 at the key | an error there | D5 | | not stated | code verification (behaviour) |
| W11 | `linear_upwind` with and without `slanted_diffusion`, key set | same bits | D6: the part must not count twice | same | not stated | code verification |

**Planted fault:** the distance of the upstream cell in place of that of the face. W1 must fail.

**Decision rule.** Done when every row holds. A miss of W1, W4, W8, W9 or W11 leaves the item todo; any other miss makes it partial. W2 is judged again together with F-1761, in the ADR of that item. Whether the key may ever be the default is the maintainer's decision.

**Not claimed:** heat transfer, transient flow, gas, moving meshes, `k_omega_wilcox`, a validation beyond W5.

## Amendment 1, 2027-01-01, before any result of the code: more sets of keys for W2, and the follow-up

The lead wants the smallest set of keys that gives a good answer. So the channel of W2 is also run with fewer keys: everything at its default and this key alone; with the wider fit of the gradient (`point_neighbours`) added; with `face_velocity` added; with `change_along_wall` added; with `slanted_diffusion = "always"` added. The limit of 5 percent stays with the full set, as registered. The other rows are only reported.

Expected: this key alone does not reach 5 percent, because without `face_velocity` the mass flux is taken beside the face centre (ADR 1803) and without `change_along_wall` the friction is 12 to 14 percent off (ADR 1808). With `upwind` and without `slanted_diffusion` about 7 percent too much `omega` stays.

**Follow-up, not part of this item:** gas of variable density and moving, sliding and adapted meshes, which users need later. On a moving mesh the distances of the face centres have to be computed again with those of the cells.

## Amendment 2, 2027-01-01, before any result of the code: W2 without symmetry planes as well

A symmetry plane gives its face the value of the cell, which is wrong on tetrahedra (ADR 1808, amendment 9; F-1762). All channel rows so far have two such planes. The same split bricks, 8 cells, with the three older keys of "All keys", periodic in z instead:

| Width in cells | symmetry planes | periodic in z |
|---|---|---|
| 4 | 19.325 (-1.6 %) | 21.674 (+10.3 %) |
| 8 | 18.531 (-5.7 %) | 21.744 (+10.7 %) |
| 16 | 18.798 (-4.3 %) | 21.779 (+10.9 %) |

In percent of the bricks, 19.647. Periodic, the width hardly matters, as it should be. With symmetry planes it does, and y+ varies from 45 to 83 along the walls. **So the planes hid an error of about 11 percent, and W2 with such planes can not show what this key does.** W2 is therefore judged on meshes that are periodic in x and z. Limits and expectations stay. The rows with symmetry planes are reported beside them.

## Amendment 3, 2027-01-01, before any result of the code: the conclusion of amendment 2 is wrong

Another agent (`aaa157c8fa58fb259`, F-1762) objected that the effect does not fade in a wider channel. They are right. All bricks are split the same way, so the mesh has a preferred direction, and with periodic sides the flow drifts across it. Width 8, periodic: mean speed along x 21.744 and **across -3.515**, near the walls -1.67. Without the three keys, width 4: 2.46 across. The walls see the sum of both speeds. The comparison is not a fair one, and it does not show that symmetry planes hid an error of 11 percent.

The free mesh has no such direction. Made anew, periodic in x and z, 8 cells, mean speed along x and across:

| | symmetry planes | periodic in z |
|---|---|---|
| three keys | 20.237, 0.02 | 20.682, -0.09 |
| none | 21.637 | 21.566, -0.08 |

The two meshes are not the same one. The difference is 2 percent and less, not 12.

**W2 is judged on** the free mesh periodic in x and z, and on bricks split in alternating directions, each the mirror image of its neighbours, also periodic in z. The mean speed across is printed with every row. A row with more than 1 percent of the mean speed across does not count. Split bricks that all lean the same way are not used for it any more. Limits stay.

## Amendment 4, 2027-01-01, before any result of the code: a row for the runaway at 24 cells

On the free mesh with 24 cells and a half-height Reynolds number of 1000, `omega` runs away in the 4th or 5th iteration with the three older keys, with `linear_upwind` and with `tvd_van_leer` (ADR 1808, amendment 10). Without keys it does not.

| Row | Check | Limit | Expected | Kind |
|---|---|---|---|---|
| W12 | that mesh and Reynolds number, this key alone, and with the three older keys (`linear_upwind`, and `upwind` with `slanted_diffusion`): the run does not end early, `omega` stays above zero | no run ends early in 3000 iterations | holds with `upwind`. With `linear_upwind` open: the rebuilt value of `omega d` can still fall below zero where the gradient is steep | robustness |

A miss leaves the item todo, as W8.

## Note on the form, 2027-01-01

The lines "Size (agent)" and "Brief", the column "Margin" and the wording of the column "Kind" were brought into the form of `docs/process/agent-rules.md` after the registration. No check, limit, source or expectation was changed. The margins were not stated when the rows were registered.

## Amendment 5, 2027-01-01: the key alone, on its own branch

The key goes to `main` without the older keys. `solver.face_velocity` (F-1747, ADR 1803) is parked: on a large case with layers it ran away. The coupled rows in the free mesh showed that this key with `linear_upwind_gradient = "point_neighbours"` is enough. So the code was put on the new branch `f1760-omega-times-distance`, from `main`, without the code of F-1746, F-1747 and F-1752. ADR 1802, 1803 and 1808 are named in this record and are not on `main` yet.

Where the older keys are off, the new branch and the old one (`f1760-convection-of-omega`, 3766a9d82) assemble the same equations. The rows measured with the old program and without the older keys therefore stand.

What this changes in the table:

- **W1** was worked out with the whole diffusion, which `upwind` has only with `turbulence.slanted_diffusion` (F-1746). Here `upwind` runs without it. The limit of 1.15 stays for all three schemes. If `upwind` misses it, that is the error of F-1746 and is reported as a miss.
- **W8** runs without `slanted_diffusion`. Its other half, and **W11**, need F-1746 in the same program. They move to whichever of the two lands second.
- **W2** and **W12**: sets with `solver.face_velocity` are no longer run, on the lead's order. What was measured with them is reported.
- **D5**: the refusals are the same as before; the code no longer borrows them from F-1747.

## Amendment 6, 2027-01-01: what "W2" means without the older keys, a row for a uniform stream, and a hint

Written after the rows with `upwind` on the free mesh, before those with `linear_upwind`, before any row of W2 on mirrored bricks, and before W3 and W7.

**W2** is judged with this key and `point_neighbours` alone, on the free mesh and on mirrored bricks, for both schemes of `turbulence.convection` that are left: `upwind`, which is the default, and `linear_upwind`. The registered set of `upwind` with `slanted_diffusion = "always"` goes with W11 to whichever of F-1746 and F-1760 lands second. **W3** uses mirrored bricks with 22 layers of prisms on each wall, the first cell centre at y+ 1, and **W7** the kinked duct at 8 and 16 cells against bricks at 32. Both run with `upwind` and with `linear_upwind`. Limits stay. This change came after results, and all rows that were run are reported.

**W6 by hand.** The test stopped because the run with `linear_upwind` and the key had not settled. Small cases with the program, free mesh of 2 x 1 x 0.5 with 8 cells to a unit, inlet with given turbulence, `simplec`, `point_neighbours`, `barth_jespersen`, 3000 iterations:

| Case | `turbulence.convection` | with the key | without |
|---|---|---|---|
| two plates, Reynolds number 20 000 with the gap | `linear_upwind` | settles, mean `omega` 3.26 | runs away in iteration 4 |
| | `upwind` | settles, 3.53 | settles, 5.17 |
| | `tvd_van_leer` | runs away in iteration 4 | runs away in iteration 3 |
| uniform stream along a wall that moves with it | `linear_upwind` | rms error 8.8e-3 | 5.5e-3 |
| | `upwind` | **rms error 0.142** | 6.3e-3 |
| | `tvd_van_leer` | runs away in iteration 7 | runs away in iteration 6 |

The error is that against the exact decay from the inlet, over the value at the inlet.

**What the 0.142 is.** The key assumes that `omega d` changes slowly. Where `omega` is still uniform beside a wall, as just behind an inlet, `omega d` falls to zero at the wall, and with `upwind` the face takes the product of a cell whose distance is not its own. `linear_upwind` carries the slope of the product and hardly has the error.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| W13 | uniform stream along a wall that moves with it, as above, `upwind` and `linear_upwind`, with and without the key | none: known before it was registered, so it is a report and no test | none | as measured: 0.142 and 8.8e-3 with, 6.3e-3 and 5.5e-3 without | not stated | code verification (report) |

**A hint, SV330**, severity `info`, from the case alone: the key is set and `turbulence.convection` is `upwind`. It names W13 and `linear_upwind`. It is added only if `linear_upwind` with the key holds in W2, W3, W7 and W12.

**Not cured by this key:** losses by separation at edges that a mesh without layers does not resolve.

## Amendment 7, 2027-01-01: second hosted run

Hosted run 53078821809 (ubuntu, the branch of amendment 5). **W1, W1c, W4, W8, W9, W10 hold**, and so do `baseline_hashes`, the page of the case schema and the unit tests of `rcfd-turb`. W1 holds with `upwind` too, although the diffusion lacks its slanted part there.

**W6**, error against the exact decay over the value at the inlet:

| scheme | with the key | without | ratio | verdict |
|---|---|---|---|---|
| `upwind` | 6.726e-3 | 6.606e-3 | 1.02 | holds |
| `tvd_van_leer` | 5.944e-3 | 5.828e-3 | 1.02 | holds |
| `linear_upwind` | runs away | runs away | - | no answer |

So the key is not what keeps `linear_upwind` from settling. My test gave this scheme the gradient of four neighbours, which is known to fail on tetrahedra (ADR 1670), while W1 and all the channels use the one of the point neighbours. W6 now uses that one for `linear_upwind`, and it fails if a run does not settle. The limit of 1.5 stays.

## Amendment 8, 2027-01-01: W2 is missed on mirrored bricks; control rows, before they are run

With the key and `point_neighbours`, half-height Reynolds number 1000. Both runs are settled, and the mean speed across is below 0.1 percent:

| Mesh, cells | `upwind` | `linear_upwind` |
|---|---|---|
| free, 8 | 18.975 (-3.4 %) | 19.086 (-2.9 %) |
| mirrored bricks, 8 | **22.205 (+13 %)** | **22.450 (+14 %)** |

The limit is 5 percent, so **W2 is missed on mirrored bricks**. An earlier run on that mesh with the key and the default gradient of the convection gave 16.963 (-14 %). The gradient that the speed is carried with moves the result by more than the miss. So the cause may lie in the speed and not in `omega`. These rows are to tell, on mirrored bricks periodic in x and z, 8 and 16 cells:

| Row | Case | Expected | How it is read |
|---|---|---|---|
| R1 | turbulent, Reynolds number 1000, without the key: `upwind` and `linear_upwind` with `point_neighbours`, and everything at its default | further off than with the key | if it is at least as far off without the key, the key does no harm here but does not cure this mesh either |
| R2 | laminar, viscosity 0.1, force 1.2, exact mean speed 1: `point_neighbours` and the default gradient, against the free mesh | off by 5 % or more at 8 cells, more than on the free mesh | if so, the speed is wrong without any turbulence model |

They have no limit and do not change the verdict on W2.

## Amendment 9, 2027-01-01: an error at the periodic faces in W2, registered before the repeats

Another agent (F-1773) found that on `main` the velocity gradient in cells at a periodic face is wrong where the line to the image of the partner cell misses the centre of the face (slope error 37 percent rms on mirrored bricks, 18 to 21 on the free meshes, in those cells alone). The meshes of W2 are periodic both ways since amendment 3, so W2 contains it, and W3 too.

These rows run again with `solver.periodic_gradient = "partner_cell"`, which is exact for the momentum of `simple` and `simplec`. The gradient in the turbulence equations has no such setting, so that part of the error stays. All at the half-height Reynolds number 1000, with `point_neighbours`:

| Mesh, cells | Sets |
|---|---|
| mirrored bricks, 8 and 16 | key with `upwind`, key with `linear_upwind`; at 8 also without the key |
| free, 8 and 16 | key with `upwind`, key with `linear_upwind` |

**W2 is judged on the registered rows.** The repeats are reported beside them and say how much of each number is this error. No limit changes.

## Addendum 1, 2027-01-01: results; W5 is still running

**Hosted.** Run 53081396690 (ubuntu): all tests of `omega_face_value_f1760.rs` hold, W1, W1c, W4, W6, W8, W9 and W10. Run 53087442308 (Windows): the same tests, `baseline_hashes` and the unit tests of `rcfd-turb` hold. Run 53082522043, the **planted fault** on a run-only branch, since deleted: W1 fails on both meshes with all three schemes (1.45 to 3.30 against 1.15), W6 fails as well, W4, W8, W9 and W10 do not notice.

**W2**, mean speed against bricks at the same y+, key and `point_neighbours`, periodic in x and z:

| Mesh, cells | Reynolds number | key, `upwind` | key, `linear_upwind` | no key, `upwind` | no key, `linear_upwind` |
|---|---|---|---|---|---|
| free, 8 | 1000 | -3.4 % | -2.8 % | +9.8 % | |
| free, 16 | 1000 | -1.1 % | -0.3 % | | |
| free, 24 | 1000 | -1.1 % | -0.2 %, 3000 iterations | | |
| free, 8 | 5000 | -1.8 % | -1.4 % | | |
| free, 16 | 5000 | +0.7 % | +1.7 % | | |
| **mirrored, 8** | 1000 | **+13.0 %** | **+14.3 %** | +20.3 % | +17.5 % |
| **mirrored, 16** | 1000 | **+11.6 %** | **+13.7 %** | +27.8 % | +15.2 % |
| **mirrored, 8** | 5000 | **+14 %** | **+15 %** | | |
| **mirrored, 16** | 5000 | **+13 %**, still rises | **+15 %**, still rises | | |

**W2 holds on the free mesh and is missed on mirrored bricks** (limit 5 percent). The mean speed across is below 1 percent in every row. The row with everything at its default (R1) gives 15.47 on mirrored bricks with 8 cells (-21 %) and does not settle.

**Why mirrored bricks miss.** R2 showed the error without any turbulence: the laminar channel is 6.7 and 8.6 percent too slow on mirrored bricks, and 5.7 and 6.3 on the free mesh. The expectation that only the mirrored one shows it was wrong. The cause is in [ADR 1825](1825-f1769-registration-a-laminar-channel-that-does-not-converge-on-tetrahedra.md): the mass flux takes the velocity beside the centre of the face. With that velocity moved to the centre, `upwind` and this key are 1.3 percent above bricks at 8 cells and 1.5 below at 16. That setting has faults of its own (F-1773) and is not on `main`.

**The repeats of amendment 9**, `periodic_gradient = "partner_cell"`, mean speed, in brackets the registered row:

| Mesh, cells | key, `upwind` | key, `linear_upwind` |
|---|---|---|
| mirrored, 8 | 22.209 (22.205) | 22.455 (22.450) |
| mirrored, 16 | 21.749 (21.746) | 22.155 (22.151) |
| free, 8 | 19.219 (18.975), -2.2 % | 19.329 (19.086), -1.6 % |
| free, 16 | 19.351 (19.234), -0.5 % | 19.501 (19.382), +0.3 % |

Without the key, mirrored, 8 cells: 23.626 (23.645). No verdict changes.

**W3**, layers from y+ 1, bricks with the same layers 20.885. **Holds.**

| | no key | key |
|---|---|---|
| `upwind` | 21.097 (+1.0 %) | 21.078 (+0.9 %) |
| `linear_upwind` | 20.909 (+0.1 %) | 20.866 (-0.1 %) |

**W7**, kinked duct, loss; bricks with 32 cells 0.692, which still moves from 16 cells to 32. **Holds with `upwind`**, 0.3 and 0.6 percent further off, limit 1. **No answer with `linear_upwind`**: it runs away within 6 iterations with and without the key.

| Cells | no key, `upwind` | key, `upwind` |
|---|---|---|
| 8 | 0.4857 | 0.4839 |
| 16 | 0.6147 | 0.6103 |

**W12 holds** for both schemes: 24 cells, 3000 iterations, no run ends early. **W13** is a report and stands in amendment 6. **W11** and the sets with `slanted_diffusion` go with whichever of F-1746 and F-1760 lands second.

**With a limiter.** `barth_jespersen` on the velocity takes away a part of the gain: with the key 18.751 (-3.6 %) at 16 cells and 18.540 (-3.8 %) at 24. That is F-1766.

**The hint SV330 is dropped.** Its condition was that `linear_upwind` with the key holds in W2, W3, W7 and W12. It misses W2 and has no answer in W7.

**State: partial**, because of W2 on mirrored bricks. W5 is added when its run has ended.

## Addendum 2, 2027-01-01: a second error at the periodic sides in W2 and W3

`linear_upwind_gradient = "point_neighbours"` leaves out the cells that a cell at a periodic side touches across an edge or a point (F-1777, ADR 1833; shown in amendment 5 of [ADR 1822](1822-f1766-registration-a-limiter-that-leaves-a-curved-profile-alone.md)). `periodic_gradient = "partner_cell"` does not cure it, so the repeats of amendment 9 contain it too.

- **With it:** every row of W2, W3, W12 and R1 on tetrahedra, except the R1 and R2 rows with the default gradient. **Without it:** the bricks that are the reference, which ran with the default gradient, and W13, W6 by hand and the cases with an inlet and outlet.
- **With the key against without it** compares runs with the same fault. That covers W3 and the gain of the key in W2.
- **Against bricks** does not: only one side has the fault. So the verdicts of W2, held on the free mesh and missed on mirrored bricks, may depend on it. On a channel of plain bricks with 8 cells it is +0.5 percent of the mean speed. On tetrahedra it was not measured. W2 has to run again after F-1777; until then both verdicts stand as measured.

## Addendum 3, 2027-01-01: W2 again with the repair of F-1777

The same case files, run by hand with this code and the repair of F-1777 (ADR 1833, on its own branch, its hosted tests still to come). Mean speed, in brackets against bricks at the same y+. Bricks as in addendum 1; where y+ is above their coarsest mesh, that mesh is taken, as there.

| Mesh, cells | Reynolds number | `turbulence.convection` | before | with the repair |
|---|---|---|---|---|
| free, 8 | 1000 | `upwind` | 18.975 (-3.41 %) | 18.955 (-3.51 %) |
| free, 8 | 1000 | `linear_upwind` | 19.086 (-2.84 %) | 19.039 (-3.08 %) |
| mirrored, 8 | 1000 | `upwind` | 22.205 (+13.02 %) | 22.186 (+12.92 %) |
| mirrored, 8 | 1000 | `linear_upwind` | 22.450 (+14.27 %) | 22.417 (+14.10 %) |
| free, 8 | 5000 | `upwind` | 23.495 (-1.80 %) | 23.458 (-1.96 %) |
| free, 8 | 5000 | `linear_upwind` | 23.594 (-1.39 %) | 23.520 (-1.70 %) |
| mirrored, 8 | 5000 | `upwind` | 27.249 (+13.89 %) | 27.233 (+13.82 %) |
| mirrored, 8 | 5000 | `linear_upwind` | 27.475 (+14.83 %) | 27.446 (+14.71 %) |
| free, 16 | 1000 | `upwind` | 19.234 (-1.07 %) | 19.225 (-1.12 %) |
| free, 16 | 1000 | `linear_upwind` | 19.382 (-0.31 %) | 19.361 (-0.41 %) |
| mirrored, 16 | 1000 | `upwind` | 21.746 (+11.61 %) | 21.743 (+11.59 %) |
| mirrored, 16 | 1000 | `linear_upwind` | 22.151 (+13.68 %) | 22.142 (+13.64 %) |
| free, 16 | 5000 | `upwind` | 24.099 (+0.75 %) | 24.098 (+0.74 %) |
| free, 16 | 5000 | `linear_upwind` | 24.328 (+1.70 %) | 24.309 (+1.63 %) |
| mirrored, 16 | 5000 | `upwind` | 27.036 (+13.01 %) | 27.039 (+13.02 %) |
| mirrored, 16 | 5000 | `linear_upwind` | 27.451 (+14.74 %) | 27.448 (+14.73 %) |

**Both verdicts stay:** W2 holds on the free mesh, 3.5 percent off at most, and is missed on mirrored bricks, by 11.6 to 14.7 percent. The error of F-1777 is 0.31 points at most, and 0.11 or less with 16 cells. On the free mesh with 8 cells it hid a little of the real error. The rows with 16 cells at the Reynolds number 5000 still move by 0.1 to 0.4 percent over the last quarter of the run, before and after. Two of the old rows were repeated with this code without the repair and gave the same numbers.

## Addendum 4, 2027-01-01: W5 is open on its mesh; the two coarser ones; how it goes on

Hosted run 53081879522 of F-1746, free meshes of tetrahedra, `point_neighbours`, `k_omega_sst`, `velocity_correction = "face_flux"`, 5000 iterations. Reattachment behind the step, measured 6.26, in step heights:

| Mesh | Cells | no key | key | distance with the key less the one without |
|---|---|---|---|---|
| 0.12 | 60048 | 6.907 | 5.703 | -0.09 |
| 0.08 | 154566 | 6.888 | 5.633 | 0.00 |
| 0.055, the registered one | about 415000 | 7.325, not settled (residual 5.3e-4), does not count | no answer, time limit of 6 hours | **open** |

**No verdict on W5.** The two coarser meshes are a report; there the limit of 0.2 would hold. The key moves the point from 0.6 too long to 0.6 too short, so it does no harm by this measure and it does not help either. The step has planes of symmetry at its sides, so the error of F-1777 is not in these numbers.

**How the registered mesh is run,** fixed before the run: both settings start from their own result on the 0.08 mesh (`--interpolate-case`) and go on from a checkpoint in up to three jobs of 5 hours each. A run counts when the velocity residual is below 1e-5, as in ADR 1802, or when the point has moved by less than 0.05 over the last 2000 iterations. The second way is new and is said with the result, if it is the one that counts. If neither is met after three jobs, W5 stays open and no further run follows. The start cannot decide the result of a run that has settled.

**Decision of the lead, 2027-01-01:** the run on the registered mesh is put off, since up to 30 job hours would hold up finished requests. W5 stays open, without a verdict. The plan above stays registered.

**Correction to addendum 4:** the jobs were stopped by the limit of 350 minutes in that workflow, not by GitHub's own limit of 6 hours. The run on the registered mesh was still changing: the friction on the floor came within 0.1 percent of its last value only at iteration 4943 of 5000, on the 0.08 mesh at 870.

## Amendment, 2027-01-02, before the run: W10 without the gas

F-1835 is to bring this key to the gas solver and lifts this refusal. So row W10 no longer asks for the refusal of `fluid.density`; the code goes on refusing it with the same words. The refusal for a gas stays until F-1835 and is not held by a test until then. All other refusals of W10 stay in the test, and the planted fault of this item uses W1 only.
