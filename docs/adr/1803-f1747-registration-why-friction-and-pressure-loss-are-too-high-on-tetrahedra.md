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

## Addendum 1, 2026-12-31: the cause

**The mass flux of a face takes the velocity at the point where the line between the two cell centres meets the face, not at the centre of the face** (`face_flux` in `crates/rcfd-fv/src/convection.rs`). On tetrahedra the two lie apart by a fifth of the distance of the centres. The exact flow then has a divergence that does not become smaller with the mesh. The pressure removes it with cross-flows from cell to cell. Their size falls with the cell, their slope does not, and their friction is the extra loss.

From the mesh alone, without the solver, the exact parabola on the cells, rms divergence:

| mesh, cells across | as the solver takes it | at the centre of the face |
|---|---|---|
| split bricks, 8 and 16 | 1.05 and 1.06 | 0.041 and 0.022 |
| free mesh, 8 and 16 | 0.89 and 0.95 | 0.12 and 0.067 |

In the solver, case A on split bricks: largest cross-velocity 0.027 and 0.016, range of the pressure 0.21 and 0.24 to both sides where it should be 0. On bricks both are 0.

A trial program that moves the velocity to the centre of the face, by the gradient of the last iteration, and changes nothing else (`simplec`, constant density, `linear_upwind`), percent:

| case | split bricks, 8 | 16 | free mesh, 8 | 16 | bricks, 8 | 16 |
|---|---|---|---|---|---|---|
| A, mean speed, before | -6.3 | -5.7 | -5.5 | no result | +3.1 | +0.8 |
| A, mean speed, trial | -2.2 | -1.5 | +0.5 | no result | +3.1 | +0.8 |
| inflow, loss, before | +6.2 | +5.8 | +6.3 | +6.6 | | |
| inflow, loss, trial | +1.9 | +1.4 | -0.5 | -0.3 | | |
| inflow, friction, before | +4.7 | +5.0 | +8.0 | +9.8 | | |
| inflow, friction, trial | +0.1 | +0.3 | -1.5 | -0.5 | | |

The rule of this record is met: below 2 percent at 16 cells on both kinds, and the case that isolates the term (the divergence from the mesh alone) shows it by itself. Case A on the free mesh at 16 cells diverges without the change; with it the run did not end within the time given. With `skew_corrected` in addition the loss moves by 0.05 at most.

The third size, before: split bricks 6.2, 5.8, 5.6 and free mesh 6.3, 6.6, 6.6 at 8, 16 and 24 cells. A finer mesh does not cure it.

**Case C.** The friction read from the exact flow is 3.1 and 1.6 percent low on split bricks and 3.3 and 1.7 on the free mesh: an error of reading that a finer mesh cures.

**Case F, prisms at the plates.** Mean speed below that on bricks of the same layout: 1.9 and 2.9 percent at 8 and 16 cells.

**Open.** Case D: friction and force differ by 0.9 to 1.6 percent with the trial too, so this has another cause. The other solvers have the same function but were not tried. The part that `upwind`, `central` and `blended` leave out, and that the coupled solver always leaves out, is separate (ADR 1801).

## Amendment 1, 2026-12-31: a key for the cure, before its code

**Base.** Branch `f1747-velocity-at-the-face-centre`, on `f1733-total-pressure-along-a-line` (4f32b963c), since that is the version pressure losses are read with.

- **K1.** `solver.face_velocity` = `"centre_line"` (default, as today) or `"face_centre"`. With `face_centre` the mass flux of an internal face adds the way from the point where the centre line meets the face to the centre of the face, times the interpolated least-squares gradients of the velocity of the last iteration, and the part that follows from a face that is not plane. This is `GeometryCorrections` of F-368 ([ADR 0367](0367-f368-registration-overset-skewness-and-non-orthogonal-corrections.md)), used again.
- **K2.** Served: the steady constant-density solver, `simple` and `simplec`, with and without a turbulence model. **Refused at the key** elsewhere, since it was not tried there: `coupled`, `piso`, `pimple`, `compressible`, gas of variable density, VOF, `frozen_flow`, `[mesh.overset]`, `[mesh.adapt]`; and with a rotating zone, an immersed solid or a pressure jump at faces.
- **K3.** The key enters the hash and the written case only when it is set. Default: no operation is added, all bits stay.
- **K4.** Faces of periodic pairs keep today's velocity. The docs say so.
- **K5.** The part of the diffusion that `upwind`, `central` and `blended` leave out is not touched (ADR 1801).

Flow between plates of this record, length 2, inlet parabola, `simplec`, `linear_upwind`. The free mesh is a file of about 2600 tetrahedra written by a mesh generator for this test. Tests: `crates/rcfd-api/tests/face_velocity_f1747.rs`.

| Row | Check | Limit | Source of the limit | Estimate | Kind |
|---|---|---|---|---|---|
| V1 | free mesh, 8 cells across, `face_centre`: loss, friction | 2e-2, 3e-2 | half of what the default is off, rounded down | 5e-3, 1.5e-2 | code verification |
| V1c | the same, default: loss | at least 4e-2 | shows that V1 can fail | 6.3e-2 | control |
| V2 | split bricks, 8 cells across: loss, friction | 3e-2, 2e-2 | as V1 | 1.9e-2, 1e-3 | code verification |
| V2c | the same, default: loss | at least 4e-2 | as V1c | 6.2e-2 | control |
| V3 | bricks: loss with and without the key, relative difference | 1e-7 | the correction is zero up to rounding; the runs stop at 1e-9 | 1e-9 | no regression |
| V4 | a case without the key and one that writes the default: hash, written text and fields | same | K3 | same | no regression |
| V5 | every refusal of K2 | an error at the key | K2 | | behaviour |
| V6 | `baseline_hashes`, the case hashes, schema and inventory tests | unedited, green | K3 | green | no regression |

**Planted fault:** the correction with the other sign. V1 must fail.

By hand, no limit set: a turbulent channel on the free mesh without layers, two ducts with a bend, time and iterations.

**Not claimed:** other solvers; a better result where something else is off, such as the wall treatment; the friction that is read on such meshes with a turbulence model (F-1751).

## Amendment 2, 2026-12-31: two more refusals, before the first run of the code

K2 also refuses `[mesh.sliding]` and solids: neither was tried.

## Amendment 3, 2026-12-31: with the other keys that are used on tetrahedra, before the first run of the code

`solver.velocity_correction = "face_flux"` (ADR 0084) corrects the cell velocity with the difference of two face fluxes, the one of the new pressure and the one of the old. By reading, K1 stands in both and cancels, so nothing is counted twice, and at rest the difference is zero. Two rows check it, both on the free mesh with `face_centre`:

| Row | Check | Limit | Source of the limit | Estimate | Kind |
|---|---|---|---|---|---|
| V7 | `velocity_correction` `"face_flux"` against `"gradient"`: relative difference of the loss | 1e-6 | both have the same solution at rest; the runs stop at 1e-9 | 1e-8 | code verification |
| V8 | `face_flux`, `linear_upwind_gradient = "point_neighbours"`, `linear_upwind_limiter = "none"`, `alpha_u = 0.8`: loss, friction | 2e-2, 3e-2 | those of V1 | 5e-3, 1.5e-2 | code verification |

**A turbulent pair that is thrown away.** k-omega SST on a free mesh, 20 cells, no layers, `linear_upwind` with its default gradient: after 3000 iterations the velocity residual stood at 7e-2 without the change and 1e-1 with it, with a cross-speed of 65 and 119 in one cell at a mean speed near 23. Neither is a solution. The pair is repeated with `point_neighbours` (ADR 1670).
