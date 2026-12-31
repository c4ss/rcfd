# ADR 1803: F-1747 registration: why friction and pressure loss are too high on tetrahedra

- Status: accepted, diagnosis
- Date: 2026-12-31
- Item: F-1747

## What is known before this record

Laminar flow between two plates at distance 1, mean speed 1, Re 10, length 2, the parabola given at the inlet, pressure 0 at the outlet, symmetry at the sides. The loss is twice the volume mean of the pressure, against `12 nu U L / H^2`; the friction is the reported viscous force on both plates. Percent above the closed form, `simplec`, constant density, `linear_upwind` (the default):

| mesh | cells across | loss | friction |
|---|---|---|---|
| bricks split into six tetrahedra, inner points shifted | 8 | 6.2 | 4.7 |
| the same | 16 | 5.8 | 5.0 |
| the same | 24 | 5.6 | 5.1 |
| free mesh | 8 | 6.3 | 8.0 |
| free mesh | 16 | 6.6 | 9.8 |

`upwind`, `central` and `blended` give 12 to 25 in the loss: they leave out the part of the diffusion that follows from slanted cells (ADR 1801). The coupled solver leaves it out with `linear_upwind` too, and gives 12 to 20. Conduction with a uniform source on the same meshes, `linear_upwind`: the mean temperature is within 1.9 percent. `solver.pressure_interpolation = "skew_corrected"` takes 1.4 points off the loss at most.

These runs were made before this record. They are its cause and no test of it.

## The split

Each case is small and has a closed form. All use the meshes above unless said otherwise.

| Case | what it does | what it tells |
|---|---|---|
| A | periodic along the flow, a uniform body force `12 nu`; the mean speed is read | the momentum operator without a pressure gradient, an inlet or an outlet |
| B | pressure given at both ends, `zero_gradient` velocity; the mean speed is read | the same with a pressure gradient and without a given inflow |
| C | the exact velocity and pressure held; friction and pressure gradient are computed from them | reading a value against solving for it |
| D | the sum of the forces of a solved run: pressure at the ends, friction, momentum | whether the reported wall force is a fault of its own |
| E | bricks that are not split, same sizes | an independent check of the set-up: exact there? |
| F | layers of prisms at the plates, tetrahedra inside | the mesh that users have |
| G | turbulent flow, k-omega SST, layers at the walls, against the same flow on bricks | what it means in practice |

## How it is judged

- The cause counts as found when one change of one term, in a trial program, takes the error of the default at 16 cells below 2 percent on both kinds of tetrahedra, and the case that isolates that term shows the error by itself.
- "A finer mesh does not cure it" is said only if the error at 24 cells is more than half of the error at 8.
- No cure is part of this record. A cure gets its own registration with limits before its code.
