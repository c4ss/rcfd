# Dynamic mesh and rigid-body dynamics (F-063, F-229; ADR 0033)

rcfd can move the mesh during a run and integrate a rigid body driven by the flow. Status: partial. Incompressible laminar
PISO/PIMPLE with implicit Euler on a mesh whose points move every step, and the explicit compressible solver with a
prescribed motion or a layered piston. Decisions and checks are in `docs/adr/0033-wave20b-dynamic-mesh.md` (read its addendum
for the misses), `docs/adr/0090-wave38c-dynamic-mesh-layering.md`,
`docs/adr/0191-f259-registration-case-tree-and-cli-wiring-of-layering-and-compressible-ale.md`,
`docs/adr/0213-f257-registration-prism-layering-and-incompressible-layering.md` and
`docs/adr/0215-f247-registration-local-remeshing-on-unstructured-tetrahedral-meshes.md`.

This page explains how the mesh moves, how the body is integrated, and where the method stops. It is for users who plan a
moving-wall or moving-body case and want to know what the solver does and does not cover. For the exact keys and defaults of the
case section see [case-schema.md](case-schema.md); for the full decision record and the measured checks read the ADRs named above.

## Limits and gaps

* Euler time scheme only (PISO/PIMPLE) in the case tree. The library's moving-mesh step takes BDF2 as an opt-in since F-345
  (ADR 0379; see "BDF2 on a moving mesh" below); `[mesh.sliding]` takes it from the case file (F-1047, ADR 1286, ADR 1308; see "BDF2 on
  the sliding mesh" below); `replace_mesh` stays Euler-only.
* No turbulence, energy, scalars, particles, sources, rheology or statistics, and no restart file is written; a run can start from the file of a run at rest
  (F-1473, ADR 1606; see [run-control.md](run-control.md#a-run-whose-mesh-or-frame-moves)); k-omega SST runs on the sliding
  annulus and sector pairs of the case tree (F-1046, ADR 1273; see "k-omega SST on the sliding mesh" below), and
  on a mesh that moves or deforms (F-1048, ADR 1295; F-1259, ADR 1309; F-1291, ADR 1354; see "k-omega SST on a deforming mesh" below).
* Threads with the compressible solver (F-1594, ADR 1679): the flow step uses several threads from 32 768 cells on; below that it
  runs on one, whatever `--threads` says. The result does not depend on the number of threads. With `deformation = "smoothing"` most of a
  step is the displacement solve, which gains nothing from threads: in the bench of ADR 1679 one thread was the fastest for a whole run.
* One smoothing solve per direction of motion (F-1600, ADR 1685): `[dynamic_mesh.smoothing] solves = "once"` solves the stretching once for
  each direction of a prescribed motion, at most five in a run, and adds the solutions up at every step. The points agree with a solve
  at every step to the tolerance of the solve; those of the moving walls are the same to the bit. A run shorter than its directions gets
  slower. Refused at the key for bodies, solved motions, `[mesh.sliding]` and every `deformation` but `smoothing`. With
  `[dynamic_mesh.slide]` the wall points are still put on their shapes at every step, and a change of mesh solves anew.
* Gas whose density changes with pressure and temperature (`fluid.density = "ideal_gas"` or `"real_gas"` with
  `solver.algorithm = "pimple"`) runs on a moving mesh too (F-1504, ADR 1663; see "Variable density on a stretching mesh" below).
* Sliding interfaces (F-250, ADR 0216): a rotor block turning against a stator block across a cylinder, the interface
  rebuilt every step, in the PISO/PIMPLE path (`rcfd_fv::sliding`, `PimpleSolver::step_sliding`). In the case tree since
  F-303 (ADR 0637): the optional table `[mesh.sliding]` (`angular_velocity`, `rotor_walls`, and `resting_walls` for walls at rest in the turning block, F-1049, ADR 1571) on
  `mesh.generator = "annulus_3d_cylindrical_interface"` runs it from a case file (see docs/case-schema.md); constant-property
  piso / pimple, laminar or with k-omega SST, with Euler or BDF2 (below), no expression boundary values; at a constant speed it can be stopped and
  continued ([run control](run-control.md#a-run-on-a-sliding-mesh), F-1452, ADR 1591). A non-axisymmetric flow
  through the turning rotor (an m = 2 vortical field with every wall at rest) checks the rotor mesh flux: the sliding run
  against the static join, after whole rotor pitches, cell for cell. On a step where rotor and stator nodes coincide the
  interface drops its zero-area overlaps and its graph falls into parts; since F-710 (ADR 0638) the GCL closure and the
  remap of the old flux are then solved on the interface faces together with the faces between the parts (only when a
  part's targets do not sum to zero beyond rounding), so a uniform flow stays uniform to `1e-14` on those steps too; every
  other step is bit-identical to before. The periodic (sector, planar) path is not changed by this. Since F-724 (ADR 0659)
  `sliding_step_with` takes the rule (`PartCoupling`); the opt-in `FluxScale` measures "beyond rounding" against `1e-10` of
  the largest term magnitude of the targets over the interface cells (the sum of the absolute values of the fluxes, and for
  the GCL also of `V/dt`, that make up a cell's target: the bound of its rounding) instead of the largest target, so a flow
  whose targets are all rounding (an axial uniform flow at a coincidence) stays on the uncoupled step. `sliding_step` keeps
  F-710's rule (making `FluxScale` its default is open for the maintainer).
* Planar and sector sliding interfaces with periodic seams (F-304, ADR 0629; in the case tree see below): a slider
  periodic in the slide direction, or a rotor sector against a stator sector of the same pitch (`rcfd_mesh::sliding_periodic`,
  `rcfd_fv::sliding_periodic`, `PimpleSolver::step_sliding_periodic`). The periodic join keeps the blocks' seam pairs; the
  part of the rotor beyond the stator's seam meets the stator's periodic image through a pair of coupled boundary faces
  (patches `sliding_wrap_a` / `sliding_wrap_b`, appended last). Beyond one period (F-704, ADR 0634):
  `PeriodicSlidingInterface::mesh_turned(turned)` takes any turned offset `>= 0`, builds the mesh at the offset reduced to
  one period and records the periods taken off in `PeriodicSlidingMesh::image`; the step whose image changes by one
  re-images the rotor (its swept volumes from the old offset less one period, its cells' velocity and history turned back
  by one pitch, in `periodic_sliding_step` and `step_sliding_periodic`). Steps of less than one period, forwards; boundary
  data set per face on rotor patches are the caller's to set on the new mesh; sectors of different pitch are refused.
  At steps where rotor and stator nodes
  coincide (F-720, ADR 0640) the interface graph falls into parts here too, but a uniform flow invariant under the motion
  (axial on a sector, any on a planar slider) gives every part a zero target, so the step is unchanged and the uniform state
  is kept to `1e-13` on those steps; a flow without the parts' symmetry leaves the parts' means in the remapped old flux
  (`flux_residual` up to `1e-3` on those steps), which `periodic_sliding_step` does not correct. Since F-721 (ADR 0641)
  `periodic_sliding_step_coupled` (opt-in, the same arguments) couples the parts through the internal faces and the seam
  pairs between them, the quotient of F-710's coupling on the full annulus: on the 60-degree sector with an inlet periodic
  in the pitch but not in the coincidence spacing the remapped old flux stays divergence-free to `2.5e-14` on every step
  from the second (50 coincidence steps, two re-imagings), and its step data built from the full annulus's state equal the
  annulus's to `2e-14` (old flux) and `1.6e-13` (mesh flux); off coincidences it is the base step bit for bit. The default
  `periodic_sliding_step` keeps the base path (ADR 0641 Q1). Since F-724 (ADR 0659) its threshold has the term-magnitude
  scale of the full annulus, so on F-720's uniform flows it equals the base on every step, coincidences included.
  Against the full annulus with that inlet (F-725, ADR 0661), from a start consistent with the inlet the sector stays within
  `2.0e-2 U_in` of the annulus over 400 steps; nearly all of it is the lagged partner value of the momentum equation on the
  coupled (seam and wrap) faces, which outer iterations remove (`n_outer = 6`: `6.0e-3`), and what is left is the orthogonal
  coupling of the wrap faces (ADR 0629 Q4: with no non-orthogonal corrector in either run `1.5e-4`).
  The opt-in `PimpleSettings::rotational_periodic_implicit` (F-743, ADR 0664) takes the rotated partner of the seam and wrap
  pairs into the momentum matrix implicitly (one block system of the velocity components), so one outer iteration does what
  six did: within `2.4e-4 U_in` of `n_outer = 6` on every step of the same lockstep, and ADR 0641's step-1 difference falls
  from `3.5e-2` to `6.7e-4`. The default keeps the lagged partner.
  The opt-in `PimpleSettings::coupled_non_orth` (F-744, ADR 0667) gives the coupled pairs the explicit non-orthogonal
  correction of an internal face (the partner cell's image in the owner's frame, `pressure::CoupledNonOrth`) in the pressure
  equation, its flux and the momentum diffusion, with the partner-point least-squares gradient of ADR 0077 F-H0; the wrap
  pairs' remainder `|k| / |S|` reaches `1.1`. With both opt-ins and one outer iteration the sector stays within `1.1e-4 U_in`
  of the annulus over the 400 steps (without the correction `5.9e-3`), within `3.8e-5` of the reference without any
  non-orthogonal corrector. The default keeps the orthogonal coupling. The pressure part of the correction (F-752, ADR 0672)
  is shown on translational pairs: on a periodic channel whose cut is tilted by `0.3` under a body force across it, the
  periodic run stays within `5.8e-15 U_ref` of its unrolled twin (the same cells with the cut where the faces are
  orthogonal) over 200 steps, its converged corrected flux is divergence-free per cell to `3.6e-15`, and the setting with its
  pressure part left out (`PimpleSettings::coupled_non_orth_without_pressure`, a control) misses the twin by `1.5e-3` to
  `1.9e-3 U_ref` on every step. On rotational pairs (F-753, ADR 0674), with the rotation `R` in the pressure part's face
  gradient exercised: a 60-degree sector whose wrap faces are tilted (`|k| / |S|` up to `0.36`) under a balanced potential
  `r^6 cos 6 theta` and a swirl driver stays within `6.8e-15 U_ref` of its unrolled full annulus (all six copies) over 200
  steps, against `2.6e-3` to `4.6e-3` for the control without the pressure part; its converged corrected flux is
  divergence-free per cell to `4.0e-15`. Those runs had the transient Rhie-Chow term (`ddt_correction`) off, because by
  default it acts on internal faces only; the opt-in `PimpleSettings::coupled_ddt_correction` (F-754, ADR 0675; default
  `false`) gives the coupled pairs the same term with the partner cell (its old velocity rotated by `R`) and the pair mean of
  `rAU`. With `ddt_correction` on, the channel stays within `5.6e-15 U_ref` of its twin and the sector within `7.1e-15` of
  its annulus over 200 steps; without the opt-in they miss by up to `1.4e-5` and `9.4e-5`. The default is unchanged.
  On a periodic box of vortices the opt-in also restores the second order in time of BDF2 (F-1391, ADR 1497). Since
  F-757 (ADR 0687) the same opt-in acts in the fractional step with `fractional_step_consistent` (the pair-harmonic `Gamma`
  of ADR 0356's carried-defect flux), checked on the channel's meshes together with the opt-in
  `fractional_periodic_implicit` (the implicit periodic partner of the fractional predictor), and the PISO term is checked
  with BDF2 together with the opt-in `periodic_partner_extrapolated` (the BDF2 deferred-correction state of the periodic
  partner extrapolated in time, without which a BDF2 periodic run differs from its twin by up to `4.2e-4 U_ref`).
  Since F-771 (ADR 0691) the fractional step reads `PimpleSolver::body_force` with the opt-in `fractional_body_force`
  (incremental form only; default `false`): the walls' balancing pressure gradient (`pressure::apply_body_force_wall_gradient`,
  shared with the PISO step), the predictor's cell term and the balanced-force face term with each face's pressure
  coefficient; on the channel with its body force the fractional run stays within `1.8e-14 U_ref` of its twin over 200 steps
  (`4.4e-4` to `1.5e-3` without `coupled_ddt_correction`), and a discrete hydrostatic rest state stays exactly at rest.
* Planar and sector sliding in the case tree, since F-711 (ADR 0646) for the sector: `[mesh.sliding]` on `mesh.generator =
  "annulus_3d_sector_cylindrical_interface"` runs ADR 0634's turned loop (`mesh_turned`, `periodic_sliding_step`,
  `step_sliding_periodic`), the rotor's walls through `rcfd_fv::sliding_periodic::periodic_rotor_wall_conditions` (the wall
  velocity at the face as the mesh shows it, the old values of the rotor faces turned back on a re-imaging step). The
  sector run is checked against the full-annulus tree run of F-303 over two pitches. Since F-730 (ADR 0654) the opt-in
  table `[mesh.sliding.coincidences]` with `coupled = true` makes the sector loop call `periodic_sliding_step_coupled` (and
  write the monitor `sliding_flux_residual`); without it the loop is unchanged. With ADR 0637's step `pitch / 8` (50
  coincidence steps in 400) the remapped old flux stays divergence-free to `1e-13` and the sector stays within `1.25e-2` of
  the full-annulus tree run; off coincidences the run is the same bit for bit. The planar slider is in the case tree since
  F-729 (ADR 1035): `[mesh.sliding]` with `[mesh.sliding.planar]` on a periodic `box_2d` channel cut at `y = ly / 2` into
  a slider and a stator, its walls through `rcfd_fv::sliding_periodic::planar_slider_wall_conditions`.
* Local remeshing of tetrahedral meshes is in the library since F-247 (ADR 0215), for the compressible solver in a box
  with planar walls. In the case tree since F-305 (ADR 1165): `dynamic_mesh.deformation = "remeshing"` on a `box_3d` box with
  one piston (`xmax`).
* Overset (chimera) meshes in the library (F-134, ADR 0219): one component mesh moving rigidly over a static
  background mesh (`rcfd_mesh::overset`, `rcfd_fv::overset::OversetSolver`), PISO with implicit Euler and upwind, central
  or blended convection, no non-orthogonal correctors; outer iterations (F-335, ADR 0238) and BDF2 (F-338, ADR 0241) as
  opt-ins of the solver. In the case tree since F-312 (ADR 1163): `[mesh.overset]`, an O-grid about a cylinder over a `box_2d`
  background, `piso` with implicit Euler. No second component, no moving background.
* Layering in the case tree on a `box_3d` stack with one piston (`xmax`), for the compressible solver and, with
  `[mesh.box_3d] section = "rectangles"` or `"triangles"`, for PISO/PIMPLE and for prism layers (ADR 0257). The library
  stacks prisms over any planar cross-section (F-257, ADR 0213); the tree offers the two rectangular ones. The mesh is the
  generator's or a file that `build_mesh` wrote for the family `box_3d`, which records its layer stack (F-1094, ADR 1361).
  The record describes the mesh in the file; a run that adds or removes layers changes neither (ADR 1364 D7).
* Compressible runs in the case tree: the time step leaves out the mesh speed unless
  `[dynamic_mesh.compressible] time_step = "mesh_speed"` asks for it (ADR 0257; the default is ADR 0207 Q2, open). No
  six-DOF body (F-244).
* The explicit (loose) coupling of the case driver, the default, needs a
  body that is not much lighter than the displaced fluid: it is derived and measured unstable above an added-mass to body-mass
  ratio of 2 (ADR 0250), and the checks use a ratio of 0.2. The library has a sub-iterated strong coupling since F-251
  (`rcfd_fv::fsi::strong_step`, ADR 0250), which a case selects with `[dynamic_mesh.six_dof.coupling] scheme = "strong"`
  (F-350, ADR 0266), and a participant interface since F-139 (`rcfd_fv::cosim`, ADR 0256), which a case uses through `[cosim]`
  (F-444, ADR 0380).
* A side wall with a zero-gradient pressure leaves its flux free for a transverse flow; a coupled wall problem that is meant
  to be one-dimensional needs symmetry sides (ADR 0256 amendment 1).
* A time-step limit of the default PISO step found by F-244 (ADR 0211 amendment 1) and located by F-299 (ADR 0214): across a
  narrow gap the step grows unstable above a diffusion number `nu dt/dx^2` of about 3 to 4 across the finest cells (16 cells
  across the gap, two correctors), on a fixed mesh as on a moving one. The first corrector over-corrects a pressure error by
  about that number, and on the collocated mesh the second corrector does not remove what is left for a pressure wave of four
  cells along the gap (the Rhie-Chow term the cell-gradient velocity update leaves); the mode alternates in sign every step.
  More correctors only raise the onset (three: unstable at `tau/10` with `-1.66` per step). Keep `nu dt/dx^2` near 3 or below
  in narrow gaps, or use the consistent correctors (SIMPLEC-type correctors, ADR 0214; the case key
  `[solver.consistent_correctors] enabled = true` since F-301, ADR 0223), which remove the instability: F-244's registered `tau/10`
  falling block passes with them. On a fixed mesh the ADR 0073 lag check in Raise mode refuses the default at step 1 (3.30 per
  step). On a moving mesh the library makes the same estimate on the moving step's own matrices with the opt-in
  `PimpleSettings::moving_mesh_lag` (ADR 0223 E0: the check, the adaptive corrector count and `lag_preflight_moving`, the pre-run
  estimate of the next moving step); the case path does not use it yet (the adaptive count and SV301 still exclude dynamic meshes,
  ADR 0223 Q2).
* The same limit in a plane channel (F-530, ADR 0451): the oscillating channel of F-421 (40 cells across the gap) diverges with
  the default PISO step above `nu dt/dy^2` of about 3 (the ADR 0073 estimate crosses one between 2.5 and 3.0; 9.4 per step at
  25), on a fixed mesh with an inflow as with the moving piston. The rate depends on the number of cells across, not on the
  diffusion number alone (5.0 per step with 16 cells at the same number). The consistent correctors keep the step bounded at
  `nu dt/dy^2` of 25 to 100. With only one outer iteration, though, the step does not converge the pressure at such numbers:
  each corrector removes a few per cent of a smooth pressure error, and the response loses inertia (the imaginary part of the
  channel impedance is 14 percent low at 50 and 3 percent low at 25, also with 8 correctors). With outer iterations (8, two
  correctors, no relaxation) the same runs match the discrete model within 0.6 percent and the extrapolated impedance within
  0.6 percent. At large diffusion numbers use the consistent correctors with outer iterations, and run enough periods for a
  slowly decaying numerical mode (the ADR 0073 estimate with the option is 0.95 to 0.99 per step with one outer iteration, 0.73 to 0.92 with eight).
* The outer count by a criterion (F-536, ADR 0458): the opt-in `PimpleSettings::outer_pressure_tolerance = Some(tol)` makes
  `n_outer` a cap. After each outer iteration the largest pressure change of the iteration is compared with that of the step's
  first one; once the ratio is at most `tol`, one more (final, unrelaxed) iteration is run and the step ends.
  `PimpleSolver::outer_record` holds the count of every step. On the channel above with `tol = 1e-3` and a cap of 50, every
  level (`nu dt/dy^2` of 25, 50 and 100) matches the discrete model within 0.57 percent and the extrapolation the impedance
  within 0.61 percent, at a mean of 8.1, 11.1 and 14.4 outer iterations per step. Some steps reach the cap, though (10 of 250 at
  100 and at 50). At an extreme of the pressure history the step's own pressure change is nearly zero (diagnosed at 50: 4e-4 of
  its largest value), and the criterion is met only near the cap (49 iterations). So keep a cap. The case key is
  `solver.outer_tolerance` (ADR 1388).
* A scale that does not vanish (F-550, ADR 0617): `PimpleSettings::outer_scale_window = Some(w)` (with the criterion above)
  forms the ratio against the largest first-iteration pressure change of the step and the `w - 1` steps before it. On a
  periodic history of `N` steps per period the scale then stays above `sin(pi (w - 1)/N)` of the period's largest, so the
  extremes of the pressure no longer drive the count to the cap. On the same channel with `w = 18`, `tol = 1e-3` and a cap of
  50, every step of every level meets the criterion (at most 12, 9 and 7 outer iterations at `nu dt/dy^2` of 100, 50 and 25;
  means 10.9, 8.2 and 6.6), with 24, 26 and 19 percent fewer outer iterations in total than the step's own scale and the same
  accuracy (within 0.57 percent of the discrete model, the extrapolation within 0.61 percent). For a few steps after a start
  from rest the scale is the start's larger jump, so the criterion is looser there. With the criterion the pressure-lag
  estimate of a step (ADR 0073) and the adaptive corrector count run the outer iterations the step used. There is no case key
  yet.
* Refusal at the onset (F-535, ADR 0471): the opt-in `PimpleSettings::lag_onset_refusal = Some(20)` makes the first step the
  solver takes refuse, through the divergence guard and before any field is touched, when the ADR 0073 estimate of that step
  (20 power iterations on a copy of the solver) is at least one. The message names the largest cell diffusion number
  `nu dt/dx^2` (`PimpleSolver::max_cell_diffusion`), the estimate and the remedies (the consistent correctors with 8 outer
  iterations, a smaller step). On the channel above it refuses at `nu dt/dy^2` of 100, 50, 25, 5 and 3 (estimates 25.9, 16.2,
  9.2, 2.0, 1.2) and runs at 2.5 (0.96), bit for bit as without the option. The estimate depends on the iteration count (at 2.5
  it is 0.96 with 20 iterations and 1.0003 with 200), and later steps are not examined. The case key is
  `solver.outer_scale_window` (ADR 1388), default 18.
* The streamwise velocity in the cell next to an accelerating piston lags by about 3e-4 of the piston speed (registered limit
  1e-6 missed, cause not proven).
* The cyclic-face lag of PISO that earlier needed 10 outer iterations no longer reproduces (test `g4b`, moving-vs-fixed mesh
  difference 1.84e-14, re-run 2026-10-21).
* Baseline limitation met: `Symmetry` boundaries with the averaged diagonal produce a spurious tangential force (use
  `zero_gradient` sides).

## Method

- **Mesh motion.** Prescribed: displacement `d(t)` (expressions of `t`) and a rotation `angle(t)` about an axis through a point,
  applied to the points of the moving patches. Interior: `rigid` (all points follow) or `smoothing` (Laplacian,
  inverse-distance or inverse-volume diffusivity of the displacement equation solved from the initial mesh each step,
  prescribed on the moving patches, zero on `fixed_patches`, sliding in the plane for all other patches). Every moved mesh is
  validated; a failure stops the run with `dynamic_mesh: step N, t = ...: mesh error: cell i has non-positive volume ...`.
- **Swept volume and mesh flux.** For every face the volume swept between the old and the new position, divided by `dt`, is the
  mesh flux. The cell volume change equals the sum of its swept volumes to round-off (geometric conservation law, checks G1 to G3).
- **ALE momentum and pressure.** The convective flux is the relative flux `phi - W/dt`, the time derivative uses the old and new
  volumes, and the continuity equation of the flux uses the relative flux. A wall that follows the mesh has the mesh velocity as
  boundary value. On accelerating walls the pressure condition is the fixed-flux `dp/dn = -n.a_wall` (a condition of the ALE path
  only).
- **Walls at rest on a rigidly moving mesh** (`dynamic_mesh.rest_patches`, ADR 0183 P-B). An example is the hub and casing of a
  rotating passage whose faceted faces do not lie on a surface of revolution. Each face gets the velocity `(m_f/|S_f|) n_f`: no
  tangential part (the wall is at rest) and a normal part that carries the swept volume, so no relative flux crosses the wall.
  A plain `fixed` 0 wall would leave the relative flux `-m_f`. The pressure condition is that of a following wall. A rigid
  prescribed motion may then have no moving patch at all. The checks are V5 and PB-1 of the ADR 0183 amendment P-AB.
- **Limited `linear_upwind`.** `solver.linear_upwind_limiter = "barth_jespersen"` also applies to the momentum convection of the
  moving-mesh step (ADR 0183 P-A).
- **Six degrees of freedom.** A rigid body (mass, inertia tensor, translation locks, rotation locked / free / about a principal
  axis / hinge about a fixed axis) with gravity, translational and torsional springs and dampers, a user force hook (library
  only) and a linear drag. Integrators: classical RK4 (all modes) and Newmark average acceleration (translations and single-axis
  rotations). Orientation is a unit quaternion. The flow force and moment are
  `F = rho sum [p S - nu (grad u + grad u^T).S]` on the force patches. Coupling is loose and explicit: the force comes from the
  old step, the body advances, the mesh moves to the new pose, and the flow steps.
- **Flow-coupled validation (F-244, ADR 0211; library tests in `crates/rcfd-fv/tests/sixdof_flow_f244.rs`).** A block
  falling along a closed 2-D channel, the displaced fluid returning through two side gaps of a 500:1 length ratio, reaches
  the lubrication terminal velocity `U_t = (M - rho V_b) g / C`, `C = 2 mu H_b dz (3 B^2 + 1)/h`, `B = (w_b + h)/h`, to
  0.55 percent after 10 time constants (added-mass ratio 0.18; the neglected end, inertia and finite-time terms are bounded
  to 0.46 percent before the run, the end effect by a minimum-dissipation argument). The C2 piston on a spring oscillates
  at `sqrt(k/(M + rho A L0))` to 0.13 percent (mass ratio 0.2), where without the fluid force it is 9.5 percent off, and its
  amplitude decays by about 5 percent per period at 100 steps per period (the lag of the explicit coupling).

## A named motion on the mesh (F-1070, ADR 1258)

`dynamic_mesh.region_motion = "<name>"` moves the patches by a motion of `[motions]` and its `[connectors]`, on a rigid or a
smoothed mesh with PISO/PIMPLE. The six-DOF table stays; both are motion sources of the same step and share one strong
coupling loop (`rcfd_fv::fsi::strong_step_motion`). A motion has one degree of freedom: a rotation about an axis, or a solved
translation along one. Six free degrees of freedom, a body with two, Newmark and a gravity term need `six_dof`; with a motion
the weight is a constant connector. The keys are in [case-schema.md](case-schema.md).

The mesh as given is the one at the motion's initial angle: a solved rotation turns it by the angle less the angle at `t = 0`.

A plate hinged at mid-chord on a torsional spring at Re 100 (F-1084, ADR 1362) comes to rest at the root of `k (theta - theta0) = M(theta)`, with `M` the
solver's own moment at fixed angles, to `2e-6`. Below the stiffness `dM/dtheta` it leaves zero, which the rules of the motion history call `runaway`; above it
it returns. This checks the coupling, not the moment, which on the finest of the three meshes is still several percent from converged. The run writes this history and its outcomes itself, `motions/<name>.csv` and
`motions/summary.json` (F-1298, ADR 1363), for a solved motion; a flap that comes to rest gets no outcome.

## Several walls, each with its own motion (F-1554, ADR 1662)

`[dynamic_mesh.wall_motions.<name>]` gives some patches a prescribed motion of their own. The smoothing stretches the one mesh between
all of them, with PISO/PIMPLE, with the variable-density solver and with the compressible solver, on any mesh, tetrahedra from a file included:

```toml
[dynamic_mesh]
enabled = true
deformation = "smoothing"

[dynamic_mesh.wall_motions.left]
patches = ["sphere_a"]
displacement_expression_x = "0.1 [m/s] * t"

[dynamic_mesh.wall_motions.right]
patches = ["sphere_b"]
rotation_angle_expression = "2 [1/s] * t"
rotation_origin = [1.0, 0.0, 0.0]
rotation_axis = [0.0, 0.0, 1.0]
```

One motion may be written in either form. The run records `worst_cell_ratio`, the smallest share of its first size that a cell has left,
and `worst_cell`, its number. The size of a cell is that of its smallest pyramid over a face, so a cell turns over at 0. At 0.01 the run
ends with a message that names step, time, cell, place and the nearest moving wall, and keeps the mesh of the step before. An even squeeze
of a gap may thus go to a hundredth. The measure says that the cells are sound, not that the mesh is fine enough for the flow.

On every mesh that smoothing stretches, in either form, the run warns once when its worst cell is below 0.2 of its first size, in the log
and in the status, with cell, place and nearest moving wall ([ADR 1770](adr/1770-f1686-registration-a-run-that-ends-on-a-squeezed-mesh-says-so.md)).
A run that breaks down on such a mesh says so in its last message. The default `dynamic_mesh.smoothing.method = "laplacian"` squeezes the
cells next to a moving wall most. `inverse_volume` with `exponent = 1.0`, or `inverse_distance` with the same, spreads the squeeze; which one
is better depends on the mesh, and neither takes the end of the travel away.

Not covered: a solved motion or a body beside such walls, layering, remeshing, `[mesh.sliding]`, a gap that closes.

## Which smoothing method (F-1688, ADR 1772)

A wall that moves gently can still press cells flat, because the method decides where the strain goes. **No method is safe in general:
try both `inverse_volume` and `inverse_distance` on your mesh**, before any run and without the flow (F-1690, ADR 1775):

```
rcfd check valve.toml --motion
```

moves the mesh through the whole prescribed motion and prints, for each of 20 times and each method, the share of its first size that the
worst cell has left. `--poses 100` takes more times, which a motion that goes back and forth needs; `--json` gives the cells and their
places too. The exit code is 4 when the smoothing of the case would press a cell flat. Bodies and solved motions need the flow and are refused.

The smallest share of its first size that a cell keeps when a poppet
goes 6 mm, on five meshes with this edge length round the poppet and its way (below 0 a cell is turned over):

| `[dynamic_mesh.smoothing] method`, exponent | 2.5 mm | 1.8 mm | 1.4 mm | 1.2 mm | 1 mm | Where the strain goes |
|---|---|---|---|---|---|---|
| `laplacian` (default) | -0.37 | -0.07 | -3.45 | -1.05 | -1.17 | into the first cells at a sharp moving rim |
| `inverse_volume`, 1 | 0.51 | 0.61 | 0.23 | 0.17 | 0.32 | into the large cells |
| `inverse_distance`, 1 | -0.24 | 0.68 | 0.56 | 0.36 | -0.30 | away from the moving wall, to the sharp rims of the still walls |
| `inverse_distance`, 2 | -0.52 | 0.71 | 0.35 | 0.32 | -1.15 | the same, more so |

On another mesh of a similar poppet `inverse_volume` left 0.15 and `inverse_distance` 0.68. For a part with sharp edges, a valve for
example:

1. Make the mesh fine and even round the whole moving part and along its way: large cells beside a small part take its strain and turn over.
2. Start with

   ```toml
   [dynamic_mesh.smoothing]
   method = "inverse_volume"
   exponent = 1.0
   ```

3. If the check leaves a cell less than about 0.2, try `inverse_distance` with exponent 1.
4. If neither leaves enough, change to other meshes on the way (F-1509, below).

A run in which a cell is pressed flat ends with a message, see above; with the compressible solver this holds for one motion too.
With every solver its state is `failed`, its exit code 1, and `end_kind` in the last event and in `status.json` is `mesh_squeezed`.

With `inverse_volume` and `inverse_distance` the displacement is solved until no cell would still move by more than `smoothing.tolerance` of the largest displacement of a wall. Until
ADR 1772 `inverse_distance` with exponent 2 or more ended after an iteration or two, with cells still percents of the way off their
places. `laplacian`, and the other two with exponent 0, which are the same, keep their old stop: the residual of the solve is down to
`smoothing.tolerance` of the first one. If a solve cannot reach its aim, the run says so once (`displacement_unsettled`).

## Walls that points slide along (F-1593, ADR 1678)

While the mesh stretches, the points of a wall that neither moves nor is fixed slide. In a case that says nothing they move across the
normals of the first faces. That is right for a flat wall. On a curved wall with irregular triangles, or when the points go round it, they
leave it, and the volume of the mesh becomes wrong. Every run with `deformation = "smoothing"` measures this and warns
(`wall_off_shape`) with wall, place, distance and limit. The cure:

```toml
[dynamic_mesh.slide]
on = "shape"
```

The points then stay on the true shape of the wall. A patch is cut at edges sharper than 40 degrees, and each piece is recognised as a
plane, a cylinder or a cone from its first points; any other piece keeps its first triangles. A point on the edge of two pieces stays on
both, a corner of three stays where it is. A volume mesher may have split an edge of the wall; the new point lies on the straight edge,
a little inside the round wall. The shape is then recognised from the other points, and such a point keeps its distance from it. With the table the run records the monitor `wall_distance`. It is not the default because it
changes the results of such cases. A round wall of few flat sides needs its shape by name:

```toml
[dynamic_mesh.slide.walls.liner]
shape = "cylinder"
```

The limit of the warning is the smaller of what would change the volume of the mesh by 0.1 percent if the whole piece were off by it, and
of what its flat faces are off a smooth shape anyway.

The rim of a moving patch goes where its motion takes it, also off the wall beside it, as with a lid that moves along the axis of a cone.
The same warning then names that patch (`moved_by`); the table does not change it.

After a change of mesh (below) shapes, distances and limit are those of the new file.

Not covered: a CAD surface cannot be named.
`[mesh.sliding]` does not use the table.

## Other meshes on the way (F-1509, ADR 1673)

When the walls move far, one stretched mesh gets too thin somewhere. `[dynamic_mesh.meshes.<name>]` gives the run further mesh files:

```toml
[dynamic_mesh]
enabled = true
deformation = "smoothing"
moving_patches = ["piston"]
displacement_expression_x = "0.1 [m/s] * t"
wall_difference = 1e-4

[dynamic_mesh.meshes.half_way]
file = "half_way.msh"
time = 0.2
```

A file holds the mesh as it is at its time: every wall must stand where its motion has brought it by then. From there on it is
stretched as the first mesh was. It needs the patches of the first mesh in the same order; cells and points may differ. The steps up to
a change, and from the last change to the end, are of equal length and at most `solver.dt`, so that one ends on each change: a single
short step would put a false force on a wall that is accelerated. Mass, momentum and energy go over by the common volumes of the cells
and are kept to rounding; the pressure of the incompressible solver goes over as a mean.

Every change is tried before the first step, on the mesh that the motion will leave, so a file that does not fit ends the case at the
start with its name. Round walls with other points enclose slightly another volume. `wall_difference` is the part of the whole volume
that may differ there, up to 4e-3, which is 41 faces around. In a closed space density and pressure then step by that much. The run records
this as `mesh_volume_step` and `mesh_pressure_step`, and `worst_cell_ratio` at every step, which shows when the next mesh is due.

In a project every file must lie inside it. `run.json` holds the hash of each file under `settings.later_meshes`. When a file changes,
a design study runs the case again and does not take over an older result.

With a gas (`fluid.density = "ideal_gas"`) k-omega SST goes over too (F-1585, ADR 1774): `rho k` and `rho omega` keep their totals.

Not covered: other turbulence and turbulence in the incompressible solver, a real gas, the explicit compressible solver, `bdf2`, a body or solved motion, `[mesh.sliding]`, periodic patches, the
adaptive time step, velocity expressions and user functions.

### Turbulence in a gas on a moving mesh

`turbulence.model = "k_omega_sst"` with `fluid.density = "ideal_gas"` runs on a mesh that stretches and through a list of meshes
(F-1585, ADR 1774). It is not finished. Know this before you use a result:

* **Most time steps with a moving valve do not settle.** In the round poppet valve of the checks (22344 cells, steps of 1e-4 s, at
  most 100 passes) nearly every step used up all its passes with `barth_jespersen`, and about half with `convection = "upwind"`. The
  valve held still did the same. In a short part of the opening (3 to 4 mm, F-1793) it was the second-order convection of speed and
  energy with its limiter that kept steps from settling. Three times the passes did not change the flow there.
* **Advice for now: keep the limiter and set `fluid.pressure_upwind = "flux"`.** It does not settle in every step (78 instead of 51
  percent in that part), but it closes the mass of every cell, and Cd is unchanged within 0.11 percent in the test case. First-order
  convection settles nearly every step but gives 6.7 percent more flow; how much of that is its error is being measured. Do not set
  `solver.alpha_u = 1`: almost no step settled.
* **The run says so.** `unsettled_steps` counts such steps and names the worst one ([run control](run-control.md)). If it is there, the
  mass balance and the values of those steps may be wrong. When it was more than half of the steps, the run ends with a warning in the
  log, the report and the status: how many, how large the last change was, and what to compare before you use the result.
* **The mass of single cells is not closed to the limit set for it.** The worst error was 6e-9 where 1e-10 was asked for.
* **What agrees all the same:** the mass flow of the slowly opening valve and of the same valve held still at 4, 6 and 8 mm, within
  0.5 percent. Meshes finer by 1.5 changed the discharge coefficient by at most 0.43 percent. Both sides of such a comparison share the
  errors of unsettled steps, so this does not show that the flow is right.
* **No comparison with a measured valve** has been made, and the friction heat at moving walls is not right (see
  `energy.viscous_heating` in the [case schema](case-schema.md)).

For your own valve: check `unsettled_steps`, then run a short part again with more `fluid.inner_iterations` and with half the step, and
see whether the number you need stays.

### A gap that shuts or opens

Walls never touch in the mesh. When the gap between two walls is narrow, the run changes to a mesh that leaves the space between them
out; narrow strips of wall, as high as the gap was, shut its two mouths. Opening is the same the other way round:

```toml
[dynamic_mesh.meshes.shut]
file = "shut.msh"
time = 0.4
closes = ["plate", "seat"]
gap_volume = 2.5e-7

[dynamic_mesh.meshes.open_again]
file = "open.msh"
time = 0.7
opens = ["plate", "seat"]
gap_volume = 2.5e-7
```

A strip belongs to either wall, as the file has it. A wall named in `closes` may have no faces until it opens again. While the gap is
shut the two walls rest on each other or move together. The gap may hold at most 1 percent of the space at each mouth. What it holds
goes to the cells next to that mouth, so each side keeps its mass, momentum and energy. In the incompressible solver the mass of the gap
is lost, because volume is mass there. With `separates = false` there is another way round the gap; otherwise a second way is refused.

A shut gap is exactly tight. Each space then has a pressure level of its own. The run records `space_mass_error`, the largest
difference between the change of mass of a space and the flux through its boundary in a step, over that mass, and `mesh_spaces`, their
number. A closed space of an incompressible fluid must keep its volume, and its pressure level is not known (warning
`pressure_level_not_known`). In the low-Mach mode two spaces that join may differ in pressure by 1 percent; the compressible mode takes
any difference, but the shock that follows needs a small enough `solver.dt`.

Not covered: contact, walls that slide on each other while the gap is shut, leaks through a gap too narrow for the mesh, two gaps in one
change.

## k-omega SST on the sliding mesh (F-1046, ADR 1273)

`rcfd_fv::pimple::closure` lets a turbulence model travel with the solver through a sliding step: `SlidingClosure::install`
moves it to the new joined mesh, `sweep` runs at the start of every outer iteration with the flux relative to the mesh. The
model's side is `KOmegaSst::move_to`. Per cell the sweep solves

```text
(V1 q1 - V0 q0)/dt + sum (phi - m)_f q_f - sum Gamma_f (grad q)_f . S_f = V0 (sources)
```

The sources take the volume of the start of the step: with the geometric conservation law `V1 - V0 = dt sum m_f` this, and
not `V1`, keeps a uniform decaying k and omega uniform and equal to the mesh at rest, while every flux stays conservative.
The two faces of a wrap pair take one diffusivity and each other's new value. The wall distance is exact and renewed every
step (cells times wall faces, on a sector three times the faces), which is a visible cost on large meshes.

### The true seams of a sector at the new level (F-1252, ADR 1302; F-1253, ADR 1318)

The true seams of a sector (its periodic patches, not the wrap pairs) take the partner's k and omega of the last sweep. With few outer
iterations a uniform k and omega then become non-uniform by about 1e-4, on a frozen sector too. The model option
`set_option("periodic_partner", "new_level")` of `k_omega_sst` solves for the partner's value on every periodic pair, sliding or frozen,
with implicit Euler, BDF2 or steady sweeps. The default is `lagged`. The option acts on k and omega only: the momentum equation has
its own opt-in for rotated seams (`PimpleSettings::rotational_periodic_implicit`), and one diffusivity per pair is
`turbulence.periodic_seam.diffusivity`. The case key
`solver.periodic_partner = "implicit"` sets both opt-ins of the seams.

### One pressure corrector at a large eddy viscosity or a large step (F-1269, F-1272; ADR 1311, 1315)

With `solver.n_correctors = 1` and no relaxation (`alpha_u = alpha_p = 1`) an error of the pressure grows in every step longer than about
`dt* = c0 / lambda_d`, `c0 = 1` for implicit Euler and 1.5 for BDF2, `lambda_d` the sum over the faces of a cell of `nu_eff |S_f| / (d_f V)` and of
the outflow relative to the mesh over `V`. In a nearly inviscid flow the limit is a Courant number of about 1.5 with Euler; the rotor of ADR 1286
with `nu = 0.01` reaches it between 1.1 and 1.5. This
is the pressure lag of ADR 0073; it is the same on a fixed mesh. On the test annulus with `nu_eff = 0.5` the limit is 0.0017 with Euler and
0.0025 with BDF2, and at 0.0075 the error grows 20 to 80 times per step. The default of two correctors keeps a uniform flow uniform there.
A run with one corrector on any moving mesh (`[dynamic_mesh]`, `[mesh.sliding]`, `[mesh.overset]`) makes the check `solver.pressure_lag_check` at its
first step (`warn` by default) and again when the eddy viscosity, the flow or the mesh has made the lag larger (F-1273, ADR 1316). It warns once. A library
caller sets `pressure_lag_check`, `moving_mesh_lag` and `lag_follow` of `PimpleSettings`. Runs with two or more correctors have SV301 instead, before the run and during it (next section).

A fast flow past narrow cells does the same without any eddy viscosity: one corrector without relaxation grows once the Courant number of a cell, taken relative to
the moving mesh, is somewhat above 1 (F-1337, ADR 1446). A rotor that reverses meets this when it then turns against the flow. With 24 cells in 60 degrees and a step
of 0.01 s it grew at 4 rad/s and not at 2, with `solver.periodic_partner` `implicit` or `lagged`, on the sector, on the full annulus and on a ring at rest. The default of
two correctors, a smaller step or relaxation stops it; the sector with the settings of `sector_as_annulus` then stays equal to the annulus over many reversals.

### Two pressure correctors at the Courant numbers of a fan (F-1276, ADR 1455)

Two correctors, the default, have a limit too. On the rotor of ADR 1286 with `nu = 1e-5`, central convection and implicit Euler
a run stays bounded up to a Courant number of 7 with `piso` and grows at 7.5; with 3 outer iterations it is 9.2 and 9.6. On the
same mesh at rest both are bounded to 21. The number is the largest of the first step, in the frame at rest. What counts is the
flux relative to the mesh, which grows as the fluid falls behind the wall. Treat 5 as the limit for a rotor and look at the
warning.

What raises it: `solver.n_correctors = 3` (bounded to 21 with `piso`, to 14 with 3 outer iterations), 4 (to 21 with both), a smaller
`solver.dt`, or `solver.alpha_u` and `solver.alpha_p` of 0.8 with 3 outer iterations. A relaxation of 0.5 made it worse. The adaptive corrector count is not
available with `[mesh.sliding]`.

**SV301** warns before the run and, once, during it. The estimate before the run looks at the mesh at rest and misses a turning rotor just above its limit. From a
Courant number of 4 relative to the mesh the run therefore repeats the estimate inside its own steps 1, 3, 9, 27, 81, ... after that
number is reached, and when the number has grown by 1.2 (at most 5 times and once more per 500 steps). With several outer
iterations it warns early, from about two thirds of the limit. The estimate changes no result; `solver.pressure_lag_check = "off"` switches it off.

BDF2 with central convection at such a small viscosity is another matter: it grew at Courant numbers between 0.3 and 2.2, with eight
correctors as with two, on the mesh at rest too. That is the part of the convection taken from known velocities, extrapolated in time,
not the pressure (F-1380, ADR 1471), and **no warning sees it**. `solver.central_implicit = true` stops it; the limits and the other ways
out are under "BDF2 with central convection" in the [case schema](case-schema.md).

## k-omega SST on a deforming mesh (F-1048, ADR 1295; F-1259, ADR 1309; F-1291, ADR 1354)

`step_ale_with_walls` takes a lent turbulence closure as the sliding step does, with the same equations. Here the cell volumes change,
so the volume of the sources matters: over `V0` a uniform k and omega stay those of the mesh at rest. The wall distance is
exact and renewed every step.

- A case file with `turbulence.model = "k_omega_sst"` and `[dynamic_mesh]` runs with `deformation` `rigid` or `smoothing` and `piso` or
  `pimple`. The displacement expressions, a six-degree-of-freedom body or a `region_motion`, prescribed or solved, may move the patches.
- `Simulation::set_dynamic_mesh_of(&moving)` moves the mesh of an SST run (`pimple`) as the laminar case `moving` does. The two cases
  may differ only in `[dynamic_mesh]` and the turbulence settings; for `piso` in `moving` the SST case has `n_outer = 1`, the same step. The
  case file with both tables gives the same bits.
- `DeformingRotorJoin::set_turbulence_closure(true)` lets the turning rotor with deforming walls run with a lent closure. Without it the
  join refuses one, and it always refuses a face viscosity without a closure.

Refused by name: BDF2, layering, remeshing and the other turbulence models.

The load of a six-degree-of-freedom body and of a solved motion takes the face viscosity of the solver when one is set (F-1260, ADR 1351), as the
sliding rotor's load and the reports do. The strong coupling puts a lent turbulence state back to the start of the step in every
iteration. Before the first step no face viscosity is set, so an explicit first step holds the molecular load.

## BDF2 on the sliding mesh (F-1047, ADR 1286, ADR 1308)

A case with `[mesh.sliding]` and `solver.time_scheme = "bdf2"`, and in the library `Simulation::set_sliding_time_scheme` (or
`SlidingJoin::set_bdf2` with the solver's scheme), step the annulus and the sector pair with BDF2, also with k-omega SST and a
solved, sub-iterated rotation. The first step is an Euler step. `rcfd_fv::pimple::sliding_bdf2` holds the method:

- the mesh flux is the three-level one, closed on the interface against `(c0 V1 - c1 V0 + c2 V00)/dt`, so a uniform flow stays
  uniform with any step sizes and rotor speeds;
- the face fluxes of both old levels are projected onto the new interface faces;
- the walls of the rotor take the three-level mesh flux and pressure gradient;
- on a sector with `solver.periodic_partner = "implicit"` the seam faces take the partner of the velocity extrapolated in time, as an internal
  face does, so the sector is the full annulus to rounding with one outer iteration (ADR 1332; with the seams' non-orthogonal correction and
  without `ddt_correction`). With the lagged partner their central part is of first order in time on the first outer iteration;
- the sources of k and omega are taken over `(1 + r) V0 - r V00`, `r` the ratio of the step sizes, and each cell gets
  `-r (V0 - V00)(q1 - (1 + r) q0 + r q00)/dt`. That volume alone is exact only for a q that is linear in time; with the term, which is
  of second order, a uniform decaying k and omega stay uniform to rounding (F-1262, ADR 1304).

On a laminar rotor (annulus, three waves, steps of 2 and 1 degrees of the rotor) halving the step divides the time error by 3.9;
Euler's by 2.3. Not available with it: the planar slider, turning walls at rest, shaft walls, a radial inlet and an
`angle_expression`.

## A sliding rotor at rest (F-1251, ADR 1292; the case key F-1257, ADR 1327)

A sliding step gives every interface face an interpolated old flux and no old Rhie-Chow defect, also when the rotor has not
turned. A `[mesh.sliding]` run at 0 rad/s is therefore not the run on the frozen join (up to `5.6e-3` of the velocity in ADR
1273). `keep_interface_flux = true` in `[mesh.sliding]`, and in the library `Simulation::set_sliding_keep_interface_flux(true)` or
`SlidingJoin::set_keep_interface_flux(true)`, keeps both on a step in which the rotor does not turn. It is off by default, and a case written out by the engine names the key only when it is `true`. A turning step is the same with and without it: every
interface face then joins two cells that have moved against each other.

**With the opt-in a rotor that starts after a rest gets a pressure pulse** in its first turning step, because the defect that
the rest has built up is dropped there. On 144 x 8 against 120 x 8 cells it is `6.8e-3` of the largest pressure at `dt = 0.005` and
`1.4e-2` at `dt = 0.0025`; it grows as `1/dt` and halves in about one step. Without the opt-in there is no such switch. Use it for a rotor that stays at
rest, or to compare with a frozen join.

It works with k-omega SST, BDF2, a solved rotation (explicit or sub-iterated) and `DeformingRotorJoin`. Refused by name: the planar
slider, the step-consistent Rhie-Chow form, the fractional step and `coupled_ddt_correction`.

### The defect carried over a turning step (F-1258, ADR 1340; the case key F-1289, ADR 1356)

`carry_interface_defect = true` in `[mesh.sliding]`, and in the library `Simulation::set_sliding_carry_interface_defect(true)` or `SlidingJoin::set_carry_interface_defect(true)`, gives every new interface face the old
Rhie-Chow defect of the faces it overlaps, per area, in the stator's frame. The old flux and the mesh flux are those of a step without it. It is off by default,
a case written out by the engine names the key only when it is `true`, and it is independent of `keep_interface_flux`:

- both on: a step at rest is the frozen join, and a rotor that starts after a rest takes the defect with it instead of dropping it. This is the choice for a
  rotor that rests and turns;
- carry alone: the defect is carried on every step, also at rest, where the old flux is still remapped, so a rotor at rest is not the frozen join.

From a smooth start the pressure pulse of ADR 1292 halves with the step instead of doubling. From an abrupt start (2 rad/s at once) it stays bounded, at `4.1e-3` of the largest pressure for small steps,
but it is not gone, and from `dt` 0.005 to 0.000625 it still rises to that value. What it does to the
accuracy of a turning run was measured on one laminar flow between walls at rest, annulus and 60 degree sector, Euler and BDF2, at 4 to 32 steps per rotor cell, with
`solver.component_diagonal = "corrected"` (ADR 1382). The reference is a finer run without an interface whose own error is at most 0.6 % of the errors it judges. By the rule fixed
before the run, the key **makes no difference that this mesh can show**, for velocity and for pressure, because not every run gained 2 % and none lost 2 %. The ratios of the error with the key to that without it:

| | Velocity | Pressure |
| --- | --- | --- |
| Annulus | 1.001 | 0.97 to 0.99 |
| Sector | 1.000 to 1.001 | 0.82 to 1.00 |

So the velocity does not become more accurate. The error of the pressure on the sector falls by 13 to 18 % with BDF2 at 8 steps per rotor cell or more, and with Euler by 4 % at 8 steps, 13 % at 16 and 16 % at 32;
at 4 steps it changes by less than 1 %. Against the frozen join on the same mesh, which has its own error, the ratios are 0.85 to 1.00 for the velocity and 0.70 to 1.00 for the pressure. With the default
`"averaged"` between symmetry planes the effect on the accuracy is not known: on such a thin mesh the velocity itself was off by about 20 %
([the page on that key](component-diagonal-default.md)).

With BDF2 the defect of the oldest level is carried too. Refused by name: the planar slider, deforming rotor walls, the step-consistent Rhie-Chow form, the fractional step and
`coupled_ddt_correction`.

### A sector that equals the full annulus (F-1284, ADR 1350; the case key F-1293, ADR 1357)

`PimpleSettings::sliding_seam_ddt` (default `false`) gives the side seam pairs of a sliding sector, in every sliding step with `ddt_correction`, the old Rhie-Chow defect that
the internal face in the same place carries on the full annulus, with implicit Euler and BDF2. The wrap pairs of the interface keep none, as the direct interface faces. It is
refused with the fractional step.

Together with `rotational_periodic_implicit` and `coupled_non_orth` it makes a sliding sector the full annulus: on a 120-degree sector with BDF2 the velocity after 128 steps, a re-imaging among them, is that of the annulus to `3.4e-13` of the rotor speed, laminar and with
k-omega SST. Without `coupled_non_orth` and this setting the difference is `2.8e-4`, most of it from the wrap pairs without the non-orthogonal correction.

In a case file `sector_as_annulus = true` in `[mesh.sliding]` switches on both, for a sector pair with `solver.periodic_partner = "implicit"`. It is off by default. With k-omega SST set
`turbulence.periodic_seam.diffusivity = "pair"` as well: the default takes the diffusivity of one side on a seam face, which no internal face does. The key is refused with `keep_interface_flux` and `carry_interface_defect`: they give
an old defect to the interface faces but not to the wrap pairs, so the sector would not be the annulus. The agreement is with the annulus on the same mesh, not with an exact solution.

ADR 1357 checked it on a second mesh and Reynolds number with BDF2: the velocity is that of the annulus to `6.1e-13` of the rotor speed, k and omega to `3.0e-13`; without the key the difference is `1.7e-3` (laminar) and `1.2e-3` (SST).
A rotor that stops and starts again agrees to `2.6e-13`.

**Which settings make the two equal** (F-1322, ADR 1394). With the key, a periodic face takes the convection scheme as an internal face does, so it holds with

- `solver.convection` = `linear_upwind` (the default), `quick`, `upwind`, `central` and `blended`, at every pitch: `7.2e-13` of the rotor speed after 60 steps, against `3.3e-3` without the key;
- every scheme in `turbulence.convection` of k-omega SST: k and omega to `7.1e-13` of their largest value;
- the limited schemes (`tvd_*`, `high_resolution`, `compressive`, `bounded_central`) and `solver.linear_upwind_limiter` for the velocity **only when the pitch is a multiple of 90 degrees about a coordinate axis**: `6.9e-13`.

At another pitch the limited schemes cannot agree. They limit each Cartesian component of the velocity by itself, which is not the same after a turn, so the full annulus is not periodic by the pitch either: turned by 60 degrees it differs from itself by `4.4e-3` to `6.8e-3` of the rotor speed
(`1.7e-3` with the limiter). The sector is then `3.8e-3` to `6.8e-3` from the annulus (`1.0e-3`). Nor does it hold with `viscous_stress = "full"` (`1.0e-2`), the consistent correctors (`3.7e-5`) or, with SST, the seam's default diffusivity (`4.8e-5`) and
`solver.gradient_equations.turbulence` beside a gradient scheme for k and omega (`3.8e-5` of the largest k). The key is allowed there. The check of a case and the start of a run name the setting, its size and the value that avoids it in the warning `SV304`.

**The sector becomes the annulus, not more accurate in general.** Against an exact solution, the steady swirl between the walls, `linear_upwind` has a largest error of `1.80e-3` of the rotor speed on 48 and 40 x 8 cells and `4.29e-4` on twice as many each way, on the annulus and on the sector alike.
With the treatment before F-1322 it was `1.92e-3` and `4.45e-4`: 7 % and 4 % more. Second order in all of them.

**Do not use `linear_upwind` for k and omega** (`turbulence.convection`) without watching omega. It has no limiter, and omega can run away on the full annulus too, so this has nothing to do with the sector. In one run of ADR 1394 omega fell to its floor within 4 steps, jumped from 171 to 2.6e10 at step 23
and reached 1e80 by step 32. Such a run now says so (F-1340, ADR 1415), and the check of a case warns of the scheme (`SV309`). The cause: the extrapolated face value of omega falls below zero beside the steep fall off the wall, the cell drops to the floor of 1e-10,
and the cross-diffusion source, which is divided by omega, becomes 1e10 there. Until step 23 the sector and the annulus agreed; after it they did not. Use `upwind`, the default there, or `tvd_van_leer`, which stayed bounded for all 60 steps of the same run.

**`upwind` is no guarantee** (F-1486, ADR 1614). On a coarse sliding ring and a 60 degree sector, with 4 cells across each side, `time_scheme = "bdf2"` and `wall_omega = "automatic"`, omega ran away with `upwind` too, to 7e7 and more within 5 to 11 steps, with `pimple`
on both and with `piso` on the sector. It starts in a cell at the outer wall: k falls to its lower limit there, and the production of omega, which divides the production of the law of the wall by the eddy viscosity of that cell, then multiplies omega by up to 6 in every sweep.
On that mesh implicit Euler, a quarter of the time step, or `wall_omega = "low_re"` kept omega in its range. `low_re` needs `y+` near 1. **A finer mesh did not help**: with 2 and 4 times the cells it ran away at the same time step, and at a time step made smaller in step with the cells.
The run says so at the first step outside; look for `turbulence_runaway`.
Two opt-in keys take out the two causes found: `turbulence.wall_omega_production = "bounded"` (ADR 1616) and `turbulence.time_fallback = "euler"` (ADR 1619). With both, omega stayed in range on these cases and on every finer mesh tried.

## A sliding rotor whose walls deform (F-1043, ADR 1290, ADR 1291; F-1044, ADR 1294)

`motion_mesh::DeformingRotorJoin` is the sliding annulus join with a prescribed displacement `d(X, t)` of rotor wall points,
given in the rotor frame: a rotor point is at `O + R(theta) (X - O + d)`. The other points of the rotor block follow by the
smoothing of F-063, always from the reference mesh, with the interface held, and the faces sweep the volume between the
composed positions. While the displacement is zero the step is `step_sliding`, bit for bit; a step in which the rotor does not
turn is the deforming-mesh step `step_ale_with_walls`. A wall turns with the rotor and its displacement, or is at rest (no
tangential velocity). A step that would invert a cell is refused, names the cell and leaves the solver as it was.

A uniform flow stays uniform to `1e-14` while a wavy wall moves and the rotor turns. A breathing cylinder gives
`u_r = a a'/r` within `8.6e-3` of the largest wall speed, with and without rotation; the two runs differ by `1.7e-3`.

**A rotor that stops or starts (ADR 1291).** With displaced walls a step without turning is the deforming-mesh step and a turning
one is a sliding step, so the flow crosses from one to the other. A uniform flow stays uniform to `1e-14` and the interface keeps the
mass across both switches. The two steps are not equal, though: the sliding step gives the interface faces no old Rhie-Chow defect,
because they are new faces. One step of each from the same state, on 144 x 8 against 120 x 8 cells with `dt = 0.005`, differs by
`1.9e-4` of the largest velocity and by `4e-3` to `8e-3` of the largest pressure. This is a property of `step_sliding`: against
`step` on a fixed joined mesh it differs by as much. The difference falls with the mesh (orders 2.2 in velocity and 2.5 in pressure at a
fixed time step, 1.7 and 1.5 with the step refined too), **but on a given mesh its pressure part grows as `1/dt`**: the first
turning step after a rest carries a pressure pulse, `8e-3` at `dt = 0.0025`. Do not read a load from that one step. It then falls
by about 1.6 a step. A rotor without displacement takes the sliding step throughout and has no switch.

**The numbering of the mesh (ADR 1297).** By default a run with an axial displacement that varies round the wall depends on how the mesh
is numbered: by `1e-5` of the largest velocity on 48 x 4 x 2 cells, for example between a generator mesh and its import from a file.
There are two reasons. The quad swept by an edge is cut along the diagonal that the numbers of its two points give, and on a `symmetry` plane the non-orthogonal
diffusion of the normal velocity is taken only where the rounded face normal is exactly along an axis. `DeformingRotorJoin::independent_of_numbering`
takes the mean of both diagonals (`rcfd_mesh::motion::EdgeCut::Mean`) and the plane by a tolerance (`PimpleSettings::rounded_symmetry`) in the steps with a
displacement. A case with `[dynamic_mesh.wall_displacement]` always does.
The smoothing of the rotor block is not part of that: where the rotor's cells are tilted against its end planes in the reference position, it still depends on
the numbering. `DeformingRotorJoin::with_independent_smoothing`, or the case key below, takes it in too (F-1309, ADR 1409).

Every other run may depend on the numbering in the same two ways, and a smoothed mesh in a third: the smoothing equation treats its sliding patches
as the flow treats a symmetry plane. `Simulation::set_independent_of_numbering(true)` (ADR 1353) asks for all of it in a steady, transient or compressible run, with a sliding,
layered or smoothed mesh too; it is off by default, and `solver.independent_of_numbering = true` makes the call for a case (F-1309, ADR 1409). In the library the switches are `SimpleSettings::rounded_symmetry`,
`PimpleSettings::set_independent_of_numbering`, `MovingMesh::set_independent_of_numbering`, `PeriodicSlidingMesh::set_edge_cut` and `CompressibleSolver::edge_cut`.
The coupled, variable-density and VOF solvers and overset meshes refuse the call.
So do rotor walls that are already displaced and a `[mesh.adapt]` run before it has adapted; there the case key does it.
Without it the strong coupling of a body may not converge where a smoothed mesh is tilted against a symmetry plane: on the hinged body of ADR 1353 it stops at 20
iterations by default and converges with the call.

Converge the non-orthogonal correction if the mass through the interface matters: with two correctors it is off by `5e-8` of the wall
flux, with six by `1e-13`.

Refused by name: a sector or planar pair (the smoothing does not take rotationally periodic patches), BDF2, a turbulence model
(its wall distance would be stale; k-omega SST by the opt-in of F-1048, above, in the library), the fractional step, a solved
rotation, turning walls at rest, shaft walls and a radial inlet.

**In a case (F-1044, ADR 1294)**, on the generator's full annulus or on a mesh file with one declared pair of `mesh.interfaces`:

```toml
[mesh]
generator = "annulus_3d_cylindrical_interface"
nx = 48
ny = 4
nz = 2
nx_right = 40
ny_right = 4
nz_right = 3
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.4

[mesh.sliding]
angular_velocity = 1.0

[physics]
nu = 0.1

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
algorithm = "piso"
non_orthogonal_correctors = 6
component_diagonal = "corrected"
dt = 0.02
end_time = 0.5

[dynamic_mesh]
enabled = true
deformation = "smoothing"
moving_patches = ["inner"]

[dynamic_mesh.wall_displacement]
x = "0.1 * sin(4 [1/s] * t) * x"
y = "0.1 * sin(4 [1/s] * t) * y"
```

`x`, `y`, `z` of the table are the components of `d(X, t)` in m; the variables `x`, `y`, `z` in them are the position `X` of the wall
point on the undeformed mesh with the rotor at angle 0, and the axes are those of the mesh at angle 0. The run starts on the mesh
displaced by `d(X, 0)`, which `inspect_mesh` shows too. `mesh.sliding.rotor_walls`, `dynamic_mesh.fixed_patches` and
`[dynamic_mesh.smoothing]` keep their meaning. Every combination above is refused at its key, and so are a prescribed motion of
`[motions]` (use `angular_velocity`) and a moving patch that is no wall of the rotor or also has stator faces. Points on
the interface must have a displacement of exactly zero. A step that would move one or invert a cell stops the run with the
fields of the step before. Use `non_orthogonal_correctors = 6`, or two with
`[mesh.sliding.pressure] conservative_non_orth_flux = true`. Force reports on a deforming wall do not contain the wall's own
acceleration.

With thin layers between `symmetry` planes keep the default `solver.component_diagonal = "corrected"`: on one layer of thickness 0.1 `averaged`
is off by 4 percent of the wall speed for the breathing cylinder, the corrected form by 0.9 percent. A generator mesh and the same mesh imported from
a file agree to `1e-12`, whatever the displacement (ADR 1297).

## Overset meshes (F-134, ADR 0219; case tree F-312, ADR 1163)

- **Composite mesh.** `rcfd_mesh::overset::compose` joins a background mesh and a component mesh into one mesh with no
  face between them (the component patches get a prefix). Every step the component is moved rigidly to a pose and
  `Overset::connectivity` sorts the cells into calculated, fringe and hole cells: the component cells on its outer patches
  are fringe, the background cells where the user's hole function is true (in the component's frame) are holes, and the
  background cells next to a hole are fringe.
- **Interpolation.** A fringe cell takes its values from the cell of the other part that contains its centre and that
  cell's calculated neighbours, with weights that reproduce linear fields exactly. The fringe rows of the momentum and
  pressure systems are these interpolations, so the coupling is implicit (one system for both meshes).
- **Donor search on warped and non-convex cells (F-352, ADR 0253; F-356, ADR 0260).** A convex cell with planar faces is
  tested by the planes of its faces. A cell with a warped face, or a flat cell with a point outside one of its own face
  planes beyond the locator's tolerance (a non-convex cell), is tested as the polyhedron of the triangles of its faces:
  the distance from the triangles, signed by the winding number. A face's triangles are the fan about its centre, or, when
  that fan folds out of the face (an L-shaped face whose centre lies in its notch), the triangles of ear clipping; either
  way the two cells of a face use the same triangles, so the cells tile the mesh. On meshes of convex cells with planar
  faces no cell takes the new path and the donors are unchanged, bit for bit. Checked on 100000 random points in each of a
  mesh of dart prisms and a mesh of L-shaped prisms: every point in exactly one cell.
- **Mass.** With `MassMode::Conservative` one offset of the background fringe pressures makes the net flux into the hole
  region zero (or, in a closed domain, keeps the reference cell exact). Then every calculated cell keeps its continuity
  and the domain keeps its mass. `MassMode::Interpolated` leaves the overlap non-conservative.
- **Checks.** A cylinder at Re 40 moving 7.5 diameters through a Cartesian background: the net outflow of the domain is
  `7.5e-15` of `U D L` and the continuity `8e-17` in every step, and the drag is within 0.62 percent of a body-fitted run of
  the same motion between `t = 2` and `t = 8` (limit 5 percent). Without the offset the domain loses `2.7e-3` of `U D L`. A
  uniform flow through a moving, turning component stays uniform to `1.4e-14`. In the Taylor-Green vortex the overset error
  stays within 1.82 times that of the background alone; its largest value, in an interpolated cell of the component,
  converges at order 1.62 between the two meshes tried (registered limit 1.7, missed), and the background at order 1.98.
- **Outer iterations (F-335, ADR 0238).** `OversetSolver::set_outer_iterations(n_outer, alpha_u, alpha_p)` repeats the
  PISO pass within a step on the kinds, donors and weights of the new pose, each pass with the convecting flux and the
  pressure of the pass before it (the under-relaxation factors act on every pass but the last), as `PimpleSolver::step`
  does; a solver that does not call it runs as before, bit for bit. On a moving component one pass leaves a first-order
  time error from the lagged convecting flux; in the Taylor-Green set-up on the finer mesh at `dt = 0.0025` three passes
  bring it from `4.49e-4` to `1.69e-4` and the overset error from 3.31 to 1.86 times that of the background alone. More
  passes do not lower it further (`1.69e-4` with five): the rest is the truncation of the implicit Euler scheme along the
  paths of the moving cells.
- **Prescribed flux on the fringe faces (F-445, ADR 0347).** `OversetSolver::set_fringe_flux(
  FringeFlux::PrescribedOwnGradient)` replaces the flux of every face between a calculated and a fringe cell by the face
  interpolation of the velocity each pressure corrector starts from, plus one correction per region of calculated cells
  that makes its net flux zero (it takes the place of the offset of the background fringe pressures); the pressure
  gradient of a calculated cell next to a fringe cell is then taken from its own part, and the pressures of the two parts
  are tied only by their levels. A solver that does not call it runs as before, bit for bit. The coupling of the normal
  velocity is then an identity (the flux follows the face value of the two cell velocities to `4e-4`), continuity and
  the mass of the domain hold to `5e-13`, a uniform flow through a moving, turning component stays uniform to `4e-15`,
  and the response to the truncation of the background fringe converges at orders 1.96 and 1.79 (2.70 and 2.12 within
  the parity families of the second set-up) where the default coupling has 0.98 and 1.02. The price on the meshes tried:
  the interpolation error reaches the calculated cells in full, so with the default linear stencils the error against the
  exact Taylor-Green solution is 1.6 to 1.8 times that of the default coupling; with the quadratic donor interpolation
  1.04 to 1.14 times. The variant that keeps the interpolated fringe pressure in that gradient
  (`FringeFlux::Prescribed`) is unstable and is kept for its record tests only.
- **Start value of the fringe cells (F-1214, ADR 1500).** A fringe cell starts a step from its new donors' old values. The
  explicit part of the central convection takes the difference to its neighbour, which still holds a value of its own old
  place, so a moving component makes an error of about the velocity gradient times the motion of one step.
  `OversetSolver::set_own_frame_fringe_start(true)` (off by default) starts each fringe cell from its own old time and
  place: a linear flow with a translating component then keeps its error at 8e-15 instead of 3.1e-4. On the Taylor-Green
  vortex across a turning component it changes the error by at most 0.5 percent for the worse and does not change the order
  (F-1399, ADR 1508), so it is no gain there. It works with the other options of this list, BDF2 too. A step with it and
  `FringeFlux::Prescribed` is refused. `OversetSolver::own_frame_undetermined_donors()` counts donors whose neighbours do not
  determine a velocity gradient; they were 0 in every run.
- **Second-order ring gradient under the prescribed fringe flux (F-479, ADR 0409).** Under
  `FringeFlux::PrescribedOwnGradient`, `OversetSolver::set_second_order_ring_gradient(true)` takes the pressure gradient
  of the calculated cells next to a fringe cell from a weighted least-squares fit of a quadratic polynomial to the
  calculated cells of the same region within two face steps (exact for a quadratic pressure, no fringe value; a
  rank-deficient fit refuses the step) instead of the one-sided extrapolation of ADR 0347, which is first order there.
  On the moving Taylor-Green set-up with the quadratic donor interpolation the largest error of the calculated
  background cells within two cells of the background fringe falls from 1.93 and 1.52 times that of the default
  coupling to 0.89 and 1.02 times (levels 1 and 2). A solver that does not call it runs as before, bit for bit.
  On RE and RL of ADR 0347 (component at rest) with the quadratic donor interpolation (F-503, ADR 0418) the root mean
  square velocity error of the calculated cells at `t = 0.5` is 1.0025, 1.0007, 1.0004 (RE) and 1.0013, 0.9994,
  0.9994 (RL) times that of the default coupling at levels 1 to 3, where G without it was 1.145, 1.056, 1.035 on RE;
  the orders of `R_b` on RE stay 1.96 and 1.79.
- **Pose-continuous donor stencil (F-468, ADR 0396).** `Overset::set_donor_interpolation(DonorInterpolation::Continuous)`
  gives every fringe cell the calculated cells of the other part whose support (1.5 times the cell's largest extent)
  contains its centre, with the weights of the moving least-squares plane under the weight `(1 - (rho / 1.5)^2)^2 /
  (rho^2 + 0.25)`, which vanishes with its slope at the edge of the support. The donor cell does not choose the stencil,
  so the fringe value no longer jumps when its centre crosses a face of the other part (the linear stencil jumps by
  `1e-3` there for a quadratic field; this one by `2e-13`); it is exact for linear fields and continuous in the pose
  wherever no candidate cell changes kind. A connectivity that does not ask for it is built as before, bit for bit. On
  the moving Taylor-Green set-up with BDF2 (TG_2 of ADR 0359) the step-size-dependent remainder at the component cells
  falls from `2.06e-5` (ratio 2.45) to `1.11e-6` (ratio 5.07) and the error against the exact field from `3.186e-4` to
  `3.145e-4`; the remainder next to the hole, made by the background cells changing kind, stays (`1.14e-5`, ratio 2.14).
- **Skewness and non-orthogonal corrections (F-368, ADR 0367).** `OversetSolver::set_geometry_corrections(true)` makes
  the face flux of a cell field (the Rhie-Chow flux of `HbyA`, the refreshed and the initial flux, the interpolation of
  the `ddt_correction` defect) the exact flux of a linear field through the mesh's triangulated faces (a skewness term
  `G_f s_f . S_f` plus a warp term `G_f : W_f` for non-planar faces, with least-squares cell gradients, donor-interpolated
  in the fringe cells), adds the same correction to the convected face value, the explicit non-orthogonal correction to
  the momentum diffusion, and the explicit non-orthogonal flux of the pressure to `phiHbyA` (shared by the pressure
  equation and the corrected flux, so continuity stays exact). A solver that does not call it runs as before, bit for
  bit; it is refused with BDF2, a prescribed fringe flux and `rhie_chow_step_consistent`. On the warped B3d with the
  component moving, the linear shear of ADR 0264 has an error `9.97e-4` (default stencils) and `1.005e-3` (quadratic),
  1.14 and 1.15 times that on the planar B3 (without the corrections `1.36e-2`, 15.6 times); the corrected operators
  keep the exact field to round-off in continuity and diffusion and to `1.8e-3` per unit volume in convection (second
  order, from `0.14`). The rest of the error on B3d is the coupling's (the warped meshes alone carry `3.1e-4`).
  With a varying pressure (F-472, ADR 0382: a Taylor-Green vortex with an axial velocity) the corrections are not enough
  on B3d: the cell pressure gradient of the momentum predictor and of the velocity correction stays the Green-Gauss
  gradient, which is inconsistent on skewed and warped cells (`0.19 abs(grad p)` for a linear pressure on B3d), and the
  error is 3.3 (default stencils) and 6.8 (quadratic) times that on B3. The diagnostic opt-in
  `OversetSolver::set_least_squares_pressure_gradient(true)` (only together with the corrections) takes that gradient
  from the least-squares gradients of the corrections instead: it removes 63 % and 66 % of the error on B3d, leaving 1.22
  and 2.33 times that on B3. What it leaves (F-487, ADR 0387) is in the wall cells of the warped background: with every
  patch at a fixed velocity the pressure condition is a zero normal gradient, and the least-squares row of such a face
  with the value `p_c` is exact only when the cell centre lies on the face normal through the face centre, which it does
  not on B3d. `OversetSolver::set_consistent_geometry_corrections(true)` switches the corrections on with a cell pressure
  gradient whose prescribed-gradient boundary faces contribute their normal row only
  (`GeometryCorrections::consistent_pressure_gradients`): exact for linear fields under the step's pressure conditions on
  any mesh, equal to L in every cell without such a face. The vortex on B3d is then 1.21 (default stencils) and 1.41
  (quadratic) times its error on B3; the shear and the uniform flow of ADR 0367 keep their limits.
  `set_geometry_corrections` and L are unchanged.
- **BDF2 (F-338, ADR 0241).** `OversetSolver::set_time_scheme(TimeScheme::Bdf2)` switches the three-level scheme on; a
  solver that does not call it runs as before, bit for bit. The time term is the backward difference of `V u` of the
  moving cell, and the mesh flux is `(c0 W^{n+1} - c2 W^n) / dt` of the swept volumes of the last two steps, so that a
  uniform flow stays uniform on a deforming mesh (to `3e-15`). The first step is an implicit Euler step; a cell that was a
  hole two steps back takes the implicit Euler row once (its old-old value is not a fluid value). On a mesh at rest with
  every cell calculated the step is `PimpleSolver::step` with BDF2, bit for bit, and on a moving mesh it is the
  library's BDF2 moving-mesh step (F-345, ADR 0379), bit for bit on BF. In the Taylor-Green set-up on the finer mesh at `dt = 0.0025` with three passes the time error falls from
  `1.69e-4` to `2.1e-5`. What is left does not fall with the square of the step (ratio 2.46 between 200 and 400 steps,
  second order gives 5); the library's BDF2 step shows the same on a single mesh at rest (ratio 2.30), independent of
  the start, the correctors and the passes (named by ADR 0245 and ADR 0359). Since F-345 `prepare` gives the moving
  walls the three-level follow conditions when BDF2 is on. On the cylinder TR the time error with BDF2 does not fall
  with the step in the background cells next to the hole (`2.30e-3` and `2.11e-3` at `dt = 0.02`, `0.01`; ratio 1.09),
  while the component cells fall at 4.22 and the body-fitted BF at 5.04: the kind changes of the coupling (ADR 0359). The bounded BDF2 and Crank-Nicolson are refused.
- **Not available:** a second component, a moving background, hole cutting from the wall geometry, more than linear
  interpolation, non-orthogonal correctors, linear-upwind convection, turbulence and energy. The case tree
  runs the component of `[mesh.overset]` only, without the opt-ins above (ADR 1163).

## BDF2 on a moving mesh (F-345, ADR 0379; library only)

- `PimpleSolver::set_moving_mesh_time_scheme(TimeScheme::Bdf2)` opts in; without it `step_ale_with_walls` refuses BDF2 as
  before. The three-level step takes the mesh flux `(c0 W^{n+1} - c2 W^n) / dt` of the swept volumes of the last two
  steps (the discrete geometric conservation law of BDF2), the old and the old-old volumes in the transient term and the
  three-level Rhie-Chow defect. A moving step without the history of the moving step just before it (the first, the first
  after a step at rest, a `restore`) is the implicit Euler moving step. A uniform flow stays uniform to `7e-15` on the four
  motions of ADR 0033 G2, with uniform and alternating steps.
- `ale::set_follow_conditions_bdf2` with a `FollowHistory` gives a following wall the mid-step velocities of the last two
  steps extrapolated to the end of the step, the normal part carrying the three-level mesh flux (no relative flux through
  the wall), and `dp/dn` from the BDF2 derivative of the wall velocity. On the body-fitted cylinder BF (ADR 0219, to
  `t = 1`, three outer iterations, `rhie_chow_step_consistent`) the time error falls by 5.04 when the step is halved;
  with BDF2 but the two-level walls by 3.04, with implicit Euler by 2.97.

## Steps of uneven length

With implicit Euler the fluid beside a moving wall takes the wall's mean speed over the step, because the volume must fit the
way of the wall. Two such speeds are `(h1 + h2)/2` apart in time, but the scheme divides their difference by `h2`. So the
pressure that belongs to the acceleration of a wall is `(h1 + h2)/(2 h2)` times too large in a step `h2` after a step `h1`:
1.5 times in a last step cut to half, 0.92 times while the steps grow by 1.2 each. Smaller steps do not help. The velocities
are right, and walls of steady speed and steps of one length have no error (F-1655,
[ADR 1736](adr/1736-f1655-registration-the-pressure-on-a-moving-wall-in-a-step-of-another-length.md)).

`dynamic_mesh.uneven_steps = "corrected"` takes the error out of the pressure, the forces and so the motion of a body that
the flow drives. It solves one more equation like that of the pressure in each such step. The default `"plain"` keeps every
earlier result; a run then says once, in a warning of the kind `uneven_steps`, how large the false part is. The key acts with
`piso` and `pimple`, with `fluid.density = "ideal_gas"` or `"real_gas"`, and with `[mesh.overset]`. The explicit compressible
solver has no such error. On `[mesh.sliding]` the key is refused: its steps are equal but for a last one cut at `end_time`.
In the library, `set_uneven_steps` of the three solvers chooses it; BDF2 does not read it.

## Case tree

The section is `dynamic_mesh`; keys, defaults and unset values are in `docs/case-schema.md`. Static errors are located at the
key; incompatible sections are reported at `dynamic_mesh.enabled`. How the time-series field store keeps a moving mesh is in
[run control](run-control.md#field-store-adr-0124) (F-1580, ADR 1666).

The force, moment and force-coefficient reports take, on the following and resting walls, the face pressure of
`sixdof::patch_force_moment_wall_gradient` with the fixed-flux gradient of the last step, which the driver keeps; the run
itself does not change (F-440, ADR 0342; the default since ADR 0346). The stored face pressure, which on a moving wall is
the wall-cell value (low by `1/(2N)` on a column of `N` cells accelerated by its wall, ADR 0269), is
`[dynamic_mesh.force_reports] wall_pressure = "boundary_value"`, the default before ADR 0346; layered and compressible
runs keep it. The body force of a six-DOF body takes the same corrected wall pressure by default
(`[dynamic_mesh.six_dof.coupling] wall_pressure`, ADR 0269, 0346); `"extrapolated"` is the old one.

## Variable density on a stretching mesh (F-1504, ADR 1663)

The pressure-based solver of `fluid.density = "ideal_gas"` or `"real_gas"` takes `[dynamic_mesh]` with
`deformation = "smoothing"` and a prescribed motion, on a mesh from any source. Name every patch that moves in
`moving_patches`; walls that keep their place go into `fixed_patches`. All other patches slide in their plane, which suits
a `velocity = "symmetry"` side beside a moving end.

- The flow is laminar and the time scheme is `euler`. Gravity, a body or motion driven by the flow, rigid, layered and
  remeshed meshes, `[dynamic_mesh.force_reports]`, turbulence, species, particles, statistics, sources and restart are refused.
- In a closed volume the pressure level follows from the mass, which a moving wall does not change. The gas gets the work of the
  wall: `VarDensitySolver::wall_work` holds the work it gives to the walls in a step.
- If the mesh pushes through a wall that the case does not name as moving, the run stops and names the patch.
- On meshes with very flat tetrahedra set `solver.linear_upwind_limiter = "barth_jespersen"`, or `solver.convection = "tvd_minmod"`,
  or `"upwind"` (first order). The default `linear_upwind` without a limiter can end the run there as diverged, also with a mesh
  at rest. The warning SV323 names such a mesh at the start
  ([ADR 1730](adr/1730-f1649-registration-a-limiter-for-linear-upwind-in-the-variable-density-solver.md)). It looks at the start mesh only; one that becomes
  flat on the way is named by the message of the divergence.
- In the library: `VarDensitySolver::advance_moving` with a step of `rcfd_fv::ale::move_mesh`.

## Layering and compressible ALE (F-230, ADR 0090; case tree F-259, ADR 0191)

- **Compressible ALE.** `CompressibleSolver::step_ale(new_geom, dt)` advances the explicit density-based solver while the points
  move (same topology). The fluxes are computed in the frame of the moving face, and a moving slip wall mirrors relative to the
  wall. A uniform state stays uniform to round-off. In the case tree: `solver.algorithm = "compressible"`,
  `compressible.mode = "transient"` and a prescribed `dynamic_mesh` motion with `deformation = "rigid"` or `"smoothing"`.
- **Characteristic conditions on moving faces and the mesh-speed step (F-258, ADR 0207; in the case tree since ADR 0257).** On a moving
  face, `step_ale` evaluates the total inlet, the pressure outlet, the non-reflecting outlet and the far field in the
  frame of the face (`compressible::characteristic_face_state`): the switches read the normal velocity relative to the
  face, the far field's free stream and the total inlet's total conditions are lab-frame data, and the flux is
  `F(q).n - w_n U(q)`. A uniform flow stays uniform to 1.9e-14 with all four on faces that move, and a piston-generated
  simple wave leaves through an outlet moving at Mach 0.2 with a reflection of 4.6e-4 (far field) and 3.8e-4
  (non-reflecting, `sigma = 0`) of its pressure jump, where a fixed-pressure outlet reflects all of it.
  `max_dt_moving(wn)` is the explicit step with the signal speed `|u.n - w_n| + c` relative to each face, and
  `max_dt_ale()` takes the face speeds of the last ALE step (`mesh_speeds()`). `max_dt()` stays the absolute step. In
  the case tree a characteristic `compressible_bc` may be on a patch that moves, and
  `[dynamic_mesh.compressible] time_step = "mesh_speed"` selects `max_dt_ale()`; without that table the tree steps with
  `max_dt()` as before.
- **Layering.** `rcfd_mesh::layering::LayerStack` is a planar layer stack along x whose last plane is a piston. Only the layer
  next to the piston deforms. Below `a_min h0` it merges with its neighbour; above `a_max h0` it splits into `h0` plus the rest
  (`1 + a_min <= a_max` is required). Every change returns a cell source map, `remap` carries cell totals over exactly, and
  `replace_mesh` installs the new mesh and state. In the case tree: `dynamic_mesh.deformation = "layering"` on a
  `mesh.generator = "box_3d"` mesh, the piston `xmax` moved by `displacement_expression_x`, `h0 = lx / nx`, `a_min = 0.4`,
  `a_max = 1.6`. The example below is ADR 0090's piston P as a case, with the compressible keys at their defaults (HLLC, van
  Leer, SSP-RK3, CFL 0.4): 9191 steps, 24 removals and 24 additions, and `p_bar V^gamma` back within 3.4e-5 of its start
  after the stroke.
- **Prism layers and layering on the PISO/PIMPLE path (F-257, ADR 0213; in the case tree since ADR 0257).**
  `rcfd_mesh::layering::ExtrudedStack` stacks prisms over the cells of a planar cross-section `Section` (for example
  `Section::rect_triangles`, rectangles cut into triangles) with the piston, the thresholds and the cell source map of
  `LayerStack`. ADR 0090's piston on triangular prisms meets ADR 0090's limits (`p_bar V^gamma` within 1.5e-5 and 3.4e-5,
  conservation over an event 6.7e-16, mass drift 7.0e-13). For the incompressible solver, `face_sources` and
  `remap_face_flux` carry the face flux through an event: a merged side face takes the sum of the two old faces, a split
  one the share of its layer height, and the faces of a new plane close the balance of the cell below them, so the
  discrete continuity holds across the event. `PimpleSolver::replace_mesh` then installs the new mesh with the remapped
  velocity, pressure and flux. On ADR 0033's piston channel (mirrored: the piston is `xmax`) with 7 removals, every step
  keeps the continuity within 3.1e-15 and the outlet flux within 1.3e-14 of the piston's swept flux, and each event
  conserves the volume to 2.2e-16. The piston can only be the last plane, and `replace_mesh` refuses BDF2, a face
  viscosity, body forces, sources and jumps. In the case tree: `[mesh.box_3d] section = "triangles"` (prisms) or
  `"rectangles"` (the hexahedra of the extruded stack) on a `box_3d` mesh, with `deformation = "layering"` for the
  compressible solver or for `piso` / `pimple`.
- **The tree equals the library.** Run through the case tree, the piston and the moving-mesh checks of ADR 0191 give the same
  bits as the same set-ups driven by library calls, and `rcfd run` gives the same reports. ADR 0257 checks the same for
  the prism piston, the piston channel of ADR 0213 on the PISO path (removals and additions), a uniform flow with the four
  characteristic conditions on moving faces and the mesh-speed step.
- **Stiffness.** The smoothing method `SmoothingMethod::InverseVolume(k)` uses the diffusivity `1/V^k`, so small cells deform less.
  In the case tree it is `dynamic_mesh.smoothing.method = "inverse_volume"` with `k = smoothing.exponent` (F-290, ADR 0203),
  on the incompressible and the compressible moving paths; `V` is the volume of the initial mesh, from which the displacement
  is solved. On ADR 0033's piston with cells 8 times smaller at the ends it keeps the smallest cell at 0.945 of its initial
  volume where the Laplacian keeps 0.75, and lowers the largest aspect ratio from 9.3 to 7.4.
- **Not available:** non-planar layers, more than one moving layered boundary, a piston at the first plane, and, in the
  case tree, a cross-section other than the two rectangular ones and layer thresholds other than 0.4 and 1.6.

```toml
# ADR 0090's piston P: a closed box compressed to 0.4 of its length and re-expanded (peak piston Mach 0.05)
[mesh]
generator = "box_3d"
nx = 40
ny = 2
nz = 2
lx = 1.0
ly = 0.1
lz = 0.1

[solver]
algorithm = "compressible"
end_time = 32.0

[compressible]
gamma = 1.4

[compressible.initial.left]
density = 1.0
pressure = 1.0

[dynamic_mesh]
enabled = true
deformation = "layering"
moving_patches = ["xmax"]
displacement_expression_x = "-0.3 [m] * (1 - cos(pi * t / 16 [s]))"
```

## Local remeshing of tetrahedral meshes (F-247, ADR 0215; case tree F-305, ADR 1165)

- **What it is.** `rcfd_mesh::remesh::TetRemesher` holds a tetrahedral mesh bounded by axis-aligned planes (for example
  the six sides of a box from `box_planes`). `move_plane_with_band(k, value, w)` moves one plane (a piston) with its
  points and drags the points within `w` behind it in proportion, so no point is overtaken and the motion alone inverts no
  cell. After each step `needs_event()` checks the cells: a mean ratio below `q_trigger`, or an edge shorter than `l_min`
  or longer than `l_max`. `remesh()` then repairs the mesh locally with edge splits, edge collapses, edge removals (3-2
  flips, larger rings and the 2-2 flip of an edge on a wall), 2-3 flips and point relocations, each checked to tile the
  same region with its boundary on the planes. `RemeshSettings::for_size(h0)` gives the registered thresholds
  (`l_min = 0.5 h0`, `l_max = 2 h0`, `q_trigger = 0.3`).
- **Conservation.** Every operator gives the totals of the cells it removes to the cells it makes in proportion to their
  intersection volumes, so an event returns, for every new cell, the fractions of the old cells it receives
  (`RemeshChange::sources`). `remesh::remap` carries the cell densities through it, and
  `CompressibleSolver::replace_mesh` installs the new mesh. Mass, momentum, energy and volume are kept to round-off; the
  remap is first order (cell averages).
- **Measured** (ADR 0215, `crates/rcfd-fv/tests/remesh_f247.rs`). ADR 0090's piston on a Delaunay tetrahedral mesh of
  1711 cells (`tetmesh::tetrahedralize`, `h0 = 0.035`), compressed to 0.4 of its length and back with remeshing instead
  of layering: `p_bar V^gamma` within 3.7e-6 at full compression and 9.4e-6 after the stroke (limit 2e-2), 1806 events,
  volume, mass, momentum and energy through every event within 1.6e-15, smallest mean ratio over the run 0.241 (threshold
  0.2), and no point below `x = 0.35` touched. Without remeshing the mean ratio falls below 0.2 when the piston is 0.14
  into its 0.6 stroke. The run takes 55497 steps (193 s); events are frequent, and many find nothing to change.
- **Limits.** Walls must be axis-aligned planes; one uniform target size; no face-flux map, so not for the PISO/PIMPLE
  path (ADR 0215 Q3). The case tree moves one piston, `xmax`, of a `box_3d` box (ADR 1165).
- **A poor cell held by a long edge (F-1233, ADR 1243).** An improvement collapse is refused when it would leave an edge
  longer than `l_max`. By default every edge of the cells it leaves counts (ADR 0215 amendment 2), also one that was
  there before; on a faster piston (ADR 1165, `T = 4`) a cell beside a 0.1 long edge of the piston's rim was held that
  way down to a mean ratio of 0.140. With `RemeshSettings::collapse_made_edges`, or in a case
  `[dynamic_mesh.remeshing] improvement_collapse = "made_edges"`, only the edges the collapse makes count. The default is
  unchanged.
- **A long edge of the piston's rim (F-1237, ADR 1449).** An edge on an edge of the box is split at its midpoint only, so a
  point close to the midpoint protects it, and the long edge then holds poor cells for hundreds of steps. With
  `RemeshSettings::absorbing_split`, or `[dynamic_mesh.remeshing] long_edge_split = "absorbing"`, the point is drawn into
  the new one, or the edge is split clear of it. The default is unchanged.

## Where to go next

* [mesh-quality.md](mesh-quality.md): what the mesh validation checks after every move.
* [meshing.md](meshing.md): how the meshes that move are generated.
* [cosimulation-protocol.md](cosimulation-protocol.md): exchanging a wall's displacement and force with a structural solver
  (library interface, F-139).
