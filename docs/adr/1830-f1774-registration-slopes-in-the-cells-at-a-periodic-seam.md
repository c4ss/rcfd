# ADR 1830: F-1774 registration: slopes in the cells at a periodic seam

- Status: registered 2027-01-01, before any measurement and any code of this item
- Item: F-1774
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`

Size (agent): a measurement, then a repair of one report or one setting; 0; 0; 0; 39198

Brief: [docs/adr/briefs/f1774-slopes-at-a-periodic-seam.md](briefs/f1774-slopes-at-a-periodic-seam.md)

## The fault

In a cell at a periodic face the least-squares slope uses the value interpolated between the cell and its partner, as if it stood at the centre of the face. It stands where the line to the partner's image crosses the face. Where that is not the centre, the slope is wrong even for a linear field. F-1773 measured slope errors of 37 % rms on mirrored bricks and 18 to 21 % on free meshes, in those cells only.

| Who | Today |
|---|---|
| momentum of `simple` and `simplec` | `solver.periodic_gradient = "partner_cell"` (ADR 0077) uses the partner cell and is exact for linear fields; off by default |
| turbulence, energy and scalars, `piso`, `pimple`, coupled, variable density | the wrong slope, no setting |
| friction report with `wall_loads.cell_offset = "corrected"` | the wrong slope also with `partner_cell`: 2.6 % and 1.35 % above the driving force on a free mesh of 8 and 16 cells |

What is not known is whether this changes results that matter.

## To be measured before anything is chosen

**The flow:** a row of bodies, endless across the flow, one or more of them between the periodic sides. Free triangles, one layer, made once for one pitch; a longer row is that mesh repeated. So every comparison is on the same cells, and **only the place of the seam differs.**

- **Reference:** three pitches, the body in the middle. Its seam lies a whole pitch away.
- **Seam between the bodies:** one pitch, plain sides halfway.
- **Seam through the bodies:** one pitch, the same cells cut along the line of the bodies.

| Row | Body | Flow |
|---|---|---|
| S1 | circle of diameter 1, pitch 1.5 | laminar, Reynolds number 40, heated body |
| S2 | ellipse, chord 1, thickness 0.2, turned by 30 degrees, pitch 0.6 | laminar, Reynolds number 100, heated body |
| S3 | the ellipse of S2 | k-omega SST with wall functions, Reynolds number 1e5, heated body |
| S4 | rows S1 to S3 with `partner_cell` | tells how much of the difference the existing key removes |

Each with about 8 and about 16 cells per pitch, `simplec`, `linear_upwind`, run until forces stand still to 1e-5 or better.

**Measured:** force on a body along and across the flow, pressure loss, heat flow of a body, each against the reference. A force across the flow near zero (the circle) is taken over the force along it.

## What follows from it

Set by the lead: the largest difference of a force, the pressure loss or the heat flow on the 16-cell meshes decides.

- **Below 1 %:** the friction report follows `partner_cell`, and the docs say how large the effect is. Nothing else.
- **1 % or more:** one setting for all solvers and equations, off by default, the existing key if that is possible. Its checks are registered in an amendment before its code.

The 8-cell meshes are given beside it. A case where the reference itself does not settle is reported and replaced by one that does, not left out.

**Expected:** below 1 % for the forces at 16 cells, since few cells are touched and the slope enters the momentum as a correction; more where the seam runs through the boundary layer of a body.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| T1 | the friction report with `partner_cell`, `cell_offset = "corrected"`, a periodic channel on a free mesh, against the driving force | 1e-3 | the residual of the settled run is far below; the momentum balance is exact | not stated | code verification |
| T2 | the friction report without `partner_cell` | the same bits | the default does not change | exact | unchanged default output |

T1 and T2 hold in both outcomes.

## Amendment 1, 2027-01-01, before the rows count: three changes of the cases

Found in trial runs on the 8-cell meshes.

- **`simplec` does not settle** on the three-pitch meshes of triangles with `linear_upwind`, at Reynolds numbers 10 to 40. `simple` with the factors 0.7 and 0.3 and one non-orthogonal corrector does. All rows take that.
- **S3 has no heat.** The k-omega SST model together with the energy equation is refused by the program. S3 gives forces and pressure loss only.
- **Two fits of the slope for the convection.** With `point_neighbours` a second fault at periodic sides was found (F-1777, ADR 1833). Trial runs of S1 with that fit and without its repair gave up to 1.3 % on the 8-cell mesh; they mix both faults and do not count. Every row runs with `face_neighbours`, the default, which decides, and with `point_neighbours` on a program that has the repair of F-1777.

The limit of 1 % and the rule stay.

## Amendment 2, 2027-01-01, after S1 to S3 on the 8-cell meshes: S3 replaced

S3 as registered did not settle on any mesh, the reference included: the forces still moved by 10 % and more after 3000 iterations. As the registration asks, a case that settles takes its place: the same flow with `linear_upwind_limiter = "barth_jespersen"` and the factors 0.5 and 0.5. In a trial with one pitch its forces stood still to 4e-10.

S1 and S2 on the 8-cell meshes were already known when this was written (largest difference 0.25 %). They are not changed.

## Amendment 3, 2027-01-01: when the three-pitch reference is no reference

Known when this was written: S1 and S2 on 8 cells, and of S3 (as replaced) the reference and the seam between the bodies. That one is off by 3 % in the force along the flow, 10 % across it and 6 % in the pressure loss.

**The three bodies of the reference do not agree with each other.** Force along the flow on the three: 0.02412, 0.02241, 0.02218. In S1 they agree to 0.07 %, in S2 to 0.1 % along and 1.3 % across the flow. In S3 the flow separates, and with three pitches the passages can differ, while one pitch forces them to be equal. So the difference of S3 is another flow, not the place of the seam. `partner_cell` changes it by 0.04 % at most.

Therefore:

- A reference counts only if the force along the flow on its three bodies agrees to 0.5 %.
- Where it does not count, the two runs with one pitch are compared with each other: seam between the bodies against seam through them. Same cells, same flow, only the seam lies elsewhere. This is also given for the other rows.
- **S5 is added**, for a turbulent case with a reference that counts: the ellipse turned by 10 degrees instead of 30, everything else as in S3.

The limit of 1 % and the rule stay, and S3 is reported, not dropped.

## Result, 2027-01-01: small, parked

Largest difference of the forces, the pressure loss and the heat flow against the row of three pitches, in percent. "Key" is the largest change that `partner_cell` makes in the same run.

| Row, cells | Fit | Side between | Side through | Key | Does the case count? |
|---|---|---|---|---|---|
| S1, 8 | `face_neighbours` | 0.02 | 0.02 | 0.01 | yes |
| S1, 8 | `point_neighbours` | 0.02 | 0.03 | 0.00 | yes |
| S1, 16 | both | | | 0.02 | no: forces still move by 1 % |
| S2, 8 | `face_neighbours` | 0.25 | 0.06 | 0.03 | yes |
| S2, 8 | `point_neighbours` | 0.29 | 0.07 | 0.01 | yes |
| S2, 16 | `face_neighbours` | 0.03 | 0.01 | 0.01 | yes |
| S2, 16 | `point_neighbours` | 0.04 | 0.02 | 0.00 | yes |
| S3, 8 | both | | | 0.3 | no: separated, the three bodies of the reference differ by 8 % |
| S5, 8 | `face_neighbours` | 0.02 | **34** | 0.8 | yes |
| S5, 16 | `face_neighbours` | 0.28 | **46** | 2.5 | yes |
| S5, 16 | `point_neighbours` | 0.13 | not run | | yes |

- **Laminar:** the place of the side changes results by less than 0.3 % on 8 cells and less than 0.05 % on 16.
- **Turbulent, side between the bodies:** below 0.3 %.
- **Turbulent, side through the bodies:** large, but not through this fault. `partner_cell`, which makes the slope exact there, leaves the difference as it is. The cause is the value that convection takes on a periodic face; that is F-1784, ADR 1840. The key itself moves the lift by up to 2.5 % there, on top of an error of 46 %.

**The registered rule was not followed.** By it a setting for all solvers was due, since the row S5 on 16 cells is 46 % off and the limit is 1 %. The rule assumed that such a difference would come from the slope. It does not: `partner_cell` makes the slope exact and the difference stays, so the setting would not cure it. The lead has therefore parked the item. The cure is F-1784. The state stays `todo`.

**Open line:** the friction report does not follow `periodic_gradient = "partner_cell"` (T1 and T2 were not done). With that key and `wall_loads.cell_offset = "corrected"`, a user who checks a periodic channel sees a wall friction 1.35 to 2.6 % higher than the force that drives the flow, although the flow itself is in balance.
