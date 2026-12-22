# ADR 1305: F-1246 registration: the wall stress of a curved wall that moves along itself

Status: **REGISTERED 2026-12-22, written before any code of F-1246 was committed and before any registered run.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1246-moving-wall-stress.md` ([the brief](briefs/f1246-moving-wall-stress.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1246-moving-wall-stress` at d9b667118.
Scratch folder `E:/projects/cfd/w49i-work/f1246-moving-wall-stress-scratch`.

Size (agent): done; 0; 4; 0; 150000

## Why

[ADR 1265](1265-f1050-registration-energy-method-for-a-general-wall-mode.md) (F-1050) missed two companion rows of the rotating
cylinder. Its amendment 1 traced both to the wall force: along a curved wall that moves along itself the tangential part of
`(grad u)^T . n` is the speed over the radius, and the code takes it from the wall cell, half a cell inside the fluid.

## What was read

The brief and the rules; ADR 1265, whole; its test file and `diag_radial.py`; `sixdof.rs` from `patch_force_moment` to the end;
`FlowWall` in `cosim.rs`; `set_follow_conditions` in `ale.rs`; the wall forces of `rcfd-post/src/integrals.rs`; `wall_shear` in
`derived.rs`; the callers of these functions by search.

## Design

### D1. The term

The viscous load of the wall on a face with outward normal `n` is `-rho nu |S| t`, `t = (grad u) n + (grad u)^T n`, with
`(grad u)_ij = d u_i/d x_j`. The first part is the one-sided difference `s = (u_wall - u_c)/dn`. The second has the normal part
`n (n . s)` and, for a tangent `e` of the face, the tangential part `e . (grad u)^T n = n . (e . grad) u`: a derivative **along the
wall**, so the velocity of the wall alone determines it.

For a wall in rigid motion `u = v0 + w x r`: `n . (w x e) = e . (n x w)`, so the tangential part is the vector `n x w`. For the
cylinder of radius `a` turning at `Omega`, seen from the fluid outside, its size is `Omega = v/a`; the shear stress is `mu (dv/dr -
v/r)`, as in ADR 1265 D3. The wall cell gives `v/r` at `r = a + dn`: the error is `dn d(v/r)/dr`, of first order in the wall cell.

- A **flat wall** has the same `n` everywhere and `n . u_wall` constant along it when it moves along itself: the term is zero, and in a
  parallel flow the wall cell gives zero as well. The load is the same to rounding.
- A **wall at rest, or one that translates**, has zero exactly with the option. The wall cell gives `-(v_c - v_wall)/r` there
  on a curved wall, which vanishes with the cell but not at a finite one. So the brief's "a wall at rest is unchanged" holds in
  the limit of a fine mesh, not in the numbers, if the wall is curved. This is stated, not hidden: row H prints the difference.
  The default's error there has the opposite sign of the one-sided difference's, so the transverse cylinder is **less**
  accurate with the option on a coarse mesh (see the probe). The option is meant for walls that move along themselves.

### D2. The evaluation

- `sixdof::surface_gradient(mesh, f, point_velocity) -> G`: the tangential gradient on a face from the velocities of its points, by
  Gauss's theorem in the plane of the face, `G = 1/|S| sum_edges (v_mid - v_first) (e x n)`. `G n = 0`. Exact for a velocity linear in
  the position on a plane face, so for every rigid motion on every mesh, with no neighbour stencil and no rule for sharp edges;
  exactly zero for a translation.
- `sixdof::patch_face_forces_wall_velocity(geom, u, p, rho, nu, patches, wall_dpdn, point_velocity)`: `patch_face_forces` with
  the gradient `G + s n` on each face. The pressure and `s` are the same.
- `cosim::WallStress { OwnerCell (default), WallVelocity }` and the field `FlowWall::wall_stress`. With `WallVelocity` the wall keeps the
  velocity of the mesh points over the last step, `(x_new - x_old)/dt`, which is the velocity its boundary condition is made of
  (`ale::follow_velocity`). It is part of the checkpoint. Before the first step there is no velocity and the load is the
  default's, as for `wall_dpdn`.

Alternative considered: a fit through the velocities of neighbouring wall faces, which needs no point velocities. It needs a rule at sharp
edges and is one-sided at the rim of a patch. The points are known on every moving mesh, so they are used. Taken on the maintainer's
standing instruction of 2026-11-11 (take the recommendation).

### D3. Who takes it

| consumer of the wall load | function | takes the option |
|---|---|---|
| surface load of a coupling: `coupled_step`, the energy method, the service of `rcfd serve`, `solid_fsi` | `FlowWall` | **yes**, by `wall_stress`; no case key sets it |
| solved body motions and motion tables | `patch_force_moment` and its two variants | no |
| force and torque reports, turbomachinery torque, design objective | `rcfd_post::integrals::wall_force_and_moment*` | no, the same error on a spinning wall |
| `wall_shear`, `wall_y_plus` of the `.vtp` files | `rcfd_post::derived::wall_shear` | no; it has no transposed part at all, so on a turning wall it lacks `v/r` altogether |

No case key, reply field, golden or inventory row. The key and the other consumers are proposed as a follow-up.

## Exploratory probe (disclosed, not a registered run)

The design was coded on a `git archive` copy with its own target folder and the fast tests ran once (`probe1.log`): F `1.185e-2;
4.024e-2`; the default on the same flow `5.046e-2; 7.774e-2`; FT `2.10e-2; 2.2e-3` (default, ADR 1265: `4.4e-3; 5.7e-3`); G `1.9e-15`; H `5.3e-16`; B 0. The
one-dimensional model of ADR 1265 had predicted `1.185e-2; 4.023e-2` for F. **None of the four records at 64 cells was
run.** The hash of row D, `0x54316293cbe4bc12`, was recorded on the unchanged code at d9b667118 (`base_d.log`).

Estimates of the records: rotation from the same model with `v/r` of the wall; transverse from FT's change of `1.7e-2` scaled by the wall
cell (`0.040` against `0.080`), added to ADR 1265's values.

## Checks

Test file `crates/rcfd-api/tests/wall_velocity_stress_f1246.rs`; case, meshes and solver keys of ADR 1265 D6, unchanged. "Each part" is
the relative error of the real and of the imaginary part. `Z_dt` is the discrete closed form of ADR 1265 D4.

| id | check | limit | source of the limit | estimate | margin | kind |
|---|---|---|---|---|---|---|
| R1 | rotation, `S = 10`, 64 x 48, option on: each level `N = 50, 100, 200` against `Z_dt`, each part | `<= 3e-2` | acceptance of F-1246 | `1.13e-2` | 2.7 | code verification |
| F | rotation, `S = 10`, 32 x 28, `N = 50`, option on: against `Z_dt`, each part | `<= 5e-2` | acceptance of F-1246 | `4.02e-2` | 1.2 | code verification |
| FT | transverse, the same mesh, option on: against `Z_dt`, each part | `<= 5e-2` | ADR 1265, row F | `2.1e-2` | 2.4 | code verification |
| T1 | transverse, `S = 10`, 64 x 48, option on: each level against `Z_dt`, each part | `<= 3e-2` | ADR 1265, row L | `1.2e-2` | 2.5 | code verification |
| T2 | transverse, `S = 100`, 64 x 60, option on: the same | `<= 3e-2` | ADR 1265, row L | `7e-3` | 4 | code verification |
| R2 | rotation, `S = 100`, 64 x 60, option on: the same | `<= 3e-2` | ADR 1265, row L | `9.6e-3` | 3 | code verification |
| X | R1, R2, T1, T2: `2 Z_200 - Z_100` against the closed form, each part | `<= 3e-2` | ADR 1265, rows T1 to R2 | `1.2e-2` | 2.5 | code verification |
| O | R1, R2, T1, T2: observed order from the three levels | `0.5` to `1.5` | tolerance table, observed order (formal order 1) | `1.0` | 1 | solution verification |
| P | every run: change of the last two cycles | `<= 1e-4` | ADR 1265, row P | `2.2e-5` | 4.5 | code verification |
| Q | F with the option and without it: velocity and pressure at the end | equal bits | tolerance table, bit identity (the option changes no flow solution) | equal | 1 | code verification |
| G | `surface_gradient` of `v0 + w x r`, oblique `w`, on every wall face: `G e = w x e` and `G n = 0`, relative; of a translation | `<= 1e-12`; exactly 0 | tolerance table, only rounding separates the two | `2e-15` | 500 | code verification |
| H | the load of every face of a turning, a translating and a resting cylinder in a fluid with noise in the cells against D1's formula, relative | `<= 1e-12` | tolerance table, only rounding separates the two | `5e-16` | 2000 | code verification |
| B | a flat wall sliding over a linear shear flow: the option against the default, relative | `<= 1e-12` | tolerance table, only rounding separates the two | `0` | 1 | code verification |
| K | the load before the first step is the default's; after checkpoint, step and restore it is that of the checkpoint, and the repeated step's | equal bits | tolerance table, bit identity | equal | 1 | code verification |
| V | a vector of the wrong length (points, wall gradients) and an unknown patch are refused by name | each | rule of the function's siblings (ADR 0256) | refused | 1 | code verification |
| D | default: face loads and generalised forces of 16 steps, rotation and transverse, against the hash of the unchanged code (one machine, ignored test) | equal hash | tolerance table, bit identity | equal | 1 | unchanged default output |
| X0 | `baseline_hashes`, `aerodamp_wall_mode_f1050`, `cosim_case_f444`, the cosim and body-force tests of `rcfd-fv` and `rcfd-post`, unit tests of the touched crates, `docs_site`; no file edited | pass | tolerance table, bit identity | pass | 1 | unchanged default output |

Negative control NC1: the default on F's own flow must miss the imaginary part by at least `5e-2` (ADR 1265: `7.77e-2`). In H the default must
differ from the option by at least `1e-6` of the load in each of the three cases.

| mutation | expected to be caught by |
|---|---|
| MU1 `WallVelocity` evaluated with the owner cell (**committed** as `wall_velocity_stress_f1246.mutation.patch`) | F |
| MU2 the edge normal `n x e` instead of `e x n` | F, G, H |
| MU3 the point velocity not divided by `dt` | F |
| MU4 the point velocity left out of `restore` | K |
| MU5 the normal derivative left out of the gradient | F, FT, H, B |
| MU6 the default is `WallVelocity` | F (the assertion on the default), D |

## Decision rule

**Done** if every row meets its limit in the one registered run, NC1 holds and every mutation is caught. **Partial** if a limit is
missed with a recorded number or met only after an amendment. No clause claims agreement with a measured case.

## Not covered

A wall that moves over a fixed mesh (a spinning wall by its boundary condition), body motions, force reports, the `.vtp`
wall shear (D3); a turbulent wall viscosity, which `patch_face_forces` does not take either; the first-order error of the one-sided
normal difference, which remains; walls whose faces are not plane.
