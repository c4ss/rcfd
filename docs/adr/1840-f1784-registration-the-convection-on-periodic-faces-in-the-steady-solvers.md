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

## Amendment 3, 2027-01-01: two faults found by hand, before the repaired code ran

S1 and S2 were run by hand with the program before any hosted run of the tests. They failed. "Internal", the sides at two places, largest difference of the velocity over the largest speed, limit 1e-9:

| Case | `simple` | `simplec` |
|---|---|---|
| S1, row of blocks | 2.5e-7 | 9.7e-3 |
| S2, 90 degree sector | 1e-13 | 5.0e-3 |

With and without the limiter the sizes are the same. They did not change with the number of iterations or with `alpha_p`, so these are other solutions and not unfinished runs.

- **`simplec`: the sum of the neighbours' coefficients left out the partner cell.** `simplec` forms `rAtU` from that sum. The converged flow still depends on `rAtU` at the outlet and in the non-orthogonal part of the flux. With `simplec_non_orthogonal_compensation` on, 1.3e-3 was left; with `simplec_boundary_compensation` as well, 3.6e-4. Now the partner counts, as `coupled_offdiag_in_h1` ([ADR 0113](0113-wave44c-mrf-cyclic-seams.md), F1) does it for rotating zones.
- **`simple`: so did the relaxation.** It raises a diagonal that is smaller than the sum of its row. That happens in outlet cells of sheared bricks, where the flux keeps a small mass error. The row of a cell at the side lacked its partner, so the diagonal stayed lower there.

Both repairs act only with the key. **The limits stay.** S1, S2 and the "internal" runs of S3 and S4 are run again with the repaired program.

**One more check, written down before it runs:** `simplec` with the key at `alpha_u` 0.7 and 0.5. The flow of `simplec` depends a little on `alpha_u` on every mesh, also far from a side. So the two flows need not be equal. The check is that S1 and S2 hold at both values.

## Result, 2027-01-01, S1 and S2 by hand with the repaired program

Largest difference of the velocity over the largest speed, the sides at two places, without and with the limiter. Limit 1e-9.

| Case | `simple` | `simplec` | `simplec`, `alpha_u` 0.5 |
|---|---|---|---|
| S1, row of blocks | 6.6e-14, 3.4e-14 | 2.4e-14, 4.1e-14 | 1.8e-14, 5.5e-14 |
| S2, 90 degree sector | 5.4e-14, 8.2e-14 | 7.9e-14, 1.1e-12 | 3.7e-12, 7.0e-12 |

**S1 and S2 hold**, at both values of `alpha_u`. With `"central"` the differences are 1e-2 to 4e-2.

**The flow itself is not the same at the two values of `alpha_u`**: 2.2e-2 (row) and 2.7e-2 (sector) between 0.7 and 0.5 on the same coarse mesh, without the limiter. With `"central"` it is 2.1e-2 and 2.3e-2, and with both compensation keys of `simplec` on still 1.5e-2 to 1.6e-2 in either case. So this comes from the face flux of the solver on every mesh and not from the key.

**Two more planted faults** go with the repairs: the partner left out of the sum for `simplec` (`no_partner_in_h1`, S2 must fail) and out of the relaxation (`no_partner_in_relaxation`, S1 must fail).

## Result, 2027-01-02, S3 and S4 by hand with the repaired program

The row of turbulent ellipses, `simple`, `linear_upwind` with the limiter, one diffusivity per pair in every run, 3000 iterations.

| Cells a pitch | Scheme | Side | Drag | Lift | Pressure loss |
|---|---|---|---|---|---|
| 8 | `internal` | between | 0.003778462 | 0.007003873 | 0.063689038 |
| 8 | `internal` | through | 0.003782071 | 0.007037698 | 0.063739013 |
| 8 | `central` | between | 0.003779451 | 0.007005162 | 0.063779827 |
| 8 | `central` | through | 0.004042119 | 0.009393842 | 0.067921549 |
| 16 | `internal` | between | 0.003033511 | 0.007714193 | 0.051737936 |
| 16 | `internal` | through | 0.003036039 | 0.007739225 | 0.051780390 |
| 16 | `central` | between | 0.003033554 | 0.007714417 | 0.051737155 |
| 16 | `central` | through | 0.003489545 | 0.011031642 | 0.059336376 |

| Row | Drag | Lift | Pressure loss | Limit (drag and lift) | |
|---|---|---|---|---|---|
| S3, 8 cells | +0.10 % | +0.48 % | +0.08 % | 1 % | holds |
| S3, 16 cells | +0.08 % | +0.32 % | +0.08 % | 1 % | holds |
| S4, 8 cells | -0.03 % | -0.02 % | -0.14 % | 0.5 % | holds |
| S4, 16 cells | 0.00 % | 0.00 % | 0.00 % | 0.5 % | holds |

With `"central"` the same two places differ by 6.9 % in drag and 34 % in lift on 8 cells, and by 15 % and 43 % on 16. In the last quarter of a run the values moved by less than 2e-6 of themselves.

The maintainer approved the one line that changes in check K3 of `periodic_scheme_key_f1411.rs` on 2027-01-01.

## Result, 2027-01-02, the row of amendment 2 on 32 cells

One pitch, side between the bodies, 3000 iterations. Effect of the key where people place the side:

| Scheme | Drag | Lift | Pressure loss |
|---|---|---|---|
| `central` | 0.003820119 | 0.010421119 | 0.064982949 |
| `internal` | 0.003820115 | 0.010421068 | 0.064982447 |
| difference | 0.000 % | 0.000 % | -0.001 % |

**Neither run is settled:** in the last quarter drag moved by 6e-4 of itself, lift by 1e-3 and pressure loss by 6e-3, alike in both. So the values themselves are not the answer on 32 cells. The two runs stay together far more closely than either moves. No limit was registered for this row.
