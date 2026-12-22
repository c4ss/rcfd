---
type: source
tags: [adr-thread, moving-mesh, aeroelasticity, aerodynamic-damping, wall-force]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: mode shapes on a CFD wall, the energy method and the wall load

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a.
**Kind:** ADR thread (registrations with result addenda), 4 ADRs, 2026-12-16 to 2026-12-22.
**How read:** [1305](../../docs/adr/1305-f1246-registration-the-wall-stress-of-a-wall-moving-along-itself.md) in full; 1120, 1151 and 1265 by a script-made digest only (its opening, the start of its design, its decision lines, result addenda and lead notes, each cut to a length), so a detail missing here may still be in the ADR.

The path from a structural mode to its aerodynamic damping: map the mode shape of a solid case to a flow wall (F-1051, F-1194), move the wall in that shape on a deforming mesh and integrate the work of the fluid (F-1050), and evaluate the wall load correctly where a curved wall moves along itself (F-1246). All of it is library code; none of these ADRs adds a case key.

## Current state

- **Mode shapes to a wall** (F-1051, ADR 1120, partial): `rcfd_api::mode_wall` maps modal, pre-stressed, rotating or Coriolis (complex) shapes of a named surface set to a named wall patch on a non-matching mesh, with the transposed map for the generalised force. 6-node faces are refused there and 8-node faces are interpolated piecewise linearly.
- **Quadratic faces** (F-1194, ADR 1151, partial): the opt-in `map_modes_quadratic` maps Tet10, Wedge15 and Hex20 sets by their own shape functions; the uniform-pressure error on the twisted strip is `2.5e-5` against `5.5e-4` for the default map on the same wall.
- **Energy method for a general mode** (F-1050, ADR 1265, partial): `rcfd_post::solid_aerodamp::drive_wall_mode` moves a wall patch of a `[cosim]` case in a real or complex shape given per wall point.
- **Wall stress of a wall moving along itself** (F-1246, ADR 1305): **done once the hosted gate passes** (done by its registered rule in addendum 1; `docs/roadmap.json` still says todo). `cosim::WallStress::WallVelocity` on `FlowWall` takes the velocity gradient along the wall from the wall's own points instead of the wall cell. Library option, default unchanged.
- **Who does not take the option:** solved body motions and motion tables, the force and torque reports, the turbomachinery torque, the design objective, and the wall shear in the `.vtp` files, which "has no transposed part at all, so on a turning wall it lacks `v/r` altogether" (ADR 1305 D3).

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [1120](../../docs/adr/1120-f1051-registration-mode-shapes-to-wall.md) | 2026-12-16 | registration (2 amendments) | F-1051 | Mode shapes of a solid case on a named CFD wall | partial: two set-ups corrected by amendments; generalised force conserved to `6.5e-17` | 1151 (quadratic faces) |
| [1151](../../docs/adr/1151-f1194-registration-quadratic-faces-to-wall.md) | 2026-12-16 | registration (1 amendment) | F-1194 | The map from 6-node and 8-node faces by quadratic shape functions | partial: the first wall (10 x 200) was too coarse for the chordwise quadrature | |
| [1265](../../docs/adr/1265-f1050-registration-energy-method-for-a-general-wall-mode.md) | 2026-12-21 | registration | F-1050 | Energy method for a wall in a general mode shape | partial: every clause met, two companion rows of the rotating cylinder missed | 1305 (their cause) |
| [1305](../../docs/adr/1305-f1246-registration-the-wall-stress-of-a-wall-moving-along-itself.md) | 2026-12-22 | registration | F-1246 | The wall stress of a curved wall that moves along itself | done by the registered rule, no amendment | |

## Key numbers and limits

- **Oscillating cylinder at Stokes numbers 10 and 100** (ADR 1265, after time-step extrapolation, limit `3e-2`): added mass and damping within `3.3e-3` (transverse), torque within `2.9e-2` (rotation).
- **Rotating cylinder at Stokes number 10, 64 x 48 cells** (ADR 1305): both parts of the torque within `1.13e-2` with the option, `3.08e-2` without (limit `3e-2`); on the 32 x 28 mesh `4.03e-2` against `7.78e-2` (limit `5e-2`).
- **The option is for walls that move along themselves.** On the transverse cylinder the damping error is 2 to 5 times larger with it (`7.2e-3` against `3.3e-3` on the record meshes), because the default's error there partly cancels that of the one-sided normal difference (ADR 1305).
- The term in question, for a wall in rigid rotation $\boldsymbol\omega$ with outward normal $\mathbf{n}$, is the tangential part of $(\nabla \mathbf{u})^T \mathbf{n}$, which is $\mathbf{n} \times \boldsymbol\omega$ (ADR 1305, D1). On a cylinder the shear stress is then $\mu (dv/dr - v/r)$; the wall cell gives $v/r$ half a cell inside the fluid, a first-order error.

## Open questions

- A follow-up of ADR 1305 (`wall-velocity-stress-consumers`) would give the option to body motions, reports and the written wall shear, and with the maintainer's word a case key.
- ADR 1151 Q1: on which wall mesh the clause b4 is read.

## Related

- [[added-mass]], [[dynamic-mesh]], [[sliding-mesh]], [[strong-fsi-coupling]]
- [[adr-thread-structural-fsi-coupling]], [[adr-thread-six-dof-fsi-cosimulation]], [[adr-thread-sliding-sst-bdf2-deforming-walls]], [[adr-thread-solved-motion-and-connectors]]
- [[adr-thread-structural-modal-buckling-cyclic]] (the mode shapes)
- [[roadmap-moving-meshes-rotors-and-coupling]]
- [[adr-thread-harmonic-balance-and-flutter-plan]] (the plan of F-1050 to F-1059, ADR 0933)
