# ADR 1232: F-1065 registration: one interface from a motion source to the mesh techniques

Status: **REGISTERED 2026-12-16, written before any code of F-1065 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), a background agent of the lead. It answers the lead's brief given in the
prompt that started this agent (no file under `docs/adr/briefs/` was written for it) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1065-motion-to-mesh-interface`,
base 58195c682dcd55aa348c7f153d64885ba8959bce (the lead's batch 4, not yet on `origin/main`; this branch is stacked on it),
worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1065-motion-to-mesh-interface`, scratch folder
`E:/projects/cfd/w49i-work/f1065-motion-to-mesh-interface-scratch`. The part is the whole item.

Size (agent): done; 0; 0; 0; 450000

(Expected done; no further registration; no run over two minutes on the shared machine; no question that rule 6 must leave
open is foreseen; about 450 000 bytes read.)

## What was read

AGENTS.md and the rules (version 6), whole. The entries of F-1065 and of its deps and dependants in `docs/roadmap.json`
(F-063, F-229, F-250, F-290, F-303, F-711, F-1062, F-1066, F-1069, F-1072, F-1074, F-1082), with their acceptance and gap.
ADR 0941 (the scoping record) in the parts that bind this item: decisions D1 to D10, the item table and the acceptance texts
of the library, case-tree and results items. The code: `crates/rcfd-api/src/sim/sliding.rs` (whole), `crates/rcfd-api/src/
dynmesh.rs` (lines 660 to 1412: the drive, `DynMesh`, its step, strong step and compressible geometry),
`crates/rcfd-fv/src/fsi.rs` (`strong_step_with`, lines 255 to 400), `crates/rcfd-fv/src/sixdof.rs` (`Body`, `map_point`,
`advance`, `patch_force_moment*`), `crates/rcfd-fv/src/region_dof.rs` (the public items of F-1062: `DofSystem`,
`map_point`, `generalized_loads`, `advance`), `crates/rcfd-fv/src/sliding.rs` (`SlidingStep`, `gcl_residual`), the public
items of `crates/rcfd-fv/src/sliding_periodic.rs`, `crates/rcfd-fv/src/ale.rs` and `smoothing.rs` by signature. The tests
`crates/rcfd-api/tests/sliding_sector_case_f711.rs` (the case text, the per-step measures and the library loop LibLoop),
`sliding_case_f303.rs` (its limits), `dynamic_mesh.rs` and `tree_wiring_f259.rs` (case texts). The limit rows of ADR 0637
(M1) and ADR 0646 (M1, U2s) and `docs/process/tolerances.md`.

No published source is needed beyond those the techniques already cite (ADR 0033, ADR 0216, ADR 0634, ADR 0646): the
interface moves no new physics; it routes the angle, the speed and the rigid map that today's code computes inline. No
vendor document was read.

## What touches this item from the partial deps

- **F-250** (partial). Its gap's known misses are the interface mass `1.51e-10` against `1e-10` with two non-orthogonal
  correctors (met with six) and continuity `1.8e-9` to `1.7e-8` against `1e-9`. Both touch this item: the checks M1 and M2
  below run with six non-orthogonal correctors, as ADR 0637's and ADR 0646's M1 did, and continuity is recorded, not
  limited, because the acceptance names the interface mass and the GCL only. The planar slider (periodic only) and the
  sector on a named pair (F-1092) do not touch it: the planar slider stays on its own loop (below).
- **F-303** (partial). The known miss NA2c (a negative control of the non-axisymmetric check) does not touch this item.
  Its limits do: laminar piso or pimple with Euler and no restart are the limits of every sliding run through the interface.

## Design

One module `crates/rcfd-fv/src/motion_mesh.rs` (ADR 0941 D3). Nothing in it is a case key; the case tree keeps its keys
and its refusals, and selects the sources below from the keys it has today.

### Types

- `FluidLoad { force: Vec3, moment: Vec3 }`: the force of the fluid on the motion's wall patches and its moment about a
  point the source names.
- `Turn { angle, speed, acceleration }`: the rotation about the motion's axis at the end of the step [rad, rad/s, rad/s^2].
- `RigidMap`: where an initial point is at the end of the step, in the two forms the code computes today, each with the
  same operations in the same order as now so that the bits are kept:
  `AxisAngle { origin, axis, angle, translation }` gives `origin + R(axis, angle) (p0 - origin) + translation`
  (`DynMesh::map` of the prescribed drive, `crates/rcfd-api/src/dynmesh.rs:1156-1167`; a sliding rotor with translation 0);
  `Body { x0, r0, x, r }` gives `x + r (r0^T (p0 - x0))` (`Body::map_point`, `crates/rcfd-fv/src/sixdof.rs:327-332`).
- `Pose { turn: Option<Turn>, map: RigidMap }`: a six-degree-of-freedom body gives its map alone (`turn = None`): its
  rotation is not a scalar about one axis, and the translation and free rotation of a solved motion are "later" in ADR
  0941 D1 and D3.

### The motion source

```rust
pub trait MotionSource {
    fn moment_point(&self) -> Vec3;
    fn needs_load(&self) -> bool;
    fn trial(&mut self, t: f64, dt: f64, load: FluidLoad) -> Result<Pose, String>;
    fn accept(&mut self);
}
```

`trial` gives the pose of the end of the step from `t` to `t + dt` from the fluid load of the trial step, starting every
time from the state accepted last: a second `trial` of the same step is the restore of a sub-iteration. `accept` makes the
last trial the state of the end of the step. `needs_load` is false for a prescribed source, which the driver then gives a
zero load without computing one (so a prescribed run does no work it did not do before).

Two sources are built here:

- `Prescribed`: an angle function `theta(t)` and a translation function `d(t)` (closures, so the case tree passes its
  compiled expressions and the library has no expression type of its own), about an `origin` and `axis`. `trial` takes
  `t1 = t + dt` and gives `angle = theta(t1)`, `translation = d(t1)`. Its speed is a constant `omega` when built by
  `Prescribed::constant_speed(origin, axis, omega)` (with `theta(t1) = omega * t1`, the operation of
  `crates/rcfd-api/src/sim/sliding.rs:749` and `:802`), else the secant `(theta(t1) - theta(t)) / dt` (the mean speed of
  the step, which is the speed of the swept volume the GCL closes), and its acceleration 0 for the constant speed, else the
  difference of the step's secant and the accepted one over `dt` (first order; 0 on the first step).
- `BodyMotion`: F-229's `Body` with its integrator. `moment_point` is the body's accepted position (the reference of
  `patch_force_moment` in `DynMesh::step`, `dynmesh.rs:1287` and `:1291`). `trial` sets the body's state back to the
  accepted one, advances it by `Body::advance(dt, integrator, (force, moment))` and gives `RigidMap::Body` of the advanced
  state; `accept` keeps the advanced state.

A solved source over F-1062's `DofSystem` is not built here (F-1066 builds it; see "What each dependant gets").

### The mesh technique

```rust
pub trait MeshTechnique {
    fn step_data(&mut self, s: &mut PimpleSolver, pose: &Pose, dt: f64) -> Result<StepData, String>;
    fn load(&self, s: &PimpleSolver, about: Vec3) -> Result<FluidLoad, String>;
    fn accept(&mut self);
}
pub enum StepData { Sliding(..), PeriodicSliding(..), Moved(..) }
impl StepData { pub fn run(self, s: &mut PimpleSolver, dt: f64) -> Result<StepInfo, String>; }
```

`step_data` builds the mesh at the pose, the step data from the current mesh to it and the conditions of the moving walls
(on `s.u`, as today), and keeps the new mesh as pending; `StepData::run` is the flow step on that data
(`step_sliding`, `step_sliding_periodic` or `step_ale_with_walls`); `accept` makes the pending mesh current. A second
`step_data` before `accept` starts again from the current mesh (the restore of a sub-iteration on the technique's side; the
flow's restore is the caller's, by the pattern of `fsi::strong_step_with`). `load` is the force and moment on the motion's
wall patches.

The techniques:

- `SlidingJoin`: the annulus pair (`SlidingInterface::mesh_at(angle)`, `sliding_step`, `rotor_wall_conditions`) and the
  sector pair (`PeriodicSlidingInterface::mesh_turned(angle)`, `periodic_sliding_step` or `_coupled`,
  `periodic_rotor_wall_conditions`), the cell zone `rotor`, the non-orthogonality refusal with today's message, the rotor
  walls at the pose's speed (or at rest), the record of the step (angle, interface flux, GCL, non-orthogonality, image,
  flux residual) as today. Its angle is the pose's `turn.angle` about the pair's own axis; a pose without a turn is refused.
  The planar slider of F-729 (a translation) stays on its own loop in `sim/sliding.rs`: it is neither the annulus nor the
  sector, and a translating pose is later (ADR 0941 D1).
- `MovingMesh`: the rigid and smoothed dynamic mesh: the initial mesh mapped by the pose's map (rigid), or the moving
  patches' displacements by the map and `smooth_displacement` (smoothed), `move_mesh`, `set_follow_conditions`,
  `set_rest_conditions`, the wall gradients kept for the next load; `load` is `patch_force_moment` or
  `patch_force_moment_wall_gradient` by the case's wall pressure, as `DynMesh::step` does now.

`step_explicit(source, technique, s, dt)`: the load of the start of the step (when the source needs one), `trial`,
`step_data`, `run`, both `accept`s. This is today's order in `SlidingRun::step` and `DynMesh::step` (`dynmesh.rs:1276-
1310`).

### The case tree

`SlidingRun` (annulus and sector) holds a `SlidingJoin` and a `Prescribed::constant_speed` source of
`mesh.sliding.angular_velocity` about `+z` (or the named pair's axis) and steps by `step_explicit`. `DynMesh` holds a
`MovingMesh` and a `Prescribed` (its expressions) or a `BodyMotion` source; its loose step is `step_explicit`. Its strong
step (F-350) keeps `fsi::strong_step_with` and its iteration, whose point function becomes the technique's points of
`RigidMap::Body` of the trial body: the bits pass through the interface's map and technique; the sub-iterated coupling of a
solved motion on the interface is F-1067's. The compressible geometry and the layered piston (ADR 0191, ADR 0257) take the
prescribed source's map and translation; layering is neither rigid nor smoothed and is not a technique of this item.

Public signatures added: the module `rcfd_fv::motion_mesh` and its items. No existing public signature changes. Shared
files changed: `crates/rcfd-fv/src/lib.rs` (one `pub mod`), `crates/rcfd-api/src/sim/sliding.rs`,
`crates/rcfd-api/src/dynmesh.rs`. No case key, schema entry, golden or hash table changes.

## Checks

Kinds by rule 14. Hashes are FNV-1a 64 over the bit patterns of the cell velocity, the pressure, the face flux and the mesh
points after the stated steps. Each "recorded" hash is measured by the test file `crates/rcfd-api/tests/
motion_mesh_bits_f1065.rs`, committed second, at this registration's commit, before any library code; the limit is
equality, and the same file runs unedited at the head.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| B1 annulus pair (`annulus_3d_cylindrical_interface`, rotor walls rotating, angular_velocity 1), 30 steps through the interface (constant-speed source): hash | equal to the recorded hash | acceptance ("bit for bit"); tolerances row 1 | equal | exact | unchanged default output |
| B2 sector pair (`annulus_3d_sector_cylindrical_interface`, rotor walls at rest), 30 steps: hash | equal to the recorded hash | as B1 | equal | exact | unchanged default output |
| B0c control: B1 with angular_velocity one ulp above 1 | hash differs from B1's | tolerances (negative control of row 1) | differs | exact | negative control |
| D1 prescribed smoothed piston (`dynamic_mesh.rs`'s `piston`), 30 steps: hash | equal to the recorded hash | acceptance ("the existing ... prescribed dynamic-mesh cases give their bits"); row 1 | equal | exact | unchanged default output |
| D2 prescribed rigid motion with rotation and translation expressions (box_2d, rigid), 30 steps: hash | equal | as D1 | equal | exact | unchanged default output |
| D3 six_dof loose, smoothed piston (`dynamic_mesh.rs`'s T4 text), 30 steps: hash and body state bits | equal | acceptance ("existing six_dof ... cases"); row 1 | equal | exact | unchanged default output |
| D4 six_dof loose, rigid, `rotation = "about_axis"` with a torsion spring, 30 steps: hash and body state bits | equal | as D3 | equal | exact | unchanged default output |
| D5 six_dof strong (`scheme = "strong"`), the T4 piston, 20 steps: hash and body state bits | equal | as D3 | equal | exact | unchanged default output |
| D6 compressible layered piston of F-259 (`tree_wiring_f259.rs`'s `piston([20, 1, 1], ...)`), 30 steps: hash of the conserved state and points | equal | acceptance (prescribed dynamic-mesh cases); row 1 | equal | exact | unchanged default output |
| A1 a prescribed angle expression `theta(t) = t + 0.25 (1 - cos 2t)` (rcfd's expression compiler, `t` in s, angle in rad; speed 0.5 to 1.5 rad/s, changing every step) through the interface on the annulus and the sector pair, 200 steps of 0.005 (1.35 rad, past one sector pitch of 60 deg): at every step the technique's recorded angle against `theta` in f64 closed form at the solver's time | `<= 1e-12` rad | acceptance ("to round-off"); tolerances row 2 (`1e-12` where only rounding separates) | `1e-15` | 1000 | code verification |
| A2 the same on the annulus: every rotor cell centre against the initial rotor cell centre turned by the closed-form `theta` about z | `<= 1e-12` m (radii 1 to 1.5 m) | as A1 | `1e-15` | 1000 | code verification |
| A1c control: a source giving `theta(t)` of the start of the step | A1's measure `>= 1e-12` | negative control of A1 | `2.5e-3` | | negative control |
| M1 annulus, M2 sector, the A1 runs with one sub-iteration taken back every step: a trial at the pose of 1.5 times the step's angle increment is solved, then the flow is restored (`fsi::strong_step_with`'s pattern) and the technique and source take the true pose; on every trial and every accepted step: net interface flux over (1 m/s times the interface area), and the GCL residual of the step data | `<= 1e-10` and `<= 1e-12` | F-250 acceptance (1e-10 relative per step); ADR 0637 and ADR 0646 rows M1 (GCL 1e-12) | `1e-14`, `1e-14` | `1e4`, `100` | code verification |
| R1 the M1 and M2 runs against the same runs without the taken-back trials: u, p, phi and points after 200 steps | equal bits | acceptance ("restores its state for a sub-iteration"); tolerances row 2 (two routes, here no rounding separates them) | equal | exact | code verification |
| Mc control: in M1, the technique accepts the taken-back trial's mesh | step data refused or M1's measure above its limit | negative control of M1 | refused or `1e-3` | | negative control |
| H baseline hashes (`cargo test -p rcfd-api --release --test baseline_hashes`) | unchanged, passing | acceptance; rule 3 | passing | exact | unchanged default output |
| E the existing test files that exercise the code changed, unedited: `sliding_case_f303`, `sliding_sector_case_f711`, `sliding_named_interface_f1031`, `sliding_coincidence_f710`, `sliding_sector_coincidence_f730`, `sliding_planar_case_f729`, `dynamic_mesh`, `tree_wiring_f259`, `inverse_volume_f290`, `force_reports_moving_wall_f440`, `wall_pressure_defaults_flip`, and the `--lib` tests of `rcfd-fv` and `rcfd-api` | pass (heavy ignored records not run) | rule 3, rule 7 | pass | exact | unchanged default output |

The M runs take an FS-like initial field of ADR 0646 (the stream function `psi = (1/12) (r^2 - 1)(4 - r^2) sin 6 theta`),
rotor walls rotating at the pose's speed, symmetry planes, piso with six non-orthogonal correctors and the tolerances of
ADR 0646's case text, on the pairs of `sliding_sector_case_f711.rs` (sector 24 by 8 against 20 by 8 cells of 60 deg;
annulus 144 by 8 against 120 by 8). A1, A2 are measured on the R1 runs without trials and on the M runs.

### Mutations (rule 16)

Run on a scratch copy, each against the full set of the new tests; the first is committed as
`crates/rcfd-api/tests/motion_mesh_bits_f1065.mutation.patch`.

- MU1 `Prescribed::trial` takes the angle at `t` (start of the step) for the constant speed: B1, B2 expected to catch.
- MU2 `SlidingJoin` gives the rotor walls speed 0 whatever the pose: B1 (rotating walls) expected.
- MU3 `RigidMap::AxisAngle` drops the translation: D1, D2, D6 expected.
- MU4 `SlidingJoin::step_data` builds from its pending mesh when it has one (a trial not taken back): R1, M1, M2 expected.
- MU5 `BodyMotion::trial` gives the map of the accepted state, not the advanced one: D3, D4, D5 expected.

## Decision rule

Done when every row above is met. Partial when a row that carries an acceptance clause (B1, B2, D1 to D6, A1, A2, M1, M2,
R1, H, E) misses or is not run: the miss is kept as a `*_known_miss` test with its limit and diagnosed. A failed negative
control makes its check's row unproven and the item partial. Todo if the interface cannot carry today's bits at all.

## What is not covered

The solved source over `DofSystem` (F-1066), case keys (F-1069), the history file (F-1072), the rotating frame (F-1071),
overset (later, ADR 0941 D3), translation as a scalar DOF of a pose (later, ADR 0941 D1), the planar slider on the
interface, layering on the interface, and the sub-iterated coupling of a solved motion (F-1067). The source's axis is not
compared with the pair's axis (a set-up diagnostic of F-1032 and F-1069).

## What each dependant gets

- **F-1066** (solved rotation on the sliding join, explicit): `step_explicit` with the start-of-step load, `SlidingJoin::load`
  (force and moment on the rotor walls about the source's `moment_point`), the sector and annulus pairs; it adds a
  `MotionSource` over `DofSystem` (trial: clone the accepted system, `generalized_loads(motion, force, moment, about)`,
  `advance`; the turn from `position`, `rate`, `acceleration` of the rotation DOF).
- **F-1069** (case keys): a `SlidingRun` built with any `Box<dyn MotionSource>`; today's `angular_velocity` is
  `Prescribed::constant_speed`, a motion's `angle_expression` is `Prescribed::new` with the compiled expression, which this
  item shows bit for bit and to round-off.
- **F-1072** (history): per step the accepted `Pose` (angle, speed, acceleration) and `FluidLoad`, read where
  `step_explicit` accepts them.
- **F-1074** (solid reads the history): nothing directly; it reads F-1072's file.
- **F-1082** (bladed rotor build tool): the named-pair sliding path through the same `SlidingJoin`; nothing new.
- Also F-1067 (implicit coupling: `trial` again from the accepted state, `step_data` again before `accept`, the flow restored
  by the caller) and F-1070 (a named motion on `MovingMesh`).

## Amendment 1 (2026-12-16): kinds of the three negative controls; the brief

Written after `python scripts/process_report.py --check` and before any code or run of a check. The three control rows were
given the kind "negative control", which is not one of the four of rule 14. Their kind is that of the row they control
(ADR 1145's table below; no limit or row changes):

| Id | Kind |
| --- | --- |
| B0c control: B1 with angular_velocity one ulp above 1 | unchanged default output (negative control of B1) |
| A1c control: a source giving `theta(t)` of the start of the step | code verification (negative control of A1) |
| Mc control: in M1, the technique accepts the taken-back trial's mesh | code verification (negative control of M1) |

The process report also names that this registration cites no brief file: the lead's brief for F-1065 was given in the
prompt and no file `docs/adr/briefs/f1065-*.md` exists on the base. That is left to the lead (rule 9: briefs are written on
main).

## Amendment 2 (2026-12-16): A2 measured on the rotor cells off the interface

Written after the first run of the checks and before any corrected run. The first run of A2 on the annulus measured
`9.057e-5` m against `1e-12` m (A1, M1, M2, R1, B1, B2, B0c, D1 to D6 met at that run; the numbers go in the results).
Diagnosis, from the construction and not from a search: every rotor cell next to the interface has its outer face replaced
by the interface pieces of the joined mesh at the step's angle (`SlidingInterface::mesh_at`), and those pieces change with
the angle. The cell centre is the volume-weighted centre of the cell's face pyramids, so it is not a rigid rotation of the
initial centre for those cells. The defect is in the set-up of A2 (its set of cells), not in the angle turned. This is
rule 2's case of a defective set-up.

- **A2b.** The same measure and limit (`<= 1e-12` m, tolerances row 2) on the rotor cells that own or neighbour no
  interface face of the step's joined mesh (the faces of `SlidingJoin::interface_faces`). Their faces are the rotor
  block's faces turned rigidly. Estimate `1e-15`, margin 1000, code verification.
- The test of the first A2 stays as the ignored record `a2_annulus_all_rotor_cells_known_miss`, with its limit, and the
  committed test asserts A2b.

| Id | Kind |
| --- | --- |
| A2b | code verification |

## Addendum 1: results (2026-12-16)

Every run is in the release profile, `CARGO_BUILD_JOBS=2`. The hashes of B1, B2 and D1 to D6 were measured at
`0da80210c` plus amendment 1 (the build of the base, no interface code) and committed in `motion_mesh_bits_f1065.rs`
before the code. Then the code (commit `12a354e91`) was run once with every check (A2 missed, amendment 2). After that,
the corrected run of A2b was made once with the other checks of `motion_mesh_f1065.rs`.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| B1 annulus, constant speed, rotating walls, 30 steps | recorded hash `0xac3e4fcc6a66bac8` | equal | met |
| B2 sector, constant speed, walls at rest, 30 steps | recorded `0xf882f9874ae80b4f` | equal | met |
| B0c one ulp of speed | hash differs | `0xbf8923fa299f0e9e` | met |
| D1 prescribed smoothed piston | recorded `0xbd4b00b1d1a1072f` | equal | met |
| D2 prescribed rigid rotation and translation | recorded `0x34ac0ecb2d104a47` | equal | met |
| D3 six_dof loose smoothed | recorded `0x246923101bc8bc2b` | equal | met |
| D4 six_dof about_axis rigid | recorded `0x35bf92d05f348bbd` | equal | met |
| D5 six_dof strong | recorded `0x411d8f277fbd14d8` | equal | met |
| D6 compressible layered piston | recorded `0xd935be730ec96f01` | equal | met |
| A1 annulus, sector (200 steps, 1.354 rad, sector image 1; speed changes by at least `3.98e-6` rad/s each step) | `1e-12` rad | `0` and `0`, with and without trials | met |
| A2 annulus, every rotor cell (first registered set) | `1e-12` m | `9.057e-5` | missed: defective set-up (amendment 2); ignored record `a2_annulus_all_rotor_cells_known_miss` |
| A2b annulus, rotor cells off the interface | `1e-12` m | `1.196e-15` | met |
| A1c a source one step late | `>= 1e-12` | `5.237e-3` | met |
| M1 annulus: accepted steps net, GCL; taken-back trials net, GCL | `1e-10`, `1e-12` | `2.78e-16`, `1.21e-14`; `4.07e-16`, `1.21e-14` | met |
| M2 sector: the same | `1e-10`, `1e-12` | `2.74e-15`, `1.16e-14`; `3.01e-15`, `1.13e-14` | met |
| R1 runs with taken-back trials equal the runs without | equal bits | equal, annulus and sector | met |
| Mc the technique keeps the trial's mesh | refused or over the limit | refused at step 0 ("sliding_step: the old geometry is not that of the old sliding mesh") | met |
| H `baseline_hashes` | passing | 3 passed, 1 ignored | met |
| E the existing files (`sliding_case_f303`, `sliding_sector_case_f711`, `sliding_named_interface_f1031`, `sliding_coincidence_f710`, `sliding_sector_coincidence_f730`, `sliding_planar_case_f729`, `dynamic_mesh`, `tree_wiring_f259`, `inverse_volume_f290`, `force_reports_moving_wall_f440`, `wall_pressure_defaults_flip`), `rcfd-fv --lib`, `rcfd-api --lib` | pass | all pass (rcfd-fv lib 117, rcfd-api lib 161; ignored records not run) | met |

Continuity (recorded, not limited): it was not printed separately; the M runs use six non-orthogonal correctors, as
F-250's gap requires.

Mutations, on the worktree with the file restored after each (`w49i-work/.../mutate.py`): MU1 (angle at `t`) was caught
by B1, B2, D1, D2, A/M/R annulus and sector. MU2 (wall speed 0) was caught by B1. MU3 (translation dropped) was caught by
D1 and D2. D6 did not catch it, because the layered piston reads `translation_at`, not the map; its expectation was
wrong. MU4 (a trial kept) was caught by the A/M/R tests of both pairs (R1). MU5 (the map of the accepted state) was
caught by D3. D4 and D5 did not catch it: D5 runs `strong_step_with`, as expected. D4's miss is not diagnosed; its body
may not turn far enough in 30 steps for the map's one-step lag to reach the hash. Five of five mutations were caught.
MU1 is committed as `crates/rcfd-api/tests/motion_mesh_bits_f1065.mutation.patch`.

`rustfmt --check` on the six touched Rust files passes. `cargo clippy -p rcfd-fv -p rcfd-api --release --all-targets -- -D
warnings` is clean after `#[allow(clippy::large_enum_variant)]` on `SlidingRun`, as on `Drive` before.

Deviations: the brief file is absent (amendment 1). A2 was corrected by amendment 2. Mutations ran on the worktree, with
the file restored, not on a separate copy.

Size (actual): done; 0; 0; 1; 520000

Decision by the registered rule: **done**. Every row that carries an acceptance clause is met. The missed A2 is a
defective set-up, corrected by an amendment before its corrected run, and A2b carries the clause.

### Open questions for the maintainer

1. The planar slider of F-729 and the layered piston (ADR 0191, ADR 0257) are not techniques of the interface. They are a
   translation and a re-meshing, not the annulus, the sector, or the rigid and smoothed mesh. Options: (a) leave them on
   their own loops until a translating DOF (ADR 0941 D1, "later"); (b) add a translating pose now. Recommendation: (a).
   It is taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

### For the lead: roadmap entries

> status: done

> ADR 1232, 2026-12-16, done: rcfd_fv::motion_mesh is the interface of ADR 0941 D3 (MotionSource with trial and accept, Pose with turn and rigid map, MeshTechnique with step data and fluid load), with Prescribed and BodyMotion sources and the SlidingJoin (annulus and sector) and MovingMesh (rigid and smoothed) techniques; the case tree's sliding and dynamic-mesh loops step through it and keep their bits (eight recorded hashes, baseline hashes unchanged); an angle expression is turned exactly (0 rad) and interface mass 4e-16 / 3e-15 and GCL 1.2e-14 hold with a sub-iteration taken back every step, the runs equal to those without bit for bit.

## Addendum 2: the hosted gate (2026-12-17)

Run 49935407993 (head 9495f5d64) failed at the `fmt` step of all four shards, before any test ran. The cause was
`crates/rcfd-fv/src/lib.rs`: the line `pub mod motion_mesh;` was out of rustfmt's order. My local check had run rustfmt
on the six files I wrote, not on `lib.rs`. `cargo fmt -p` fails on this Windows machine with os error 206 (the command
line is too long). Commit e02a5c845 moves the line and changes nothing else. After it, `rustfmt --check` passes on every
tracked `.rs` file of rcfd-fv and rcfd-api.

Run 49936142443 (head e02a5c845, four shards, windows-latest) concluded success: `decide`, the four shards and
`complete` all passed, with 6987 tests ok, 0 failed and 1942 ignored (split 44c6aa8a). The base run 49811001639 had no
failed test, so no test fails on this branch that passed there. The 13 tests of `motion_mesh_bits_f1065` and
`motion_mesh_f1065` are ok in the gate; the record `a2_annulus_all_rotor_cells_known_miss` is ignored, as registered.
The gate branch is deleted.

Verdict by the registered rule: **done**, unchanged from addendum 1. The hash checks B1, B2 and D1 to D6 are to be run
again after main is merged into this branch, because other items change `sim/sliding.rs`.

## Addendum 3: merge of 40d35e99b (2026-12-17)

The lead's batch 6 (40d35e99b: F-1199, F-1092, F-312) was merged locally. Only `crates/rcfd-api/src/sim/sliding.rs`
conflicted, in four hunks. `dynmesh.rs` (F-312, two lines) merged without a conflict.

- **Imports and the `SlidingRun` type:** this branch's versions were kept (the enum of F-1065).
- **The annulus step:** F-1199 (ADR 1154 K) adds the turning walls at rest to the annulus step, after the rotor walls'
  conditions and before `step_sliding`. That step is now `rcfd_fv::motion_mesh::SlidingJoin::step_data`. The same loop
  over `turning_surface_gradients`, on the step's new geometry, moved there with the same operations. It is set through a
  new additive builder, `SlidingJoin::with_turning_walls(Vec<(String, Vec3, Vec3, f64)>)`; with no turning walls the
  join is unchanged. The sector and planar steps of 40d35e99b have no turning walls, and they still have none.
- **The constructor tail of `new_sliding`:** this branch's tail was kept, with F-1199's
  `pressure_keys(case, &mut sim, mesh0, &is_rotor_face)?` called before the join is built, and its result passed to
  `with_turning_walls`. F-1092's named sector pair reaches `Pair::Sector`, and so `SlidingPair::Sector`, with the named
  entry's origin and axis. F-312's `models_on` and everything above the tail are theirs, unchanged.

The resolution is not purely mechanical. One block of F-1199's code moved into this branch's library function, and one
method was added. No existing signature of `rcfd_fv::motion_mesh` changed.

Checks after the merge (release, unedited tests):
- `motion_mesh_bits_f1065`: B1, B2 and D1 to D6 still equal the hashes recorded at 58195c682, and B0c differs. No default
  sliding or dynamic-mesh run changed, so no separate base worktree on 40d35e99b was needed.
- `motion_mesh_f1065` passes.
- `baseline_hashes` passes.
- Row E's suites pass.
- `sliding_pressure_keys_f1199`, `sliding_sector_named_interface_f1092`, `sliding_named_interface_f1031`,
  `mesh_interfaces_f1030`, `overset_case_f312` and `case_hashes_w48u` pass, with their base-record checks met.
- The lib tests of rcfd-fv (117) and rcfd-api (161) pass.
- `rustfmt --check` passes on every tracked `.rs` file of rcfd-fv and rcfd-api.
- `clippy -D warnings` is clean.
- `apps/studio-web/capabilities/inventory.json` is equal to 40d35e99b's.

Verdict unchanged: done.

## Addendum 4: the hosted gate after the merge (2026-12-17)

Run 49971176210 (head 6ba87026f, the merge of 40d35e99b; four shards, windows-latest) concluded success. `decide`, the
four shards and `complete` all passed. The run had 7118 tests ok, 0 failed and 1965 ignored (split e67d96c9). The base
run 49811001639 had no failed test, so no test fails here that passed there. The 13 tests of `motion_mesh_bits_f1065` and
`motion_mesh_f1065` are ok, and the record `a2_annulus_all_rotor_cells_known_miss` is ignored, as registered. The gate
branch is deleted. Verdict unchanged: done.

## Amendment (lead, 2026-12-17): the brief file

It changes no check, limit, case or rule. The item was issued by a message without a committed brief; the lead wrote
`docs/adr/briefs/f1065-motion-to-mesh-interface.md` afterwards to record what was asked.
