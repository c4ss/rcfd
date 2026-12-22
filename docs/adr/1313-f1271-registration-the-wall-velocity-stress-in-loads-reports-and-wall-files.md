# ADR 1313: F-1271 registration: the wall-velocity stress in loads, reports and wall files

Status: **REGISTERED 2026-12-22, written before any code of F-1271 was committed and before any registered run.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1271-wall-velocity-consumers.md` ([the brief](briefs/f1271-wall-velocity-consumers.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1271-wall-velocity-consumers` at a6b1a193e
(the lead's ninth batch b601ed074 with F-1246, dfbfaa549, merged). Scratch folder
`E:/projects/cfd/w49i-work/f1271-wall-velocity-consumers-scratch`.

Size (agent): done; 0; 0; 0; 120000

## Why

[ADR 1305](1305-f1246-registration-the-wall-stress-of-a-wall-moving-along-itself.md) (F-1246) gave the wall of a coupling the velocity
gradient along the wall from the wall's own points. The body motions, the reports and the wall files kept the wall cell, or
nothing at all.

## Who uses which evaluation today

The viscous load of a wall per area is `-rho nu (s + n (n . s) + q)`, `s = (u_wall - u_c)/dn`, `q` the tangential part of `(grad u)^T n`. For
a rigid motion of the wall with angular velocity `w`, `q = n x w`.

| output | function | `q` today | with the key |
|---|---|---|---|
| `wall_shear`, `wall_y_plus` in `wall_<patch>.vtp` (laminar, constant viscosity) | `rcfd_post::derived::wall_shear` by `postproc::wall_arrays` | **left out** | wall |
| reports `force`, `moment`, `force_coefficient`, with the `*_effective` and `total_second_order` components | `rcfd_post::integrals::wall_force_and_moment*` by `Simulation::eval_report` | wall cell | wall |
| load of a solved body (`dynamic_mesh.six_dof`), loose and strong; of a region motion | `MovingMesh::load`, `fsi::strong_step_motion` | wall cell | wall |
| load of a solved rotation on `[mesh.sliding]` | `SlidingJoin::load` | wall cell | wall |
| load of a solved rotating frame | `FrameMotion::begin` | wall cell | wall |
| the wall of `[cosim]` | `cosim::FlowWall` | wall cell | wall, from its points (ADR 1305) |
| report `y_plus` (turbulent runs) | the turbulence model's own `y_plus_boundary` | not a function of `q` | unchanged |
| `turbo::torque_on_fluid`, `design/adjoint.rs` (library, no case key) | `wall_force_and_moment` | wall cell | unchanged |

`docs/particles.md` describes the wall shear as a drive of the wall film; no program of the repository reads the arrays back.

## What today's outputs lack: exploratory measurement (disclosed, not a registered run)

The design below was coded on a `git archive` copy with its own target folder and the tests ran there (`p1.log`, `p2.log`, `p3.log`).

**The turning cylinder of the acceptance**: `R1 = 1`, `R2 = 2`, 128 x 32 cells. The shear on the inner wall is `mu (dv/dr - v/r) = -(5/3 + 1) mu
Omega`; the written one keeps `5/3`, so it lacks 37.5 % of the stress (50 % for `R2 -> oo`), at every mesh.

| | exact | today | with the key |
|---|---|---|---|
| torque of the report, wall turning over a fixed mesh | `-1.675516` | `-1.648614` (-1.6 %) | `-1.674505` (-0.06 %) |
| torque of the written wall shear, the same | `-1.675516` | `-1.046439` (**-37.5 %**) | `-1.674505` (-0.06 %) |
| the report, wall turning with the mesh | `-1.675516` | `-1.650322` (-1.5 %) | `-1.676241` (+0.04 %) |
| the written wall shear, the same | `-1.675516` | `-1.048216` (**-37.4 %**) | `-1.676241` (+0.04 %) |
| `y+` of the first cell | | `0.02027` | `0.02564` (the root of the stress: 21 % low today) |

**The fan passage** `cases/axial_fan_sector/axial_fan_sector.toml` as shipped (laminar, `nu = 0.02`, rotating frame at 20 rad/s; hub and
blade at rest in the frame, the casing turning backwards in it), converged in 356 iterations:

| torque about the axis | report today | report with the key | written shear today | written shear with the key |
|---|---|---|---|---|
| casing | `0.113609` (+0.44 %) | `0.113115` | `0.146755` (**+29.7 %**) | `0.113137` |
| hub | `-2.7692e-3` (-0.50 %) | `-2.7831e-3` | `-2.7818e-3` | the same bits |
| blade (pressure included in the report) | `-4.7034e-2` (-1.5 %) | `-4.7756e-2` | `-9.7335e-3` | the same bits |

**What it means for the fan work.** Reports are wrong by the order of a per cent, and by less as the wall cell shrinks. The written wall
shear on a wall that turns *in the frame of the run* is wrong by a fixed share that no mesh removes: `mu Omega` against the
stress. The hub and the blades of a rotating-frame run are at rest in the frame, so theirs is right; the casing's is not. That
share falls with the Reynolds number: for a 120 mm fan at 2000 rpm in air (`Omega = 209 1/s`, `nu = 1.5e-5`, an assumed friction
velocity of `0.6 m/s`) it is `Omega nu/u_tau^2`, about 0.9 %. So the item matters for laminar shafts, seals and bearings, and little for a
turbulent fan, whose runs write no `wall_shear` today in any case. The last estimate is arithmetic, not a measurement.

## Design

### D1. The gradient from the wall's faces

`sixdof::wall_tilt(geom, patch, u_boundary) -> q` per wall face: the tangential vector `q` that fits `q . (x_k - x_f) = n_f . (u_k - u_f)`
over the faces `k` of the patch that share a point with `f`, by least squares with the weight `1/d^2`. For `u = v0 + w x r` the right side is
`(n_f x w) . (x_k - x_f)`, so the fit is exact for every rigid motion on a wall of any shape, over edges and at the rim of a patch as well; it is
exactly zero for a wall at rest, in translation, or plane and sliding in itself. If the neighbours lie on one line (a mesh one
cell deep) the direction they do not see gets zero.

It needs only the face velocities of the boundary condition, so it is the same for a mesh that moves, a `moving_wall`, a velocity
expression, a sliding rotor and a rotating frame. ADR 1305 evaluated the points of the wall instead, which these consumers do not
have; its objection to a fit (edges, rims) does not hold for this form, because the normal of the face itself is used, not the
neighbours'. The wall of `[cosim]` keeps the evaluation of ADR 1305, and row L5 compares the two. Taken on the maintainer's standing instruction of 2026-11-11 (take
the recommendation).

`moving_wall` with `wall_velocity_projection = "tangential"` turns the velocity of each facet into its plane. On facets that are not
symmetric about their centre this is no rigid motion, and the fit has an error of first order in the facet: on the casing of the fan passage
14 % of `Omega` on the worst face, 0.17 % in the mean, 1.5e-4 in the torque (row GT).

### D2. The option

- `sixdof::WallStress { OwnerCell (default), WallVelocity }`, moved from `cosim`, which re-exports it. `PimpleSettings::wall_stress` carries it to the
  body motions, which all hold the flow solver; no signature of a public function changes. `sixdof::patch_force_moment_with` takes the
  parts of the load in one struct.
- `integrals::wall_force_and_moment_wall_velocity`, `wall_force_and_moment_second_order_wall_velocity`, `derived::wall_shear_wall_velocity` beside the existing functions.
- With a turbulent wall viscosity `q` gets the same effective viscosity that the transposed part has today.

### D3. The case key

The optional table `[solver.wall_loads]` with the key `stress = "owner_cell" | "wall_velocity"`; one key for every output of the table
above. Refused at the key with the compressible, multiphase and variable-density solvers. Additive: a row of the Studio inventory
and an entry of `schema_ui.toml`.

The first draft on the scratch copy was a plain key `solver.wall_stress`. `case_hashes_w48u` (row H1) failed with it: a plain key with a default enters the data,
text and hash of every case, 29 recorded ones among them. The test's list of such keys was not extended; an optional table stays out of a case
that does not set it, the way `solver.rhie_chow` and `solver.gradient_equations` went. With the table H1, the schema, registry and
`schema_ui.toml` tests passed on the copy (`q2.log`).

## Checks

Test file `crates/rcfd-api/tests/wall_stress_key_f1271.rs`. Estimates are the values of the exploratory run.

| id | check | limit | source of the limit | estimate | margin | kind |
|---|---|---|---|---|---|---|
| S1 | wall turning over a fixed mesh, 128 x 32, steady: torque of the report against the closed form | `<= 1e-2` | acceptance of F-1271 | `6.0e-4` | 16 | code verification |
| S2 | the same: integral of `wall_shear` read back from the written `wall_cylinder.vtp` | `<= 1e-2` | acceptance of F-1271 | `6.0e-4` | 16 | code verification |
| M1 | the ring and its mesh turning, outer wall at rest on it, 100 steps to `t = 2`: the report | `<= 1e-2` | acceptance of F-1271 | `4.3e-4` | 23 | code verification |
| M2 | the same: the written wall shear | `<= 1e-2` | acceptance of F-1271 | `4.3e-4` | 23 | code verification |
| Q | S and M with the key and without it: velocity at the end | equal bits | tolerance table, bit identity (no load drives these flows) | equal | 1 | code verification |
| G | `wall_tilt` of an oblique rigid motion on blade, hub and casing of the fan passage against `n x w`, worst face; of a translation; of a plane wall sliding in itself | `<= 1e-10`; exactly 0; exactly 0 | tolerance table, closed form (exact scheme) `1e-9`, tightened | `2.1e-13` | 470 | code verification |
| GT | the casing with the velocities of `moving_wall`, tangential: the torque of `q` | `<= 1e-2` | acceptance of F-1271, its torque limit | `1.5e-4` | 68 | code verification |
| H | a flow without symmetry on the ring: reports `force` viscous, `moment` total, `force` `total_second_order`, and every face of the written shear, against the formula written out in the test | `<= 1e-10` | tolerance table, closed form, tightened | `8.5e-13` | 118 | code verification |
| L1 | free body, loose coupling: `I dw/dt` of a step against the report at its start, key on and off | `<= 1e-8` | tolerance table, two routes, loosened for the difference of two speeds | `2e-15` | 1e6 | code verification |
| L2 | free body, strong coupling (tolerance `1e-9`): against the report at the end of the step | `<= 1e-7` | 100 times the coupling's own tolerance | `9.7e-11` | 1000 | code verification |
| L3 | solved rotor on `[mesh.sliding]`: as L1 | `<= 1e-8` | as L1 | `3e-15` | 1e6 | code verification |
| L4 | solved rotating frame: as L1 | `<= 1e-8` | as L1 | `3.3e-11` | 300 | code verification |
| L5 | the key reaches the wall of `[cosim]`; its torque (points) against `patch_force_moment_with` (faces) | `<= 1e-10` | tolerance table, closed form, tightened | `2e-16` | 1e6 | code verification |
| LK | L1 to L5: the load with the key apart from the default's | `>= 1e-3` | a thirtieth of the gap expected from the wall cell (3 %) | `3.2e-2` | 31 | code verification |
| V | refusal at the key with three solvers and none without it; an unknown value; an unknown patch and a wrong length | each | rule of the sibling keys and functions | refused | 1 | code verification |
| D | default: torque, velocity, wall shear and y+ of four short runs (fixed, turning, loose body, strong body) against the hash `0x5e5cef0af9391379`, recorded on the unchanged code at a6b1a193e (one machine, ignored test) | equal hash | tolerance table, bit identity | equal | 1 | unchanged default output |
| F | the fan passage (ignored record, printed): hub shear unchanged; casing torque of the report against the written shear | `0`; `<= 1e-2` | a wall at rest has `q = 0`; acceptance of F-1271 | `0`; `1.9e-4` | 1; 52 | code verification |
| X0 | `baseline_hashes`, the schema, registry and golden tests, the existing tests of force reports, body motions, sliding, frames and coupling, unit tests of the touched crates, `docs_site`; none edited | pass | tolerance table, bit identity | pass | 1 | unchanged default output |

Negative control NC1: without the key the written wall shear of S and of M misses the closed form by at least `0.3` (`0.375` expected).

| mutation | expected to be caught by |
|---|---|
| MU1 the written wall shear ignores the key (**committed** as `wall_stress_key_f1271.mutation.patch`) | S2, M2, H |
| MU2 the force reports ignore it | S1, M1, H |
| MU3 the second-order report ignores it | H |
| MU4 the sign of `wall_tilt` | G, S, H |
| MU5 five load sites, each on the owner cell: body loose, body strong, sliding, frame, wall of `[cosim]` | L1, L2, L3, L4, L5, one each |

MU5 is one build: its five edits lie in five functions, each reached by one of the tests.

## Decision rule

**Done** if every row meets its limit in the one registered run, NC1 holds and every mutation is caught. **Partial** if a limit is
missed with a recorded number or met only after an amendment. No clause claims agreement with a measured case.

## Not covered

`turbo::torque_on_fluid` and the adjoint objective; a wall shear array for turbulent or variable-viscosity runs, which is refused today; the first-order
error of the one-sided normal difference; walls that deform within a facet; the measurement of a turbulent fan.

## Amendment 1 (2026-12-22, before its run): the case key is taken out

The registered run at 5a2e3c957 met every row of the test file with the key. X0 did not pass: `d1_a_case_without_the_table_and_the_schema_keep_their_bytes` in
`crates/rcfd-api/tests/sliding_deforming_case_f1044.rs` (F-1044) compares a digest of the whole case schema, without its own table, with the constant
`BASE_SCHEMA`. Every new key of the schema changes it. With `solver.wall_loads` also removed the digest is the recorded `14310203211931309339`, so the key is
the only cause (`d1.log`). The brief rules this case: the key is left out, the library part finished, the test, line and options reported.

What changes:

- **Selection**: `Simulation::set_wall_stress(WallStress)` in place of `[solver.wall_loads]`, the form of `set_sliding_time_scheme` and
  `set_rotation_coupling`. It acts on every consumer of the table above except the wall of `[cosim]`, which has the field `FlowWall::wall_stress`. The schema,
  `schema_ui.toml`, the Studio inventory and `cosim_case.rs` are those of the base again.
- **Row V**: the setter refuses the three solvers and leaves the run as it was; an unknown value cannot be written any more. **Row L5**: the field in
  place of the key.
- **MU5**: the fifth site, the wall of `[cosim]`, is no longer an edit of this item; the mutation has four sites, L1 to L4.
- The test file is now `wall_velocity_consumers_f1271.rs`. **No limit changes**; every row runs again.
- The key with its table, refusals, documentation and inventory row is kept on the local branch `f1271-wall-loads-key`.

By the decision rule the verdict can now be **partial** at best, because the rows are met after an amendment and no case key selects the option.

## Addendum 1 (2026-12-22): results

**Verdict by the decision rule: partial.** Every row is met, after amendment 1: the case key is taken out, so the clause of the acceptance that a
key selects the option is open. The registered run (5a2e3c957, with the key) and the run of the amendment (3bfac9967, with the setter) gave the
same value in every row, digit for digit; they are also those of the exploratory run: same machine, same formulas.

| id | limit | both runs |
|---|---|---|
| S1; S2 | `1e-2` | `6.03e-4`; `6.03e-4` (torque `-1.674505`, exact `-1.675516`) |
| M1; M2 | `1e-2` | `4.32e-4`; `4.32e-4` (`-1.676241`) |
| Q, S and M | equal bits | equal |
| G blade, hub, casing; translation; plane wall | `1e-10`; 0; 0 | `2.1e-13`, `4.2e-14`, `2.6e-14`; 0; 0 |
| GT | `1e-2` | `1.47e-4` (worst face `1.4e-1`, mean `1.7e-3` of `Omega`) |
| H viscous, moment, second order, written shear | `1e-10` | `8.5e-13`, `8.9e-16`, `3.2e-14`, `4.2e-15` |
| L1, key on; off | `1e-8` | `2.2e-15`; `1.9e-15` |
| L2 | `1e-7` | `9.7e-11`; `9.2e-11` |
| L3 | `1e-8` | `3.3e-15`; `2.3e-15` |
| L4 | `1e-8` | `2.4e-11`; `3.3e-11` |
| L5 | `1e-10` | `2.2e-16` |
| LK, L1 to L5 | `>= 1e-3` | `3.5e-2`, `3.4e-2`, `3.2e-2`, `4.1e-2`, `4.2e-2` |
| V | each | met (key, then setter) |
| D | equal hash | equal |
| F hub; casing | 0; `1e-2` | 0; `1.9e-4` |
| X0 | pass | pass: 1904 passed, 0 failed, 538 ignored. `rcfd-fv` and `rcfd-post` were run whole at 5a2e3c957 (unchanged since), except that 67 heavy files that call no wall load (immersed, overset, multiphase, wave drive and the like) were stopped by hand after 8 s to free the machine: they did not finish and are left to the hosted gate. Five more were stopped the same way, do call a wall load, and were then run whole. With the key one test failed (amendment 1) |
| NC1, S; M | `>= 0.3` | `0.375`; `0.374` |

The tables of the exploratory measurement stand for the registered run too.

**Mutations**, on a copy with a target folder of its own; the unmutated copy passed.

| mutation | caught by |
|---|---|
| MU1 the written wall shear ignores the option (committed) | S2, M2, H |
| MU2 the force reports ignore it | S1, M1, H, L1 to L4 |
| MU3 the second-order report ignores it | H |
| MU4 the sign of `wall_tilt` | G, GT, S, M, H, L5 |
| MU5 four load sites on the owner cell | L1, L2, L3, L4, one each |

All five were caught, by the rows the registration named and more.

**The body of L1 and L2 turns freely**, not about one axis: with `rotation = "about_axis"` the key `dynamic_mesh.six_dof.angular_velocity` is
accepted and has no effect, because the rate about the axis starts at zero and overwrites it (`sixdof.rs`, the projection of the single-axis state). Seen in
the exploratory run, where such a body stayed at rest. Not changed here; proposed below.

**One change of form**: the second-order report first chose its function before the call, which broke the context of `f1145_wall_force_report_component.mutation.patch`; it now
evaluates the variant after the unchanged call. Changed before the registered run.

**Checks of form.** rustfmt on the tracked files of `rcfd-fv`, `rcfd-post` and `rcfd-api`: clean. Clippy of the three with all targets and `-D
warnings`: clean. All 409 mutation patches apply. `process_report.py --check`: only `docs/adr/index.md` is not current, the lead's file.

**Existing tests, goldens, hash tables**: none edited, nothing additive.

### Held: the case key

`[solver.wall_loads] stress = "owner_cell" | "wall_velocity"`, with refusals, documentation, `schema_ui.toml` entry, inventory row and a test of its own, is one commit on
the local branch `f1271-wall-loads-key` on top of 3bfac9967. Commit 575ac4368; its three tests, `ui_metadata_adr0730`, `case_schema_page`, `case_hashes_w48u` and `feature_registry_f1111` pass there (22 tests, `k1.log`). It breaks one existing test: `crates/rcfd-api/tests/sliding_deforming_case_f1044.rs`,
`d1_a_case_without_the_table_and_the_schema_keep_their_bytes`, the row that compares the digest with `BASE_SCHEMA`. That constant holds the whole case schema of 970458bf0, so
**every** later additive key breaks it. Options:

1. D1 also removes `solver.wall_loads` before the digest: one line. The next key meets the same wall.
2. D1 digests the `dynamic_mesh` section only, which is what F-1044 changed: the constant is recorded once more, and later keys elsewhere pass. **Recommended**: the
   text, JSON and hash of whole cases are compared by the test's other rows and by `case_hashes_w48u`.
3. No key: the option stays in the library.

**Not covered**: as registered.

Size (agent): partial; 1; 0; 1; 150000 (the bytes estimated, not counted)

### Open questions for the maintainer

Which of the three options for D1; with 1 or 2 the branch of the key can be merged as it is.

### For the lead: roadmap entries

> status: partial

> ADR 1313, 2026-12-22, partial: Simulation::set_wall_stress(WallStress::WallVelocity) takes the velocity gradient along a wall from the wall's own velocity (sixdof::wall_tilt, exact for rigid motions) in the force, moment and force_coefficient reports, the load of solved bodies, sliding rotors and rotating frames, and wall_shear and wall_y_plus of the output files. Between a turning and a resting cylinder (128 x 32) the report and the integral of the written wall shear are within 6.1e-4 of the closed-form torque over a fixed mesh and 4.4e-4 on a turning one (limit 1e-2). The default's written shear lacks 37.5 % there on every mesh, its report 1.6 %. On the shipped laminar fan passage the casing's written shear torque is 29.7 % too large by default, the reports are within 1.5 %, hub and blade shear are right; for a turbulent 120 mm fan the part is estimated at 0.9 %, and wall_shear is not written there. Defaults keep their bits; five of five mutations caught. The case key solver.wall_loads.stress was built, met the same limits, and is held on branch f1271-wall-loads-key: it changes the schema digest of an existing test.

> gap: No case key selects the option (nor for the wall of [cosim], which has the field FlowWall::wall_stress): the additive key changes BASE_SCHEMA in sliding_deforming_case_f1044.rs, test d1. The key is ready on branch f1271-wall-loads-key and needs the maintainer's word on that one test.

> Follow-up `six-dof-single-axis-initial-speed`: The initial angular velocity of a six-dof body that turns about one axis. Every limit not stated here is registered in the ADR before the run. dynamic_mesh.six_dof.angular_velocity acts for rotation = "about_axis" and "hinge": the body starts at the component along the axis, or a non-zero value there is a located error that says what to write instead. Today the key is accepted and has no effect: the state's rate about the axis starts at zero and overwrites it (found in ADR 1313). Cases without the key keep their bits; an existing case that sets it with such a rotation is listed in the ADR with what changes.

The same entries are in `docs/roadmap/proposals/1313-F-1271.json`.

## Amendment 2 (2026-12-22, before its run): the case key comes back

Written before any build of the merged tree. The maintainer approved on 2026-12-22 (second list, S6) that the row with `BASE_SCHEMA` leaves
`sliding_deforming_case_f1044.rs`; it is gone in 5daf52617, which is merged here. That edit is not one of this item. The branch `f1271-wall-loads-key`
(575ac4368) is merged after it (c412bb255), so D3 stands again, for the wall of `[cosim]` too. The setter of amendment 1 stays, and the key gives the run its first value.

Two things differ from 575ac4368:

- The table `[solver.wall_loads]` is also left out of the hash and of the written text while it holds its default (`hash_omit_default`,
  `write_omit_default`), as `solver.periodic_partner` beside it. Before, a case that wrote the default out had another hash than one without the table.
- The key's test compares more than one report: the rows KS and KH below.

Rows, all in `crates/rcfd-api/tests/wall_loads_key_f1271.rs`, on a ring `1 <= r <= 2` of 24 x 6 cells:

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| KS the key against the setter after 5 steps: steady and transient with a turning wall and a sheared start, and a body that follows its load. Compared: velocity, force and moment reports, second-order force report (without the body), wall shear, y+, body rate | 0 differing bits | equality, the same function by two selections (`docs/process/tolerances.md`, unchanged output) | 0: both set one enumeration before the first step | none | code verification |
| KN control of KS: the loads with the key differ from those without it; the velocity differs with the body and is equal without it | differs; equal | negative control of KS; the option acts on loads only (D2) | the torque of the first key test differed on this ring | none | code verification |
| KH hash and written text of a case without the key, against the same case with the default written out | equal; no `wall_loads` in the text. With the other value both differ, and the text reads back to the same hash | equality, ADR 0156 D6, ADR 1109 | equal by construction | none | unchanged default output |
| KC the wall of `[cosim]` holds the key's choice, and the owner cell without it | equal | equality | met at 575ac4368 | none | code verification |
| KV compressible, multiphase and variable-density cases with the key | an error at `solver.wall_loads.stress` that names the solver; none there without the key; an unknown value refused | D3; the refusals of `set_wall_stress` | met at 575ac4368 | none | code verification |
| KX the rows of `wall_velocity_consumers_f1271.rs`; the tests `case_hashes_w48u`, `sliding_deforming_case_f1044`, `periodic_partner_key_f1253`, `ui_metadata_adr0730`, `case_schema_page`, `feature_registry_f1111` | all pass, none edited here | equality with their recorded values | pass | none | unchanged default output |

**Mutation** MK, `wall_loads_key_f1271.mutation.patch`: the transient solver starts with the owner cell whatever the key says. KS must fail. It
has a copy and a target folder of its own.

**Additive**: one row of `apps/studio-web/capabilities/inventory.json` (`case:solver.wall_loads.stress`) with the counts of `docs/studio-coverage.md`. The merge
resolved the counts by hand (1050 keys, 1486 rows); the run regenerates both files, which must not change.

**What the acceptance leaves open.** Nothing, if the rows are met: the loads, reports and wall shear, both kinds of wall, the closed form, the fan case, the
key with the wall of `[cosim]` and the unchanged defaults are each covered by a row here or in addendum 1. The status is then **done**. The decision
rule above gives "partial" to a limit met only after an amendment, and X0 is such a row: it failed once, on `BASE_SCHEMA`. No limit was changed for it; the test
row was withdrawn by the maintainer. The lead asked for the status by the acceptance, and the proposal's note will say so. The six-dof key
`angular_velocity` is F-1278 (ADR 1330).

## Addendum 2 (2026-12-22): results of amendment 2

**Status: done.** Every row of amendment 2 is met in the one registered run (8c5f32042, `a1.log`; the two ignored record tests in `a3.log`). It replaces
the "partial" and the roadmap entries of addendum 1, whose held key, options and open question are settled. X0's first failure was the schema
digest `BASE_SCHEMA`, not a limit or a clause of the acceptance. The maintainer has since removed that row (second list, S6), and the lead ruled on 2026-12-22 that the status
is done when these rows pass. Nothing of the acceptance stays open.

| id | limit | result |
|---|---|---|
| KS steady, transient, body | 0 differing bits | 0, 0, 0 |
| KN | loads differ; velocity differs with the body only | as stated |
| KH | equal; both differ with the other value; read back to the same hash | as stated |
| KC | equal | equal |
| KV | an error at the key for three solvers, none without the key, unknown value refused | as stated |
| KX `wall_velocity_consumers_f1271.rs` | pass | 12 passed, the records F and D among them; hash of the default `0x5e5cef0af9391379`, as recorded |
| KX the other six files | pass | 43 passed, 0 failed; one record of ADR 1294 ignored, as always |

**Mutation** MK: caught by KS, at its assertion that the solver holds the run's choice; the other three tests pass, as they should. The unmutated copy passed.

**Additive edits.** The regenerated `inventory.json` and `docs/studio-coverage.md` are the merged files unchanged: 1050 case keys, 1486 rows, one of them new.

**Other checks.** `build_mesh_f1088`, `build_mesh_same_transform_f1088`, `build_mesh_annulus_pipe_f1091`, `rules_w19c`, `w48v_adaptive_correctors`, `docs_site` and
`motion_mesh_bits_f1065` pass (43 tests; their ignored tests were not run). rustfmt on the tracked files and clippy with all targets and `-D warnings`, both for `rcfd-fv`,
`rcfd-post` and `rcfd-api`: clean. All 414 mutation patches apply. `process_report.py --check`: only `docs/adr/index.md` is not current, the lead's file. No time limit was missed.

**Existing tests, goldens, hash tables**: none edited here.

Size (agent): done; 2; 0; 0; 175000 (the bytes estimated, not counted)

### For the lead: roadmap entries, in place of those of addendum 1

> status: done

> ADR 1313, 2026-12-22, done: solver.wall_loads.stress = "wall_velocity" (library: Simulation::set_wall_stress) takes the velocity gradient along a wall from the wall's own velocity in the force and moment reports, the load of solved bodies, sliding rotors and rotating frames, the wall of [cosim], and the written wall_shear and wall_y_plus. Between a turning and a resting cylinder (128 x 32) report and written wall shear are within 6.1e-4 of the closed-form torque over a fixed mesh and 4.4e-4 on a turning one (limit 1e-2). By default the written shear lacks 37.5 % there, the report 1.6 %. On the shipped laminar fan passage the casing's written shear torque is 29.7 % too large by default, the reports are within 1.5 %; for a turbulent 120 mm fan the part is estimated at 0.9 %. Key and setter agree bit for bit; defaults keep bits, hash and text; 6 of 6 mutations caught. The key was taken out once (amendment 1) because the schema digest BASE_SCHEMA of an existing test changed; no limit or clause was missed, the maintainer has since removed that row (second list, S6), and amendment 2 brought the key back.

No follow-up: the six-dof key `angular_velocity` is F-1278 (ADR 1330), which the lead enters. The entry is in `docs/roadmap/proposals/1313-F-1271.json`.
