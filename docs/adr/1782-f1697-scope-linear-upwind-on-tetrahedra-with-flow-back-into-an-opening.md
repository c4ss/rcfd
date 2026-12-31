# ADR 1782: F-1697 scope: `linear_upwind` diverges on tetrahedra when gas flows back in at an opening

Status: **SCOPE 2026-12-31. No limits registered, no code.**

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead.

## What was seen

The duct of ADR 1780 (0.1 x 0.015 x 0.015 m), `ideal_gas`, `pimple`, one end moving in and out by 30 mm in 0.1 s, gas of 300 K everywhere, the other end with `velocity = "zero_gradient"`, a fixed pressure and `temperature = "zero_gradient"`. All settings but the convection scheme are the same.

| `solver.convection` | Mesh (bricks of six tetrahedra) | Steps | Result |
|---|---|---|---|
| `linear_upwind` | 20 x 3 x 3 | 400 | **diverges at 0.0945 s**, while gas comes in and the end slows down |
| `linear_upwind` | 20 x 3 x 3 | 800 | **diverges at 0.0928 s** |
| `linear_upwind` | 10 x 1 x 1, 10 x 2 x 2, 20 x 1 x 1 | 400 | mass error below 1e-8 |
| `linear_upwind` with `linear_upwind_limiter = "barth_jespersen"` | 20 x 3 x 3 | 400 | 1e-9 |
| `tvd_van_leer` | 20 x 3 x 3 | 400 | 4e-10 |
| `upwind` | 20 x 3 x 3 | 400 | 1e-9 |

A smaller step does not help. The smallest case that shows it is the first row. **Until this is solved, a user with tetrahedra and flow both ways takes `linear_upwind_limiter = "barth_jespersen"` or `tvd_van_leer`.**

A former note named `tvd_van_leer` as the scheme that diverges. That was with a fixed temperature at the opening, whose own fault (ADR 1780) was in the run as well.

## What the item asks

1. Find where it starts: the cells at the opening, or the inside. Two suspects: the velocity of gas that comes in is that of the cell behind the face (`zero_gradient`), so nothing holds a disturbance that is carried in; and the unlimited gradient of a cell with boundary faces. ADR 1730 found the second kind on flat tetrahedra; these are not flat.
2. If it is the opening: a condition for gas that comes in, such as a total pressure with the direction along the normal, as `pressure_outlet` has with `backflow_direction` and `backflow_pressure` in the solver of constant density. The states of the faces from F-1696 fit.
3. If it is the gradient: whether the check can name the danger before the run, as SV323 does for flat cells.
4. A steady port on tetrahedra with `linear_upwind`, since port flow is where it will be used.

Size: not known before step 1.
