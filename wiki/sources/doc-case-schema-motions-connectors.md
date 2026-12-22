---
type: source
tags: [interface, case, moving-mesh, rotating]
sources: [doc-case-schema]
origin: docs/case-schema.md
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# Case schema: motions and connectors

**Origin:** [docs/case-schema.md](../../docs/case-schema.md), section "`motions` and `connectors` (F-1069, ADR 1241)", at d9f1af34a. Hub: [[doc-case-schema]]
**Kind:** reference section, read in full

## Summary

Two optional tables of named entries. A motion is a rotation of a region about an axis, or a translation along it; a connector is a load between the solved motions. A sliding mesh, a rotating frame or a dynamic mesh takes a motion by its name.

## Key points

- **Who takes a motion:** `mesh.sliding.motion`, `sources.<n>.motion` (F-1071, ADR 1259) and `dynamic_mesh.region_motion` (F-1070, ADR 1258). Beside `angular_velocity` a motion is a located error.
- **`[motions.<name>]`:** `region` (the cell zone it moves; empty: a lumped inertia that moves no mesh), `kind` (`fixed` by default, `prescribed`, `solved`), `axis`, `origin`, `dofs` (`rotation` or, for a dynamic mesh only, `translation`; one per motion).
- **Prescribed:** `angular_velocity` in rad/s, or `angle_expression` of $t$ in radian.
- **Solved:** `inertia` about the axis in kg m^2 of the whole rotor, also on a sector pair, whose torque is multiplied by the number of sectors. Or `inertia_from` with `solid_case` and `set`: the inertia of an element set of a [[solid-case-file]] (F-1068). `initial` gives the angle and speed at the start; `force_patches` the walls whose torque loads the motion.
- **Coupling:** `scheme = "explicit"` is the only one yet: the torque of the start of the step, integrated with the fourth-order Runge-Kutta scheme.
- **Advice of the page:** set `solver.component_diagonal = "corrected"` where the ends are symmetry planes, and keep $\nu\,\Delta t/h^2$ below about 10 with non-orthogonal correctors (ADR 1233).
- **`[connectors.<name>]`** acts between `a` and `b` (`"ground"` by default) with $d = q_a - q_b$. Types: `spring` $L = -k(d - \text{rest})$, `damper` $L = -c\,\dot{d}$, `constant`, `table` (against speed, position or time; `extrapolation` `refuse` or `hold`), `limit` (bounds on speed or position, `action` `stop` or `end_run`, `restitution`), `brake` (a `torque`, from the start or engaged at a speed or time) and `controller` (`pi` or an expression).
- **Refused at load, at the key:** an axis of zero length, a region named by two motions, a connector end that is no solved DOF, a motion on the planar slider, a table of fewer than two points.
- **Files of a run on a sliding pair** (F-1072, ADR 1260; partial): `motions/<name>.csv` with angle, speed, acceleration, torques and power per step, and `motions/summary.json` with the outcomes, each by a fixed rule.

| Outcome | It fires when (shortened) |
|---|---|
| `spin_up` | the start speed is at most half the final speed and the speed stays beyond half once past it |
| `balance` | over the last fifth of the run the speed is within 1 % of its mean and the net torque within 1 % of the opposing torques |
| `overspeed` | the speed reaches a bound of a `limit` connector |
| `runaway` | the net torque drives at the end, the speed is the highest yet, and no balance is predicted |
| `oscillation` | the speed crosses its mean upwards at least three times in the last half, with an amplitude of 1 % or more |

- A run that is too short can mislead a rule: a spin-up stopped before about a tenth of its time constant reads as a runaway.
- **On a dynamic mesh** the motion's `region` stays empty. For a translation `inertia` is the mass in kg, and a spring's `rest` is a coordinate along the axis. `[dynamic_mesh.region_coupling]` has the keys of `[dynamic_mesh.six_dof.coupling]`; without it the coupling is loose. The falling block and the pistons of ADRs 0211 and 0250 written this way equal their `six_dof` runs bit for bit.
- **Sandbox:** under the service sandbox and in `validate_case` the solid case, its mesh and its superelement files must lie inside the root (F-1261).

## Contradictions with the wiki

_None found at ingest._

## Pages this source informs

- [[adr-thread-solved-motion-and-connectors]], [[sliding-mesh]], [[solid-case-file]], [[case-file]]
- [[doc-case-schema-sources]], [[doc-case-schema-dynamic-mesh]], [[doc-case-schema-mesh-generators]]
- [[roadmap-moving-meshes-rotors-and-coupling]], [[adr-thread-sliding-mesh-rotor-stator]], [[doc-dynamic-mesh]], [[adr-thread-validate-case-diagnostics]]
