# ADR 1396: F-1307 registration: the start velocity of a constrained six-dof body

Status: **REGISTERED 2026-12-23, written before any code of F-1307 and before any run.** Results go in addenda at the end; nothing above them is changed after a run.

Brief: `docs/adr/briefs/f1307-six-dof-start-velocity.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-1278. Written by Claude Opus 5.6 (`claude-opus-5-6`).
Branch `f1307-six-dof-start-velocity` from cf8d3afb8 (`lead-batch19-1223`), scratch folder `E:/projects/cfd/w49i-work/f1307-six-dof-start-velocity-scratch`.

Size (agent): done; 0; 0; 0; 60000

## The state of F-1278

The brief takes F-1278 for finished. It is not: ADR 1330 is a registration with two measurements, already on this base; its code is not written and is held until the maintainer allows an edit of one
existing test (`motion_mesh_bits_f1065.rs`, line 200). So `angular_velocity` still has no effect on a hinge, and every hinged body starts at rest. F-1307 is therefore built without the
code of F-1278, so that it is right on this base and stays right when F-1278 comes (D1).

## The defect, by reading

`dynmesh.rs` puts `dynamic_mesh.six_dof.velocity` into the start state. `Body::new` then sets the components along the locked world axes to zero, and for a hinge `sync` replaces the whole vector by
`theta_dot a x (x - pivot)`. No message in either case. Row B0 shows it first.

## Design

- **D1. One rule.** Once the body is built, the velocity it starts with, `v0`, is compared with the stated `v`. `|v - v0| > 1e-6 |v|`, or `v` zero and `v0` not, is an error at
  `dynamic_mesh.six_dof.velocity`. The rule reads `v0` from the body, not from `angular_velocity`: today `v0 = 0` for every hinge; with F-1278 it is the velocity that belongs to `angular_velocity`, with
  no edit here. `1e-6 |v|` is the limit of ADR 1330 E3, the rounding of typed numbers; the body takes `v0`.
- **D2. A hinge without a start rate** has `v0 = 0`, so any other velocity is refused. No rate is worked out from it: a velocity has a part that no turning gives, and two keys for one freedom could contradict each other.
- **D3. The message** names the rotation kind, or the locked axes, and gives the vector to write, or to leave the key out.
- **D4. When.** With the other static checks of the case, after them and only if they found nothing, so `rcfd check` shows it without a mesh. The building of the body moves into a function of its own that both use.
- **D5.** An absent key and `[]` are not compared: today's bits.
- **D6.** The table of `docs/case-schema.md` and the schema text say that the velocity is along the world's axes and what is refused. The text of `angular_velocity` belongs to F-1278.

## Tracked cases that state the key

Searched: all 77 tracked files with `six_dof`, for the key in a TOML text, a JSON value or a path. **None states `six_dof.velocity`.** The other lines with `velocity =` in those files belong to `[initial]`,
`[compressible.initial]` or `[motions]`. So no existing test or example should change (row X).

## Checks

`crates/rcfd-api/tests/six_dof_start_velocity_f1307.rs`: the ring of ADR 1313 (`cylinder_ogrid`, 24 x 6 cells, `1 <= r <= 2`), the cylinder as the body, `dt` = 0.005. The hinge has its pivot at the origin, axis z, the centre of mass at
`(0.5, 0, 0)`. A1 is a unit test in `dynmesh.rs`, since no case can give a hinge a start rate today.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| B0 before the code: the start velocity with `[0, 1, 0]` on the hinge, and with `[1, 0.5, 0]` and x locked for `locked`, `free`, `about_axis` | recorded, no limit | the defect | 0; `[0, 0.5, 0]` | none | code verification |
| R1 hinge: `[0, 1, 0]`, `[0, 0, 1]`, `[1e-9, 0, 0]`, and `[0, 1, 0]` with `angular_velocity = [0, 0, 2]` | an error at the key that names the hinge; the vector it gives is accepted | D1 to D3 | met by construction | exact | code verification |
| R2 x locked, `[1, 0.5, 0]`, for the three other kinds; all three axes locked | the same, naming the locked axes; the body then starts with that vector | D1, D3 | met by construction | exact | code verification |
| A1 a hinged body with the rate 2 (`v0` = `[0, 1, 0]`): `v0`, and `v0` with a relative error of 5e-7; 5e-6, `-v0`, zero | accepted; refused, with `v0` in the message | D1 | as stated | 2; 5 | code verification |
| U a body of mass 1e9 with x and z locked and `[0, 0.5, 0]`, for the three kinds: velocity and path after 20 steps | relative 1e-6 | closed form, constant velocity | the fluid's force over the mass, 1e-8 | 100 | code verification |
| Z key absent, `[]`, `[0, 0, 0]`, for the four kinds, 10 steps | 0 differing bits in velocity, pressure, points and body | D5 | 0 | exact | unchanged default output |
| X `motion_mesh_bits_f1065`, `dynamic_mesh`, `region_motion_f1070`, `wall_velocity_consumers_f1271`, `numbering_case_f1268`, `strong_coupling_case_f350`, `approved_keys_f1306`, `feature_registry_f1111`, `case_hashes_w48u`, `baseline_hashes`, `ui_metadata_adr0730`, `schema_defaults_f834`, `case_schema_page`, the unit tests of rcfd-api, rcfd-fv `sixdof`, `docs_site` | 0 failed, no existing test edited | rules 3, 7 | 0 | exact | unchanged default output |
| Q rustfmt, clippy with `-D warnings`, tracked mutation patches apply, proposal check, `process_report.py --check` | clean; the last may name `docs/adr/index.md` | rules 7, 9 | clean | exact | code verification |

### Mutations

- MV1 the check is not called: R1, R2. Committed as `six_dof_start_velocity_f1307.mutation.patch`.
- MV2 the limit is 1e-4: A1.
- MV3 the message gives the stated vector: R1, R2.
- MV4 a stated zero is never compared: A1.

## Decision rule

**done** when every row is met in its one run and every mutation is caught; a missed row keeps the item partial, with its limit. An existing test that breaks stops the work, and its text goes to the lead.

## Not covered

A case whose hinge starts with a rate: that is F-1278, and its registered run should add the agreeing velocity as a case. `[motions]` has its own start keys. Library callers of `Body::new` get no message.

## Open questions for the maintainer

None.

## Amendment 1 (2026-12-23, after the registered run and the mutations, before the corrected run)

Every row was met on the commit of the code. One text was wrong all the same, and no row looked at it: for a body with one locked axis the message ended with "write [0.0, 0.5, 0.0] or leave the key out", but without the key that body
starts at rest. *Corrected*: "or leave the key out" stands only where leaving it out gives the same start, that is for a hinge and where the vector is zero. R1 and R2 also check this, and run once more with A1, U, Z and clippy.

## Addendum 1: results (2026-12-23)

Status: **done.** Every row was met in the registered run on 2c9581a17, and R1, R2, A1, U and Z again after amendment 1. Actual size: done; 1 amendment; 0; 0 questions; bytes not measured.

| Check | Result | Met |
| --- | --- | --- |
| B0, unchanged code | hinge with `[0, 1, 0]`: starts with 0 and stays; x locked with `[1, 0.5, 0]`: starts with `[0, 0.5, 0]` for the three other kinds; no message | recorded |
| R1, R2 | each refused at the key with its reason; the vector of the message is accepted and is the start velocity | yes |
| A1 | accepted: `v0` and 5e-7 off; refused: 5e-6 off, `-v0`, zero | yes |
| U | velocity off by 2.0e-9 at most, path by 1.3e-9 (limit 1e-6) | yes |
| Z | 0 differing bits for the four kinds | yes |
| X | with the new tests 284 passed, 0 failed; `ui_byte_identity_adr0730` and `ui_cli_adr0730` were run too; no existing test edited | yes |
| Q | rustfmt and clippy clean; the tracked patches apply | yes |

**Mutations**: 4 of 4 caught. MV1 by R1 and R2 (also after amendment 1), MV2 by A1, MV3 by R1, R2 and A1, MV4 by A1.

**What F-1278 changes here.** With its start rate `body.state.v` is the velocity that belongs to `angular_velocity`, and an agreeing `velocity` passes. Its rate has to be set in `six_dof_body`, which now builds the body for the check and
for the run. Row R1 has a hinge with `[0, 1, 0]` and `angular_velocity = [0, 0, 2]`, refused today because the rate is dropped; that is the agreeing value, so F-1278 must turn that one entry into an accepted case.

### Open questions for the maintainer

None of its own. F-1278 still waits for the word on line 200 of `motion_mesh_bits_f1065.rs` (ADR 1330).

### For the lead: roadmap entries

Proposed status: done.

> ADR 1396, 2026-12-23, done: dynamic_mesh.six_dof.velocity is compared with the velocity the body really starts with; beyond 1e-6 of its size it is a located error at the key that gives the vector to write. Shown first on a case: a hinge given 1 m/s started at rest, and a part along a locked world axis was set to zero, without a message. For a hinge the start velocity follows from the rate about the pivot; angular_velocity does not act there before F-1278, so today any velocity other than zero is refused, also one that agrees with angular_velocity. The rule reads the body, so the agreeing value is accepted once F-1278 sets the rate (shown on the library body, not on a case). Free axes keep their velocity; cases without the key, [] and zero keep their bits. No tracked case states the key; no existing test edited.
