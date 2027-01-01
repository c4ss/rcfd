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
