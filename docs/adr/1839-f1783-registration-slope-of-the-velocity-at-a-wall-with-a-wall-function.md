# ADR 1839: F-1783 registration: slope of the velocity in cells at a wall with a wall function

- Status: REGISTERED 2027-01-01 08:49 UTC, before any code of F-1783 and before any run of its checks
- Item: F-1783
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`, version 10

Size (agent): a measurement and a decision; further registrations expected 1; heavy runs on the shared machine 1; questions for the maintainer 0; bytes to read 300 kB

Brief: [docs/adr/briefs/f1783-wall-slope.md](briefs/f1783-wall-slope.md)

## Question

The momentum equation of `simple` and `simplec` fits the slope of the velocity in each cell to the cells around it and to the velocity on its boundary faces. Behind a wall function the wall's own velocity is the wrong one: the profile does not reach it in a straight line, and the slope comes out several times too steep. This was found in F-1773 (record on its branch) with `solver.face_velocity = "face_centre"` on. How much does it change a run **without** that key, and which use of the slope counts? F-1760 (ADR 1816, not on main yet) leaves mirrored bricks 12 to 15 percent too fast without an explanation.

The slope is used in three places:

- **V**, the value that `linear_upwind` carries to a face;
- **D**, the slanted part of the friction on inner faces, where the line between the centres does not stand square on the face;
- **W**, the slanted part on the wall face itself. It takes only the slope along the wall, times the viscosity of the wall function. F-1752 (on its branch) has a key that leaves it out.

## What replaces the wall's velocity

Two candidates. The held layer below decides between them before any run.

- **law**: `u_c - r (u_c - u_w)` along the wall, `r` the viscosity at the wall face over that of the cell, at most 1. Its line through the centre has the slope friction over viscosity. In the logarithmic layer with `nu + nu_t = kappa y u_tau` that is the slope of the profile at the centre. Where no wall function acts, `r` is 1 and nothing changes.
- **free**: the wall face is left out of the fit. Exact for a straight profile only.

**Which slope is the right one.** The value carried to a face is `u_c + g . (x_f - x_c)`, so `g` has to be the slope at the centre. The mean slope over the cell is another number: behind a wall function most of it lies in the thin layer that the mesh does not see, and the fit to the wall's velocity is close to it. That is why it is wrong for these uses. Both are printed.

## Measurement

Trial program: main with the branch of F-1760 joined in, and a switch for V, D and W each. Nothing of it is committed. Channel, k-omega SST, `simplec`, `linear_upwind`, given force, half-height Reynolds number 1000, periodic along the flow and across; mirrored split bricks and the free mesh of F-1760. Speeds against plain bricks at the same mean y+ (19.64 at 8 cells, 19.42 at 16). A run counts if its last quarter moves the mean speed by less than 1e-3 and no failure is reported; else it is printed as not settled. A value that is not a number is a miss.

Sets of keys: **none** (all defaults); **pn** (`linear_upwind_gradient = "point_neighbours"`); **pn + omega** (and `omega_face_value = "omega_times_distance"`, turbulence `upwind`); **pn + omega, lu** (turbulence `linear_upwind`).

Known before, without any change, from the runs of F-1751: mirrored 8: none -21 (friction 3 percent off, so not sound), pn +20, pn + omega +13.0, lu +14.3. Mirrored 16: pn +28, pn + omega +12.0, lu +14.1. Free 8: none +14.5, pn + omega -3.4, lu -2.8. Free 16: pn + omega **-1.0**, lu **-0.2** percent.

| Row | Check | Limit | Prediction | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|---|
| S1 | held logarithmic layer, no flow: slope in cells with a wall face over the exact one at the centre, both candidates, both fits (face and point neighbours) | the chosen one within 15 percent rms, and better than today | today 3 to 6 times; law within 10 percent; free 20 to 50 percent off | friction error wanted below 15 | 1.5 | code verification |
| S2 | the same layer: error of the friction on the slanted inner faces of these cells, over the friction at the wall | smaller than today | today above 0.5, law below 0.2 | must not add a fault | 2.5 | code verification |
| S3 | mirrored 8, pn + omega: V alone, D alone, W alone, all | tells which counts | V -1, **D -15**, W -2 points | none, a diagnosis | | solution verification |
| S4 | mirrored, 8 and 16, pn + omega and lu, all three | within 5 percent of bricks | -3 at 8, -2 at 16: holds | the 5 percent of ADR 1816 | 1.7 | solution verification |
| S5 | **free mesh, 16 cells, pn + omega and lu, all three: distance from bricks** | **not above that without the change by more than 0.2 points** | **missed: about -4.** With `face_centre` the same change took 5.7 points off on the free mesh at 8 cells | the lead: must not get worse | none, a miss is expected | solution verification |
| S6 | free 8, same sets | the same | missed: about -9 | as S5 | none, a miss is expected | solution verification |
| S7 | both meshes at 8, sets none and pn | reported | towards bricks for pn, no guess for none | none, a diagnosis | | solution verification |
| S8 | one layer of prisms at y+ 60 on both walls, tetrahedra between, 8 and 16: known today +10.5 and +17 percent with pn | not further from bricks than without | small, less than 2 points: the prisms stand square on the wall | as S5 | not known | solution verification |
| S9 | layers from y+ 1, no wall function | the same to 1e-6 of the mean speed | `r` is 1 | same problem by two routes | 1000 | code verification |
| S10 | plain bricks at y+ 60, 8 cells | the same bits of velocity and pressure | holds, if the products that should be zero are zero in rounding too | exact by construction | | unchanged default output |

**Decision rule.** A key is proposed only if S4, **S5**, S6, S8, S9 and S10 hold for the same choice of V, D and W. S5 is the row that parked F-1773: it is not weighed against a gain on mirrored bricks. If S5 fails for all three together but a part alone holds every row, that part may be proposed, after an amendment with a fresh check on another mesh. Otherwise the item ends as a diagnosis. After these rows the work stops and the table goes to the lead.

**Not claimed:** other solvers, other turbulence models, a validation against experiments.

## Addendum 1, 2027-01-01 08:54 UTC: the held layer (S1, S2), before any run with a flow

Logarithmic profile held on the cells, `nu_t = kappa y u_tau`, 8 and 16 cells (y+ 61 and 31 in cells with a wall face). Slope over the exact one at the centre, and its rms error; then what the scheme makes of it in those cells, over the friction at the wall: D on the inner faces (rms of the sum of each cell), W on the wall face (mean); V is the error of the carried value in `u_tau`, rms.

| Fit over | Wall value | slope, mirrored | error | slope, free | error | D mirrored, free | W mirrored, free | V mirrored, free |
|---|---|---|---|---|---|---|---|---|
| faces | today | 3.8, 3.4 | 2.8, 2.4 | 4.2, 3.7 | 3.4, 2.9 | 0.19, **2.53** | **+0.29**, +0.11 | 5.8, 3.9 |
| faces | **law** | 0.86, 0.87 | **0.14, 0.14** | 0.88, 0.87 | **0.14, 0.15** | 0.04, 0.08 | +0.02, +0.01 | 0.25, 0.15 |
| faces | free | 0.69, 0.69 | 0.31 | 0.69, 0.68 | cells with two wall faces cannot be fitted | 0.04, - | 0, - | 0.14, - |
| points | today | 0.56, 0.55 | 0.44, 0.45 | 1.02, 0.87 | 0.27, 0.25 | | | 0.25, 0.70 |
| points | law | 0.42, 0.43 | **0.58, 0.57** | 0.50, 0.49 | **0.51, 0.51** | | | 0.36, 0.30 |
| points | free | 0.40, 0.41 | 0.60 | 0.43, 0.44 | 0.57 | | | 0.38, 0.36 |

- **S1: law is chosen.** It holds for the fit over the faces (0.14 and 0.15, limit 0.15: no margin on the free mesh at 16). **It is missed for the fit over the point neighbours.** That fit reaches over many layers of cells and reads the slope too flat; today the wall's own velocity makes up for it by accident. So with `point_neighbours` V should get no better, by the profile even worse.
- **S2 holds.** D on the free mesh is 2.5 times the friction at the wall today and 0.08 with law.
- D and W always use the fit over the faces, whatever `linear_upwind_gradient` says.
- The slope **along** the wall, which should be nothing, is 1.5 to 2.4 times the slope of the profile today. That is where W comes from, and on mirrored bricks W is a false 29 percent of the friction.

**Predictions changed for S3, before the runs:** W counts most on mirrored bricks, D less than written above, V hardly with `point_neighbours`. On the free mesh D counts most. S4, S5 and S6 stay as predicted.

## Amendment 1, 2027-01-01 09:13 UTC: W alone at 16 cells too, after the rows at 8 cells and before any at 16

S3 on mirrored bricks: +13.1 percent today, V alone +13.1, D alone +13.2, **W alone -2.1**, all -1.9. So W is the whole of it, as the held layer said. W alone is then a candidate of its own under the decision rule, and is run on both meshes at 16 cells with `pn + omega` and `lu`, with the limits of S4 and S5. Prediction: free 16 is **missed**, about -3; free 8 is already missed (-6.9 with W alone against -3.4 today).

## Amendment 2, 2027-01-01 09:16 UTC: ordinary settings at 16 cells, after S7 and before any run at 16

S7 gives on the free mesh with 8 cells, all three uses changed: none +14.5 to +3.7 percent, pn +9.8 to +5.0. Without `omega_face_value` the change brings the free mesh **towards** bricks, with it away from them. Ordinary runs do not set that key, so S7 is run at 16 cells as well, W alone and all three, both meshes; reported, no limit. Prediction for free 16: pn about +10 today and +6 after, none worse settled than at 8. This does not soften S5: it stays the row that decides.

## Addendum 2, 2027-01-01 10:38 UTC: all rows; no key, the item ends as a diagnosis

Mean speed against plain bricks in percent, each run with the trial program, switched off or on. Cross flow in percent of the mean speed in brackets.

| Mesh, cells | Keys | today | V | D | W | all three |
|---|---|---|---|---|---|---|
| mirrored 8 | pn + omega | +13.1 (1.3) | +13.1 (0.9) | +13.2 (1.3) | **-2.1** (1.5) | -1.9 (1.1) |
| mirrored 8 | pn + omega, lu | +14.3 | | | | -0.7 |
| mirrored 16 | pn + omega | +11.9 \* | | | **-0.8** | -0.7 |
| mirrored 16 | pn + omega, lu | +14.0 \* | | | **+0.9** | +1.1 |
| free 8 | pn + omega | -3.4 (0.6) | -4.9 (0.4) | -3.7 (0.6) | -6.9 (0.6) | -8.6 (0.4) |
| free 8 | pn + omega, lu | -2.8 | | | | -8.4 |
| **free 16** | pn + omega | **-1.0** | | | **-4.7** | **-6.3** |
| **free 16** | pn + omega, lu | **-0.2** | | | **-4.0** | **-5.8** |
| mirrored 8 | pn | +20.4 | | | +5.8 | +6.9 |
| mirrored 16 | pn | +28.0 \* | | | +14.8 \* | +15.2 \* |
| free 8 | pn | +9.8 | | | +6.9 | +5.0 |
| free 16 | pn | +25.7 \* | | | +22.2 \* | +20.4 \* |
| one layer of prisms 8, 16 | pn | +10.5, +16.5 | | | | +11.2, +17.3 |

\* not settled at the end (last quarter 1e-3 to 6e-3). The mirrored 16 rows of today settle at +12.0 and +14.1 after 10000 iterations.

**With all defaults (none) no run on tetrahedra is sound**, changed or not: cross flow 7 to 18 percent and mean speeds between -52 and +32 percent. Nothing is read from them, and S7 says nothing for that set.

| Row | Result | |
|---|---|---|
| S1 | law 0.14 to 0.15 for the fit over the faces; 0.51 to 0.58 over the points | missed for `point_neighbours` |
| S2 | free 2.5 to 0.08, mirrored 0.19 to 0.04 | holds |
| S3 | **W alone counts on mirrored bricks.** The registered guess (D) was wrong, the one after the held layer right | |
| S4 | at most 1.9 percent off with all three, 2.1 with W alone | holds |
| **S5** | **free 16: 1.0 to 6.3 and 0.2 to 5.8 percent; W alone 4.7 and 4.0** | **missed** |
| S6 | 3.4 to 8.6, 2.8 to 8.4 | missed |
| S8 | 0.7 and 0.8 points further off | missed |
| S9 | the same number to the last digit | holds |
| S10 | differences 1e-13 (D, W) and 1e-7 (V), not the same bits. The bricks had y+ 125, not 60 | missed |

**What this says**

- **The 12 to 15 percent of F-1760 on mirrored bricks are explained: it is W**, the slope along the wall on the wall face. The true one is zero in a channel. The fit gives one because the wall's own velocity pulls it, and times the viscosity of the wall function it is a false 29 percent of the friction. All bricks there lean so that it has one sign.
- **This is the error of F-1752 (ADR 1808), not a new one.** Its key `change_along_wall = "wall"` takes the same term away in another manner. No second key is needed for it.
- **On the free mesh the same repair takes the result away from bricks**, by 3.5 to 3.8 points for W alone and 5 to 6 for all three, at 8 and at 16 cells. So the good numbers of F-1760 on free meshes are in part two errors that cancel: this one makes the flow too fast, and another one, not known, makes it too slow by about 6 percent. It falls slowly with the mesh (8.6, then 6.3). The production gradient was ruled out for a like gap in F-1773 (ADR 1829, T15). The wrong slope itself is an error without doubt; the held layer needs no flow to show it.
- D is large on the held free mesh and hardly moves the flow. V lowers the cross flow by a third and the speed on the free mesh by 1.5 points.

**Decision by the registered rule:** S5 fails for all three together and for W alone. V and D alone do not hold S4 on mirrored bricks. So no key is proposed. Vorticity and Q of the post-processing use the same fit (read from the code, not measured); they are noted here and not changed.

**What a next item would ask:** what makes the free mesh 6 percent too slow once the wall slope is right. Until that is found, neither this repair nor F-1752 should be recommended for free meshes.

Where this record names the branch of F-1773: that branch is not on GitHub. Its record is ADR 1829.

## For the lead: roadmap entries

> **F-1783 (new item), done as a diagnosis, no code.** In cells at a wall with a wall function the momentum equation fits the slope of the velocity to the wall's own velocity, 3.4 to 4.2 times too steep. On mirrored split bricks that explains the +12 to +14 percent of F-1760: with the right slope -0.7 to -2. On free meshes the repair makes the mean speed worse (16 cells: 1.0 to 6.3 percent off), so no key (ADR 1839).
>
> **Open, for a new item:** the second error on free meshes, about 6 percent too slow, which today's wrong slope hides.

## Addendum 3, 2027-01-01 10:45 UTC: the item is partial, and how it stands to F-1752

The lead's decision: F-1783 is **partial**, not done. The cause is found for mirrored split bricks; there is no cure, because S5 is missed on the free mesh. Nothing was added to the code.

**F-1752 (ADR 1808) removes the same term.** Its key `solver.change_along_wall = "wall"` leaves the slope along the wall out of the friction on the wall face, which is W here; its code is only on its branch. It stays parked, and these rows are a further reason:

- W alone moves the free mesh away from bricks: 3.4 to 6.9 percent off at 8 cells, 1.0 to 4.7 at 16. W is measured here with the other wall value, not with the key of F-1752 itself; both take the slope along the wall away, and no run of that key was made here.
- It was parked together with F-1747. Its own rows P5, S1 and S3 are missed, and its planted fault has not run.
- Its turbulent rows used the key of F-1747 as well, which is not on main, so they need a new registration.

It can come back when the other error on free meshes is found (F-1791, ADR 1847).

**The entry for the roadmap, in place of the one above:**

> **F-1783 (new item), partial, no code.** In cells at a wall with a wall function the momentum equation fits the slope of the velocity to the wall's own velocity, 3.4 to 4.2 times too steep. On mirrored split bricks this explains the +12 to +14 percent left by F-1760: with the right slope the mean speed is off by -2.1 to +1.1 percent (ADR 1839).
>
> **Gap:** no cure. With the right slope free meshes get worse (16 cells: 1.0 to 6.3 percent off), because another error there, of about 6 percent, no longer cancels. That one is F-1791. F-1752 removes the same term and stays parked for the same reason.
