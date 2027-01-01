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

## Amendment 4, 2027-01-01: a bound on the way to the face centre, before its code

**What happened.** On a user's large mesh with prism layers, tetrahedra inside and a steep corner (k-omega SST, `simplec`, `alpha_u` 0.8) a run with `face_centre` ran away from a cold start, and the guard stopped it. Without the key the same run is sound. It also ran away with `alpha_u` 0.5, with `upwind` and without `point_neighbours`. Without `velocity_correction = "face_flux"` it did not run away in 120 iterations, but its largest speed swung. So rows V1 to V8 were not enough: none of their meshes has layers.

**The cause, by geometry.** K1 adds the gradient of the velocity times the way `s` from the point where the centre line meets the face to the centre of the face. `lever` is the largest share, over the faces of both cells, of the distance from the centre of a cell to the plane of its face that `s` covers along the normal of that face. At 1 the way ends level with a face of the cell. Measured on a duct with a sharp kink (length 1 before and 2 behind, height 1, 8 cells across, 22 prism layers from 2e-4 on both walls, split bricks inside; 12,464 inner faces):

| Faces | largest lever, kink of 60 degrees | 90 degrees |
|---|---|---|
| between tetrahedra | 0.9 | 0.9 |
| between tetrahedra and prisms | 0.3 | 0.3 |
| between prisms | 232, above 1 on 88 faces | 312, above 1 on 88 faces |

At the kink the centre line of two neighbouring columns of prisms passes the face at another distance from the wall, many layers away. Across thin layers the gradient is steep, so what is added is far larger than the difference of the two cells. The pressure must take the divergence of it away, and `face_flux` writes that answer into the velocity of the cells. Amendment 3 was right that K1 cancels in the difference of the two fluxes, and wrong to conclude that nothing feeds back: it left out the way through the pressure.

**The fault shows on the kinked duct too**, though no run there ran away. Kink of 60 degrees, `nu` 1e-5, mean speed 1, inlet intensity 0.05 and length 0.07, `linear_upwind` with `barth_jespersen` and `point_neighbours`, `face_flux`, `alpha_u` 0.8; twice the inlet pressure:

| Mesh | loss |
|---|---|
| bricks with the same layers, 8 and 16 cells across | 1.154 (speeds still moved, residual 3e-3), 1.219 |
| prisms and tetrahedra, 8 cells, default | 1.082 (400 iterations, residual 1e-3) |
| the same, `face_centre` as it is | 0.673 (400 iterations, residual 1e-3) |

**K6.** Where `lever` is above 1, the way is bounded. It is fixed by the mesh alone, so it cannot make a run swing as a bound on values can. 1 was chosen because no face between tetrahedra of the meshes here reaches it, so the gain there stays. The limit is not tuned afterwards.

**K7.** The run says how many faces were bounded and the largest lever, once at the start.

**Two ways to bound, decided by this rule:** (a) the way is shortened to lever 1; (b) the correction of the way is left out on that face. Both run by hand on the kinked ducts of 60 and 90 degrees, each with even wall triangles and with wall triangles shifted by up to a quarter of a cell. For each, the loss is compared with that of bricks with the same layers and 16 cells. The way with the smaller mean distance is taken; if both are within 1 percent of each other, (a), since it changes less. Both results are written down.

| Row | Check | Limit | Source of the limit | Estimate | Kind |
|---|---|---|---|---|---|
| V9 | kinked duct of 60 degrees, prisms and tetrahedra with shifted wall triangles, settings as above, cold start: loss against bricks with the same layers, 16 cells (1.219) | 15 percent | the default is 11 percent off on this mesh size; 4 for the bound | not known; today about 45 percent off | validation against a finer mesh |
| V9c | V9 without the bound (planted fault) | V9 fails | shows that V9 can fail | 45 percent | negative control |
| V10 | the free mesh and the split bricks of V1 and V2: largest lever; number of bounded faces | below 1; 0 | K6: so V1, V2, V7 and V8 keep every bit | 0.9 | code verification |
| V11 | the message of K7 on V9, and none on V1 | there, and not there | K7 | | behaviour |

V1 to V8 keep their limits. The first planted fault stays.

**Not claimed:** that the bound is enough on every mesh. Before the key is handed out it is tried on the large mesh that showed the fault; that result is reported and is no row here. If it is not enough, a bound of the value to the cells round the face is registered next.

**Added the same day, before the first run with the bound:** on the mesh of V9 the default gives 1.029 (1500 iterations, residual 1e-3), 15.6 percent below the bricks and not 11, which was the mesh with even wall triangles; `face_centre` as it is gives 0.642. So V9 can miss by the coarseness of the mesh alone. Its limit stays at 15 percent, and a miss is recorded as one.

## Amendment 5, 2027-01-01: where the key does harm, and two notes

**Measured under F-1752** ([hosted run 53061048864](https://github.com/c4ss/rcfd/actions/runs/53061048864), not by this record): a channel with k-omega SST and its wall function on a free mesh of tetrahedra without layers, 8 cells across, this key as the only change (commit fe8191bb6 or its trial build, without the bound, which such a mesh does not need). Mean speed at a given force against bricks:

| half-height Reynolds number | default | `face_centre` |
|---|---|---|
| 1000 | +10.1 percent | +17.1 percent |
| 5000 | +8.5 percent | +14.8 percent |

In laminar flow and with a given viscosity the key helps. So two errors partly cancel there, and the other one sits in the turbulence part. On bricks split into tetrahedra the key moves the mean speed towards bricks, by other runs of F-1752; so the direction depends on the mesh.

With layers from y+ 1 (17 layers of prisms, friction Reynolds number 395, `periodic_seam.diffusivity = "pair"`) the mean speed against bricks with the same layers is +0.60 percent by default and +0.67 with the key at 8 cells, +0.84 and +0.85 at 16: no harm and hardly any use.

- **K8.** The docs name the use: laminar flow, and meshes with layers on the walls.
- **K9.** The warning **SV328**: `face_centre` with `k_epsilon`, `k_omega_sst` or `k_omega_wilcox`, and tetrahedra on at least half of the wall area. It does not know y+.
- The note of K7 is **SV329**.

| Row | Check | Limit | Kind |
|---|---|---|---|
| V12 | SV328 comes on the free mesh of V1 with `k_omega_sst`; not without the key, not in laminar flow, not on the layers of V9 | all | behaviour |

## Amendment 6, 2027-01-01, before any run of the test file with the bound

By hand, with a trial build of both bounds, V9 with (a) is 1.033: **15.3 percent off against a limit of 15, a miss.** The limit stays and F-1747 is partial at most. Without the key the same mesh is 15.6 percent off. So the miss comes with the mesh or the layers, and V9 cannot judge the key. A test that gates on V9 would only ever be red, so V9 is printed and a second row gates:

| Row | Check | Limit | Kind |
|---|---|---|---|
| V9d | the run of V9 against the same mesh without the key (1.0285 by hand, 1500 iterations) | 5 percent | the key does not run away at the kink; **not blind**: 0.4 percent is known from the trial build, 38 percent without the bound |
| V9c | V9 without the bound (planted fault) | V9d fails | negative control; replaces "V9 fails" |
