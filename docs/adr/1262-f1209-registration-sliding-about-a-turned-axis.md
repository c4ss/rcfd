# ADR 1262: F-1209 registration: sliding on a named interface pair about a turned axis, and the rotor rules about it

Status: **REGISTERED 2026-12-21, written before any code of F-1209 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1209-sliding-turned-axis.md` ([the brief](briefs/f1209-sliding-turned-axis.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1209-sliding-turned-axis`,
base 9a7278cef, worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1209-sliding-turned-axis`, scratch folder
`E:/projects/cfd/w49i-work/f1209-sliding-turned-axis-scratch`.

Size (agent): done; 0; 0; 1; 420000

## The item

The acceptance of F-1209 (`docs/roadmap.json`), in clauses:

- **a1** Every limit not stated is registered in the ADR before the run.
- **a2** F-1031's NA file turned by a rotation (30 degrees about x) and shifted, run through `[mesh.sliding] interface =`
  with the entry's axis and origin turned alike, gives the generator case's sliding run turned by the same rotation, cell
  for cell, over at least one full cell pitch, within a limit registered before the run.
- **a3** The rotor rules of `[mesh.sliding]` (ADR 1083) measure the rotor radius about the named pair's axis through its
  origin.
- **a4** Generator cases keep their bits and their rule output.

## What was read

AGENTS.md, the rules (version 7) and the brief, whole; the entries of F-1031, F-1033, F-1209 and F-1224; ADR 1114 (the
registration, amendments and addenda); ADR 1083 (the design D1 to D7 and the checks); ADR 1111, Registration 3 and
Addendum 3 (the round-off crossings of a turned cylindrical join); ADR 1194 to line 110; ADR 0010 to line 60; the lines of
ADR 1233 on `component_diagonal`; `docs/process/tolerances.md`. Code: `crates/rcfd-api/src/sim/sliding.rs`,
`rotor_rules.rs`, `mesh_interfaces.rs` whole; `crates/rcfd-mesh/src/sliding.rs` and `non_conformal.rs` (the chart, the
clip, the zones); `crates/rcfd-fv/src/motion_mesh.rs` lines 1 to 520, `sliding.rs` lines 560 to 643, `bc.rs` (`Symmetry`),
`pressure.rs` (`pressure_bc_with`, `boundary_hby_a`, `corrected_flux`), `pimple.rs` lines 1900 to 2900, `pimple/moving.rs`
lines 280 to 480, `gradient.rs` (`least_squares`); the tests `sliding_named_interface_f1031.rs` whole and
`sliding_sector_named_interface_f1092.rs` lines 1 to 300. No published source is needed: the item adds no numerical
method. No probe was run.

## Findings of the reading, before any run

**F1. The path already carries the axis.** `named_blocks` hands the entry's origin and axis to
`SlidingInterface::cylindrical`; the rotor points, the join's chart, the swept volumes and the wall velocity use the step's
own axis and origin. For the turn R about x the chart's first direction `e1` is x for both axes, so the overlaps are formed
in the same order and the cells and faces of the two joined meshes have the same numbers.

**F2. The segregated scheme with a symmetry plane is not invariant under a turn of the frame, sliding or not.** The
condition `Symmetry` puts on component k the implicit part `1 - n_k^2` and takes the other components from the last iterate
(`bc.rs`). On F-1031's NA planes, normal to z, the in-plane components see no diagonal of the plane and nothing is lagged;
on planes of normal `n = (0, -1/2, 0.866)` each component gets the diagonal `S n_k^2`, `S = 2 nu A/(lz/2)`, and an explicit
part. Two differences follow, both present on a mesh that does not move:

1. With the default `solver.component_diagonal = "averaged"` the corrector divides `H_k` by the mean diagonal
   `a_P = D + S/3`. The in-plane velocity is `off/a_P` in the frame of the generator and `(off + S n_k^2 u_k)/a_P` in the
   turned one. Per unit volume `S = 2 (0.01)/((0.1)(0.05)) = 4 1/s` and `a_P` is about `1/dt = 183 1/s`, so the two differ by
   up to `(3/4)(4/183) = 1.6e-2` of the velocity in each corrector, and outer iterations do not remove it. This is the sink
   of ADR 0010 and of ADR 1233 (its open question 2). With `"corrected"` both give `(off + (S/3) u_k)/a_P` once the lagged
   part has converged.
2. The lagged part `S n_k^2 (u_k,lag - u_k)` vanishes only as the outer iterations of the step converge.

So the runs of NA's own solver keys (piso, one outer iteration, averaged) are expected to differ by percents for a reason
that is not the sliding path. **The comparison S1 is therefore made with solver keys under which the discrete equations of
a step do not depend on the frame**, the same keys on both sides: `algorithm = "pimple"`, `n_outer = 20`,
`alpha_u = alpha_p = 1`, `component_diagonal = "corrected"`. Everything else is NA: the mesh, the motion, the walls, the
planes, the initial field, `dt`, the convection, the correctors and the linear tolerances. The difference under NA's own keys
is measured too and printed, sliding and at rest (record S0 below). It is no check, and the report states it.

**F3. The axis is assumed to be +z in two places:** the rotor rules (the radius about +z through the origin, of the zone
named `rotor`, though a named pair's rotor zone may have any name), and the check of `new_sliding` that a non-zero fixed
velocity on a sector's rotor patch is axial (`value[0]` and `value[1]` zero), which a named sector pair with another axis
reaches (ADR 1231, "Not covered").

## Round-off of the turned geometry

- Points. With the shift (0.7, -0.4, 1.1) coordinates reach 3.2 m, so a stored point is off by up to 4e-16 m, and by a
  few times that after a turn of the rotor. The smallest cell size is 0.044 m: volumes and areas agree to about 1e-13
  relative.
- Interface slivers. In units of `2 pi/5760` the rotor nodes are at `40 i + 5 k` after k steps and the stator nodes at
  `48 j`; the smallest non-zero distance is 1 unit, `1.6e-3 m` on the interface, 1e13 times the point error and 1e5 times the
  join's merge distance (1e-8 relative). At k = 0 and 8 nodes coincide; the merge distance holds them together in both
  frames. The overlaps are the same set.
- Mesh flux. A swept volume is a difference of points: its error over `dt` is a velocity of `1e-15/0.00545 = 2e-13 m/s`,
  against velocities of 1 to 2 m/s. The pressure takes such an error of the flux with the factor `h/dt` (about 10 m/s) per
  cell: 1e-12 to 1e-11 of the largest pressure (order 0.5 m2/s2).
- Linear solves stop at a relative residual of 1e-13 along other paths in the two frames; the error is that times the
  condition of the pressure matrix (1e3 to 1e4): up to 1e-9, usually far less.
- Outer iterations. The Courant number is below 0.3 and the lagged part of F2 is 1.6e-2, so an outer iteration reduces
  the change by a factor of about 0.2 or better; from a first change of 5e-2, 20 iterations leave below 1e-14.

Rounding alone does not separate the two runs (the linear and outer iterations do too), so the limit is the first value of
the table's row "Same discrete problem by two routes", 1e-8, and not 1e-12. The estimate is 1e-10.

## Design

**D1. Rotor rules** (`rotor_rules.rs`). For a case with `mesh.source = "file"` and a non-empty `mesh.sliding.interface`
naming an entry of `mesh.interfaces`, the sliding rotor's radius is measured over the cells of the entry's `rotor_zone`,
about the unit vector of the entry's `axis` through its `origin` (empty = the origin). Every other case keeps the zone
`rotor` and +z through the origin. No rule, limit, code or message text changes; RP103's numbers follow the radius.

**D2. The axial check of a sector** (`sliding.rs`). A private function `off_axis(value, axis)`: with an axis along z (its x
and y zero) exactly today's test; for another axis, the part of `value` normal to the axis above 1e-6 of its size, the
tolerance of the off-axis rule RP104 (ADR 1083 D5). The message keeps its bytes for an axis along z; for another axis it
names that axis in place of `[0, 0, w]`.

**D3.** Nothing else of the sliding path changes, no key is added, and no solver file is edited. `docs/case-schema.md` gains
one sentence on the axis and the solver keys of F2.

## The cases

R turns by 30 degrees about x, `X -> R X + s`, `s = (0.7, -0.4, 1.1)`; `a = R z = (0, -sin 30, cos 30)`.

- **GN**: F-1031's NA(rotating) (`sliding_named_interface_f1031.rs`), the generator, with the solver keys of F2.
- **TN**: GN with F-1031's file F, its points moved by `X -> R X + s`, `interface = "stage"`, the entry's origin `s` and axis
  `a` (17 digits), and the initial velocity `R U(R^T (x - s))` as expressions.
- **G0, T0**: the same two with NA's own solver keys. **G0r, T0r**: G0 and T0 with `angular_velocity = 0`.
- 10 steps: 0.0545 rad, more than the stator pitch 0.0524 and the rotor pitch 0.0436 (ADR 1114).
- **RT(w)**: TN with the file's zone named `wheel`, `rotor_zone = "wheel"` and `angular_velocity = w` as a plain number.

The difference of the velocity is `max_c |R^T u_T(c) - u_G(c)| / max_c |u_G(c)|`, of the pressure and the face flux the
largest difference over the largest value of the generator's run.

## Checks

In the new test file `crates/rcfd-api/tests/sliding_turned_axis_f1209.rs` unless another is named. Each test prints its
numbers and `met` or `MISSED` before its assertion. No row is a validation: the item claims no agreement with a measured
case.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | a2 | TN against GN after 10 steps: both runs 10 steps and no failure; the same owners, neighbours and interface faces; the differences of velocity, pressure and face flux | equal; each at most 1e-8 | the tolerance table, row "Same discrete problem by two routes" | 1e-10 | 100 | code verification |
| S2 | a2 | the final meshes of S1: the largest relative difference of a cell volume, and the largest distance of a cell centre turned back, over 1 m | each at most 1e-12 | the tolerance table, the same row (only rounding separates the meshes) | 1e-13 | 10 | code verification |
| NC1 | a2 | S1's velocity difference with TN's `rotor_walls = "rest"`, and with TN's `angular_velocity = -1` | each above 1e-8 | rule 16; S1's limit | 1e-1 | 1e7 | code verification |
| A1 | a3 | the fact `rotors["mesh.sliding"].radius` of RT(100) against r_interface = 1.5 m | relative at most 1e-9 | the tolerance table, row "Agreement with a closed form" (exact for the discrete problem) | 1e-15 | 1e6 | code verification |
| A2 | a3 | `validate_case::validate`: RP103 at `mesh.sliding.angular_velocity` fires for RT(100) (150 m/s read as rad/s, 15.7 as rpm) with "radius 1.5000 m" in its message, and does not for RT(60) (90 m/s, which about +z through the origin would read above the 102 m/s of the rule) | 1 of 1; 0 of 1 | the acceptance (a3); the band of ADR 1083 D4 | as stated | 1 | code verification |
| B1 | a4 | the RP diagnostics, as JSON text, of the generator cases GA (NA at 100 rad/s), GS (the sector SE of ADR 1114 at 100 rad/s and dt 0.005) and GP (its planar case PL), against the base record below | equal bytes | the acceptance (a4); rule 3 | equal | 1 | unchanged default output |
| B2 | a4 | every non-ignored test of `sliding_named_interface_f1031` (its B1 and B2 hold the bits, hashes and messages of the generator cases), `sliding_sector_named_interface_f1092`, `sliding_case_f303`, `sliding_sector_case_f711` and `sliding_planar_case_f729` of rcfd-api, `rotor_rules_f1033` of rcfd-mcp, and `baseline_hashes` | 0 failed | the acceptance (a4); rule 3 | 0 failed | 1 | unchanged default output |
| U1 | a2 | `off_axis`, a unit test in `sliding.rs`: about +z and -z, (0, 0, 5) is axial and (1e-12, 0, 5) is not; about `a`, `2a` and `2a` rounded to 7 decimals are axial and (0, 0, 2) is not | 5 of 5 kinds | the acceptance (a4: the generator's test unchanged); ADR 1083 D5 | as stated | 1 | code verification |
| N1 | a4 | `git diff --name-only 9a7278cef HEAD` names only this ADR, `sliding.rs`, `rotor_rules.rs`, `docs/case-schema.md`, the test file, its patch and the proposal | none else | rules 2, 3 and 9 | none else | 1 | unchanged default output |

**Record S0** (no limit, no part of the rule): the velocity difference of T0 against G0 and of T0r against G0r, 10 steps
each, printed by the test of S1's file `s0_record_of_the_default_keys`.

**The base record of B1**: the test file is written first; B1 is run once on the base code with an empty record, the text it
prints is written into "Record 1" below by an addendum committed before the code, and the test file holds it.

**Runs**, release profile, each once: `python scripts/fmt_check.py rcfd-api`; clippy of rcfd-api with `-D warnings`; the new
file; `cargo test --release -p rcfd-api --lib`; B2; `docs_site`; the mutations; `git apply --check` on every tracked
`*.mutation.patch`; `python scripts/roadmap_proposals.py check`; `python scripts/process_report.py --check`. Then one hosted
gate as the brief says, read by the lead.

## Mutations (rule 16)

NC1, A2's RT(60) and U1's off-axis values are the negative controls. Each mutation is applied alone to a `git archive` copy.

| Id | Mutation | Must fail |
|---|---|---|
| MU1 (committed as `sliding_turned_axis_f1209.mutation.patch`) | the rotor rules take +z through the origin for a named pair | A1, A2 |
| MU2 | the rules take the zone `rotor` for a named pair | A1, A2 |
| MU3 | the wall velocity of `rotor_wall_conditions` is taken about +z | S1 |
| MU4 | the wall velocity of `rotor_wall_conditions` leaves the origin out | S1 |
| MU5 | `off_axis` tests x and y for every axis | U1 |

## Decision rule

**Done** if S1, S2, NC1, A1, A2, B1, B2, U1 and N1 hold in their registered run with no amendment and MU1 to MU5 are caught.
**Partial** otherwise; a miss is kept as an ignored `*_known_miss` record with its limit. A failure of the hosted gate is read
by the lead against the gate of the base.

## Not covered

A run of a sector pair about a turned axis (its join clips without the merge distance of ADR 1111 Registration 3; D2 only
corrects its check). `[mesh.transform]` with a rotation stays refused. The dependence of the default solver keys on the
frame at an oblique symmetry plane is not remedied (question 1). `[motions]` in the rotor rules.

## Open questions for the maintainer

1. **The default keys at an oblique symmetry plane.** S1 fixes solver keys that ADR 1114's NA case does not have, for the
   reason of F2. Options: (a) accept S1 as the acceptance's run, with S0 as the record of the default keys, and treat the
   frame dependence of `Symmetry` as an item of its own in the solver (recommended: it is there without any sliding, and a
   remedy changes a shared solver file); (b) hold F-1209 partial until that item is done. Taken: (a), on the maintainer's
   standing instruction of 2026-11-11 (take the recommendation).

## Record 1 (2026-12-21): the base text of B1

Measured as registered, before any code of F-1209: `b1_the_generators_keep_their_rule_output` of the new test file with an
empty record, run once in the worktree at 27aa1f896 (the library is the base's), log `base_record.log` of the scratch folder.

- GA: `[{"check":"rotor","code":"RP103","line":15,"message":"mesh.sliding: the angular velocity is read as rad/s and gives a tip speed above 102 m/s (tip Mach number 0.3 in air); read as rpm it gives a tip speed of 5 to 102 m/s (radius 1.5000 m: 150.0000 m/s read as rad/s, 15.7080 m/s read as rpm)","path":"mesh.sliding.angular_velocity","region":null,"severity":"warning","suggestion":"write the rate with its unit, e.g. \"3000 rpm\", or check the value in rad/s"},{"check":"rotor","code":"RP105","line":46,"message":"mesh.sliding: the rotor turns more than 5 degrees per time step (Ellis et al. 2023, arXiv:2305.03840, section II-C.1) (31.2500 degrees per step)","path":"solver.dt","region":null,"severity":"warning","suggestion":"lower solver.dt so that the rotor turns at most 5 degrees per step"}]`
- GS: `[{"check":"rotor","code":"RP103","line":16,"message":"mesh.sliding: the angular velocity is read as rad/s and gives a tip speed above 102 m/s (tip Mach number 0.3 in air); read as rpm it gives a tip speed of 5 to 102 m/s (radius 1.5000 m: 150.0000 m/s read as rad/s, 15.7080 m/s read as rpm)","path":"mesh.sliding.angular_velocity","region":null,"severity":"warning","suggestion":"write the rate with its unit, e.g. \"3000 rpm\", or check the value in rad/s"},{"check":"rotor","code":"RP105","line":46,"message":"mesh.sliding: the rotor turns more than 5 degrees per time step (Ellis et al. 2023, arXiv:2305.03840, section II-C.1) (28.6479 degrees per step)","path":"solver.dt","region":null,"severity":"warning","suggestion":"lower solver.dt so that the rotor turns at most 5 degrees per step"}]`
- GP: `[]`

## Addendum 1: results (2026-12-21)

Every registered check was run at the code commits of this item, release profile, limits as registered.

| Id | Measured | Limit | Met |
|---|---|---|---|
| S1 | 10 and 10 steps, no failure; owners, neighbours and interface faces equal (8712 faces, 264 on the interface); velocity 9.771e-14, pressure 2.323e-11, face flux 1.315e-13 | equal; 1e-8 | yes |
| S2 | cell volume 1.337e-14, cell centre 1.388e-15 m | 1e-12 | yes |
| NC1 | walls at rest 6.963e-1; angular velocity -1 1.415 | above 1e-8 | yes |
| A1 | 1.5000000000000004 m, relative 2.961e-16 | 1e-9 | yes |
| A2 | RT(100): one RP103, "radius 1.5000 m"; RT(60): none | 1; 0 | yes |
| B1 | GA, GS and GP equal to Record 1 | equal bytes | yes |
| B2 | `sliding_named_interface_f1031` 8, `sliding_sector_named_interface_f1092` 7, `sliding_case_f303` 7, `sliding_sector_case_f711` 5, `sliding_planar_case_f729` 7, `rotor_rules_f1033` 7, `baseline_hashes` 3 passed; 0 failed | 0 failed | yes |
| U1 | passed | 5 of 5 kinds | yes |
| N1 | the seven files of the row | none else | yes |

**S1 is not a run of NA's own solver keys.** It holds with the keys of F2 (pimple, 20 outer iterations, no relaxation,
`component_diagonal = "corrected"`) on both sides.

**Record S0**, NA's own keys (piso, one outer iteration, averaged): velocity 6.529e-2 and pressure 1.859e-1 sliding, velocity
6.529e-2 and pressure 1.758e-1 with `angular_velocity = 0`. The turned case under these keys is therefore not the generator's
turned alike. The difference is there without any motion, as F2 says; its size is larger than the 1.6e-2 F2 gives for one
corrector. S0 against S1 changes several keys together, so it does not show how much each part of F2 contributes.

**Other runs.** rcfd-api `--lib`: 162 passed, 0 failed, 5 ignored; `case_schema_page` (not registered, the page changed):
2 passed; `fmt_check.py rcfd-api`: 0; clippy of rcfd-api `--all-targets -D warnings`: 0; `docs_site`: 2 passed, 0 failed;
`git apply --check`: all 354 tracked patches apply; `roadmap_proposals.py check`: passes.

**Mutations**, 5 of 5 caught on the copy:

| Id | Caught by | Measured |
|---|---|---|
| MU1 | A1, A2 | radius 2.2913 m; RP103 fires for RT(60) |
| MU2 | A1, A2 | no radius; no RP103 for RT(100) |
| MU3 | S1 | velocity 3.250e-1 |
| MU4 | S1 | velocity 4.580e-1 |
| MU5 | U1 | the assertion fails |

**Deviations.** (1) The first release build was stopped before any test ran: the mutation patch was being made in the worktree
at that time, so the build could have read the mutated file. It was started again on the clean commit. (2) A comment was
moved in `sliding.rs` while clippy ran; clippy was run again on the committed files. (3) The test programs were started
directly, each in its crate folder, and not through `cargo test`, to run them side by side.

**Found on the way.** `validate_case` reports the error VC200 "the mesh has no patch 'rotating'" at
`mesh.sliding.rotor_walls` for the default value of that key, on generator cases of the base code too (`base_record.log`): the
feature registry lists the key as a patch name. It is not a rotor rule and was left alone; a follow-up is proposed.

**Not run.** A sector pair about a turned axis (not covered above). The hosted gate is read by the lead.

Size, actual: done; 0; 0; 1; about 450000 (the bytes read are an estimate, they were not counted).

**Decision by the registered rule: done.** S1, S2, NC1, A1, A2, B1, B2, U1 and N1 hold with no amendment and MU1 to MU5
are caught. It rests on option (a) of question 1, taken on the maintainer's standing instruction of 2026-11-11; if the
acceptance is read as NA's own solver keys, option (b), the item is partial with S0 as its gap.

### For the lead: roadmap entries

F-1209: done. Note:

> ADR 1262, 2026-12-21, done: F-1031's NA file turned by 30 degrees about x and shifted slides through [mesh.sliding] interface = as the generator case turned alike over 10 steps (more than one stator pitch), velocity to 9.8e-14, pressure to 2.3e-11, face flux to 1.3e-13 (limit 1e-8), with pimple outer iterations and component_diagonal = corrected on both sides; under NA's own solver keys (piso, one outer iteration, averaged) the two velocities differ by 6.5e-2, with the rotor at rest too, as ADR 1262 derives for symmetry planes off the coordinate axes; the rotor rules measure the radius of the entry's rotor zone about its axis and origin; generator cases keep their bits and rule output; 5 of 5 mutations caught.

Follow-up, deps F-531, F-1226: Symmetry planes whose result does not depend on the orientation of the plane under the default transient solver keys.

> Every limit not stated here is registered in the ADR before the run. Behind an opt-in, the defaults bit-identical (baseline_hashes unchanged), the runs G0 and T0 of ADR 1262 (F-1031's NA case and the same turned by 30 degrees about x, piso with one outer iteration) agree after 10 steps to 1e-8 in velocity and pressure, sliding and with angular_velocity 0; ADR 1262 measured 6.5e-2 and 1.9e-1.

Follow-up, deps F-1033: validate_case reads mesh.sliding.rotor_walls as a patch name and reports a false VC200 error.

> validate_case gives no VC200 at mesh.sliding.rotor_walls for the values rotating and rest on the annulus, sector, planar and named-pair cases of ADR 1262 and ADR 1114 (4 of 4), and still gives VC200 for an unknown patch name at a boundary key; the other diagnostics of these cases keep their bytes.
