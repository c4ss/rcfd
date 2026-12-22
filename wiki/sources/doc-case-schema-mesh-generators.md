---
type: source
tags: [interface, case, mesh]
sources: [doc-case-schema]
origin: docs/case-schema.md
origin_commit: d9f1af34a
created: 2026-11-22
updated: 2026-12-22
status: draft
---

# Case schema: mesh generators and boundary-layer inflation

**Origin:** [docs/case-schema.md](../../docs/case-schema.md), section "Mesh generators and boundary-layer inflation", at `origin/main` 2e94e5ef. The difference to d9f1af34a was read in full on 2026-12-22. Hub: [[doc-case-schema]]
**Kind:** reference section

## Summary

Parameters of the built-in mesh generators, the rotating-zone annulus blocks, the sliding interface, the axial-fan sector generator, wall-layer inflation, the `[mesh.transform]` rotation and the solution-adaptive loop `[mesh.adapt]`.

## Key points

- Generators named: `cavity_2d` (square only when `nx = ny` and `lx = ly`), `box_2d`, `channel_2d`, `box_3d` (F-259, ADR 0191; six wall patches; `[mesh.box_3d] section` `box`/`rectangles`/`triangles`, ADR 0257), `channel_2d_interface` (non-conformal, F-114), `annulus_3d` and its `_interface`, `_stage`, `_cylindrical_interface`, `_sector_cylindrical_interface`, `_sector` variants, `pipe_sweep` (F-235), `axial_fan_sector` (F-133 partial, ADR 0065), `wedge_2d`, `nozzle_2d`, `cylinder_ogrid`.
- Options a generator does not apply (`wall_layers`, `periodic_x/y`, `grading != 1`) are rejected with a located diagnostic.
- Cylindrical interface pre-flight: worst interface non-orthogonality above 70 deg is rejected before the run (ADR 0109 runs diverged at 72.7 deg and above; the largest angle with a converged run is 48.75 deg).
- `[mesh.sliding]` (F-303, ADR 0637): the rotor block turns every step; transient ~~laminar~~ `piso`/`pimple`, `euler`, laminar or with k-omega SST (F-1046, ADR 1273; on the annulus and sector pairs, not on the planar slider), without energy, sources and more; a step with interface faces over 70 deg stops the run. Sector form (F-711, ADR 0646) stays within 1.2e-2 of the full-annulus run over two pitches; `[mesh.sliding.coincidences] coupled = true` (F-730, ADR 0654).
- `axial_fan_sector`: `mesh.fan` keys (geometry, station lists ADR 0075, `topology` `h_slit`/`c_grid` ADR 0068, `c_grid_construction` `pursuit`/`smoothed`/`camber_seam`/`camber_seam_h`). It is "NOT validated for fan performance prediction"; the absolute `mrf` source is refused on it, use `rotating_frame`. `c_grid_grading` is "experimental, ADR 0181, not accepted".
- `mesh.wall_layers` (F-108): `box_2d`/`channel_2d` only; `layer_growth` 1.2; `target_y_plus` gives $h_1 = 2\, y^+ \nu / u_\tau$. Inflation on unstructured wall patches is not implemented (see `rcfd inflate`, [[doc-case-schema-decomposition-postprocessing]]).
- `[mesh.transform]` (ADR 0155): `rotate_z_deg` in [-360, 360], a plain number (a unit string is refused: `"-4 deg"` would be read in radians); only points move; settings that place things stay in world coordinates and trigger the warning rule `MT101`.
- `[mesh.adapt]` (F-342, ADR 0262): `cycles` 2, `max_level` 2, `refine_fraction` 0.4, `indicator` `velocity_gradient`; uniform lattice of `cavity_2d`/`box_2d`/`box_3d`, laminar with constant properties only; the run "cannot be checkpointed".

### Added between 2e94e5ef and d9f1af34a

- **SST on the sliding mesh** (ADR 1273): one sweep of $k$ and $\omega$ per outer iteration with `pimple`, one per step with `piso`; both are carried by the flux relative to the mesh, and the wall distance is computed again every step. Monitor `sliding_k_flux`. F-1046 is partial ([[adr-thread-sliding-sst-bdf2-deforming-walls]]).
- **Radial inlet** `[mesh.sliding.radial_inlet]` (F-1203, ADR 1155): the rotor's inner wall `inner` becomes an inlet along $\hat{r}$. This generator only.
- **Named pair** `mesh.sliding.interface` (F-1031, ADR 1114): an entry of `mesh.interfaces` slides, with any axis (ADR 1262). With a rotational entry of `mesh.periodic_pairs` it is a sector pair (F-1092, ADR 1231).
- **`[mesh.sliding.pressure]`** (F-1199, ADR 1154): `conservative_non_orth_flux` takes the face flux of the pressure equation last solved; `turning_walls` lists stator walls whose surface turns in itself. On `annulus_3d_cylindrical_interface` and on a named pair. A turning wall on the shaft of a solved motion takes the motion's speed (F-1224, ADR 1263).
- **Planar slider** (F-729, ADR 1035): `[mesh.sliding]` on `box_2d` with `periodic_x = true` cuts the channel at `y = ly / 2`; `[mesh.sliding.planar]` has `slide_velocity` and `stator_nx`. `[mesh.sliding.coincidences]` is refused.
- **Periodic pairs of a mesh file** `[mesh.periodic_pairs.<name>]` (F-1029, ADR 1021): patches `a` and `b`, `rotational` (axis, origin, angle in degrees) or `translational` (offset). Every face centre must have its partner within the tolerance, one to one, or the run is refused with the worst mismatch and its place.
- **Interface pairs of a mesh file** `[mesh.interfaces.<name>]` (F-1030, ADR 1111): the frozen non-conformal join of a rotor block (a cell zone) and the rest on a cylinder. The blocks must share no node; more than 70 degrees of non-orthogonality is refused.
- **Cell zones left out of the flow** `[mesh.exclude] zones` (F-1119, ADR 1281): the zones' cells are removed before the run and the cut faces become a wall patch named after the zone, which needs its `boundaries` entry. Refused with sliding, overset, adaptation, a dynamic mesh and `[cosim]`. `validate_case` reports VC261 and VC265 for entries that name what is gone ([[adr-thread-validate-case-diagnostics]]).
- **Overset component** `[mesh.overset]` (F-312, ADR 1163; partial): one cylinder O-grid that moves rigidly over a `box_2d` background; laminar `piso` with `euler` ([[overset-mesh]], [[adr-thread-overset]]).
- The order of these steps: `mesh.scale`, `mesh.periodic_pairs`, `mesh.interfaces`, `mesh.exclude`, `[mesh.transform]`.

## Contradictions with the wiki

> [!warning] Contradiction (within the repo doc)
> The section on `[mesh.interfaces]` ends "Sector pairs and sliding (F-1031) are not covered". The section on `[mesh.sliding]` of the same page describes both on a named pair (ADR 1114 and ADR 1231). The second is the newer text.

## Pages this source informs

- [[rcfd-mesh]], [[mrf]], [[fan-01]], [[setup-rules]], [[case-file]]
