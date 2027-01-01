# ADR 1840: F-1784 registration: the convection on periodic faces in the steady solvers

- Status: registered 2027-01-01, before any code of this item
- Item: F-1784
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`

Size (agent): the seam's convection, gradient and limiter in one solver; 0; 0; 0; 105254

Brief: [docs/adr/briefs/f1784-the-convection-on-periodic-faces-in-the-steady-solvers.md](briefs/f1784-the-convection-on-periodic-faces-in-the-steady-solvers.md)

## The fault

With `linear_upwind` a face inside the mesh takes a value carried from the cell upstream. A periodic face takes the value interpolated between its two cells. So the place of the periodic side shows in the flow. `piso` and `pimple` have `solver.periodic_scheme = "internal"` for this ([ADR 1544](1544-f1411-registration-a-key-for-the-scheme-at-periodic-faces.md)). `simple` and `simplec` refuse the key.

**The limiter has a part of its own.** `gradient::limiter` bounds a cell by its neighbours. Across a periodic face it takes the interpolated value, not that of the partner cell, so the bound is too narrow and the cell falls back towards `upwind`. It does not know the cells across a point of the side either.

## The cause, measured before this registration

The row: ellipses (chord 1, thickness 0.2, turned by 10 degrees, pitch 0.6), k-omega SST with wall functions, Reynolds number 1e5, free triangles, 8 cells a pitch. The same cells each time, only the place of the periodic sides differs: between the bodies or straight through them. Found with F-1774, where the gradient at the side turned out to be small.

| Solver and settings | Drag, between / through | Lift, between / through | Difference |
|---|---|---|---|
| `simple`, `linear_upwind`, limiter | 0.003779 / 0.004039 | 0.007006 / 0.009367 | +6.9 %, +34 % |
| `simple`, `linear_upwind`, no limiter | 0.005295 / 0.005689 | 0.016037 / 0.017548 | +7.4 %, +9.4 % |
| `simple`, `linear_upwind` with `point_neighbours` (F-1777), no limiter | 0.004309 / 0.004413 | 0.009919 / 0.010587 | +2.4 %, +6.7 % |
| `simple`, `upwind` | 0.007010 / 0.007000 | 0.011246 / 0.011211 | -0.1 %, -0.3 % |
| `pimple`, limiter, `periodic_scheme = "central"` | 0.003866 / 0.004164 | 0.007197 / 0.009879 | +7.7 %, +37 % |
| `pimple`, limiter, `periodic_scheme = "internal"` | 0.003865 / 0.003875 | 0.007197 / 0.007259 | +0.3 %, +0.9 % |
| the same with `periodic_ddt_correction = true` | 0.003865 / 0.003865 | 0.007198 / 0.007198 | none in the digits shown |

The `pimple` rows were marched to time 25 with the walls across the side counted (F-1782), one diffusivity per pair and the implicit partner. **The scheme on the periodic faces is the cause:** with it the difference goes from 7.7 to 0.3 %, and the rest is the time term, which a steady solver does not have. Other starting speeds end at the same numbers, so these are not two flows.

At 16 cells `simple` with the limiter is further off, not nearer: drag +16 %, lift +46 %.

## How large it is where people place the side

Side between the bodies against a row of three pitches, whose side lies a whole pitch away, `simple` with the limiter:

| Cells a pitch | Drag | Lift | Pressure loss |
|---|---|---|---|
| 8 | +0.02 % | +0.01 % | +0.01 % |
| 16 | 0.00 % | 0.00 % | -0.28 % |
| 32 | to be measured | | |

**Below 0.3 %.** The large numbers need a side that cuts through the boundary layers and wakes of the bodies. That happens where bodies overlap along the flow (strong stagger) and the side is a straight cut, or where a wake crosses the side.

## The key

`solver.periodic_scheme = "internal"` for `simple` and `simplec`, same name and meaning as today. Off by default: the maintainer has decided for `"central"`. It takes the scheme's own value, the gradient of the partner cell, the limiter with the partner cell's value, and the non-orthogonal part, for a shift and a turn. The coupled solver refuses periodic sides altogether, so it is not part of this item.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| S1 | a laminar flow in a box periodic in two directions, side at two places, `linear_upwind` with and without the limiter | 1e-9 of the largest speed | residuals at 1e-11; `pimple` reaches 1e-13 | not stated | code verification |
| S2 | the same for a 90 degree sector against a half ring | 1e-9 | as S1 | not stated | code verification |
| S3 | the row above, side at two places, 8 and 16 cells, with one diffusivity per pair | 1 % of drag and lift | what is left is the wall distance (F-1782), 0.6 % by hand | 1.7 | solution verification |
| S4 | the row above with the side between the bodies, `internal` against `central` | 0.5 % of drag and lift | 0.3 % above | 1.7 | solution verification |
| S5 | the limiter alone: the same cell inside the mesh and at the side has the same factor | 1e-12 | rounding | not stated | code verification |
| S6 | the default | the same bits | nothing is read | exact | unchanged default output |

Planted faults: the limiter takes the interpolated value (S1 with the limiter must fail); the gradient of the partner is not turned (S2 must fail).

**What a user is told.** A hint in the check of a case is not reliable: every channel has walls that touch its periodic sides, and there it does no harm. So the docs get a paragraph: put the side where no boundary layer or wake crosses it, or use the key.

## Amendment 1, 2027-01-01, before the code was compiled or run

- **S1 is another flow.** A box periodic in two directions has no steady flow of its own. Instead: a row of square blocks across a laminar stream (inlet, outlet, one periodic pair), Reynolds number 20 with the block's side, bricks that a wave bends so that no face is orthogonal, the periodic sides at two places, one of them through the block. Every cell is compared with the same cell of the other mesh. `simple` and `simplec`, `linear_upwind` with and without the limiter, two non-orthogonal correctors. Limits as registered.
- **S2 is the same on a ring:** the stream along the axis through a 90 degree sector between two cylinders with a block in it, the sides at two places; the velocities are turned before they are compared. Limits as registered.
- **Combinations refused** beside those of ADR 1544: `solver.pressure_interpolation = "body_force_weighted"`, and `solver.periodic_gradient = "partner_cell"`, which the key contains.
- **`simplec`** gets its flux compensation on the periodic faces with the key, as `solver.simplec_boundary_compensation` gives it; without it the converged flux there would carry another coefficient than inside.
- **One existing test must change:** `periodic_scheme_key_f1411.rs` K3 expects that `simplec` refuses the key. The patch goes to the maintainer.

## Amendment 2, 2027-01-01: the row on 32 cells

The reference of three pitches on 32 cells (101 103 cells) did not finish in the 25 minutes that one job may take on this machine, so it gives no number. Instead, before it runs: one pitch on 32 cells, side between the bodies, `"central"` against `"internal"` with one diffusivity per pair in both. That is the effect of the key itself where people place the side, and needs no third mesh. **This is not the registered comparison** against three pitches; that one stays without a number.
