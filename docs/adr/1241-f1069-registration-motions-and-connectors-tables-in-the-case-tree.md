# ADR 1241: F-1069 registration: the [motions] and [connectors] tables and [mesh.sliding] motion = in the case tree

Status: **REGISTERED 2026-12-18, written before any code of F-1069 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Fable 5.2 (`claude-fable-5-2`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1069-motions-connectors-tables.md` and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1069-motions-connectors-tables`, base 3a9c594b3 (the
brief commit), worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1069-motions-connectors-tables`, scratch folder
`E:/projects/cfd/w49i-work/f1069-motions-connectors-tables-scratch`. The part is the whole item.

Size (agent): done; 0; 0; 0; 700000

(Expected done; no further registration; no test over two minutes on the shared machine; no question that rule 6 must
leave open is foreseen, the inventory edit being of the class the maintainer approved in advance on 2026-12-17; about
700 000 bytes read.)

## What was read

AGENTS.md, the rules (version 7) and the brief, whole. The entries of F-1065, F-1066 and F-1069 in `docs/roadmap.json`.
ADR 0941 whole (decisions D1 to D10, the data model, the MO rows of the diagnostic catalogue, the answers), ADR 1232 and
ADR 1233 whole with their amendments and addenda. The code: `crates/rcfd-api/src/sim/sliding.rs` (whole),
`crates/rcfd-fv/src/motion_mesh.rs` (the sources, `step_explicit`, `SlidingJoin`), `crates/rcfd-fv/src/region_dof.rs`
(lines 1 to 365 and 600 to 1020: the specs, `DofSystem::new` and `with_connectors` with their refusals),
`crates/rcfd-api/src/mesh_interfaces.rs` and `periodic_pairs.rs` (the form of an optional named table),
`crates/rcfd-api/src/case.rs` (`parse_toml_with`, `locate_line`, `semantic_errors`), `crates/rcfd-core/src/settings.rs`
(the schema kinds, `optional`, `hash_omit_default`), `crates/rcfd-api/src/inertia_from.rs` (F-1068), the expression
helper `compile_t` of `crates/rcfd-api/src/dynmesh.rs`. The tests `solved_rotation_f1066.rs` (whole),
`sliding_named_interface_f1031.rs` (its cases, its file of two blocks, its inventory checks K2 and K2b),
`case_schema_page.rs` (its head) and `docs/process/tolerances.md`.

No published source is needed: the item adds no numerical method. It reads case keys into the specifications of
F-1062, F-1063 and F-1064 and hands the sources of F-1065 and F-1066 to the sliding loop. No vendor document was read.
No arithmetic beyond that of the cases below was done, and no probe was run.

## What touches this item from the deps

- **F-1066** (done). Its open question 2: the cases with symmetry ends set `solver.component_diagonal = "corrected"` and
  keep `nu dt/h^2` near 5. The cases below take ADR 1233's case text as it is. Its addendum 3: a turning wall of
  `[mesh.sliding.pressure]` keeps its constant rate beside a solved rotor and does not load it; `motion =` makes that
  combination reachable from the tree. It is not refused here (a wall driven on its own at a fixed rate is what such a
  case writes); the follow-up proposed in ADR 1233 stands.
- **F-1063** (table, limit and brake connectors) and **F-1064** (controllers, not a dep but on main): the tree builds
  `DofSystem::with_connectors`, and every refusal of the library reaches the user located at the entry it names.
- **F-1030, F-1031** (named pairs): the rotor zone, axis and origin of a named pair are keys of the case
  (`mesh.interfaces.<name>`), so the checks of a motion against its pair need no mesh.
- **F-1068**: `inertia_from` is read by `crate::inertia_from::parse` at load and resolved when the run is built.

## Design

One new module `crates/rcfd-api/src/motions.rs` (schemas, load checks, the builder of the DOF system and of the motion
source), one key and a few lines in `sim/sliding.rs`, two fields in `schema.rs`, one line in `case.rs`. Only one
library function is added: `SlidingJoin::with_load_patches` (below). Nothing is read unless the case writes the keys.

### The keys

Two optional top-level named tables (ADR 0941 Q2 (a)); absent from a case that does not write them.

```toml
[motions.<name>]
region = ""                  # a cell zone; empty = a lumped inertia
kind = "fixed"               # "fixed" | "prescribed" | "solved"
axis = []                    # [x, y, z], any length but zero; required unless fixed
origin = []                  # [x, y, z] in m; empty = the origin
dofs = []                    # empty = ["rotation"]; nothing else yet
angular_velocity = 0.0       # prescribed: rad/s, or
angle_expression = ""        # prescribed: theta(t), dimensionless (radian)
inertia = 0.0                # solved: kg m^2 about the axis, of the whole rotor, or
inertia_from = { solid_case = "...", set = "..." }      # optional table (F-1068)
initial = { angle = 0.0, angular_velocity = 0.0 }      # optional table, solved
force_patches = []           # solved: empty = the rotor walls of the technique
coupling = { scheme = "explicit" }                      # optional table, solved

[connectors.<name>]
type = "spring"              # "spring" | "damper" | "constant" | "table" | "limit" | "brake" | "controller"
a = ""                       # "<motion>.<dof>", required
b = "ground"                 # "<motion>.<dof>" or "ground"
stiffness = 0.0              # spring
rest = 0.0                   # spring
damping = 0.0                # damper
value = 0.0                  # constant
against = "speed"            # table: "speed" | "position" | "time"; limit: "speed" | "position"
points = []                  # table: [[x, y], ...]
extrapolation = "refuse"     # table: "refuse" | "hold"
min = -1e300                 # limit; at or below -1e300 = no lower bound
max = 1e300                  # limit; at or above 1e300 = no upper bound
action = "stop"              # limit: "stop" | "end_run"
restitution = 0.0            # limit with stop on a position
torque = 0.0                 # brake
engage = { at_speed = -1.0, at_time = -1.0 }            # optional table, brake: one of the two >= 0; absent = at time 0
law = "pi"                   # controller: "pi" | "expression"
measured = ""                # controller pi: "<motion>.<dof>.speed" or "<motion>.<dof>.position"
setpoint = 0.0
kp = 0.0
ki = 0.0
output_limits = []           # controller pi: [] or [min, max]
expression = ""              # controller expression: of t and <motion>.<dof>.position, <motion>.<dof>.speed
```

`[mesh.sliding] motion = ""` (a string, `hash_omit_default`, as `interface`): the name of the motion that turns the
rotor block; empty = `angular_velocity`, as before.

Choices inside the data model, each taken on the maintainer's standing instruction of 2026-11-11 (take the
recommendation); none changes a default, a golden entry that exists or the scope:

1. The one DOF of F-1069 is named `rotation`, so a connector end is `<motion>.rotation`. `dofs` other than empty or
   `["rotation"]` is refused, naming F-1070 (translation, all six).
2. `coupling.scheme` is an enumeration with the one value `explicit`. F-1067 appends `implicit` and adds `relaxation`,
   `tolerance` and `max_iterations` with it, which is an additive change. Keys that nothing reads are not entered now.
3. A number that may be absent has no form in the schema. `min` and `max` of a limit take `-1e300` and `1e300` for "no
   bound", and `engage.at_speed`, `engage.at_time` take a negative value for "not used". The type-specific keys are
   written only when they differ from their defaults (`write_omit_default`).
4. A limit's quantity is `against` (speed or position), the table's key, in place of a second key; `restitution` is the
   library's (`LimitAction::Stop`), default 0.
5. `inertia` and `inertia_from` together are refused. ADR 0941's MO103 (a warning when both are given and differ)
   belongs to F-1077, which may lift the refusal.
6. A written `angular_velocity = 0.0` beside `motion` cannot be told from an absent one in the settings tree, so the
   refusal is of `angular_velocity` other than 0 with `motion`.
7. A spring between rotations is the library's torsional spring; between translations it will be the linear one.
8. A key of another kind or type that differs from its default is refused at that key (an `inertia` on a prescribed
   motion, a `stiffness` on a damper), from one table of keys and their owners.

### At load (`Case::semantic_errors`, so `parse_toml` gives the line of each path)

`motions::check(case)`, empty without the tables:

- `motions.<n>.axis`: unless fixed, three finite numbers not all zero (ADR 0941 MO005, first clause); `origin` empty or
  three finite numbers; `dofs`; the keys of another kind (choice 8); `angular_velocity` finite, and not together with
  `angle_expression`; the expression compiles, of `t`, dimensionless.
- `motions.<n>.inertia_from`: with `inertia` refused; else `inertia_from::parse`.
- `motions.<second>.region`: two motions that name the same region, the message naming both motions and the region
  (MO003, first clause). The second is the later in name order.
- `connectors.<c>.a`, `.b`: an end that is not `<motion>.<dof>` of a solved motion (or `ground` for `b`), the message
  listing the ends there are (MO002). An end on a fixed or prescribed motion says so.
- `connectors.<c>.<key>`: the parameters that cannot be read (`points` rows that are not two numbers, `against = "time"`
  on a limit, `engage` with both or neither, `output_limits` of another length, `measured` not of its form), and the
  keys of another type.
- The DOF system is then built (`DofSystem::with_connectors`, an `inertia_from` standing as inertia 1 until the run is
  built). A refusal of the library is located at `connectors.<name>` or `motions.<name>` from the name in its message.

`sliding::check` gains, when `mesh.sliding.motion` is not empty:

- `mesh.sliding.motion`: `angular_velocity` other than 0 beside it; no motion of that name (the names listed); a fixed
  motion (MO003: a fixed region named by a technique as moving); the planar slider of `box_2d` (a translation, F-1070).
- `motions.<n>.region`: not the rotor zone of the pair, which is `rotor` on the two generators and
  `mesh.interfaces.<pair>.rotor_zone` on a named pair (MO004 as far as the case alone can give it). An empty region is
  refused the same way.
- `motions.<n>.axis`, `.origin`: the motion's unit axis is not the pair's (`+z` through the origin on a generator, the
  entry's on a named pair) within `1e-12` (the cross product's length, and the same sense), or its origin is more than
  `1e-12 (1 + |origin|)` m off the pair's axis. This is the comparison ADR 1232 left to F-1069.
- `motions.<n>.angular_velocity`: negative on a sector pair, as `mesh.sliding.angular_velocity` today.

What needs the mesh stays where it is found today, at the build, with the path and no line: `force_patches` that are
not rotor walls of the pair, `inertia_from` that does not resolve, a sector pair whose pitch is not `2 pi / N`.
A motion's region that no technique names is not checked against a mesh (F-1077's MO004, with F-1032).

### The run

`SlidingRun::Turning` holds its source as `Box<dyn MotionSource>`:

- no `motion`: `Prescribed::constant_speed(origin, axis, angular_velocity)`, as today;
- a prescribed motion with `angular_velocity`: the same call with the motion's speed and the pair's origin and axis.
  The join reads only the pose's angle and speed (ADR 1232), so the run is today's operations in today's order;
- a prescribed motion with `angle_expression`: `Prescribed::new` with the compiled expression at `[0, 0, 0, t]` and no
  translation (the form of `dynmesh.rs`);
- a solved motion: `SolvedRotation::new(system, name, "rotation", Integrator::Rk4, sectors)`. `system` is
  `DofSystem::with_connectors` over every solved motion of the case (the lumped ones with them) and every connector,
  the motions and the connectors each in name order. `sectors` is 1 on the annulus and `2 pi / period` on a sector
  pair, refused unless that is a whole number within `1e-9`. With `initial.angular_velocity` other than 0 the join's
  `set_wall_speed` is called once before the first step (ADR 1233). The rotor walls take the speed of the end of each
  step through the join, as in F-1066.
- `force_patches` not empty: `SlidingJoin::with_load_patches(names)`, a builder beside `with_turning_walls`, makes
  `SlidingJoin::load` sum those patches in place of the rotor walls. Each must be one of the join's rotor walls.
  Without the call the join is unchanged.

No monitor is added (the history is F-1072's): the angle is `sliding_angle`, as before. Public signatures added:
`rcfd_api::motions` (schema functions, `TABLE` constants), `SlidingJoin::with_load_patches`. None changes. Shared
solver files changed: `crates/rcfd-fv/src/motion_mesh.rs` (the builder and one field), `crates/rcfd-api/src/sim/
sliding.rs`, `crates/rcfd-api/src/schema.rs`, `crates/rcfd-api/src/case.rs`.

### Goldens

`crates/rcfd-api/tests/baseline_hashes.rs` and the case hash tables are not touched. The schema's committed record is
the Studio capability inventory `apps/studio-web/capabilities/inventory.json`, which existing tests compare with the
live schema, and the page `docs/case-schema.md`, which must name each new table. The inventory is regenerated
(`npm run capabilities` with `RCFD_BIN` on this branch's build) in a commit of its own, reported as an additive golden
edit with its diff (rule 3; the maintainer's standing answer of 2026-12-17 for additive rows). The page gains a section.

## The cases

- **CS** (solved): ADR 1233's case text, pairs and numbers (`solved_rotation_f1066.rs`: annulus `144 x 16 x 1` against
  `120 x 8 x 1`, sector of 60 degrees `24 x 16 x 1` against `20 x 8 x 1`, `r = 1, 1.5, 2`, `lz = 0.1`, `nu = 1`,
  `dt = 0.005`, piso, `component_diagonal = "corrected"`, `c = 1.6755160819145563`), with `[mesh.sliding] motion =
  "rotor"`, no `angular_velocity`, and `[motions.rotor] region = "rotor"`, `kind = "solved"`, `axis = [0, 0, 1]`. The
  tree run is `Simulation::run`. The library run is that file's `Run`: the tree builds the solver from the same text
  with `angular_velocity = 1` in place of the motion and never steps, and the test steps a `SlidingJoin` and a
  `SolvedRotation` it builds from the generators' calls and from specifications written out in Rust.
  - E1: free, `inertia = 20`, `initial.angular_velocity = 1`, the Couette field of 1 (S1 of ADR 1233); 40 steps.
  - E2: `inertia = 1`, from rest, `[connectors.drive] type = "constant"`, `value = c` (S2); 40 steps.
  - E3: `inertia = 1`, from rest, a table against speed with the points `[0, 2c]`, `[4, -2c]`, `refuse` (S3); 40 steps.
  - E4 (sector): `inertia = 1`, from rest; `drive`, a table against time `[0, 2]`, `[0.2, 2]`, `[0.4, 0]`, `hold`;
    `governor`, a limit on speed with `max = 0.15`, `stop`; `brake`, `torque = 0.5`, `engage.at_time = 0.5`; 200 steps
    (`t = 1`). Arithmetic: `2 rad/s^2` from rest reaches 0.15 at `t = 0.075`; it is held while the drive exceeds the
    fluid's `c 0.15 = 0.25`, to `t = 0.375`; it decays at about `c/(I + I_a) = 1.4 /s` to 0.126 at `t = 0.5`; the brake
    and the fluid take about `0.58 rad/s^2`, so it stops near `t = 0.72` and sticks (the fluid torque is then below
    0.5).
  - E5 (sector): `rotor` (`inertia = 1`, from rest) and a lumped `motor` (`kind = "solved"`, no region, `axis = [0, 0,
    1]`, `inertia = 0.5`); `shaft`, a spring of `stiffness = 50` from `motor.rotation` to `rotor.rotation`;
    `shaft_damping`, a damper of `damping = 1` between the same; `speed_control`, a PI controller on `motor.rotation`
    with `measured = "motor.rotation.speed"`, `setpoint = 1`, `kp = 2`, `ki = 5`, `output_limits = [-3, 3]`; `windage`,
    an expression controller on `motor.rotation`, `-0.1 * motor.rotation.speed`; 100 steps.
  - E6 (named pair): E2 on the annulus's two blocks written to one file as `two_blocks` of
    `sliding_named_interface_f1031.rs` writes them (16 radial rotor cells), `mesh.source = "file"`,
    `[mesh.interfaces.stage]` with `rotor_zone = "rotor"`, `[mesh.sliding] interface = "stage"`, `motion = "rotor"`;
    the library run is E2's on the annulus; 40 steps.
- **CP** (prescribed): the cases B1 (annulus, rotor walls rotating) and B2 (sector, walls at rest) of
  `motion_mesh_bits_f1065.rs` with `angular_velocity = 1`, 30 steps each, and NF(rotating) of
  `sliding_named_interface_f1031.rs`, 10 steps; each run as written and with `[motions.rotor] kind = "prescribed"`,
  `angular_velocity = 1.0`, `region`, `axis` and `motion = "rotor"` in place of the key.
- **CA**: CP's annulus and sector cases with `angle_expression = "t / 1 [s] + 0.25 * (1 - cos(2 * t / 1 [s]))"`
  (F-1065's A1), 60 steps of 0.005.
- **CR**: E2's annulus text with one fault each; nothing is built.

## Checks

Kinds by rule 14. "Fields" are `ux`, `uy`, `uz`, `p` and the face flux of the simulation; their difference is the
largest absolute difference over the largest absolute value of the library's (the `rel` of
`sliding_named_interface_f1031.rs`). "Acceptance" as a source means F-1069's. The estimate of every tree-against-library
row is 0: the tree calls the library's functions with the same numbers in the same order; the limit is the
acceptance's.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| E1 free rotor, tree against library, annulus and sector, after 40 steps: the fields; the mesh points [m]; `sliding_angle` at every step against the library join's recorded angle [rad] | `<= 1e-12` each | acceptance ("a tree run equals the library run of solved-rotation-on-sliding-explicit ... within 1e-12"); tolerances row 2 | 0 | exact | code verification |
| E2 constant torque, the same measures, annulus and sector | `<= 1e-12` | as E1 | 0 | exact | code verification |
| E3 table torque against speed, the same, annulus and sector | `<= 1e-12` | acceptance ("and of the table connectors within 1e-12"); row 2 | 0 | exact | code verification |
| E4 table against time, speed limit and brake, sector, 200 steps: the same measures | `<= 1e-12` | as E3 | 0 | exact | code verification |
| E4e the library run of E4 records the events `SpeedHeld`, `BrakeEngaged` and `BrakeStick` | each at least once | F-1063 acceptance (the events in the history); the arithmetic of the case | once each, at `t = 0.075`, `0.5`, `0.72` | exact | code verification |
| E5 two motions, shaft spring and damper, PI and expression controllers, sector, 100 steps: the same measures | `<= 1e-12` | acceptance (`connectors.<name>` {type, a, b, and the parameters of each type}); row 2 | 0 | exact | code verification |
| E6 the named pair: E2's tree run on the file against E2's library run on the annulus, 40 steps | `<= 1e-12` | acceptance ("on a named interface of F-1030 and F-1031"); row 2 | 0 | exact | code verification |
| Ec E2's tree run on the annulus against the library run with `value = c (1 + 1e-9)` | the fields' measure `> 1e-12` | negative control of E2 | `1e-9` | 1000 | code verification |
| P1 annulus, P2 sector (30 steps), P3 named pair (10 steps): the run with `angular_velocity = 1` against the run with a prescribed motion of that speed: the bit patterns of the fields and of the mesh points | equal | acceptance ("give the same run bit for bit"); tolerances row 1 | equal | exact | unchanged default output |
| P0c P1 with the motion's `angular_velocity` one ulp above 1 | the bits differ | negative control of P1 | differ | exact | unchanged default output |
| A1 `angle_expression` through the tree, annulus and sector, 60 steps: `sliding_angle` at every step against `theta` in closed form at the monitor's time | `<= 1e-12` rad | F-1065 acceptance ("to round-off"); tolerances row 2 | `1e-15` | 1000 | code verification |
| R1 a missing region: `region` names another zone; `region` absent | refused by `Case::parse_toml`, one diagnostic with path `motions.rotor.region` and the line of the key (of the header `[motions.rotor]` when absent) | acceptance ("refused at load with the key and the line") | refused | exact | code verification |
| R2 an unknown connector end: `a` names no motion; `a` names no DOF of its motion; `b` names no motion; `a` names a prescribed motion | refused, path `connectors.drive.a` (`.b`) and its line | acceptance | refused | exact | code verification |
| R3 `angular_velocity = 1.0` and `motion` in `[mesh.sliding]` | refused, path `mesh.sliding.motion` and its line | acceptance ("a motion with both angular_velocity and motion") | refused | exact | code verification |
| R4 `axis = [0.0, 0.0, 0.0]`; no `axis` | refused, path `motions.rotor.axis` and its line (the header's when absent) | acceptance ("an axis of zero length") | refused | exact | code verification |
| R5 a second motion `second` with `region = "rotor"` | refused, path `motions.second.region` and its line, the message holding `'rotor'` twice (the motion and the region) and `'second'` | acceptance ("a region moved by two motions is refused naming both") | refused | exact | code verification |
| R6 the other refusals of the design, one fault each: `motion` names no motion; a fixed motion; `motion` on the planar slider; an axis along `x`; an origin off the axis; a negative prescribed speed on the sector; `dofs = ["translation"]`; `angular_velocity` and `angle_expression` together; an expression with a dimension; `inertia` on a prescribed motion; `inertia` and `inertia_from` together; a solved motion with no inertia and no connector; a table with one point; `against = "time"` on a limit; `engage` with both; `output_limits` of one number; `stiffness` on a damper; `coupling.scheme = "implicit"` | each refused by `Case::parse_toml` with the path the design names and its line | acceptance (the keys of the data model); ADR 0941 MO002 to MO007 as far as the case alone gives them | refused | exact | code verification |
| Rc the text of R1 to R6 without its fault (E2's annulus text, and the sector and planar texts of R6) | `Case::parse_toml` gives no diagnostic | negative control of R1 to R6 | loads | exact | code verification |
| F1 `force_patches`: E2's annulus text with `zmin` a wall (`velocity = "fixed"`, so the rotor walls are `inner` and `zmin`) and `force_patches = ["inner"]`, 20 steps, the tree run against the library run whose join has `with_load_patches(["inner"])`: the measures of E1; `force_patches = ["outer"]` when the run is built | `<= 1e-12`; refused with path `motions.rotor.force_patches` | acceptance (the key `force_patches`); tolerances row 2 | 0; refused | exact | code verification |
| F1c F1's tree run against the tree run without `force_patches` (the torque on `zmin` then loads the rotor) | the fields' measure `> 1e-12` | negative control of F1 | `1e-3` | `1e9` | code verification |
| K1 the keys are optional: `Case::new()` holds no `motions`, no `connectors` and no `mesh.sliding`; the JSON schema marks both tables optional | as stated | acceptance ("every new key is optional") | as stated | exact | unchanged default output |
| K2 the inventory gains only the new keys: every `case_key` row of the base's inventory is in the regenerated one unchanged, and the added rows are exactly the keys of this design (`case:motions.*.…`, `case:connectors.*.…`, `case:mesh.sliding.motion`) | no row removed or changed; added rows equal the list | acceptance ("the schema golden gains only the new keys"); rule 3 | as stated | exact | unchanged default output |
| H the case hashes: `case_hashes_w48u`, `w48v_case_hashes` and B1 of `sliding_named_interface_f1031` (the hashes of three `[mesh.sliding]` cases), unedited | pass | acceptance ("a case without it keeps its bits and its case hash") | pass | exact | unchanged default output |
| B `motion_mesh_bits_f1065` (B1, B2, B0c, D1 to D6 of ADR 1232), unedited | equal hashes | acceptance ("a case without it keeps its bits ... generator meshes give identical results"); tolerances row 1 | equal | exact | unchanged default output |
| BH `cargo test -p rcfd-api --release --test baseline_hashes` | unchanged, passing | rule 3 | passing | exact | unchanged default output |
| X the existing files, unedited: `solved_rotation_f1066`, `motion_mesh_f1065`, `sliding_case_f303`, `sliding_sector_case_f711`, `sliding_named_interface_f1031`, `sliding_sector_named_interface_f1092`, `sliding_coincidence_f710`, `sliding_sector_coincidence_f730`, `sliding_planar_case_f729`, `sliding_pressure_keys_f1199`, `sliding_swirl_report_f1203`, `mesh_interfaces_f1030`, `set_inertia_f1068`, `case_schema_page`, `schema_defaults_f834`, `rules_w19c`, and the `--lib` tests of `rcfd-fv` and `rcfd-api` | pass (heavy ignored records not run) | rule 3, rule 7 | pass | exact | unchanged default output |

The row "generator meshes give identical results" of the acceptance is carried by P1 and P2 (a generator case gives
the same bits with the key and with the motion), by B and by the generator runs of X.

### Mutations (rule 16)

Each against the new test file `crates/rcfd-api/tests/motions_connectors_f1069.rs`, on the worktree with the file
restored after each; MU1 is committed as `crates/rcfd-api/tests/motions_connectors_f1069.mutation.patch`.

- MU1 the tree gives the solved source `sectors = 1` on a sector pair: the sector's E1, E2, E3, E4, E5 expected.
- MU2 the region of the sliding motion is not compared with the pair's rotor zone: R1 expected.
- MU3 a connector's `b` is read as ground: E5 expected.
- MU4 a prescribed motion's speed is read from `mesh.sliding.angular_velocity`: P1, P2, P3 expected.
- MU5 `set_wall_speed` is not called for the initial speed: E1 expected.
- MU6 the refusal of `angular_velocity` beside `motion` is dropped: R3 expected.
- MU7 `with_load_patches` is ignored by `load`: F1 expected.

## Decision rule

Done when every row above is met. Partial when a row that carries an acceptance clause (E1 to E6, P1 to P3, R1 to R5,
K1, K2, H, B, BH, X) misses or is not run: the miss is kept as a `*_known_miss` test with its limit and diagnosed. A
miss of E4e, A1, R6 or F1 alone is reported and diagnosed and makes the item partial as well, because they carry the
keys of the data model that the acceptance lists. A failed negative control makes its check's row unproven and the
item partial. Todo if the tree cannot hand a motion to the sliding loop at all.

The inventory edit is made in its own commit and reported for the maintainer; the item is done with it by the standing
answer of 2026-12-17 only if K2 shows it to be additive.

## What is not covered

The other techniques (`dynamic_mesh.region_motion`, F-1070; `sources.<n>.motion`, F-1071). Translation and all six
DOFs (F-1070). The sub-iterated coupling (F-1067). The history file and any monitor of the speed or the torque
(F-1072). `list_features` and the set-up graph (F-1075, F-1076). The diagnostics that need the mesh or the graph
(F-1077: a region of a motion that no technique names, a floating or undriven DOF beyond the library's own refusal, the
warnings MO101 to MO104). A motion that turns backwards on a sector pair through an expression or a solved rotation is
left to the join, which refuses the step. A turning wall beside a solved rotor (ADR 1233 addendum 3). A motion that no
technique names is checked at load and then does nothing: its DOFs are not advanced.

## Addendum 1: results (2026-12-18)

Every run is in the release profile with `CARGO_BUILD_JOBS=4` and a target folder of this job. The registered run of
`crates/rcfd-api/tests/motions_connectors_f1069.rs` was made once, at commit 7fc1d3021 (the code of 79321800a), and
every check held in it (25 tests, 8.3 s with four threads). No limit, check or set-up was changed after the
registration, and no existing test file was edited.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| E1 free rotor, annulus; sector (fields; points; angle) | `<= 1e-12` | 0; 0 m; 0 rad on both, 40 steps to 0.198372; 0.198373 rad | met |
| E2 constant torque, annulus; sector | `<= 1e-12` | 0; 0; 0 on both, to 0.027314; 0.027118 rad | met |
| E3 table against speed, annulus; sector | `<= 1e-12` | 0; 0; 0 on both, to 0.049669; 0.049339 rad | met |
| E4 table against time, speed limit, brake (sector, 200 steps) | `<= 1e-12` | 0; 0; 0, to 0.081781 rad | met |
| E4e the events of E4's library run | each at least once | `SpeedHeld`, `BrakeEngaged`, `BrakeStick` | met |
| E5 two motions, shaft, PI and expression controllers (sector, 100 steps) | `<= 1e-12` | 0; 0; 0, to 0.125596 rad | met |
| E6 the named pair against E2's annulus library run | `<= 1e-12` | 0; 0; 0, to 0.027314 rad | met |
| Ec a torque `1e-9` larger | fields `> 1e-12` | `8.643e-1` (points `4.1e-11` m, angle `2.7e-11` rad) | met |
| P1 annulus, P2 sector, P3 named pair: bits | equal | 31416; 5396; 31416 values, 0 differ | met |
| P0c one ulp of speed | the bits differ | 15355 values differ | met |
| A1 angle expression, annulus; sector | `<= 1e-12` rad | 0; 0 over 60 steps to 0.343666 rad | met |
| R1 a missing region (another zone; absent) | refused, `motions.rotor.region`, its line | refused at lines 50 and 49 (the header) | met |
| R2 an unknown connector end (four faults) | refused, `connectors.drive.a` / `.b`, its line | refused at lines 57, 57, 58, 57 | met |
| R3 `angular_velocity` and `motion` | refused, `mesh.sliding.motion`, its line | refused at line 16 | met |
| R4 an axis of zero length; no axis | refused, `motions.rotor.axis`, its line | refused at lines 52 and 49 (the header) | met |
| R5 a region under two motions | refused, `motions.second.region`, naming both | refused at line 61: "the region 'rotor' is moved by two motions, 'rotor' and 'second'" | met |
| R6 the 18 other refusals | each refused with its path and line | 18 of 18 | met |
| Rc the texts without their faults | no diagnostic | 8 texts, 0 diagnostics each | met |
| F1 `force_patches = ["inner"]` against the library's `with_load_patches`; `["outer"]` | `<= 1e-12`; refused at `motions.rotor.force_patches` | 0; 0; 0 over 20 steps; refused | met |
| F1c without `force_patches` | fields `> 1e-12` | `1.723e0` (angle `2.566e-3` rad) | met |
| K1 the keys are optional | as stated | both tables `x-rcfd-optional`, absent from `Case::new()`; no `mesh.sliding` | met |
| K2 the inventory gains only the new keys | base rows unchanged; the added rows are the design's | 1420 rows of base 3a9c594b3 all present and unchanged, 0 removed, 39 added (24 `case:connectors.*`, 14 `case:motions.*`, `case:mesh.sliding.motion`); only `counts` changes beside them | met |
| H `case_hashes_w48u`, `w48v_case_hashes`, B1 of `sliding_named_interface_f1031`, unedited | pass | 1 passed; 0 passed and 1 ignored (as at the base); 8 passed, 2 ignored | met |
| B `motion_mesh_bits_f1065`, unedited | equal hashes | 9 passed | met |
| BH `baseline_hashes` | unchanged, passing | 3 passed, 1 ignored; the file is not touched | met |
| X the existing files, unedited | pass | `solved_rotation_f1066` 13, `motion_mesh_f1065` 4 (1 ignored), `sliding_case_f303` 7 (4 ignored), `sliding_sector_case_f711` 5, `sliding_named_interface_f1031` 8 (2 ignored), `sliding_sector_named_interface_f1092` 7 (1 ignored), `sliding_coincidence_f710` 1, `sliding_sector_coincidence_f730` 2 (3 ignored), `sliding_planar_case_f729` 7, `sliding_pressure_keys_f1199` 7 (1 ignored), `sliding_swirl_report_f1203` 5 (2 ignored), `mesh_interfaces_f1030` 10 (1 ignored), `set_inertia_f1068` 5, `case_schema_page` 2, `schema_defaults_f834` 1, `rules_w19c` 8 (1 ignored); `--lib` of rcfd-api 161 (5 ignored) and of rcfd-fv 117 (6 ignored); 0 failed | met |

K2 in two halves: the test `k2_the_inventory_holds_the_new_keys` holds that the committed inventory has the 39 rows
with their types and no other row of the two tables; the comparison with the base's inventory needs the base commit
and was made by a script on the worktree (`git show 3a9c594b3:apps/studio-web/capabilities/inventory.json` against the
regenerated file, row by row). `sliding_named_interface_f1031` K2b (the live schema's rows equal the committed
inventory's) passes unedited.

Mutations, each on the worktree with the file restored, the whole new test file run: MU1 fails the sector's E1, E2,
E3, E4 and E5; MU2 fails R1; MU3 fails E5 (and R2, whose `b` is then not looked up); MU4 fails P1, P2 and P3; MU5
fails E1 on both pairs; MU6 fails R3; MU7 fails F1. Seven of seven are caught by the expected checks. MU1 is
`crates/rcfd-api/tests/motions_connectors_f1069.mutation.patch`; `git apply --check` passes for it and for every
tracked mutation patch but the two known stale ones (`canvas-f1150.spec`, `overset_fingerprints_adr0748`).

Other checks: `rustfmt --check` on the 780 tracked `.rs` files of rcfd-api and rcfd-fv, clean. `cargo clippy -p rcfd-fv
-p rcfd-api --release --all-targets -- -D warnings`, clean. `docs_site` (rcfd-cli) 2 passed. Studio: `npm run
test:unit` with `RCFD_BIN` on this build, 570 passed, 34 skipped (the capability tests among the passed). `python
scripts/process_report.py --check`: one failure, "generated file is not current: docs/adr/index.md", which is the
lead's file (rule 9).

Not run: the packaged part of `npm test` in `apps/studio-web` (`package:dir` and the Electron end-to-end project); it
wants the four engine binaries in the worktree's own `target/release`, and this job builds into its scratch folder. No
Studio source changes; the inventory and its report are the only Studio files touched.

Edits of goldens, each in its own commit: 226fdb464 regenerates `apps/studio-web/capabilities/inventory.json` (`npm run
capabilities`, `RCFD_BIN` on this build: 39 rows added, `counts.case_key` 984 to 1023, `counts.total` 1420 to 1459)
and the generated `docs/studio-coverage.md` (the same counts and the two new sections in the list). Additive, so
allowed by the maintainer's standing answer of 2026-12-17; listed here for the maintainer.

Additions outside the new module: `SlidingJoin::with_load_patches` in `rcfd_fv::motion_mesh` (the walls `load` sums;
without it the rotor walls, as before), `dynmesh::compile_t` made `pub(crate)`, and in `sim/sliding.rs` the key, the
check and a boxed motion source in place of the `Prescribed` value (a constant-speed `Prescribed` when `motion` is
empty, so the calls and the numbers of an existing case are the same: B, BH and X).

Behaviour of existing cases: none changes.

Size (actual): done; 0; 0; 0; 900000

Decision by the registered rule: **done**. Every row is met and every negative control fails its check as it must.
The hosted gate is addendum 2.

### Open questions for the maintainer

None. The choices of the design were taken on the maintainer's standing instruction of 2026-11-11 and are in the
registration. For the maintainer's eye only: commit 226fdb464 (the additive inventory edit above).

### For the lead: roadmap entries

> status: done

> ADR 1241, 2026-12-18, done: the optional tables [motions.<name>] (fixed, prescribed or solved rotations) and [connectors.<name>] (spring, damper, constant, table, limit, brake, controller) and [mesh.sliding] motion = <name> are in the case tree (rcfd_api::motions), on the two annulus generators and on a named pair; tree runs of a free rotor, a constant torque, a table torque, a table against time with a speed limit and a brake, and two motions with a shaft and controllers equal the library runs of ADR 1233 bit for bit (limit 1e-12), a prescribed motion gives the bits of angular_velocity on the annulus, the sector and a named pair, an angle expression is turned exactly, and a missing region, an unknown connector end, angular_velocity with motion, an axis of zero length and a region under two motions are refused at load with the key and the line; the Studio inventory gains 39 case_key rows and loses or changes none, and cases without the keys keep their bits and hashes.

No follow-up. The same entries are in `docs/roadmap/proposals/1241-F-1069.json`, which passes
`python scripts/roadmap_proposals.py check docs/roadmap/proposals/1241-F-1069.json`.

## Addendum 2: the first hosted gate and the feature registry (2026-12-18)

Hosted gate run 50282279126 (`gate.yml`, windows-latest, 4 shards) on head a98954c58: **failure**. Shards 3/4 and 4/4,
`decide` and `complete` succeeded; shard 1/4 failed `feature_registry_f1108::n1_each_wrong_registry_is_refused_naming_its_cause`
and shard 2/4 failed `feature_registry_f1108::a2_every_table_is_a_feature_or_not_a_feature`, one test each and no
other. The base's run 50249096049 on main was green, so both are this item's.

Cause, reproduced on the worktree at a98954c58: the two new top-level tables were not entered in
`crates/rcfd-api/rules/feature_registry.json`. A2 prints "flow table motions is neither a feature nor listed as not a
feature" and the same for `connectors`; N1's case d (the not-feature `study` removed) expects exactly two coverage
problems and found four, the same two beside its own.

Why the runs of addendum 1 missed it: row X of the registration lists the sliding, motion and schema files and the
`--lib` tests, and no file of the feature registry; the registration did not read ADR 0947's rule that every table of
the schema is entered in the registry, and the whole test suite of rcfd-api was not run on the worktree. A defect of
the registration's reading, not of a limit: no limit, check or set-up of this ADR changes.

Correction: two rows added to `not_features` of the registry, `motions` and `connectors` of the flow case, as
definitions that a technique names (as `registers` and `tables` are entered); the feature that turns the rotor is
`sliding`, which is entered already, and the catalogue of motion kinds and connector types is F-1075's. No test file,
golden, hash table or mutation patch is edited. With it, on the worktree: `feature_registry_f1108` 6 passed (1
ignored), `_f1109` 3 (2 ignored), `_f1109_restore` 2, `_f1110` 6, `_f1112` 6, `_f1113` 7, `_f1140` 4 (1 ignored),
`motions_connectors_f1069` 25, `rules_w19c` 8 (1 ignored), `baseline_hashes` 3 (1 ignored), and every test of
rcfd-mcp (26 binaries, which hold the registry's catalogue and its goldens) with 0 failed.

The decision of addendum 1 stands by the registered rule (no registered row is touched); the item is done when the
second hosted gate is green. That run is addendum 3.

## Addendum 3: the second hosted gate (2026-12-18)

Hosted gate run 50301143267 (`gate.yml`, windows-latest, 4 shards) on head 32961719c (addendum 2's commit, the code
and tests of addendum 1 with the two registry rows): **success**. `decide`, the four shards and `complete` succeeded;
`issues` was skipped, as on every run without a failure. The two tests of addendum 2 pass in it.

Decision by the registered rule: **done**. Every registered row is met (addendum 1), and the full gate is green on
the head that holds the correction of addendum 2. The gate branch `gate/f1069-motions-connectors-tables` is deleted.
