# ADR 1825: F-1769 registration: a laminar channel that does not converge on tetrahedra

- Status: registered 2027-01-01, after the rows under "Known before" and before all others
- Item: F-1769
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`

Size (agent): small, one pull request (diagnosis alone, no repair)

Brief: [docs/adr/briefs/f1769-laminar-channel.md](briefs/f1769-laminar-channel.md)

## Known before

Channel of height 1, periodic along the flow and across, `nu` 0.1, body force 1.2, exact mean speed 1, `simplec`, constant density, no limiter, `convection = "linear_upwind"`, `non_orthogonal_correctors` 0. "Free" is a free mesh of tetrahedra, "mirrored" are bricks split into six tetrahedra, each brick the mirror image of its neighbours. Mean speed:

| Mesh, cells across | `point_neighbours` | default gradient (`face_neighbours`) |
|---|---|---|
| free, 8 | 0.943 | 0.944 |
| free, 16 | 0.937 | 0.938 |
| mirrored, 8 | 0.933 | 0.933 |
| mirrored, 16 | 0.914 | 0.914 |

All settled at 1e-8. The record of F-1747 (ADR 1803, on its own branch and not on `main`) had this flow on split bricks and on a free mesh, 5 to 6 percent, with the same lack of convergence. It named a cause: the mass flux takes the velocity where the line between two cell centres meets the face, not at the centre of the face. The key `solver.face_velocity = "face_centre"` of that item moves it there. That item is parked because the key ran away on a large case.

**Hypothesis H:** the cause of ADR 1803 is also the cause here. The exact flow then has a divergence on the mesh, the pressure answers it with cross flow, and the friction of the cross flow costs speed. **This needs no convection of momentum, so Stokes flow must show it too.** So "Stokes shows it" does not by itself put the fault into the diffusion or the pressure gradient. Only the key tells these apart.

## Rows

By hand, with the program of the older branch (3766a9d82, which has all keys). Base: as above with `point_neighbours`. Each row changes one thing. All on both meshes at 8 and 16 cells unless it says otherwise. Every row also gives the sum of the wall forces over the driving force, the largest cross velocity, and its rms.

| Row | Change | Expected under H |
|---|---|---|
| L1 | none, mirrored, 32 cells | between 0.89 and 0.915: levels off |
| L2 | `linear_upwind_limiter = "barth_jespersen"` | lower, by less than 2 % |
| L3 | `convection = "central"`, `non_orthogonal_correctors` 0: diffusion without the part for slanted faces | much lower, 12 % and more |
| L4 | `central`, `non_orthogonal_correctors` 1: with that part | within 2 % of the base |
| L5 | Stokes: `nu` and force 1000 times larger, same exact speed | within 1 % of the base |
| L6 | `face_velocity = "face_centre"` | error below 3 % at 8 and below 2 % at 16 |
| L7 | Stokes and `face_centre` | as L6 |
| L8 | base on plain bricks | +3.1 and +0.8 %, as in ADR 1803 |
| L9 | turbulent, half-height Reynolds number 1000, mirrored, key of F-1760, with `face_velocity`, `upwind` and `linear_upwind` | nearer to bricks than +13 and +14 % |

## How it is judged

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| H | error of L6 and of L7 at 16 cells on both meshes | below 2 % | the rule of ADR 1803 | 0.5 to 1.5 % | not stated | solution verification |
| H2 | error of L5 at 16 cells over that of the base | 0.8 to 1.2 | the same fault must be there without convection | 1.0 | not stated | solution verification |

If both hold, H is shown for these meshes, and a repair belongs to the item of `face_velocity`. If L5 shows the error and L7 does not cure it, the cause is in the diffusion or the pressure gradient. If L5 does not show it, the cause is in the convection of momentum. L9 is a report and decides nothing here.

No repair is part of this item.

## Addendum 1, 2027-01-01: results

Error of the mean speed against the exact value, percent. In brackets the rms of the cross flow, percent of the mean speed. All runs settled at 1e-8 unless it says otherwise.

| Row | mirrored, 8 | mirrored, 16 | free, 8 | free, 16 |
|---|---|---|---|---|
| base | -6.71 (2.3) | -8.60 (1.2) | -5.68 (1.4) | -6.27 (0.8) |
| default gradient, known before | -6.7 | -8.6 | -5.6 | -6.2 |
| L2, `barth_jespersen` | -6.77 (2.2) | -8.63 (1.1) | -5.78 (1.4) | -6.34 (0.8) |
| L3, `central` without the part for slanted faces | -9.37 (2.3) | -10.39 (1.2) | -12.38 (1.9) | -12.99 (1.0) |
| L4, `central` with it | -7.05 (2.4) | -9.08 (1.3) | diverges | diverges |
| L5, Stokes | -6.44 (2.3) | -8.51 (1.2) | -5.30 (1.4) | -6.10 (0.8) |
| **L6, `face_centre`** | **+0.24 (0.7)** | **-0.60 (0.3)** | **-1.21 (0.6)** | **-0.87 (0.2)** |
| **L7, Stokes and `face_centre`** | **+0.40 (0.7)** | **-0.57 (0.3)** | **-1.00 (0.7)** | **-0.84 (0.2)** |

- **L1**, base, mirrored, 32 cells: **-9.25 (0.6)**. It levels off and does not go away.
- **L8**, plain bricks: +3.05 and +0.68 (0.1).
- **H holds:** at 16 cells L6 and L7 are at 0.57 to 0.87 percent, limit 2.
- **H2 holds:** Stokes over base at 16 cells is 0.99 (mirrored) and 0.97 (free), limit 0.8 to 1.2.

**The cause is the one of ADR 1803, and it is shown for both meshes:** the velocity in the mass flux is taken beside the centre of the face. It is not the convection of momentum, since Stokes flow has the same error. It is not the diffusion or the pressure gradient, since moving that velocity alone removes the error, in Stokes flow too. Limiter and gradient change nothing to speak of. The missing part of the diffusion on slanted faces is a second and separate error: about 2 percent on mirrored bricks and 7 on the free mesh, and only `upwind`, `central` and `blended` have it.

**Expectations missed.** L3 on mirrored bricks, 12 percent and more expected, 9.4 and 10.4 found. L4 on the free mesh diverges; why was not looked at.

**Forces.** The reported wall force over the driving force is 1.00 on bricks. On mirrored bricks it is 1.11, 1.10 and 1.10 at 8, 16 and 32 cells, with `face_centre` 1.05 and 1.03; on the free mesh 1.00 and 1.02, with `face_centre` 0.98 and 0.99. These runs used the default way of reading the wall force. The turbulent rows below use `wall_loads = { stress = "wall_velocity", cell_offset = "corrected" }` and balance within 0.1 percent when settled. I take the gap for the error of reading that F-1751 describes; no laminar row was run with that setting, so this is not shown here.

**L9**, turbulent, half-height Reynolds number 1000, mirrored, key of F-1760, against bricks at the same y+. In brackets the cross flow:

| Cells | `turbulence.convection` | without `face_centre` | with it |
|---|---|---|---|
| 8 | `upwind` | +13 % (1.3) | +1.3 % (**9.6**) |
| 8 | `linear_upwind` | +14 % (1.4) | **stops at iteration 46** |
| 16 | `upwind` | not run yet | -1.5 % (6.6) |
| 16 | `linear_upwind` | not run yet | +2.3 % (6.5) |

The mean speed comes near to that of bricks. But the cross flow grows to 5 to 10 percent, where the laminar rows with the key have less of it than without. So the key adds a fault of its own in turbulent flow, and part of the good agreement may be chance. The run that stops takes one second and is a small case for the runaway that F-1747 is parked for.

**What follows.** No repair here. A repair belongs to `solver.face_velocity`, and has to begin with the cross flow and the runaway of L9.

## Addendum 2, 2027-01-01: an error at the periodic faces in these rows, registered before the repeats

Another agent (F-1773) found that the velocity gradient in cells at a periodic face is wrong where the line to the image of the partner cell misses the centre of the face: a slope error of 37 percent rms on mirrored bricks and 18 to 21 percent on the free meshes, in those cells alone. All channels of this record are periodic both ways and contain it. `solver.periodic_gradient = "partner_cell"` is the exact form for the momentum of `simple` and `simplec`.

The rows that decide, base, L5, L6 and L7 at 16 cells on both meshes, run again with that setting as the only change. H and H2 are read on them with the same limits. Expected: both still hold, since the error of ADR 1803 was first computed from the mesh alone and was also found with inlet and outlet. Nothing above is changed.

## Addendum 3, 2027-01-01: the repeats with the exact periodic gradient

`solver.periodic_gradient = "partner_cell"`, otherwise as addendum 1, 16 cells. Error of the mean speed, percent, in brackets the value of addendum 1:

| Row | mirrored | free |
|---|---|---|
| base | -8.59 (-8.60) | -5.93 (-6.27) |
| Stokes | -8.50 (-8.51) | -5.77 (-6.10) |
| `face_centre` | -0.59 (-0.60) | -0.49 (-0.87) |
| Stokes and `face_centre` | -0.56 (-0.57) | -0.47 (-0.84) |

**H and H2 hold as before:** 0.47 to 0.59 percent against the limit of 2; Stokes over base 0.99 and 0.97. The error at the periodic faces is 0.01 points on mirrored bricks and 0.3 to 0.4 on the free mesh. It is not the cause of what this record is about.

**The reported friction does not follow this setting.** With `partner_cell` the wall term of the momentum equation takes the exact gradient. The correction of the report (`crates/rcfd-fv/src/wall_offset.rs`) always fits with the value at the periodic face. In the settled turbulent channel on the free mesh the reported friction is then 2.6 percent above the force at 8 cells and 1.35 at 16, where both agreed within 0.1 before (ADR 1816). Found by reading the code and by these numbers; no test of it was made. It belongs to F-1774.

## Addendum 4, 2027-01-01: a second error at the periodic sides in these rows

`linear_upwind_gradient = "point_neighbours"` leaves out the cells that a cell at a periodic side touches across an edge or a point (F-1777, ADR 1833). The base, L1, L2, L6, L8 and L9 use it. In L5 and L7, Stokes flow, the convection of momentum has no weight, and so neither has this error. The rows with the default gradient and L3 and L4 (`central`) do not contain it.

The conclusion does not depend on it: Stokes flow shows the error (L5) and loses it with `face_centre` (L7), and the base differs from the default gradient by 0.1 points at most. L9 may contain more of it, since its profile is steeper at the wall; L9 decides nothing here.
