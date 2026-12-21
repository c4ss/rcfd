# ADR 1258: F-1070 registration: a named motion drives a rigid or smoothed dynamic mesh

Status: **REGISTERED 2026-12-21, written before any code of F-1070 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1070-motion-dynamic-mesh.md` and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1070-motion-dynamic-mesh`, base 9a7278cef, scratch folder
`E:/projects/cfd/w49i-work/f1070-motion-dynamic-mesh-scratch`. The part is the whole item.

Size (agent): done; 0; 1; 1; 600000

(Expected done; no further registration; one heavy run, the falling block; one question for the maintainer, below; about
600 000 bytes read.)

## What was read

AGENTS.md, the rules and the brief, whole. The entries of F-1070, F-1069, F-1065, F-350, F-290, F-1067, F-1071, F-1072 and
F-1224 in `docs/roadmap.json`. ADR 0941 (its decisions, data model and catalogue rows on motions), ADR 1241 (design, table,
addenda). The code: `crates/rcfd-api/src/motions.rs` and `dynmesh.rs`, `crates/rcfd-fv/src/motion_mesh.rs` (sources,
`step_explicit`, `MovingMesh`), `fsi.rs`, `region_dof.rs` (to line 630 and `with_connectors`), `sixdof.rs` (the body and its
integrators). The tests `sixdof_flow_f244.rs`, `strong_fsi_f251.rs` (its set-up), `strong_coupling_case_f350.rs` (its case
and library run), `motion_mesh_bits_f1065.rs`, `motions_connectors_f1069.rs` (refusals and keys).

The added inertia of the hinged plate is derived below from first principles; no source is cited for it.

**F-350's gap.** It is partial because its status is the maintainer's word (ADR 0266 Q1), and Newmark (Q3) and resting
patches (Q4) are not covered by the strong coupling. No clause of F-1070 needs either: the strong coupling itself is in
the tree and reproduces ADR 0250. No clause is recorded as not met for it.

## Design

### Keys

```toml
[motions.piston]
kind = "solved"
dofs = ["translation"]        # new value; empty or ["rotation"] as before
axis = [1.0, 0.0, 0.0]
origin = [0.01, 0.0, 0.0]     # the reference point (centre of mass) at t = 0
inertia = 0.2                 # the DOF's inertia: the mass in kg of a translation, kg m^2 of a rotation

[connectors.spring]
type = "spring"
a = "piston.translation"      # a linear spring, N/m and m
stiffness = 9.47

[dynamic_mesh]
enabled = true
region_motion = "piston"      # new
moving_patches = ["xmin"]
deformation = "smoothing"

[dynamic_mesh.region_coupling]  # new, optional; absent = loose (explicit)
scheme = "strong"
```

1. `dynamic_mesh.region_motion` (string, empty = as before; left out of the hash and of the written text while empty) names a
   motion that moves `moving_patches`: a prescribed rotation, a solved rotation or a solved translation.
2. `[dynamic_mesh.region_coupling]` is an optional table with the keys of `[dynamic_mesh.six_dof.coupling]` (ADR 0266,
   ADR 0269), the same schema function and the same checks; `added_mass` is in the unit of the motion's `inertia`.
3. **No new key goes under `motions.*` or `connectors.*`.** The test `k2_the_inventory_holds_the_new_keys` of
   `motions_connectors_f1069.rs` fails on any inventory row of those two tables that is not in its list, and an existing
   test is not edited. That is why the coupling's numbers are a table of the technique, why `inertia` holds the mass of a
   translation (as `DofSpec::inertia` does) and why a translation has no initial-speed key: it starts at rest, at `origin`.
   See the open question.
4. The position of a translation is the coordinate of its reference point along the unit axis `a`: it starts at
   `q0 = a . origin`, and the reference point is `(origin - (a . origin) a) + q a`. A spring's `rest` is therefore such a
   coordinate, as `six_dof.rest_position` is. The moment of the fluid load is taken about the reference point, as a six-DOF
   body's is about its centre of mass.
5. A motion has one DOF. Rotation and translation together, and six free DOFs, stay with `six_dof`.
6. `region` of the motion must be empty: the dynamic mesh moves its `moving_patches`, not a cell zone. `force_patches` of the
   motion names the loading walls; empty = `moving_patches`.

### One model

`six_dof` stays, its keys and its bits unchanged. Both now go through one model: a `MotionSource` (F-1065) and, when strong,
one sub-iteration loop. `rcfd_fv::motion_mesh` gains `SolvedTranslation` (the translation counterpart of `SolvedRotation`).
`rcfd_fv::fsi::strong_step_with` keeps its signature; its loop moves into `strong_step_motion`, which asks a closure for the
mesh points and the moment point of a trial load, so that a body and a solved DOF share it operation for operation.

A six-DOF table with one free DOF is a motion with connectors to ground: `mass` to `inertia`; `position` to `origin`;
`stiffness`, `rest_position` and `damping` on the free axis to a spring and a damper; the weight `m g` on that axis to a
constant connector; the torsional spring and damper to a spring and a damper.

### Why the bits can be equal

`Body::accel` for a translation is `(1/m) ((m g + F) - (k (x - r) + c v))`; `DofSystem::accel` is `(sum_c L_c + F) / m` with
`L = -k (d - r)`, `-c v` and the constant. For a spring alone, a constant alone, or a spring with a damper the sums are the same
floating-point operations up to the commutation of an addition, and the Runge-Kutta combination is the same. What differs is
`f (1/m)` against `f/m`. So a translation of `DofSystem` takes `f (1/m)`; no case in the tree could reach a translation
before (ADR 1241 refuses it), and a rotation keeps `f/I`, which is also what `Body` does. The map of the points is
`Placement::map_point` with the identity orientation, which is what `Body` uses.

With both a weight and a spring the order of the additions differs and equality is only to round-off. No registered case has
both.

### Refusals

Each with the key: `region_motion` with `motion = "six_dof"` or with any key of `[dynamic_mesh.six_dof]` set (at
`dynamic_mesh.region_motion`, naming `six_dof`); an unknown or a fixed motion; the compressible solver, layering or remeshing;
no moving patch under a solved motion; a displacement or rotation expression beside `region_motion` (at that key); a region
that is not empty (at `motions.<n>.region`); an unknown force patch (at `motions.<n>.force_patches`, when the run is built);
`region_coupling` without `region_motion`, with a prescribed motion, or strong with resting patches; its numbers as ADR
0266 D3; both DOFs, or a prescribed translation (at `motions.<n>.dofs`); `inertia_from` or `initial` on a translation;
`[motions.<n>.coupling]` beside a strong `region_coupling` (at `dynamic_mesh.region_coupling.scheme`). A translation on
`[mesh.sliding]` stays refused at `motions.<n>.dofs`.

## The hinged plate

A flat plate of height `H` and width `W` stands at `x = 0`, hinged at its foot (the axis `z` through the origin), and closes a
channel `0 < x < L`, `0 < y < H` of fluid at rest. The side walls are slip planes, the end `x = L` is held at `p = 0`. A
torsional spring `K` acts on the hinge, the plate's own inertia about it is `I`.

For small angles and a thin boundary layer the flow is a potential `phi`. With the plate's angle `theta` (counter-clockwise),
`phi_x(0, y) = -theta' y`, `phi_y = 0` at `y = 0, H`, `phi = 0` at `x = L`. With

    y = H/2 - sum_{n odd} b_n cos(k_n y),   k_n = n pi/H,   b_n = 4 H/(pi^2 n^2)

the solution is `phi = -theta' [ (H/2)(x - L) - sum b_n cos(k_n y) sinh(k_n (x - L))/(k_n cosh(k_n L)) ]`. With `p = -rho phi_t`
the moment of the fluid on the plate is `-I_a theta''`:

    I_a = rho W [ L H^3/4 + (H/2) sum_{n odd} b_n^2 tanh(k_n L)/k_n ],      omega = sqrt(K/(I + I_a)).

Numbers: `H = L = 0.2`, `rho = 1`, `W = lx/nx = 0.01` (the thickness `box_2d` gives): `I_a = 4.41860662485502e-6 kg m^2`, of
which the uniform column is 90.5 % and the series 9.5 %. `I = I_a/4` (the mass ratio 4 of F-350, where the explicit coupling
grows by `sqrt(4/2)` per step), `K = (2 pi)^2 (I + I_a)`, so the period is 1.

Arithmetic done beforehand: a cell-centred Laplace solution of this problem in a separate script (conjugate gradients, uniform
`n x n`) gives `I_a` high by 7.5e-4, 2.0e-4, 5.0e-5 and 1.2e-5 for `n` = 10, 20, 40, 80: second order to the series. No
solver run was made.

What the closed form leaves out, as shifts of `omega`: the plate starts at `theta_0 = 0.005` on a mesh built for that pose, so
the mean column is shorter by `2 H theta_0/(3 L)` = 0.33 %, `+0.13 %`; the Stokes layer on the plate at `nu = 1e-6`,
`delta/L = 2.8e-3`, `-0.04 %`; the time step, which gave `+0.5 %` on ADR 0250's piston at `T/100`. Estimate of the measured
ratio: 1.006.

The mesh is `box_2d` 20 x 20 graded 4 towards the walls, smoothed with F-290's `inverse_volume` (exponent 1). Strong
coupling: Aitken, `added_mass = I_a`, tolerance 1e-8, `moment_scale = K theta_0`, `force_scale = K theta_0/H`, cap 20. Runs of
6.5 periods at `T/100` and `T/200`.

## Checks

The new test file is `crates/rcfd-api/tests/region_motion_f1070.rs`. "Bits" are the bit patterns, after every step, of
velocity, pressure, face flux and mesh points, and of the body's position and velocity on its axis against the motion's.

The falling block of F-244 is the mesh and numbers of ADR 0211 (amendment 1: `dt = tau/40`, `10 tau`), built by that test's
construction and read as a native mesh file. The tree's six-DOF table has no buoyancy hook, so the net weight
`(M - rho V_b) g` is entered as `gravity`; the run that is compared is that six-DOF case.

| Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| P1 falling block, the first 10 steps, `six_dof` case against motion and constant connector: bits | equal | acceptance ("give their runs bit for bit"); tolerances row 1 | equal | exact | code verification |
| P1h the same, the whole run of 400 steps (heavy record) | equal | as P1 | equal | exact | code verification |
| P2 spring-mounted piston of F-244 (`M` = 0.2, loose, `T/100`, 650 steps): bits | equal | as P1 | equal | exact | code verification |
| P3 strongly coupled piston of F-251 (mass ratio 4, ADR 0250's settings, `T/100`, 1150 steps): bits and the coupling records | equal | as P1 | equal | exact | code verification |
| P3k P3 with the fixed factor and every other coupling key away from its default (ADR 0266 E2), 40 steps | equal | as P1 | equal | exact | code verification |
| P0c P2 with the motion's stiffness one ulp larger | the bits differ | negative control of P2 | differ | exact | code verification |
| E1 rigid mesh, a solved rotation with torsional spring and damper against `six_dof` `about_axis`, loose, 30 steps: fields and points, relative | `<= 1e-8` | tolerances row 2 (the same discrete problem by two routes) | 1e-12 | 1e4 | code verification |
| E2 rigid and smoothed mesh, a prescribed `angle_expression` against `rotation_angle_expression`, 30 steps: bits | equal | acceptance ("drives the moving patches of a rigid or smoothed dynamic mesh by a motion"); row 1 | equal | exact | code verification |
| F1 `force_patches` of the motion: P2's piston loaded by `xmax` only against `six_dof.force_patches = ["xmax"]`, 20 steps: bits; and the run differs from P2's | equal; differs | acceptance (a motion of `motions.<name>`); row 1 | equal | exact | code verification |
| H1 hinged plate at `T/100`: `abs(omega_m/omega - 1)` | `<= 0.02` | acceptance of F-350 ("omega within 2 percent"), whose coupling and mass ratio this is; the item asks for a registered limit | 0.006 | 3.3 | code verification |
| H2 `abs(omega(T/200) - omega(T/100))/omega(T/100)` | `<= 5e-3` | acceptance of F-350 ("dt halving within 0.5 percent") | 1e-4 | 50 | solution verification |
| H3 largest ratio of same-side turning points, both runs; crossings; every step converged | `<= 1 + 1e-3`; `>= 6`; all | acceptance of F-350 ("no growth of same-side turning points"), ADR 0211 B5, B6 | 0.93 | 1.08 | code verification |
| H4 the fluid moment about the hinge at every step, reduced to `-sum(M theta'')/sum(theta''^2)` over `I_a` | recorded, no limit | acceptance ("the moment of the fluid recorded") | 1.0 | none | code verification |
| Hc `omega_m` against the plate's frequency without fluid, `sqrt(K/I)` | misses by `>= 0.08` | negative control of H1; ADR 0211 BN1 | 0.55 | 6.9 | code verification |
| R1 `region_motion` with `motion = "six_dof"`; with a key of `[dynamic_mesh.six_dof]` | refused by `Case::parse_toml` at `dynamic_mesh.region_motion` with its line, the message naming `six_dof` | acceptance ("refused with the key") | refused | exact | code verification |
| R2 every other refusal of the design, one fault each | refused at the path the design names | acceptance (the keys); ADR 0941 MO002, MO003, MO006 | refused | exact | code verification |
| Rc the texts of R1 and R2 without their faults | no diagnostic | negative control of R1, R2 | loads | exact | code verification |
| K1 `Case::new()`: the written text has neither new key, `region_coupling` is optional | as stated | acceptance ("every new key is optional") | as stated | exact | unchanged default output |
| K2 the regenerated inventory against the base's: rows removed or changed; rows added | none; `case:dynamic_mesh.region_motion` and `case:dynamic_mesh.region_coupling.*` only | acceptance ("gains only the new keys"); rule 3 | 0; 10 | exact | unchanged default output |
| H `case_hashes_w48u`, `w48v_case_hashes`, unedited | pass | acceptance ("keeps its bits and its case hash") | pass | exact | unchanged default output |
| B `motion_mesh_bits_f1065`, unedited | equal hashes | acceptance ("generator meshes give identical results"; the six-DOF table stays) | equal | exact | unchanged default output |
| BH `baseline_hashes`, unedited | pass | rule 3 | pass | exact | unchanged default output |
| X existing files, unedited: rcfd-api `dynamic_mesh`, `strong_coupling_case_f350`, `strong_coupling_force_floor_f437`, `wall_pressure_case_f358`, `wall_pressure_defaults_flip`, `force_reports_moving_wall_f440`, `inverse_volume_f290`, `motions_connectors_f1069`, `solved_rotation_f1066`, `motion_mesh_f1065`, `set_inertia_f1068`, `sliding_case_f303`, `sliding_named_interface_f1031`, `case_schema_page`, `schema_defaults_f834`, `rules_w19c`, every `feature_registry_*`; rcfd-fv `region_dof_f1062`, `_f1063`, `_f1064`, `strong_fsi_f251`, `sixdof_coupled`, `sixdof`; every test of rcfd-mcp; `--lib` of rcfd-fv and rcfd-api; rcfd-cli `docs_site`; the Studio unit tests | pass (heavy ignored records not run) | rules 3 and 7 | pass | exact | unchanged default output |

### Mutations (rule 16)

On the worktree, the file restored after each. MU1 is committed as `crates/rcfd-api/tests/region_motion_f1070.mutation.patch`.

- MU1 a translation of `DofSystem` divides by the mass (`f/m`): P2 expected.
- MU2 a translation starts at 0 in place of `a . origin`: P2, P3 expected.
- MU3 `region_coupling.scheme = "strong"` is run loose: P3, H1 expected.
- MU4 the refusal of `six_dof` is dropped: R1 expected.
- MU5 the relaxation of the strong coupling starts from 1 (`added_mass` not read): P3 expected.
- MU6 the motion's `force_patches` is not read: F1 expected.
- MU7 the solved rotation is given no fluid load: H1 expected.

## Decision rule

Done when every row with a limit is met. Partial when a row that carries an acceptance clause (P1 to P3k, E1, E2, F1, H1 to H4,
R1, R2, K1, K2, H, B, BH, X) misses or is not run; a miss is kept as a `*_known_miss` test with its limit and diagnosed. A
failed negative control leaves its check unproven and the item partial. Todo if a motion cannot drive the mesh at all.

The inventory edit is its own commit; the maintainer's standing answer of 2026-12-17 covers it if K2 holds.

## What is not covered

Two DOFs in one motion, six free DOFs, an initial speed of a translation, a prescribed translation (the displacement
expressions do that), Newmark, resting patches with the strong coupling, the compressible solver, layering, remeshing. The
history file (F-1072). The sub-iterated sliding rotor (F-1067). A plate immersed on both sides. The plate check is linear in the
angle: large angles are not checked.

## Open question, stated beforehand

Better names for a translation's data (`mass`, `initial.position`, `initial.velocity`) and the coupling under
`[motions.<n>.coupling]`, as ADR 0941 drew it, need new rows under `case:motions.*`, and so an edit of the list `ROWS` of
`motions_connectors_f1069.rs`. The design avoids them. The question goes to the maintainer in the results.

## Amendment 1 (2026-12-21): the case text of P1 and P1h, before any step of either

In the first run of the test file P1 stopped in `Simulation::new`: "no boundary condition for mesh patch 'block'", and the
same for `left`, `right`, `bottom` and `top`. A mesh file, unlike a generator, needs every patch named in the case, and the
text I wrote for the block had no `[boundaries]`. No step was taken and nothing was measured. The registered set-up (the mesh
and numbers of ADR 0211, whose five walls are no-slip) is not at fault, only the text that carries it, so P1 and P1h get the
five entries `velocity = "fixed"` in place, with no second test kept. No limit changes. P1h had not been run.
