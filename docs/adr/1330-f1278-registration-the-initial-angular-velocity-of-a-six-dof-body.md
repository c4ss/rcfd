# ADR 1330: F-1278 registration: the initial angular velocity of a six-dof body

Status: **REGISTERED 2026-12-22, before any code of F-1278 and before any run; the code is HELD** on one existing test, see "Held" below. Results go
in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)). The task has no brief file of its own: it came in the lead's
message of 2026-12-22 as the continuation of `docs/adr/briefs/f1271-wall-velocity-consumers.md`
([that brief](briefs/f1271-wall-velocity-consumers.md)), whose rules hold here, after
[ADR 1313](1313-f1271-registration-the-wall-velocity-stress-in-loads-reports-and-wall-files.md) reported the defect. Branch
`f1271-wall-velocity-consumers` at 8c5f32042. Scratch folder `E:/projects/cfd/w49i-work/f1271-wall-velocity-consumers-scratch`.

Size (agent): done; 0; 0; 0; 60000

## Why

`docs/case-schema.md` says of `dynamic_mesh.six_dof.position`, `.velocity`, `.angular_velocity`: "initial centre of mass, velocity, angular
velocity", and the schema says "Initial angular velocity [rad/s] (empty = zero)". Both promise a start rate for every rotation kind. The code
keeps it for one.

| `rotation` | what happens to the key today | from |
|---|---|---|
| `free` | used, as components along the **body's** axes; the documentation does not name the frame | `BodyState::w` |
| `about_axis` | no effect: `Body::new` calls `sync`, which sets `w` from the axis times `theta_dot`, and `dynmesh.rs` never sets `theta_dot` | reading; seen once, a body at rest in an exploratory run of ADR 1313 |
| `hinge` | no effect, the same path; `sync` also sets the centre's velocity from `theta_dot` | reading only |
| `locked` (the default) | no lasting effect: the first step sets `w` to zero | reading only |

No message is given in the last three. Row B0 measures them before the code is changed.

## Design

The documentation decides: the key sets the start rate wherever the body can turn, and is refused where it cannot.

- **E1. One frame.** The components are along the body's axes for every rotation kind, as `free` has them today, so `free` keeps its bits. Without
  `orientation_axis` they are the world's. The documentation and the schema text will say so.
- **E2. `about_axis` and `hinge`.** With `a` the unit vector of `axis` (world) and `R` the initial orientation, the body starts with
  `theta_dot = a . (R w)`. For a hinge the velocity of the centre of mass follows from it, as at every later step. The value is set in `dynmesh.rs`;
  `Body::new` is unchanged, a library caller sets `theta_dot` itself.
- **E3. A part across the axis is refused** at `dynamic_mesh.six_dof.angular_velocity` when `|R w - theta_dot a| > 1e-6 |w|`. The message
  names the rotation kind and gives the vector that keeps only the part along the axis. Below the limit the part is the rounding of a typed
  direction, and is dropped.
- **E4. `locked` with a non-zero value is refused** at the same key; the message names `free`, `about_axis` and `hinge`.
- **E5.** An absent key, `[]` and `[0, 0, 0]` give today's bits for every rotation kind.

Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): E1, and the refusal of E3 in place of a silent projection.

Next to this, not changed: `six_dof.velocity` is overwritten for a hinge in the same way, and its component along a locked world axis is set to zero, both without
a message. Proposed as a follow-up.

## Held: one existing test expects today's behaviour

A search of all tracked files outside the ADRs for `six_dof` together with `angular_velocity`, here and on `lead-batch10-1222`, finds one
case that states the key with `about_axis`, and none with `hinge` or `locked`:

- `crates/rcfd-api/tests/motion_mesh_bits_f1065.rs`, function `d4()`, line 200: `angular_velocity = [0.0, 0.0, 0.5]` with `rotation = "about_axis"`, axis
  z. The test `d4_six_dof_about_axis_rigid_keeps_its_bits` compares 30 steps with the constant `D4` (line 254), recorded while the body started at
  rest. With E2 the body starts at 0.5 rad/s and the hash changes. With a refusal in place of E2 the case would not load at all.

No shipped case or example states it. Options:

1. **Take line 200 out of the case text of `d4()`. Recommended.** The key has no effect there today, so the constant `D4` should hold without it: the hash
   takes fields, flux, points and body state, not the case text. The test then goes on guarding the same bits, and no hash is recorded again. To
   be measured on the unchanged code before the edit (row B1).
2. Keep the text and record `D4` again. This gives up the comparison with the bits from before ADR 1232.
3. Leave the key without effect and only document it. This is against the goal of the item.

By the lead's instruction the work stops here until the word on this test is given; no code of F-1278 is written.

## Checks

New file `crates/rcfd-api/tests/six_dof_initial_rate_f1278.rs`. The ring of ADR 1313 (`1 <= r <= 2`, 24 x 6 cells), the inner cylinder as the
body, the mesh moved rigidly, `dt = 0.005`.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| B0 today's behaviour, before the code: rate and angle after 20 steps with the key at 1 rad/s, for the four kinds | recorded, no limit | the defect | rate 1 for `free`, the start from rest for `about_axis` and `hinge`, 0 for `locked` | none | code verification |
| B1 the run of `d4()` without line 200, on the code before the change | hash equal to `D4` | equality | equal by reading | none | unchanged default output |
| C1 `about_axis` and `hinge`, RK4, inertia 1e9 and a torsion spring with `omega = 2`: `theta = (w0/omega) sin(omega t)` over 100 steps; for the hinge the centre on its circle about the pivot, with `I + m d^2` in the spring rate | relative 1e-6 | closed form exact for the body's equation up to the integrator (`docs/process/tolerances.md`, agreement with a closed form) | integrator about `(omega dt)^4 / 120` per radian, 1e-10; the fluid's moment over the inertia, 1e-8 | 100 | code verification |
| C2 the same with `newmark`, no spring: `theta = w0 t` | relative 1e-6 | as C1; constant rate is exact for the scheme | 1e-8 | 100 | code verification |
| C3 `about_axis` against `free`, light body loaded by the flow, moment about z only: rate and angle over 20 steps | relative 1e-8 | same discrete problem by two routes (`docs/process/tolerances.md`) | rounding, 1e-12 | 1e4 | code verification |
| C4 axis of length 2 against length 1; an initial orientation of 90 degrees about y with the axis along the body's x, against `free` | relative 1e-12; 1e-8 | same problem by two routes | rounding | none; 1e4 | code verification |
| R1 a part across the axis, `about_axis` and `hinge`; a non-zero value with `locked` | an error at the key that names the kind; for the first two the vector it proposes is accepted | E3, E4 | met by construction | none | code verification |
| Z key absent, `[]`, `[0, 0, 0]`, for the four kinds | 0 differing bits | equality (E5) | 0 | none | unchanged default output |
| X `motion_mesh_bits_f1065.rs`, `region_motion_f1070.rs`, `wall_velocity_consumers_f1271.rs`, rcfd-fv `sixdof.rs`, `region_dof_f1062.rs`, `case_hashes_w48u`, `ui_metadata_adr0730`, `case_schema_page` | all pass, after the word on `d4()` | equality with recorded values | pass | none | unchanged default output |

**Mutations**, each on a copy with a target folder of its own: MW1 `theta_dot` is not set (C1, C2, C3; the committed one); MW2 the component is not divided by the axis'
length (C4); MW3 the components are taken along the world's axes (C4); MW4 the check of the part across the axis is left out (R1); MW5 the check for `locked`
is left out (R1).

## Decision rule

**Done** if B1, C1 to C4, R1, Z and X meet their limits in the one registered run and every mutation is caught. **Partial** if a limit is missed with a
recorded number or met only after an amendment.

## Not covered

`six_dof.velocity` for a hinge and along a locked axis; a start rate for library callers of `Body::new`; `[motions]`, which has its own
`initial.angular_velocity`.

## Addendum 1 (2026-12-22): B0 and B1 on the unchanged code

Run on a scratch copy of 8c5f32042 with a target folder of its own (`b0.log`), before any code of this item. The other rows wait for the word on `d4()`.

B0, on the ring of the checks: key `[0, 0, 1]`, inertia 1, no spring, 20 steps of 0.005 s.

| `rotation` | rate at the start | rate after 20 steps | angle after 20 steps |
|---|---|---|---|
| `free` | 1 | 0.768 | 0.0863 |
| `about_axis` | 0 | 0 | 0 |
| `hinge` (pivot at the centre) | 0 | 0 | 0 |
| `locked` | 1 | 0 | 0 |

Without the key all four stay at 0. So the key acts for `free` only, as read in the code.

B1: `motion_mesh_bits_f1065.rs`, copied without line 200, gives `D4 = 0x35bf92d05f348bbd`, the recorded hash, and its other eight tests pass. **Met**: option 1 keeps
the constant and what the test guards. The tracked file is not edited; the edit is with the maintainer.

### For the lead: roadmap entries

> status: todo

> ADR 1330, 2026-12-22, todo: registered; the defect is measured, the code waits for the maintainer's word on one existing test. dynamic_mesh.six_dof.angular_velocity acts for rotation = "free" only: with "about_axis" and "hinge" the body starts and stays at rest, with "locked" the value is dropped at the first step, all without a message. Decided by the documentation: it sets the start rate about the axis; a part across the axis and a non-zero value with "locked" are refused at the key. motion_mesh_bits_f1065.rs line 200 states the key in a case recorded with the body at rest; without that line the unchanged code gives the recorded hash D4.

> Follow-up `six-dof-initial-velocity-of-constrained-body`: The initial velocity of a six-dof body on a hinge or along a locked axis. Every limit not stated here is registered in the ADR before the run. dynamic_mesh.six_dof.velocity is used or refused by name. Today it is overwritten without a message for rotation = "hinge", where the velocity of the centre of mass follows from the rate about the pivot, and its component along a locked world axis is set to zero (ADR 1330, by reading). It is first shown on a case; then a value that the freedoms of the body cannot have is a located error at the key that says what to write instead. Cases without the key keep their bits; tracked cases that state such a value are listed in the ADR.

The same entries are in `docs/roadmap/proposals/1330-F-1278.json`.

## Addendum 2 (2026-12-23): what the registration lacked, before any code

Brief: `docs/adr/briefs/f1278-held-start-rate.md`. Written by Claude Opus 5.6. Branch `f1278-held-start-rate` from 7483d397c (F-1307, ADR 1396), scratch folder `E:/projects/cfd/w49i-work/f1278-held-start-rate-scratch`. The design
E1 to E5 and the checks C1 to Z stand. The word on line 200 of `motion_mesh_bits_f1065.rs` is still open: that file is not edited here, and the branch is not to be merged before.

**Tracked cases that state the key**, searched again in the 77 tracked files with `six_dof`:

| Case | `rotation` | with this item |
|---|---|---|
| `motion_mesh_bits_f1065.rs` line 200, `d4()` | `about_axis`, `[0, 0, 0.5]` | the body starts turning; the hash `D4` changes: held |
| `numbering_case_f1268.rs` line 236, `kinds()`, on main since F-1268 and not known to the search above | `hinge` through the centre of mass, `[0, 0, 0.4]`, strong coupling | the body starts turning, as ADR 1353 amendment 5 meant it to: K1 and K2b compare two runs, no recorded value, and may hold; measured in row N |
| `wall_velocity_consumers_f1271.rs` line 452 | `free` | nothing |
| `six_dof_start_velocity_f1307.rs`, `r1_a_hinge` (ADR 1396) | `hinge`, `[0, 0, 2]` with `velocity = [0, 1, 0]` | the velocity agrees with the rate and is accepted: the entry becomes row V |

**Where.** The rate is set in `six_dof_body` of `dynmesh.rs` (ADR 1396), which builds the body for the checks of the case and for the run; only for a key that is not zero, so that E5 holds to the sign of a zero. The refusals E3 and E4 stand
with the static checks, before the one of ADR 1396.

**Further checks**, limits set now, estimates by hand. T1 is a unit test in `dynmesh.rs`, where a moment can be given; the rest are in the registered file.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| T1 the body of a case text, `about_axis` and `hinge`, RK4 and Newmark, start rate 2 rad/s, inertia 1.5 (hinge: mass 2 at 0.5 m, so 2), with the moment 0 and 3 N m held for 200 steps of 0.005: `theta = w0 t + M t^2 / (2 I)`, rate `w0 + M t / I` | relative 1e-12 | closed form, exact for both schemes; only rounding separates them (`docs/process/tolerances.md`) | 1e-14 | 100 | code verification |
| V a hinge with the agreeing `velocity`: accepted, the start velocity of the centre is `w0 a x (x - pivot)`, and the run has the bits of the one without the key; the opposite sign | 0 differing bits; refused with the right vector | ADR 1396 D1 | exact | none | code verification |
| S1 `about_axis` and `hinge` with a start rate against `region_motion` with `[motions.<name>.initial] angular_velocity` and the inertia about the axis, loose and strong coupling, light body, 20 steps: velocity, pressure, points, rate | relative 1e-8 | same problem by two routes; ADR 1258 E1 | 1e-12 loose; strong 1e-9, both stop at the same tolerance | 10 | code verification |
| RS the key with a restart asked for | refused as today, at `dynamic_mesh.enabled` | ADR 0033 D2: no moving mesh restarts | met | exact | unchanged default output |
| N in a throwaway copy with line 200 deleted: `motion_mesh_bits_f1065`, whole; without the deletion: D4 alone fails; `numbering_case_f1268`, whole, with its known miss `k2_the_hinged_body` read again | D4 the recorded hash; the other rows by their own limits | B1; ADR 1353 | pass | none | unchanged default output |

*Implicit coupling*: the strong coupling of the six-dof body and of `region_motion` is row S1. `[motions.<name>.coupling] scheme = "implicit"` belongs to the sliding mesh, has its own `initial.angular_velocity`, and never reads this key.

X also takes `six_dof_start_velocity_f1307`, `strong_coupling_case_f350`, `wall_loads_key_f1271`, `baseline_hashes`, the unit tests of rcfd-api and `docs_site`. The mutations are MW1 to MW5 as registered; MW1 must also fail T1, V and S1.

**Decision rule**, added: a tracked test other than D4 that fails stops the work, and its exact text goes to the lead. If all is met the item is *done, held*: it lands with the maintainer's word.

## Amendment to addendum 2 (2026-12-23, after the first run of the new tests, before the corrected run of S1)

Every row of the new tests was met in its one run but S1: its loose part with `about_axis` gave 2.3e-9, and then the case with the strong coupling was refused, since that coupling takes no `rest_patches`. A defect of the set-up.
*Corrected*, S1c: with the strong coupling the mesh is smoothed with the outer wall in `fixed_patches`, for both routes. Limit, steps and bodies stay.

## Addendum 3 (2026-12-23): results

Status: **done, held**: every row is met and every mutation caught; the branch lands with the maintainer's word on line 200 of `motion_mesh_bits_f1065.rs`, and not before. Actual size: done; 1 amendment; 0; 1 open question (that line); bytes not measured.

| Check | Result | Met |
|---|---|---|
| B0, B1 | addendum 1 | yes |
| C1 | angle off by 5.6e-10 (`about_axis`), 4.6e-10 (hinge); centre of mass 4.3e-10 (limit 1e-6) | yes |
| C2 | 5.2e-10; 4.1e-10 (limit 1e-6) | yes |
| C3 | 3.3e-13, while the flow slows the body to 0.768 (limit 1e-8) | yes |
| C4 | length of the axis: 0; orientation: rate 8.6e-12, velocity 9.5e-12, points 8.0e-13, pressure 4.8e-9 (limit 1e-8) | yes |
| R1 | each refused at the key; the vector of the message is accepted | yes |
| T1 | 1.1e-14 (limit 1e-12) | yes |
| V | the same bits with and without the agreeing velocity; the opposite sign refused with the right vector | yes |
| S1, S1c | loose: 2.3e-9 (`about_axis`), **9.95e-9** (hinge); strong: 1.6e-10, 8.5e-10 (limit 1e-8) | yes, see below |
| RS | refused at `dynamic_mesh.enabled` | yes |
| Z | 0 differing bits, four kinds | yes |
| N, copy with line 200 deleted | D4 = 0x35bf92d05f348bbd, the recorded hash, and the eight other tests pass; `numbering_case_f1268`: K1 of the hinged body, which turns now, 7.4e-16 and 1.7e-15 (limit 1e-12), K2b 1.9e-4 (at least 1e-9), the other rows pass; its known miss `k2_the_hinged_body` misses as before (no convergence in step 2) | yes |
| N, without the deletion | D4 alone fails, 0x55e0b82e2d04387e | yes |
| X | with the unit tests 291 passed and 1 failed, D4, as it must on this branch; `docs_site` passes; clippy and rustfmt clean; the tracked patches apply | yes |

**Mutations**: 5 of 5 caught. MW1 by C1 to C4, T1, V, S1; MW2 by C4; MW3 by C4 and R1; MW4 and MW5 by R1. The patch of ADR 1396 was made again in the changed text and is caught as before.

**The margin of S1** is 0.5 % for the loose hinge, against an estimate of 1e-12, which was wrong. The difference is in the pressure alone; the velocity differs by 2.5e-13 m/s and the points by 6.7e-16 m, the rounding of two ways to turn a
point. It is not the solver's tolerance: with 1e-10, 1e-12 and 1e-14 the pressure differs by the same 1.60e-10. It follows the step (diagnosis after the run, 20 steps, tolerance 1e-12):

| `dt` | pressure difference | times `dt^2` |
|---|---|---|
| 0.01 | 8.1e-11 | 8.1e-15 |
| 0.005 | 1.6e-10 | 4.0e-15 |
| 0.0025 | 7.5e-10 | 4.7e-15 |
| 0.00125 | 2.2e-9 | 3.4e-15 |

So the rounding of the points enters the swept volumes, divided by `dt`, and the pressure that corrects them, divided by `dt` again; that is relative to a largest pressure of only about 0.02 to 0.05. No tighter solver helps, so there is no amendment for one, and the limit stays.
Another processor or C library may round otherwise and pass the limit by a little; such a failure of S1 would be this, not a fault of the key.

### Edits of existing tests that go with the landing

1. `crates/rcfd-api/tests/motion_mesh_bits_f1065.rs`, line 200, to be deleted (**needs the maintainer's word**): `angular_velocity = [0.0, 0.0, 0.5]`.
2. `crates/rcfd-api/tests/numbering_case_f1268.rs`, lines 353 and 354, a comment that is no longer true (**needs the maintainer's word**). Old:

```text
/// The body of K1 hardly moves, since a hinge drops the initial angular velocity; here a torsion spring turns it (ADR 1353,
/// amendment 5).
```

New:

```text
/// The body of K1 hardly moved before F-1278 (ADR 1330), since a hinge dropped the initial angular velocity; here a torsion
/// spring turns it (ADR 1353, amendment 5).
```

### Open questions for the maintainer

The two edits above. Recommendation: both.

### For the lead: roadmap entries

Proposed status: done, to be applied at the landing and not before. The follow-up of addendum 1 is F-1307, done in ADR 1396.

> ADR 1330, 2026-12-23, done: dynamic_mesh.six_dof.angular_velocity sets the start rate of a body with rotation = "about_axis" or "hinge"; before, it was dropped without a message. The components are along the body's axes. A part across the axis is a located error that gives the vector to write, and so is any value with "locked". Against the closed form, without a moment and with a constant one, angle and rate are off by 1.1e-14; against a named motion with the same start by 1e-8 at most, loose and strong. The centre of mass of a hinge starts with the velocity that belongs to the rate, and an agreeing six_dof.velocity is accepted (ADR 1396). Cases without the key and free bodies keep their bits. The line that stated the key without effect in motion_mesh_bits_f1065.rs goes with the maintainer's word; the recorded hash D4 holds. A run with a moving mesh still cannot restart.

## Addendum 4 (2026-12-23): the edits are made, the item lands

Approved: the maintainer's answer of 2026-12-23, item 7 (as the lead's list of that day records it). The branch is merged (1a7c7b863); line 200 of `motion_mesh_bits_f1065.rs` is deleted and
the comment of `numbering_case_f1268.rs` has the text of addendum 3 (2bdc5a4ca). The edit of `r1_a_hinge` and the refreshed patch of ADR 1396 came with the branch.

On the merged tree every test of the four files passes, D4 with its recorded hash. S1 gives, against 1e-8: `about_axis` 2.332e-9 loose and 1.586e-10 strong; hinge **9.953e-9** loose and
8.457e-10 strong. The margin of the loose hinge is as thin as addendum 3 says, and the values are the same to the digits given.

Status: **done**, the decision of addendum 3. It rests on that addendum's reading of the rule: S1 is a row of addendum 2, and its strong part was met after the set-up was corrected by an amendment.

## Addendum 5 (2026-12-23): the status checked against the commits

The lead asked whether the amended row S1 leaves the item done, by four conditions. Each was read from the commits and the logs of the scratch folder.

1. No numeric limit changed: S1 has 1e-8 in addendum 2 (6b3320603), in the first test (c3cd43758) and in the corrected one (f835c2d62).
2. The amendment corrects a defective set-up only: f835c2d62 changes the mesh motion of the strong coupling, for both routes, because that coupling refuses `rest_patches`; steps, bodies and the loose part are as they were.
3. It was committed before the corrected run: the amendment at 07:59:23 (8200e730d) and the test at 07:59:24; the log of the corrected run was created at 07:59:25.
4. The first run is kept: `new.log`, with 2.332e-9 for the loose `about_axis` and the refusal of the strong case, both also in the amendment.

All four hold: **done**. One departure from rule 2 of the house rules: the first form of the test was corrected in place and not kept as an ignored record; it is in c3cd43758.
