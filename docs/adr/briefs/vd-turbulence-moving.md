# Brief: k-omega SST in the variable-density solver on a moving mesh (F-1504, F-1585, ADR 1774)

From the lead, 2026-12-31, shortened to what binds this work.

Size (lead): not given; not given; not given; not given; 96420

- After the case file of F-1503 (ADR 1646) comes the moving mesh, with a registration first: k and omega under compression within 1e-3 of the closed form (F-1504), and the wall treatment on walls that move (F-1585).
- One record for both, with a check that a user can read directly: the flow through an opening whose size changes while a wall moves, with a mass flow one can trust. For example a poppet of simple shape, slowly moved, against the same poppet held still at three lifts.
- The poppet uses `[dynamic_mesh.smoothing] method = "inverse_distance"`, `exponent = 1.0`. With the default a cell under the rim is crushed at about 4 mm of travel, and exponent 2 is not solved on main (F-1688).
- State beforehand what a user of a valve would judge by: the discharge coefficient at three lifts, the range of y+, and the error against measured data if an open data set exists.
- Code only after F-1509 (meshes that take over during a run) is in main. The rows A2 and C1 to C5 of ADR 1646 come before that code.
- Turbulence together with species stays refused.
- The cases are general ones of this repository. Nothing from a user's project goes into it.

## Reading list

- docs/adr/1646-f1503-registration-sst-in-the-variable-density-solver.md 40385
- docs/adr/1663-f1504-registration-the-variable-density-solver-on-a-mesh-that-stretches.md 12849
- crates/rcfd-fv/src/varden/moving.rs 12935
- crates/rcfd-turb/src/sst/variable_density.rs 21514
- crates/rcfd-api/tests/vd_moving_mesh_f1504.rs 8737
