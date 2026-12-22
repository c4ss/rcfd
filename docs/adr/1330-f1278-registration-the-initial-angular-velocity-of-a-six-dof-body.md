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
