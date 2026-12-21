# ADR 1259: F-1071 registration: a rotating frame whose speed comes from a motion, with the term -dOmega/dt x r

Status: **REGISTERED 2026-12-21, written before any code of F-1071 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1071-motion-rotating-frame.md` and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1071-motion-rotating-frame`, base 9a7278cef (the brief
commit), worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1071-motion-rotating-frame`, scratch folder
`E:/projects/cfd/w49i-work/f1071-motion-rotating-frame-scratch`. The part is the whole item.

Size (agent): done; 0; 0; 0; 600000

(Expected done; no further registration; the D10 pair of runs is about two minutes in release, so no heavy record; no
question that rule 6 must leave open is foreseen; about 600 000 bytes read.)

## What was read

AGENTS.md, the rules (version 7) and the brief, whole. The entries of F-1069 to F-1072 and F-1224 in `docs/roadmap.json`.
ADR 0941 (D10, the data model, MO001 to MO007, the acceptance text of `time-varying-rotating-frame`), ADR 0183 amendment
P-C and its addendum by search, ADR 1233 (the derivations, the cases, the checks, addendum 1), ADR 1241 whole. The code:
`crates/rcfd-api/src/motions.rs` whole, `crates/rcfd-api/src/sources.rs` (the checks, `from_case`, `evaluate`),
`crates/rcfd-fv/src/sources.rs` (`RotatingFrame`), `crates/rcfd-fv/src/motion_mesh.rs` (the sources, the join),
`crates/rcfd-fv/src/ddt.rs`, the body-force parts of `crates/rcfd-fv/src/pimple.rs` and `pressure.rs`,
`crates/rcfd-api/src/sim.rs` (the transient step), `crates/rcfd-api/src/wall_motion.rs`,
`crates/rcfd-api/src/sim/sliding.rs`. The tests `exp_rot_pc.rs`, `solved_rotation_f1066.rs` and
`motions_connectors_f1069.rs`. `docs/process/tolerances.md`.

No published source is needed: the equation is Newton's law in a turning frame, derived below, and the closed forms are
ADR 0941 D10's. No vendor document was read.

## Derivation

A point at `r` (from a point of the axis) in a frame turning at `Omega(t)` about a fixed axis has the laboratory velocity
`v = w + Omega x r`, `w` its velocity in the frame. Differentiating in the laboratory, `d/dt|lab = d/dt|frame + Omega x`:

    a = dw/dt + 2 Omega x w + Omega x (Omega x r) + dOmega/dt x r,

so the momentum equation of `w` gains `-2 Omega x w - Omega x (Omega x r) - dOmega/dt x r`. The first two are ADR 0183
P-C's; the third is new.

**The discrete derivative.** Let `D` be the time scheme's difference for `dw/dt` (implicit Euler, or variable-step BDF2
with an Euler first step). Fluid at rest in the laboratory has `w_n = -Omega_n x r`, so `D w = -(D Omega) x r`. If the
term uses the same `D` on the frame's speeds, that state solves the discrete equation in time exactly, for any
`Omega(t)` and either scheme; with another difference it would leave `(D Omega - dOmega/dt) x r`. The term therefore uses
the scheme's own difference of `Omega_n, Omega_{n-1}, Omega_{n-2}`, with the scheme's own weight in `bdf2_bounded`
(whose `theta` is invariant under a scaling of the history, so it is the same for every component of `-Omega x r`).

**The speed of a step.** The Coriolis and centrifugal terms are implicit (re-evaluated every outer iteration), so they
take the speed of the end of the step:

- a constant `angular_velocity`: that number, no derivative term, nothing evaluated;
- a solved motion: the rate of the end of the step, from the fluid torque of the start of the step (ADR 1233);
- an `angle_expression`: `theta'(t_{n+1})`, taken as the derivative at the end of the quartic through the angle at the
  five points `t_n + k dt/4`: `(25 f_4 - 48 f_3 + 36 f_2 - 16 f_1 + 3 f_0) / (3 dt)`, error `(dt/4)^4 theta^(5)/5`. All
  points are inside the step, so a kink of the expression at a step's time is taken from the step's side and no time
  before 0 is evaluated. The secant that the sliding join needs (its mesh turns by the angle) is the mean speed of the
  step, `Omega' dt/2` away. The speed at `t = 0` is the same quartic's derivative at its start over the first `solver.dt`.

**A wall at rest in the laboratory** moves at `-Omega(t) x r` in the frame. Nothing in the tree gives that for a solved
speed, and the D10 case needs it (the outer cylinder). Its pressure condition also differs: the solver gives every wall
`dp/dn = n . b`, `b` the body force at the wall, which holds for a wall with `dw/dt + w . grad w = 0`. For the wall at
rest in the laboratory the absolute acceleration is zero, so `dp/dn = 0` for the static pressure: with the frame's terms
moved over, `n . (b - a_w) = n . a_abs = 0`. The present form leaves `n . b = -Omega^2 r . n`, an error of the size of
the centrifugal acceleration in the wall cell. (This is the finding of ADR 1122 D2 in the frame.) With
`centrifugal = false` the solved pressure is `p - Omega^2 r^2/2` and the condition is `dp/dn = -Omega^2 r_perp . n`.

**The load.** The viscous stress is the same in both frames (a rigid rotation has no strain rate) and so is the static
pressure, so the fluid torque on the rotor walls is `patch_force_moment` of the frame's fields.

## Probes done beforehand

With the engine built for F-1069 (main of 2026-12-18), cases with a constant `rotating_frame` only, before any code; case
texts and scripts in `probe/` of the scratch folder.

1. *Closed annulus* (`annulus_3d` 48 x 16 x 4, `r = 0.5` to 1, all walls `moving_wall` at `-1`, `Omega = 1`, from
   `-Omega x r`, one second): the largest `abs(w + Omega x r)/(Omega R)` is `1.44e-2` at `nu = 0.01`, `1.5e-3` at
   `nu = 0.1`, `3.7e-3` on 96 x 32, in the wall cells, independent of `dt`. This is the wall pressure condition above:
   everything else of that state is exact in the tangential direction on this mesh, and the radial truncation of the
   convection term (the second moments of the chords, `(Omega^2/(12 A)) sum L^3 n = Omega^2 L^2/(4 r)`, `L` the outer
   chord) is `4.3e-3 Omega^2 R` against the condition's `Omega^2 R`. With the condition corrected the estimate is
   `1.44e-2 * 4.3e-3 = 6e-5`; the tables below take `1e-4`.
2. *Full cylinder* (`pipe_sweep`, 16 core and 16 ring cells, `nu = 0.1`, `linear_upwind`): `1.43e-2`, at the corners of the
   core square, independent of `nu`, `dt` and the correctors. There the line between two cell centres misses the face centre
   by up to `0.02233 R` (computed from the mesh), so the linear interpolation of the exact field is wrong by up to
   `0.02233 Omega R`.
3. *D10 torque*: the frame at `Omega = 1` on `annulus_3d` 144 x 32 x 1 (`r = 1` to 2, the inner cylinder at rest in the
   frame, the outer at `-1`, `nu = 1`, `dt = 0.005`): `c_h/c - 1 = -1.598e-2`; ADR 1233 measured `-1.566e-2` (annulus) and
   `-1.606e-2` (sector) on the sliding pair. The difference changes the decay over `c T/I = 0.503` by `1.6e-4`.

## Design

One new module `crates/rcfd-api/src/frame_motion.rs` (load checks, the state of a driven frame), calls in `sources.rs`, one
call before the transient step in `sim.rs` and its error arm, two keys in `schema.rs`. In `rcfd-fv`:
`RotatingFrame::add_angular_acceleration` (`sources.rs`) and `ddt::rate` (`ddt.rs`), both added beside the existing code;
no existing function changes. `motions.rs` keeps its code; it is used through `drive`.

### The keys

- `sources.<n>.motion = ""` (string, omitted from hash and text at its default): for `type = "rotating_frame"`, the
  motion of `[motions]` that gives the frame's speed, about the motion's axis through its origin.
- `sources.<n>.laboratory_walls = []` (list of patch names, the same omission): with `motion`, the walls at rest in the
  laboratory. Their velocity is `-Omega(t) x r` (its tangential part on each facet, ADR 0072) at the end of each step, and
  their pressure condition is the one derived above. Each is written `velocity = "fixed"` with value 0.

Choices, each taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation); none changes a
default, an entry that exists or the scope:

1. `laboratory_walls` is a key beyond the acceptance's `motion`: without it the D10 clause has no set-up in the tree.
2. `rotation_axis`, `rotation_origin` or `angular_velocity` other than their defaults beside `motion` are refused at their
   key: the motion holds all three.
3. `region` of the motion is empty, or the source's `cell_zone` with `zone = "cell_zone"`.
4. A solved motion drives at most one frame; it needs `centrifugal = true` (the load reads the static pressure), laminar
   flow and a constant viscosity (the load reads `physics.nu`). Its walls are `force_patches`, or else the patches with
   faces in the zone, `velocity = "fixed"` of value 0 without an expression, that are not `laboratory_walls`.
   On a mesh with a rotational periodic pair the torque is multiplied by the number of sectors, `2 pi / pitch` (ADR 1233).
5. A run with a time-varying frame writes no restart file and refuses `restart.from`: the file does not hold the motion's
   state. A constant speed does both as today.
6. The monitors `frame_angle_<n>` and `frame_speed_<n>` hold the angle and speed at the end of each step when `motion` is
   written. The history file is F-1072's.

### The refusals

At `sources.<n>.motion`: `type = "mrf"` with a motion, **MO006** (an MRF zone is a frozen rotor; ADR 0941), with any
algorithm and with `transient_coupled`; `rotating_frame` with `simple` or `simplec`, MO006; another type; no motion of
that name; a fixed motion (MO003); a solved motion named by a second source or by `mesh.sliding.motion`;
`restart.from`. At their own keys: choices 2 to 4, `laboratory_walls` without `motion`, a name in it with no
`boundaries` entry or with another condition. At the build: a laboratory wall with a face outside the zone, or whose
facets are more than 0.1 (sine) from tangential to the rotation (it is no surface of revolution); no wall to load a solved
motion.

### The step (pimple)

Before the outer iterations: the load (solved), the speed of the end of the step, its difference by the time scheme, the
laboratory walls' velocity. In each outer iteration the source evaluates the frame's terms at that speed. After the step
the speed joins the history and a solved motion accepts its state. For a constant speed the path is the existing call with
the same numbers.

### Goldens

`baseline_hashes.rs` and the case hash tables are not touched. `apps/studio-web/capabilities/inventory.json` gains two
`case_key` rows (`case:sources.*.motion`, `case:sources.*.laboratory_walls`), regenerated in a commit of its own (additive;
the maintainer's standing answer of 2026-12-17).

## The cases

- **RA**: probe 1's closed annulus, `nu = 0.01`, central, `n_outer = 3`, `n_correctors = 2`, `dt = 0.02`, from rest, every
  wall `fixed` and in `laboratory_walls`, `angle_expression` of `Omega(t) = (1 - cos(pi t))/2` rad/s
  (`theta = (t - sin(pi t)/pi)/2`), 50 steps (`Omega` from 0 to 1), with `euler` and with `bdf2`.
- **RP**: probe 2's full cylinder closed by its end planes, the same motion and steps, `euler`, `nu = 0.1`, `linear_upwind`.
- **RC**: RA (`euler`) with `angular_velocity = 1` prescribed and the start `-Omega x r`.
- **C**: PC-3's sector text of `exp_rot_pc.rs` (`bdf2`, inlet, outlet, `moving_wall`, 10 steps) and RA's mesh from rest
  without laboratory walls (`euler`, 10 steps), each with `angular_velocity = 2` as today and with a prescribed motion of
  that speed.
- **D**: ADR 1233's S1 (`I = 20`, `Omega0 = 1`, `nu = 1`, `dt = 0.005`, 1200 steps, free): in the frame on probe 3's mesh,
  `pimple` with `n_outer = 2`, `outer` a laboratory wall, the start `u_Couette - Omega0 x r`; and the sliding run of the
  same rotor through `[mesh.sliding] motion` (ADR 1241's E1 text). Both on the full annulus and on the 60 degree sector
  (`annulus_3d_sector` 24 x 32 x 1 against ADR 1233's sector pair).

## Checks

Kinds by rule 14. `e(n)` is the largest `abs(w + Omega(t_n) e_z x r)` over the cells after step `n`, over
`Omega_max R_max`, with `Omega` in closed form. "Acceptance" is F-1071's, which leaves its limits to this registration.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| RA1, RA2 fluid at rest in the closed annular cylinder, the frame spun up, `euler`; `bdf2`: the largest `e(n)` over the steps | `<= 1e-3` | acceptance ("stays at rest in the laboratory frame ... at every step"); tolerances row 3 (a closed form exact for the continuum only) | `1e-4` | 10 | code verification |
| RP the same in the full closed cylinder | `<= 2.24e-2` | acceptance ("a closed cylinder"); the interpolation error of this mesh, probe 2 | `1.43e-2` | 1.6 | code verification |
| RC the same at a constant prescribed speed | `<= 1e-3` | as RA1 | `1e-4` | 10 | code verification |
| RN RA1 without `laboratory_walls` (the walls turn with the frame) | the largest `e(n)` `> 1e-2` | negative control of RA1 (ten times its limit) | `0.5` | 50 | code verification |
| S the frame's speed: the monitor `frame_speed_frame` of RA1 against `Omega(t_n)` | `<= 1e-6` rad/s | acceptance ("its speed per step"); tolerances row 3 | `6e-9` | 160 | code verification |
| C1, C2 a prescribed constant speed against today's `angular_velocity` on the two cases: the bit patterns of `u`, `p` and the face flux | equal | acceptance ("gives today's rotating_frame run bit for bit"); tolerances row 1 | equal | exact | unchanged default output |
| C3 C1 with the motion's speed one ulp above 2 | the bits differ | negative control of C1 | differ | exact | unchanged default output |
| C4 C1 with `angle_expression = "2 * t / 1 [s]"`: the largest difference of `u` over the largest `u` | `<= 1e-8` | tolerances row 2 (the same discrete problem by two routes) | `1e-12` | 10000 | code verification |
| D1 the frame's rotor, annulus; sector: the largest `abs(Omega_n/exp(-c t_n/I) - 1)` over the steps | `<= 2.15e-2` | acceptance ("gives the decay of D10"); ADR 1233 S1 | `1.28e-2` | 1.7 | code verification |
| D2 the same speeds against the sliding run's, annulus; sector: the largest `abs(Omega_n/Omega_n,sliding - 1)` | `<= 1e-3` | acceptance ("within a registered limit of the sliding run"); tolerances row 3 | `1.6e-4` | 6 | code verification |
| D2c D2 on the sector with `inertia = 20.2` in the frame | `> 1e-3` | negative control of D2 | `5e-3` | 5 | code verification |
| M1 `type = "mrf"` with a motion: with `simple`; with `pimple` and `transient_coupled = true` | refused by `Case::parse_toml`, path `sources.frame.motion` and its line, the message holding `MO006` | acceptance ("is refused with MO006") | refused | exact | code verification |
| M2 every other refusal of the design that the case alone gives, one fault each | refused by `Case::parse_toml` with the path the design names and its line | acceptance (the key); ADR 0941 MO003, MO006 | refused | exact | code verification |
| M3 the refusals at the build: a laboratory wall that is no surface of revolution; a solved motion with no wall | refused with the path `sources.frame.laboratory_walls`; `sources.frame.motion` | as M2 | refused | exact | code verification |
| M4 the texts of M1 to M3 without their fault | load and build, no diagnostic | negative control of M1 to M3 | load | exact | code verification |
| K1 the keys are optional: a case that writes neither has the hash and the text it had; `frame.motion = ""` written gives the same hash | as stated | acceptance ("a case without it keeps its bits and its case hash") | as stated | exact | unchanged default output |
| K2 the inventory gains exactly the two rows and loses or changes none | as stated | acceptance ("gains only the new keys"); rule 3 | as stated | exact | unchanged default output |
| H `case_hashes_w48u`, `w48v_case_hashes`, unedited | pass | acceptance (the case hash) | pass | exact | unchanged default output |
| BH `cargo test -p rcfd-api --release --test baseline_hashes` | unchanged, passing | rule 3 | passing | exact | unchanged default output |
| X the existing files, unedited: `exp_rot_pc`, `transient_sources`, `sources`, `rotating_foundation`, `mrf`, `f286_default_bits`, `f294_default_bits`, `motions_connectors_f1069`, `solved_rotation_f1066`, `sliding_named_interface_f1031`, `case_schema_page`, `schema_defaults_f834`, `rules_w19c`, the `feature_registry_*` files, every test of `rcfd-mcp`, `docs_site`, the Studio unit tests, `rotating_foundation` of rcfd-fv, and the `--lib` tests of `rcfd-fv` and `rcfd-api` | pass (heavy ignored records not run) | rule 3, rule 7; ADR 1241 addendum 2 | pass | exact | unchanged default output |

The acceptance's "generator meshes give identical results" is carried by C1, C2, H, BH and X, all on generator meshes.

### Mutations (rule 16)

Each against the new test file `crates/rcfd-api/tests/frame_motion_f1071.rs`, on the worktree with the file restored after
each; MU1 is committed as `crates/rcfd-api/tests/frame_motion_f1071.mutation.patch`.

- MU1 the term `-dOmega/dt x r` is dropped: RA1, RA2, RP expected.
- MU2 the term's sign is turned: RA1, RA2, RP expected.
- MU3 `bdf2` runs take the Euler difference: RA2 expected.
- MU4 the laboratory walls keep the body-force pressure condition: RA1, RC expected.
- MU5 the laboratory walls keep the speed of the start: RA1, D1, D2 expected.
- MU6 the sectors are not counted: the sector's D1 and D2 expected.
- MU7 the MO006 refusal of `mrf` is dropped: M1 expected.
- MU8 the solved motion is not accepted after the step: D1, D2 expected.

## Decision rule

Done when every row above is met. Partial when any row misses or is not run: the miss is kept as a `*_known_miss` test with
its limit and diagnosed. A failed negative control makes its check's row unproven and the item partial. Todo if a motion
cannot drive the frame at all. The inventory edit is reported for the maintainer; the item is done with it by the standing
answer of 2026-12-17 only if K2 shows it to be additive.

## What is not covered

A constant `rotating_frame` without a motion keeps its wall pressure condition at a `moving_wall` (probe 1): a default,
so not changed here; RC shows the difference `laboratory_walls` makes. A frame under a dynamic mesh or a sliding join
(refused today). The sub-iterated coupling (F-1067). A history file (F-1072). An inflow or outflow
that is steady in the laboratory is written by the user in the frame with an expression of `t`, which a solved speed does
not give. `boundaries.<p>.radial_frame_rate` stays a constant. MRF with a time-varying speed.

## Amendment 1 (2026-12-21): two defective set-ups, K1 and M3

Written after the first run of the test file and before the corrected runs. Two tests failed on their own text, neither on
the engine:

- K1 asserted that the written text of the case does not hold the substring `motion` anywhere. It holds
  `motion = "prescribed"` of another table's default. The corrected test looks at the keys of the written `sources.frame`
  table and at the top-level tables, which is what K1 registers.
- M3 (and M4 in the same test) made its box case by replacing `outer` by `xmax` in the whole text, which also made
  `n_xmax` of `n_outer`, so the case did not parse. The corrected test replaces the patch names in quotes and in the table
  headers only.

The limits do not change. The first forms stay as the ignored records `k1_first_form_defective_record` and
`m3_first_form_defective_record`.

## Addendum 1: results (2026-12-21)

Release profile, Windows, the worktree of the registration. The first run of the test file is on commit cd0cf44a8's code
(rustfmt of the new files apart); K1 and M3 are the corrected tests of amendment 1.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| RA1 closed annulus spun up, `euler` | `<= 1e-3` | `4.40e-5` | yes |
| RA2 the same, `bdf2` | `<= 1e-3` | `4.78e-5` | yes |
| RP full closed cylinder | `<= 2.24e-2` | `1.474e-2` | yes |
| RC constant prescribed speed | `<= 1e-3` | `4.55e-5` | yes |
| RN walls that turn with the frame | `> 1e-2` | `0.902` | yes |
| S the frame's speed | `<= 1e-6` rad/s | `6.09e-9` | yes |
| C1 sector, `bdf2`; C2 closed annulus, `euler`: values that differ | 0 | 0 of 2848; 0 of 22464 | yes |
| C3 one ulp of speed | differ | 2082 values differ | yes |
| C4 the angle expression of a constant speed | `<= 1e-8` | `1.14e-14` | yes |
| D1 against the closed form, annulus; sector | `<= 2.15e-2` | `1.278e-2`; `1.253e-2` | yes |
| D2 against the sliding run, annulus; sector | `<= 1e-3` | `1.13e-4`; `8.74e-4` | yes |
| D2c inertia 20.2, sector | `> 1e-3` | `3.94e-3` | yes |
| M1 `mrf` with a motion, `simple`; `pimple` | refused, MO006, key and line | refused so | yes |
| M2 the 16 other refusals | refused, key and line | refused so | yes |
| M3 the two refusals at the build; M4 the controls | refused; accepted | refused; accepted | yes |
| K1 the keys are optional | as stated | not written, the same hash | yes |
| K2 the inventory | two rows more, none changed | two rows more, none changed (the diff) | yes |
| H `case_hashes_w48u`; `w48v_case_hashes` | pass | pass; 43 files, the same hashes as the F-1069 build | yes |
| BH `baseline_hashes` | unchanged, passing | 3 passed, 1 ignored | yes |
| X the existing files | pass | 105 test binaries, 763 passed, 107 ignored; Studio unit 575 passed, 29 skipped | yes |

### Mutations

| Mutation | Caught by |
| --- | --- |
| MU1 no `-dOmega/dt x r` (committed) | RA1 `0.692`, RA2 `0.696`, RP `0.219` |
| MU2 its sign turned | RA1 `1.38`, RA2 `1.39`, RP `0.438` |
| MU3 the Euler difference under `bdf2` | RA2 `1.17e-2` |
| MU4 the body-force pressure condition at laboratory walls | RA1 `1.43e-2`, RA2 `1.44e-2`, RC `1.44e-2` (RP does not see it) |
| MU5 laboratory walls at the start's speed | RA1 `0.901`, RA2 `0.903`, RP `0.986`, sector D1 `0.146` |
| MU6 sectors not counted | sector D1 `0.522` |
| MU7 no MO006 for `mrf` | M1 |
| MU8 the solved motion not accepted | sector D1 `0.652` |

### Deviations and remarks

- K1 and M3 failed at first on their own text (amendment 1); no limit and no engine code changed after a run.
- D2 on the sector is 5 times its estimate (margin 1.14, not 6). The estimate used probe 3, the annulus' torque in the
  frame; the sector's was not probed. The two frame runs differ from each other by `2.4e-4` and the two sliding runs by
  `7.5e-4` in the other direction, so most of it is the sliding sector's own departure. It is not diagnosed further.
- RP's margin is thin by construction: it is the interpolation error at the core corners of the `pipe_sweep` mesh, and it
  tells the term's presence (MU1, MU2) but not the wall condition (MU4). RA carries that.
- RC ran twice in the registered run (a name filter matched two tests), with the same number.
- MU2 to MU8 were built once behind an environment variable in place of seven builds (the switch at 0 gives RA1, RA2, RP,
  RC, M1 and the sector's D unchanged), and D under MU5, MU6 and MU8 was run on the sector only.
- The D annulus test took 108 s beside a build; it stays in the normal suite (rule 7's bound is about two minutes).
- The rotor rules RP102 and RP103 leave out a source with a motion (`rotor_rules.rs`): its axis and speed are written in
  the motion. Not in the registered design; the rule would have warned about keys that are refused.
- `w48v_case_hashes` holds one ignored printing tool, no assertion; it was run and its output compared with the F-1069 build's.
- `structural_run_f990` of rcfd-mcp failed first because `rcfd-solid-run` was not built; built, it passes.

### Not run, not covered by a check

The whole `npm test` stops in `package:dir`, which looks for the engine in the worktree's own `target/release`; the unit
project was run instead. No check runs a restart: that a run with a varying frame writes no restart file, and that a
constant prescribed speed restarts, are by the code only (the refusal of `restart.from` is M2). The heavy ignored records
of the existing files were not run. `centrifugal = false` with laboratory walls has no check. The hosted gate is started
after this addendum.

### Additive golden edit

`apps/studio-web/capabilities/inventory.json` (its own commit, with the counts of `docs/studio-coverage.md`):

    +{"id":"case:sources.*.laboratory_walls","kind":"case_key","source":"settings.schema","type":"array"}
    +{"id":"case:sources.*.motion","kind":"case_key","source":"settings.schema","type":"string"}

with the counts `case_key` 1024 to 1026 and `total` 1460 to 1462.

Size (actual): done; 0; 0; 0; 700000

Decision by the registered rule: **done**. Every row is met and every negative control fails its check as it must.

### Open questions for the maintainer

None. The choices of the design were taken on the maintainer's standing instruction of 2026-11-11 and are in the
registration.

### For the lead: roadmap entries

> status: done

> ADR 1259, 2026-12-21, done: sources.<n>.motion = <name> gives a rotating_frame source on pimple its speed at every step from a prescribed or solved motion, with -dOmega/dt x r in the time scheme's own difference, and sources.<n>.laboratory_walls names the walls that stay at rest in the laboratory; fluid at rest in a closed annular cylinder spun up to 1 rad/s stays at rest within 4.4e-5 (euler) and 4.8e-5 (bdf2) of Omega R (limit 1e-3) and in the full cylinder within 1.47e-2 (limit 2.24e-2, the mesh's interpolation error), a constant prescribed speed gives the bits of angular_velocity, the free rotor of D10 decays within 1.1e-4 (annulus) and 8.7e-4 (sector) of the sliding run (limit 1e-3), and mrf with a motion is refused with MO006; the Studio inventory gains two case_key rows and loses or changes none.

No follow-up. The same entries are in `docs/roadmap/proposals/1259-F-1071.json`.

## Addendum 2: two refusals that M2 had left out (2026-12-21)

M2 registers every refusal that the case alone gives; the test of addendum 1 held 16 and missed two: a solved motion that
`mesh.sliding.motion` names too, and a temperature-dependent viscosity (`properties.viscosity.law`) under a solved motion.
Both are now in `m2_a_motion_that_the_sliding_join_turns_and_a_viscosity_law_are_refused`; on their first run both are
refused with the key and the line. M2 is met with 18 refusals. No engine code changed; the decision stays **done**.

## Addendum 3: a frame refuses a motion that translates (2026-12-21, by the lead)

Written on the merge of this item with F-1070 (ADR 1258), before any push to main. F-1070 lets a solved motion translate
(`dofs = ["translation"]`) for `dynamic_mesh.region_motion`; `[mesh.sliding]` refuses such a motion, but a `rotating_frame`
source, written on a branch of its own, accepted it: on the merged tree the case of `frame_motion_beside_region_motion.rs`
loaded with no diagnostic. The frame now refuses it at `motions.<name>.dofs`. The test failed before the change and passes
after it, its controls (no `dofs`, `dofs = ["rotation"]`) load before and after. No limit and no existing test changes. A
dynamic mesh beside a frame needs no such check: it is refused with every momentum source (ADR 0033 D2).
