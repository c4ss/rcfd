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
