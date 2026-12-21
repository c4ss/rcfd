# ADR 1263: F-1224 registration: a turning wall on the shaft of a solved rotation

Status: **REGISTERED 2026-12-21, written before any code of F-1224 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1224-turning-wall-solved-motion.md` ([the brief](briefs/f1224-turning-wall-solved-motion.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch
`f1224-turning-wall-solved-motion`, base 9a7278cef, worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1224-turning-wall-solved-motion`, scratch folder
`E:/projects/cfd/w49i-work/f1224-turning-wall-solved-motion-scratch`. The part is the whole item.

Size (agent): done; 0; 0; 0; 400000

(Expected done; no further registration; no test over two minutes on the shared machine; no question that rule 6 must
leave open; about 400 000 bytes read.)

## The acceptance (F-1224, `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. A turning wall of [mesh.sliding.pressure] that a
> case assigns to a solved motion takes the motion's speed of the end of each step for its velocity and its pressure
> gradient, and its fluid torque is added to the motion's load; a turning wall not assigned keeps its constant
> wall_rotation_rate. Until that is built, a case that names a solved motion on a join with turning walls is refused at
> load naming the key. Checks: the refusal; on the annulus pair of ADR 1233 with the outer wall a turning wall assigned to
> the rotor, the rotor's steady speed under a constant torque against the closed form of two cylinders turning together
> within a registered limit; a case with turning walls and no solved motion keeps its bits.

## What was read

AGENTS.md, the rules (version 7) and the brief, whole. ADR 1233 whole, ADR 1241 to its results, ADR 1154 to its runs. The
code: `crates/rcfd-api/src/sim/sliding.rs` (whole), `crates/rcfd-api/src/motions.rs` (whole), `crates/rcfd-api/src/
wall_motion.rs` (whole), `crates/rcfd-fv/src/motion_mesh.rs` (lines 246 to 712), `rotor_wall_conditions` and
`turning_surface_gradients` of `crates/rcfd-fv/src/sliding.rs`, `face_loads` of `crates/rcfd-fv/src/sixdof.rs`. The tests
`sliding_pressure_keys_f1199.rs` (whole), the cases of `motions_connectors_f1069.rs`, `solved_rotation_f1066.rs` and
`motion_mesh_bits_f1065.rs`, `docs/process/tolerances.md`. No published source is needed: the closed forms are derived
below from circular Couette flow (ADR 0941 D10, ADR 1233). No vendor document was read.

## The closed forms

The annulus of ADR 1233: `R1 = 1`, `R2 = 2`, `L = 0.1`, `rho = 1`, `nu = 1`, symmetry ends. Steady circular flow is
`u = A r + B/r`; the wall stress is `mu r (u/r)' = -2 mu B/r^2`, so only `B` gives a torque. With the walls at
`Omega_1` and `Omega_2`, `B = (Omega_1 - Omega_2) R1^2 R2^2/(R2^2 - R1^2)`, and the fluid's torque on the inner wall is
`-c (Omega_1 - Omega_2)`, on the outer wall `+c (Omega_1 - Omega_2)`, with
`c = 4 pi mu L R1^2 R2^2/(R2^2 - R1^2) = 1.6755160819145563`.

**Two cylinders turning together** (`Omega_1 = Omega_2 = Omega`): `B = 0`, `u = Omega r`, and the fluid puts no torque on
either wall. Two consequences:

1. With symmetry ends nothing else resists the shaft. A constant torque `Q` alone therefore has **no steady speed**: it has a
   steady acceleration. Adding `d(rho u)/dt = rho Omega' r` over the fluid, the walls carry
   `I_f Omega'`, `I_f = rho pi L (R2^4 - R1^4)/2 = 2.356194490192345` (0.4712 of it by the inner and 1.8850 by the outer
   wall, from the profile `nu (g'' + g'/r - g/r^2) = r`, `g(R1) = g(R2) = 0`), so `Omega' = Q/(I + I_f)`. This is
   row SA; four fifths of the fluid's torque is the outer wall's, so it shows the load.
2. For a steady speed under a constant torque the shaft needs a load of its own. The literal clause of the acceptance is
   checked with a damper `b` from the shaft to ground: `I Omega' = Q - b Omega + T_1 + T_2`, and the steady speed is
   `Q/b`. With the outer wall at rest it is `Q/(b + c)`. This is row SD. The damper is an addition to the acceptance's
   words, forced by point 1; it is taken on the maintainer's standing instruction of 2026-11-11 (take the
   recommendation) and named in the report.

Rows SD and SA cannot tell a missing steady load of the outer wall, because it is zero there. **Only the outer wall on the
shaft** (`rotor_walls = "rest"`, `force_patches = ["outer"]`): `Omega_1 = 0`, the load is `-c Omega`, and the steady
speed is `Q/(b + c)`. This is row SO: `Q/b` if the wall follows and does not load.

## Probes and arithmetic done beforehand

No code of F-1224 existed. `model1d.py`, `est.py`, `probe_f1224.rs` and `probe.log` are in the scratch folder.

**The probe** steps the base's own tree with prescribed speeds on the mesh of the checks (200 steps). Both walls at 1 from
the rigid field: `T_1/c = -4.72e-4`, `T_2/c = -5.36e-4` (the exact values are 0), so the residual load is `-1.01e-3 c`.
Inner at rest, outer at 1, from the Couette field: `T_2/c = -1.01573`, an error of `1.57e-2`; by ADR 1233's derivation the
bound is `e_m = 3h/(4R)`, which is `2.34375e-2` on the outer wall too (`h = 1/16`, `R = 2`).

**The 1D model** (`u_t = nu (u'' + u'/r - u/r^2)`, 16 and 8 cells, implicit Euler, the load of the start of the step read
as `face_loads` reads it) is stable at every inertia tried from 0.3 up on this grid and on 64 and 32 cells. `I = 1` is taken,
as in ADR 1233's S2. It gives, before the probe's residual: SD `-6.5e-5` at step 500 (`9.96` time constants `(I + I_f)/b`
at step 400), SA `-6.52e-3`, SO `-3.34e-3` at step 600; the controls SDc `-8.96e-2`, SAc `1.43`.

## Design

**Assignment.** `[motions.<name>] force_patches` is the key that says which walls load a solved motion. Today it takes
rotor walls of the pair only. It now also takes a turning wall of `[mesh.sliding.pressure] turning_walls`: a turning wall
listed there is on the motion's shaft. `force_patches = ["inner", "outer"]` puts the hub and the outer wall on the shaft;
an empty list stays "the rotor walls". No key, no enum value and no default is added, so the schema, its inventory and the
case hashes are unchanged. (The alternative, a new key under `[mesh.sliding.pressure]`, would let a wall follow and not
load, or the reverse, which the item does not want.) Taken on the maintainer's standing instruction of 2026-11-11.

**Step 1, the refusal** (first code commit). `sliding::check` refuses a case whose `[mesh.sliding] motion` is solved and
whose `turning_walls` is not empty, at `mesh.sliding.pressure.turning_walls`, naming the motion. It is made at load
(`Case::parse_toml`), so it has the key's line.

**Step 2, the capability** (second code commit) replaces it.

- `SlidingJoin::with_shaft_walls(Vec<String>)`: walls at rest in space, without rotor faces, whose surface turns with the
  pose. In `step_data` of the annulus, after the rotor walls' conditions and the constant turning walls, each gets the
  velocity `omega a x (x_f - o)`, its tangential part on the facet, and `turning_surface_gradients` at `omega`, with
  `omega` the pose's speed (the end of the step), `a` and `o` the pair's axis and origin, on the step's new geometry.
  The angular acceleration adds `Omega' a x r` to the wall's acceleration, which has no part along the normal of a surface
  of revolution, so the gradient of ADR 1122 D2 needs no further term. `set_wall_speed` sets them as well. On a sector join
  (where the case tree refuses the pressure table) the step is refused. `rotor_walls = "rest"` concerns the rotor block's
  walls and does not stop a shaft wall.
- The tree: a turning wall in the solved motion's `force_patches` goes to `with_shaft_walls`, the others to
  `with_turning_walls` as before with their constant rate. `load` sums `force_patches` as before.
- Located errors at load for an assigned wall: `boundaries.<wall>.wall_rotation_rate` other than 0 (the speed is the
  motion's; a written 0 cannot be told from an absent one, as ADR 1241 choice 6), and `wall_rotation_axis` or
  `wall_rotation_origin` that is not the pair's axis (the comparison and the `1e-12` of ADR 1241). A patch in
  `force_patches` that is neither a rotor wall nor a turning wall stays an error when the run is built.

Without an assigned wall no line of the step runs that did not run before. Files changed: `crates/rcfd-fv/src/
motion_mesh.rs`, `crates/rcfd-api/src/sim/sliding.rs`, the doc text of `force_patches` in `crates/rcfd-api/src/motions.rs`,
`docs/case-schema.md`. F-1209 edits the axis handling of `sim/sliding.rs` at the same time; this item reads `pair_frame`
and does not change it.

## The cases

The case text of ADR 1233 (annulus `144 x 16 x 1` against `120 x 8 x 1`, `component_diagonal = "corrected"`, six
non-orthogonal correctors, `dt = 0.005`), run through the tree (`Simulation::step`), the outer wall
`velocity = "moving_wall"`, `wall_velocity_projection = "tangential"`, `turning_walls = ["outer"]`, a solved `rotor` with
`I = 1` and a `constant` connector `Q`, from rest unless stated.

- **SD**: `force_patches = ["inner", "outer"]`, `Q = 10 c`, a damper `b = 10 c`; 500 steps; steady speed 1.
- **SA**: `force_patches = ["inner", "outer"]`, `Q = c`, no damper; 400 steps; `a = (Omega_400 - Omega_300)/(100 dt)`.
- **SO**: `rotor_walls = "rest"`, `force_patches = ["outer"]`, `Q = 5 c`, a damper `b = 4 c`; 600 steps; steady speed 1.
- **IN**: `force_patches = ["inner", "outer"]`, no connector, `initial.angular_velocity = 1`, the field `u = r`; 50 steps.
- **SDc**, **SAc**: SD and SA without `force_patches` (the wall is not assigned and stays at its rate 0). **SOc**: SO with
  `force_patches = ["inner"]`.
- **B1**: `angular_velocity = 1`, `outer` at `wall_rotation_rate = 1`, `turning_walls = ["outer"]`, no motion. **B2**: the
  solved rotor (`I = 1`, `Q = c`), `outer` fixed, no pressure table. **B3**: B2 with `outer` a turning wall at
  `wall_rotation_rate = 0.5`, not assigned. 30 steps each. Their FNV-1a hashes of `u`, `p`, the face flux and the mesh
  points were recorded by the probe at the base 9a7278cef: `0x4bfa2b7cf5b04085`, `0xb72f029149ed49bb`,
  `0x545ded7e6b95e044`.

`Omega_n` is predicted by the test: before each step it reads the fluid torque on the loading walls with
`patch_force_moment` and advances `I Omega' = Q - b Omega + T_n` by one RK4 step of its own.

## Checks

`e_m = 2.34375e-2`; `1e-3` is row 3 of the tolerance table (a closed form exact for the continuum only).

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| R0 the refusal, at the first code commit: B3's text (a solved motion, `turning_walls = ["outer"]`) | `Case::parse_toml` gives one diagnostic, path `mesh.sliding.pressure.turning_walls`, the key's line, the message naming the motion | acceptance ("refused at load naming the key") | refused | exact | code verification |
| R0c B1 and B2 at the first code commit | load | negative control of R0 | load | exact | code verification |
| SD steady speed under a constant torque, both cylinders on the shaft: `abs(Omega_500 b/Q - 1)` | `<= 1e-3` | acceptance ("within a registered limit"); tolerances row 3 | `1.7e-4` | 6 | code verification |
| SA their steady acceleration without a damper: `abs(a (I + I_f)/Q - 1)` | `<= 1.65e-2` | acceptance ("its fluid torque is added to the motion's load"); `e_m I_f/(I + I_f)` | `6.5e-3` | 2.5 | code verification |
| SO the outer cylinder alone on the shaft: `abs(Omega_600 (b + c)/Q - 1)` | `<= 5.7e-3` | acceptance (as SA); `e_m c/(b + c) + 1e-3` | `3.3e-3` | 1.7 | code verification |
| X1 the explicit balance: in SD, SA and SO at every step the speed read from the outer wall's face velocities against the predicted `Omega_{n+1}`, over 1 rad/s | `<= 1e-12` | acceptance ("takes the motion's speed of the end of each step", "added to the motion's load"); tolerances row 2 | `1e-14` | 100 | code verification |
| X2 at every step of SD, SA and SO the largest `abs(u_b - Omega_{n+1} t(a x x_f))` over the faces of `outer`, `t` the tangential part, and in SD and SA the same on `inner` | `<= 1e-12` m/s | acceptance ("for its velocity"); tolerances row 2 | `1e-13` | 10 | code verification |
| X3 the pressure gradient: `SlidingJoin::step_data` at a pose of speed 0.7 gives on `outer` `dp/dn = 0.49 r_f` as a shaft wall and `0.25 r_f` as a constant turning wall at 0.5: relative difference | `<= 1e-12` | acceptance ("and its pressure gradient"; "keeps its constant wall_rotation_rate"); tolerances row 2 | `1e-15` | 1000 | code verification |
| IN a free shaft that starts at speed 1 in the rigid field: the largest `abs(Omega_n - 1)` over 50 steps | `<= 1e-3` | tolerances row 3 | `4.2e-4` | 2.4 | code verification |
| G the net interface flux over (1 m/s times the interface area) and the GCL residual at every step of SD, SA and SO | `<= 1e-10`, `<= 1e-12` | F-250 acceptance; ADR 1233 row G | `2e-14`, `2e-14` | 5000, 50 | code verification |
| R1 an assigned wall with `wall_rotation_rate = 0.5`; with `wall_rotation_axis = [1, 0, 0]`; with `wall_rotation_origin = [0.1, 0, 0]` | each refused by `Case::parse_toml` with that path and its line | design; ADR 1241 choice 6 and its axis checks | refused | exact | code verification |
| R2 `force_patches = ["inner", "zmin"]` | refused when the run is built, path `motions.rotor.force_patches` | ADR 1241 F1 | refused | exact | code verification |
| SDc, SAc, SOc | SD's, SA's and SO's measures `> 1e-3`, `> 1.65e-2`, `> 5.7e-3` | negative controls of SD, SA, SO | `9.0e-2`, `1.4`, `0.25` | 90, 87, 44 | code verification |
| B1 a turning wall and no solved motion; B2 a solved motion and no turning wall; B3 a turning wall not assigned beside a solved motion | the hashes recorded at the base | acceptance ("a case with turning walls and no solved motion keeps its bits"; "a turning wall not assigned keeps its constant wall_rotation_rate"); tolerances row 1 | equal | exact | unchanged default output |
| BH `cargo test -p rcfd-api --release --test baseline_hashes` | unchanged, passing | rule 3 | passing | exact | unchanged default output |
| E the existing files, unedited: `sliding_pressure_keys_f1199`, `motions_connectors_f1069`, `solved_rotation_f1066`, `motion_mesh_f1065`, `motion_mesh_bits_f1065`, `sliding_case_f303`, `sliding_sector_case_f711`, `sliding_named_interface_f1031`, `sliding_sector_named_interface_f1092`, `sliding_coincidence_f710`, `sliding_sector_coincidence_f730`, `sliding_planar_case_f729`, `sliding_swirl_report_f1203`, `case_schema_page`, `schema_defaults_f834`, `rules_w19c`, `docs_site`, and the `--lib` tests of `rcfd-fv` and `rcfd-api` | pass (heavy ignored records not run) | rule 3, rule 7 | pass | exact | unchanged default output |

R0 is measured once at the first code commit, in the new test file as it stands there. The capability removes the refusal,
so the second code commit takes R0's test out of that file and B3 takes its place; this is registered here because it is
the only test that changes between the two.

### Mutations (rule 16)

Each against the new test file `crates/rcfd-api/tests/turning_wall_shaft_f1224.rs`, the source restored after each.

- MU1 a shaft wall's velocity is not set in the step: SD, SA, SO, X1, X2 expected.
- MU2 the turning walls are left out of `force_patches` when the load is summed: SA, SO, X1 expected (SD's steady speed not).
- MU3 a shaft wall's pressure gradient takes the rate 0: X3 expected.
- MU4 `set_wall_speed` leaves the shaft walls at rest: IN expected.
- MU5 the shaft wall turns the other way: SD, SA, SO, X1, X2 expected.

MU1 is committed as `crates/rcfd-api/tests/turning_wall_shaft_f1224.mutation.patch`.

## Decision rule

Done when every row above is met. Partial when any row misses or is not run: the miss is kept as a `*_known_miss` test with
its limit and diagnosed. A failed negative control makes its check's row unproven and the item partial. If the refusal is
met and the capability cannot be built, partial with the refusal kept.

## What is not covered

Sector pairs (the case tree refuses `[mesh.sliding.pressure]` there). A run on a named interface pair: the tree takes the
same path with the entry's axis, and no registered run covers an assigned wall there. A turning wall that follows a
prescribed motion (its rate is known and is written as `wall_rotation_rate`). A turning wall on a second motion of the case
than the one `[mesh.sliding]` names. The sub-iterated coupling (F-1067).

## Addendum 1: results (2026-12-21)

Every run is in the release profile with `CARGO_BUILD_JOBS=2` and a target folder of this job. R0 and R0c were run at the
refusal commit fefec993c; every other row of the new test file `crates/rcfd-api/tests/turning_wall_shaft_f1224.rs` in one run at
the capability commit 4a8fff2d6 (10 tests, 108 s with four threads). No limit, check or set-up was changed after the
registration, and no existing test, golden or hash table was edited.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| R0 a solved motion with a turning wall, at fefec993c | refused, the key, its line, the motion | one diagnostic, `mesh.sliding.pressure.turning_walls`, line 19, naming `'rotor'` | met |
| R0c B1 and B2 at fefec993c | load | both load (and gave the base's hashes) | met |
| SD two cylinders turning together, `abs(Omega_500 b/Q - 1)` | `1e-3` | `1.649e-4` | met |
| SA their acceleration, `abs(a (I + I_f)/Q - 1)` | `1.65e-2` | `6.535e-3` | met |
| SO the outer cylinder alone, `abs(Omega_600 (b + c)/Q - 1)` | `5.7e-3` | `3.352e-3` | met |
| X1 the explicit balance, SD; SA; SO | `1e-12` rad/s | `5.3e-15`; `4.7e-15`; `5.6e-15` | met |
| X2 the walls at the speed of the end of the step, SD; SA; SO | `1e-12` m/s | `6.0e-14`; `6.2e-14`; `6.5e-15` | met |
| X3 the pressure gradient, on the shaft; constant rate | `1e-12` | `4.4e-16`; `2.2e-16` | met |
| IN a shaft that starts at speed 1 | `1e-3` | `1.06e-4` | met |
| G net interface flux; GCL, the largest of SD, SA and SO | `1e-10`; `1e-12` | `4.7e-14`; `1.9e-14` | met |
| R1 an own rate; another axis; another origin | refused, the path, its line | three refusals, each at `boundaries.outer.<key>`, line 33 | met |
| R2 `zmin` in `force_patches` | refused at the build, `motions.rotor.force_patches` | refused | met |
| SDc; SAc; SOc | `> 1e-3`; `> 1.65e-2`; `> 5.7e-3` | `8.96e-2`; `7.44e-1`; `2.50e-1` | met |
| B1; B2; B3 | the base's hashes | equal, three of three | met |
| BH `baseline_hashes` | passing | 3 passed, 1 ignored | met |
| E the existing files, unedited | pass | all pass: `sliding_pressure_keys_f1199` 7, `motions_connectors_f1069` 25, `solved_rotation_f1066` 13, `motion_mesh_f1065` 4, `motion_mesh_bits_f1065` 9, `sliding_case_f303` 7 (and 2 in rcfd-cli), `sliding_sector_case_f711` 5 (2), `sliding_named_interface_f1031` 8, `sliding_sector_named_interface_f1092` 7, `sliding_coincidence_f710` 1 (3 in rcfd-fv), `sliding_sector_coincidence_f730` 2, `sliding_planar_case_f729` 7 (2), `sliding_swirl_report_f1203` 5, `case_schema_page` 2, `schema_defaults_f834` 1, `rules_w19c` 8, `docs_site` 2, rcfd-fv lib 117, rcfd-api lib 161 (ignored records not run) | met |

The estimate of SAc (`1.4`) was wrong: it is the 1D run in which the resting outer wall's torque still loads the shaft. The
tree's case loads the shaft with the hub alone. The control holds by a factor of 45.

Mutations, each against the new test file without its three control runs, the file restored after each:

- MU1 (a shaft wall's velocity not set): caught by SD, SA and SO, at X1 (`4.1e-2` rad/s in SO).
- MU2 (the turning wall left out of the load): caught by SA and SO, and by SD's X1 (`4.6e-2` rad/s), whose steady speed
  alone would not have shown it.
- MU3 (the pressure gradient at the rate 0): caught by X3 (`1.0`) only; the speeds of SD, SA and SO move by less than
  `1e-4`.
- MU4 (`set_wall_speed` leaves the shaft walls at rest): caught by IN (`8.1e-1`).
- MU5 (the shaft wall turns the other way): caught by SD, SA, SO and IN.

Five of five were caught. In a mutated run X1 is asserted before the speed's own limit, so the speed's assertion is not
reached there. MU1 is committed as `crates/rcfd-api/tests/turning_wall_shaft_f1224.mutation.patch`.

`rustfmt --check` passes on the 785 tracked `.rs` files of rcfd-fv and rcfd-api. `cargo clippy -p rcfd-fv -p rcfd-api
--release --all-targets -- -D warnings` is clean. `git apply --check` passes on all 354 tracked `*.mutation.patch` files.
`python scripts/process_report.py --check` names one thing, left to the lead: `docs/adr/index.md` is not current.

After the registered run one line of code moved: the committed patch of `sliding_pressure_keys_f1199` no longer applied,
because this item had shortened the lines beside its hunk in `pressure_keys`. Those lines were put back as they were on the
base. On the final code the new file and `sliding_pressure_keys_f1199`, `motions_connectors_f1069`,
`motion_mesh_bits_f1065` and `baseline_hashes` were run again: all pass, and every number printed by the new file is that
of the table.

Deviations. The steady speed of the acceptance is measured with a damper on the shaft, because two cylinders turning
together have no steady speed under a constant torque alone (section "The closed forms"); SA checks the case without it.
Mutations ran on the worktree with the file restored after each, not on a copy. After the registered run one comment of
`motion_mesh.rs` was re-wrapped. No reference-data fragment is added: the closed forms are derived above.

Not run: nothing registered. A run with an assigned wall on a named pair was registered as not covered.

Schema: no key, enum value or default is added, so the inventory and the hash tables are unchanged. The doc texts of
`motions.*.force_patches` and `mesh.sliding.pressure.turning_walls` gained a sentence each.

Size (actual): done; 0; 0; 0; 400000

Decision by the registered rule: **done**. Every row is met, and every control fails its check as it must.

### Open questions for the maintainer

None.

### For the lead: roadmap entries

> status: done

> ADR 1263, 2026-12-21, done: a turning wall of [mesh.sliding.pressure] that the solved motion of [mesh.sliding] names in its force_patches is on the shaft: it takes the motion's speed of the end of each step for its velocity and its pressure gradient, and its fluid torque loads the motion (SlidingJoin::with_shaft_walls; no key is added); on the annulus pair of ADR 1233 two cylinders turning together under a constant torque with a damper on the shaft reach the balance speed within 1.7e-4 (limit 1e-3; without a load of its own the shaft has no steady speed, and its acceleration is Q/(I + I_f) within 6.5e-3, limit 1.65e-2), the outer cylinder alone reaches its Couette balance within 3.4e-3 (limit 5.7e-3), a rate of its own or another axis on such a wall is refused at load with the key and the line, and a turning wall that is not assigned and cases without a solved motion keep their bits.

The same entries are in `docs/roadmap/proposals/1263-F-1224.json`, which passes
`python scripts/roadmap_proposals.py check docs/roadmap/proposals/1263-F-1224.json`.
