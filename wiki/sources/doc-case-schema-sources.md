---
type: source
tags: [interface, case, physics, rotating]
sources: [doc-case-schema]
origin: docs/case-schema.md
origin_commit: d9f1af34a
created: 2026-11-22
updated: 2026-12-22
status: draft
---

# Case schema: momentum sources (sources)

**Origin:** [docs/case-schema.md](../../docs/case-schema.md), section "`sources` momentum sources (F-031)", at `origin/main` 2e94e5ef. The difference to d9f1af34a was read in full on 2026-12-22. Hub: [[doc-case-schema]]
**Kind:** reference section

## Summary

`sources.<name>` adds a momentum source in a cell zone: `porous`, `rotating_frame`, `mrf`, `acceleration`, `actuator_disk`, `lorentz`.

## Key points

- Algorithms: `simple`, `simplec`, `piso`, `pimple` (ADR 0045: evaluated at the start of every outer iteration). `rotating_frame` runs with `pimple` on a static mesh (ADR 0183 P-C) and is refused with `piso`; `mrf` is steady-only.
- `zone`: `all` (default), `box`, `cell_zone` (and `register`, see [[doc-case-schema-registers]]).
- **A frame turned by a motion** (F-1071, ADR 1259): `sources.<n>.motion` takes the speed of a `rotating_frame` source (`pimple` only) from an entry of `[motions]`, prescribed or solved, and the momentum equation gains $-\dot{\boldsymbol\Omega}\times\mathbf{r}$. `laboratory_walls` lists the walls at rest in the laboratory. A constant prescribed speed gives the run of `angular_velocity` bit for bit. Monitors `frame_angle_<n>` and `frame_speed_<n>`. An `mrf` zone with a motion is refused (MO006). A solved motion turns one frame and needs laminar flow with a constant viscosity ([[doc-case-schema-motions-connectors]]).
- `porous`: Ergun or Darcy-Forchheimer, superficial-velocity form.
- `rotating_frame`: relative-velocity form $-2\,\boldsymbol{\Omega}\times\mathbf{u} - \boldsymbol{\Omega}\times(\boldsymbol{\Omega}\times\mathbf{r})$; `centrifugal = false` keeps Coriolis only.
- `mrf`: absolute-velocity frozen-rotor zone (ADR 0008); `cyclic_seams = true` (ADR 0113) for rotationally cyclic pairs; case-tree mesh `annulus_3d_sector` (ADR 0116). Validation errors: zone boundaries not surfaces of revolution, overlap with another zone, transient algorithms (ADR 0045 D4).
- "Not validated: any pump or turbine benchmark, turbulence models or the energy equation with an MRF zone."
- `actuator_disk` (ADR 0036): total force exactly `thrust` to round-off; `distribution` `smooth` (default) or `cell`.
- `lorentz` (ADR 0039): low magnetic Reynolds number MHD; steady SIMPLE/SIMPLEC only; Hartmann channel check.

## Contradictions with the wiki

_None found at ingest._

## Pages this source informs

- [[mrf]], [[fan-01]]
