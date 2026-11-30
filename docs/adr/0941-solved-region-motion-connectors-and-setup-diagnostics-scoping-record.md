# ADR 0941: Solved region motion, connectors and general set-up diagnostics from the MCP server (scoping record)

Status: RECORDED 2026-11-30, a scoping record. It registers no check and enters no item: it states the gap with its
evidence in the code, proposes a data model, an MCP surface and a catalogue of set-up diagnostics, proposes 25 items with
their dependencies, acceptance texts, phases and priority line, and lists the questions of scope for the maintainer. The
lead assigns the F ids (from F-1062) and applies the items from `docs/roadmap/scope/0941.json`; each item's own
registration fixes its limits before any code.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead, on branch
`scope-0941-solved-region-motion` at main 8c4e0cb8. It follows `docs/process/agent-rules.md` (version 6) where they apply
to a record (rules 4, 6, 9, 11 and 18); rules 1, 2, 7, 8 and 14 to 17 apply to the registrations of the items, not to this
file. Line numbers below are those of main 8c4e0cb8.

## The maintainer's request

In the maintainer's words (2026-11-30): "We need to scope out Gap 1 as real roadmap tickets and use the MCP as a way of
setting it all up, erroring and warning when a setup is uncoupled or floating or other general errors from 3D". The
example the maintainer agreed to: a rotating head with blades that spins against a resistance and is driven by the wind,
run to find instabilities and failure modes. The condition: no feature specific to that case. Every piece attaches to the
mesh set-up (named regions, interface pairs, surface pairs) of [ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md),
so that the same pieces model a fan, a propeller, a flow meter, a valve flap or an anemometer.

Two further words of the same day, passed on by the lead. First: "if we keep the case structure mesh generator this can
be a specific enum", asking for a bladed rotor head that only produces a region-annotated mesh. Then the change: the
`mesh.generator` enumeration is to be retired entirely (a separate scoping, ADR 0942), so the bladed rotor is not a
generator value. It is a mesh-build tool that the LLM harness calls through the MCP server. The tool writes a
region-annotated mesh into the project, and the case imports that mesh like any other. It is scoped here as
`bladed-rotor-mesh-build-tool` and `bladed-blade-solid-mesh-build-tool`, which depend on the placeholder
`adr0942:mesh-build-tools` for the build-tool item of ADR 0942.

"Gap 1" here is the lead's statement of solved region motion, not Gap 1 of
[ADR 0931](0931-three-solver-gaps-of-a-rotating-turbine-on-an-imported-mesh-scoping-record.md) (shells in the solid
case), which this record does not touch.

## The gap, with its evidence

### A rotor's speed is a constant of the case

- The sliding path reads one number, `mesh.sliding.angular_velocity` (`crates/rcfd-api/src/sim/sliding.rs:313`), and turns
  the rotor to `theta = omega * (t + dt)` every step (`sliding.rs:360`). The rotor walls take the same constant
  (`sliding.rs:314-318`, `:381`). Nothing feeds a speed back from the flow. The rotation is about `+z` through the origin
  (`sliding.rs:2`, `:40`), and the rotor block is the generator's cell zone `rotor` (`sliding.rs:169-185`).
- The library does not need the constant. `SlidingInterface::mesh_at(angle)` (`crates/rcfd-mesh/src/sliding.rs:112`) and
  `PeriodicSlidingInterface::mesh_at(offset)` / `mesh_turned` (`crates/rcfd-mesh/src/sliding_periodic.rs:770`, `:844`)
  take any angle per step. So a solved angle can drive the sliding join without a new mesh kernel.
- Sliding refuses a dynamic mesh (`sliding.rs:119-121`), a mesh file and every generator but two (`sliding.rs:103-109`;
  F-1031 lifts the generator check), every time scheme but Euler (`:115-118`, F-1047) and turbulence (`:241`, F-1046).
- MRF is steady only: `sources.rs:75-79` refuses `type = "mrf"` with piso and pimple. The relative-velocity
  `rotating_frame` runs with pimple (`crates/rcfd-api/src/sources.rs:80-84`, ADR 0183 P-C) at a constant
  `angular_velocity` (`sources.rs:153`, `:459`, `:471`). It has no term for the angular acceleration of the frame. A grep of
  `rcfd-api/src`, `rcfd-fv/src` and `rcfd-fem/src` for `angular_acceleration`, `omega_dot` and "Euler force" finds nothing.

### Six-DOF dynamics exist, for one body on a dynamic mesh only

- `rcfd_fv::sixdof` (F-229, ADR 0033 D6/D7) integrates one rigid body: `BodySpec` (`crates/rcfd-fv/src/sixdof.rs:124-150`)
  with mass, inertia tensor, locked translations, `Rotation::{Locked, Free, AboutAxis, Hinge}` (`sixdof.rs:92-112`), one
  translational spring and damper per world axis, one torsional spring and damper (`sixdof.rs:144-149`, applied at `:379`),
  linear drag, gravity and a user force hook (`sixdof.rs:209`, `:317`). The flow force and moment on a set of wall patches
  come from `patch_force_moment` (`sixdof.rs:547`). Integrators: RK4 and Newmark (`sixdof.rs:114-121`).
- The case tree exposes it as `dynamic_mesh.motion = "six_dof"` with one `[dynamic_mesh.six_dof]` table
  (`crates/rcfd-api/src/dynmesh.rs:269-301`, `:303`, checks `:465-515`, build `:981-1028`). The connectors are fixed fields
  of that one body, not named objects: one spring per world axis, one torsional spring. There is no table torque, limit,
  brake or controller, and no second body.
- The strong coupling (F-251, F-350, F-437) is `rcfd_fv::fsi::strong_step` (`crates/rcfd-fv/src/fsi.rs:225-232`): it
  iterates body, mesh and flow, with the added-mass relaxation of `relaxation_from_added_mass` (`fsi.rs:15`, `:93`). It moves
  the body through a closure that returns the mesh points (`fsi.rs:231`), that is, a dynamic mesh. The least-squares
  (quasi-Newton) update of F-361 is in `rcfd_fv::cosim` (`crates/rcfd-fv/src/cosim.rs:16`, `:292`, `:316`), on the
  co-simulation path.
- A dynamic mesh refuses every time scheme but Euler, turbulence and energy (`dynmesh.rs:534-543`), and with the compressible
  solver refuses `six_dof` (`dynmesh.rs:580-585`).
- The mesh-motion kernels are general: `motion.rs` gives the swept volumes of any point motion with the GCL
  (`crates/rcfd-mesh/src/motion.rs:1-20`, `swept_volumes_about` `:125`, `moved_mesh` `:101`).

So the solved motion exists for one body whose mesh deforms or moves rigidly, and not for a rotor zone that slides or a
frame that rotates. The connectors are not named, not general, and not attached to a region.

### The structural side takes one speed

- The solid case's centrifugal load takes one speed (`crates/rcfd-api/src/solid_case.rs:350`: "the angular speed, a plain
  number in rad/s (required)"); the rotating analysis takes a list of speeds for the Campbell table
  (`solid_case.rs:2122-2124`, `:2357-2376`). The `[transient]` analysis (ADR 0389, `solid_case.rs:3134-3160`) scales load
  patterns by tables (`crates/rcfd-fem/src/transient.rs:146-158`, `:217-228`). None of these takes a speed that varies in
  time, or the angular acceleration load `rho alpha x r`, or the Coriolis matrix of F-499 inside a transient.
- The Coriolis (gyroscopic) matrix and spin softening exist for the modal path (`crates/rcfd-fem/src/rotating.rs:5-22`,
  `:113`, `:174-245`).

### What the set-up checks see today

- F-240 (`crates/rcfd-api/src/rules.rs:1-16`, 21 rules in `crates/rcfd-api/rules/setup_rules.json`): SV001 to SV013 errors,
  SV101 to SV105 warnings, SV201 to SV203 infos. The mesh rules are quality limits only: SV011 (non-orthogonality over 85
  degrees), SV101 to SV104 (non-orthogonality, skewness, aspect ratio, volume ratio). The mesh context is the quality
  report alone (`rules.rs:5`).
- The quality report (`crates/rcfd-mesh/src/quality.rs:122-162`, `:247-315`) carries `Mesh::validate`'s error
  (`quality.rs:277-279`). `Mesh::validate` (`crates/rcfd-mesh/src/mesh.rs:495-566`) refuses an owner/neighbour fault, bad
  patch coverage, duplicate patch names, a cell with fewer than four faces, a directed edge twice (inconsistent face
  orientation), an open cell and a non-positive volume. It stops at the first fault.
- A patch without a boundary condition is found at the build, not before (`crates/rcfd-api/src/sim.rs:1538-1549`: "no
  boundary condition for mesh patch"), without a code.
- Closed-surface diagnostics exist for triangulated surfaces (`crates/rcfd-mesh/src/surface.rs:375-420`: free,
  non-manifold, misoriented edges, duplicate faces, components, enclosed volume), used by the tet mesher
  (`crates/rcfd-mesh/src/tetmesh.rs:1058-1077`), not by any set-up check of a case.
- Free rigid-body motions of a solid model are found at the solve (`crates/rcfd-fem/src/constraint.rs:182-186`,
  `check_rigid_body_motions`; the error `RigidBodyMotionFree`, `crates/rcfd-fem/src/error.rs:237-243`, `:413-421`), not
  before.
- Nothing checks for disconnected cell regions, duplicated nodes, a rotation axis that misses its region, a rotor and
  stator that overlap or leave a gap, a wet surface with no fluid partner, a length-unit mismatch between a linked fluid
  and solid mesh, a solved or connected DOF that floats, or a DOF that is over-constrained. The connectors and solved
  motions to check do not exist yet.
- Scoped and not yet delivered: F-1032 (`validate_case`: every existing diagnostic coded and located, missing-region names
  with the nearest matches, unassigned regions, dimension mismatches, "interface or periodic pairs that do not overlap"),
  F-1033 (length unit, axis and sign, rpm read as rad/s, sector with gravity or inflow off axis, degrees per step for a
  prescribed rotor), F-1034 (revisions; `start_run` refuses on an error-level diagnostic with code 1003), F-1026
  (`list_features`), F-1023 (`inspect_mesh`, the inventory with adjacency, radial extent and surface-of-revolution measure).

## Design decisions of this record

Each is taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation). None changes a default, a
golden or the scope. Questions that do are under "Open questions for the maintainer".

- **D1. Three motion kinds per region, one model.** A *motion* is a named object that moves a region, or no region at all
  (a lumped inertia such as the rotor of an electrical machine behind a shaft). Its kind is `fixed`, `prescribed` (a function of time:
  a constant speed or an angle expression) or `solved`. A solved motion integrates its DOFs from the fluid force and moment
  on its wall patches plus its connectors, with its inertia. The DOFs come in order of delivery: a rotation about a declared
  axis through a declared origin first, then a translation along an axis, then all six through F-229's free rotation.
- **D2. Connectors are named and general.** A connector acts between one DOF and ground, or between two DOFs of two
  motions (a shaft between a rotor and a lumped inertia). Types: linear and torsional spring, damper, constant load,
  table load (a torque or force against speed, position or time, with a stated extrapolation, refused by default), limit
  (an end stop at a position or a speed cut-out), brake (a friction torque with stick and slip), and later controller (a PI
  law on a measured DOF, or a user expression). A connector carries its own load history as a result.
- **D3. The technique is independent of the motion.** One library interface: a *motion source* gives, for the end of a
  step, the rigid pose (angle, speed and acceleration; later the translation) from the fluid load of the trial step, and
  can restore its state for a sub-iteration. A *mesh technique* takes a pose and returns the step's mesh data and the fluid
  load on the motion's walls. The techniques are the sliding join (F-250, F-303, F-711), the rigid or smoothed dynamic
  mesh (F-063, F-290) and the rotating frame (F-031, ADR 0183 P-C). Overset (F-312, F-313) implements the same interface
  later. A prescribed constant speed through the interface must give the bits of today's `angular_velocity` path, and
  today's `six_dof` table must give the bits of a solved motion with the equivalent connectors. Those two keys stay as
  they are and map onto the model.
- **D4. Inertia given or derived.** A motion's inertia about its axis is a number, or comes from a set of a solid case:
  the mass, centre of mass and inertia tensor of the elements of a set with their materials' densities, computed by
  `rcfd-fem` from the element shape functions. A solved DOF with neither inertia nor a connector is floating (MO001).
- **D5. Coupling schemes.** Explicit (the fluid load of the start of the step, ADR 0033 D7) and implicit (the step
  sub-iterated to a tolerance, with Aitken's factor, the least-squares update of F-361, and the added-inertia relaxation of
  F-251 written for a rotation). A light rotor in a dense fluid is the case that makes explicit coupling unstable. The
  diagnostic TS104 warns before the run, and the run stops with a located message when the sub-iteration does not
  converge.
- **D6. The structure takes the speed history.** A solid case's transient analysis takes a speed history (a table, or the
  motion history of a flow run named by path). The loads are the centrifugal load scaled by `omega(t)^2`, the
  angular-acceleration load `rho alpha(t) a x (x - p)` scaled by `alpha(t)`, and the Coriolis matrix of F-499 scaled by
  `omega(t)`. The spin softening of F-396 is scaled by `omega(t)^2`. All of these act on the solid case's rotating path.
  Loose one-way coupling first; the two-way coupled rotor is F-1045 and F-404.
- **D7. Outcomes are results, not features.** Spin-up, the torque-balance speed, overspeed, runaway and torque-speed
  oscillation are classified from the motion history by rules fixed in a registration. There is no case key per outcome.
- **D8. The MCP surface is the case plus three read tools.** Motions and connectors are case keys written with `edit_case`
  (F-271, F-273: journal, write rule). `list_features` (F-1026) lists the motion kinds, connector types and techniques,
  with what each needs. `validate_case` (F-1032) returns the set-up graph and the coded diagnostics below. `start_run`
  (F-1034) refuses on an error. No new write tool (Q1).
- **D9. A build tool only produces a mesh with regions.** The bladed rotor build tool (a step of ADR 0942's mesh-build
  tools, called through the MCP server) writes into `meshes/` a mesh with named regions (rotor cell zone, stator zone,
  blade wall patches, interface patches, inflow and outflow patches) and the sidecar of F-1024. The case imports it by
  `mesh.file` and declares its pairs with
  [ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md)'s keys, as for any
  imported mesh. No case key, schema entry or solver path names the tool. The proof is an equivalence check: the same
  case on the built mesh and on that mesh written out and re-imported with its regions gives equal results.
- **D10. Closed forms for the checks**, derived here from first principles so that each registration can use them:
  - *Viscous torque on a rotor in an annulus.* Circular Couette flow between an inner cylinder of radius `R1` turning at
    `Omega` and an outer one of radius `R2` at rest: `u_theta = A r + B/r` with `B = Omega R1^2 R2^2/(R2^2 - R1^2)`. The
    shear stress is `tau_r_theta = mu r d(u_theta/r)/dr = -2 mu B/r^2`, so the torque on the inner cylinder of length `L` is
    `T = 4 pi mu L B = c Omega` with `c = 4 pi mu L R1^2 R2^2/(R2^2 - R1^2)`. With symmetry planes at the ends there are no
    end torques.
  - *Spin-down, spin-up and the torque-balance speed.* Quasi-steadily (rotor inertia `I` large against the fluid's and the
    time `I/c` long against the viscous time `(R2 - R1)^2/nu`), `I dOmega/dt = Q - c Omega`. A free rotor decays as
    `Omega0 exp(-c t/I)`. Under a constant torque `Q0` it reaches `Q0/c`. Under a table torque `Q = a - b Omega` it reaches
    `a/(b + c)` with time constant `I/(b + c)`, the first-order spin-up of the linear model of a cup rotor (Pedersen and
    Dahlberg 2024, Eq. 50 to 52, read).
  - *Torsionally sprung rotor.* With a torsional spring `k`, `I theta'' + c theta' + k theta = 0` gives the damped frequency
    `sqrt(k/I - (c/(2I))^2)` while `omega (R2 - R1)^2/nu` is small; each registration bounds the error of the quasi-steady
    reading.
  - *Stability of explicit coupling.* With the torque lagged one step, explicit Euler of `I dOmega/dt = -c Omega` is
    stable for `dt < 2 I/c`. A light rotor (small `I`) crosses that bound, and the sub-iterated step must not. The
    registration adds the fluid's own angular momentum to the effective inertia and fixes the threshold before the run.
  - *Static equilibrium and divergence of a sprung flap.* A hinged plate with torsional spring `k` in a steady stream sits
    at the root of `k (theta - theta0) = M(theta)`, where `M` is the fluid moment at fixed angles. It diverges when
    `k < dM/dtheta`. Both come from fixed-angle runs on the same mesh, so the solved run is checked against the flow
    solver's own moment curve.
  - *A rod on a rotating hub.* A uniform rod from `r0` to `R`, clamped at the hub: the axial force at `r` is
    `N(r) = rho A omega^2 (R^2 - r^2)/2`. Under an angular acceleration `alpha` the tangential load is `rho A alpha r` and
    the root bending moment is `rho A alpha int_r0^R r (r - r0) dr`. A slow ramp of `omega(t)` gives these quasi-statically
    at each instant.

## Data model

Two top-level optional tables beside the existing ones. Names are proposals (Q2); every key is optional, and a case without
them takes today's code path.

```toml
[motions.<name>]
region = "<cell zone>"          # or patches = [...] for a body on a dynamic mesh; absent = a lumped DOF
kind = "fixed" | "prescribed" | "solved"
axis = [0, 0, 1]                 # required for a rotation; no default (F-1033's explicit-axis rule)
origin = [0, 0, 0]
dofs = ["rotation"]              # later "translation", then "all" (F-229's free rotation)
angular_velocity = 0.0           # prescribed: a constant speed, or
angle_expression = ""            # prescribed: theta(t)
inertia = 0.0                    # solved: about the axis, kg m^2, or
inertia_from = { solid_case = "...", set = "..." }
initial = { angle = 0.0, angular_velocity = 0.0 }
force_patches = []               # default: the wall patches that bound the region
coupling = { scheme = "explicit" | "implicit", relaxation = "aitken" | "least_squares",
             tolerance = ..., max_iterations = ... }

[connectors.<name>]
type = "spring" | "damper" | "constant" | "table" | "limit" | "brake" | "controller"
a = "<motion>.<dof>"            # b = "<motion>.<dof>" or "ground" (default)
# spring: stiffness, rest; damper: damping; constant: value
# table: against = "speed" | "position" | "time", points = [[x, y], ...], extrapolation = "refuse" | "hold"
# limit: min, max (position or speed), action = "stop" | "end_run"
# brake: torque, engage = { at_speed or at_time }
# controller: law = "pi", measured, setpoint, kp, ki, output_limits; or expression
```

The techniques name a motion: `[mesh.sliding] motion = "<name>"` (beside `angular_velocity`, which stays, and with which it
is exclusive), `dynamic_mesh.region_motion = "<name>"`, `sources.<n>.motion = "<name>"` for a `rotating_frame`. A region
moves under at most one motion. The table names are not under the F-216 `regions` table (decision R0 of ADR 0932).

The *set-up graph* that `validate_case` returns (additive field) has nodes for regions (from F-1023's inventory), motions,
DOFs, connectors, techniques, interface and periodic pairs (F-1029, F-1030), coupling surfaces and the linked solid case,
and edges labelled with the role (moves, drives, loads, joins, couples). Every diagnostic of the MO, CP and TS families is
a rule over this graph and the inventory.

The motion history is a result: `results/motions/<name>.csv` (time, angle, speed, acceleration, fluid torque, each
connector's torque, power, coupling iterations and residual) and a summary in the run's metrics, read by `read_metrics`.

## MCP surface

| Tool | Status | Item |
|---|---|---|
| `edit_case`, `read_project_file`, `new_case` | reused | motions and connectors are case keys; the journal and write rule of F-273 apply |
| `list_features` | extended (F-1026) | motion kinds, DOFs, connector types and their parameters, techniques and which motion kinds each takes, validation status by item |
| `validate_case` | extended (F-1032) | the set-up graph as an additive field; the diagnostics MO, CP, MG, SD, TS below |
| mesh-build tools (ADR 0942) | new there; two build steps here | the bladed rotor head and its solid blade, written into `meshes/` with regions and sidecar |
| `inspect_mesh` | reused (F-1023) | the inventory the rules read (adjacency, radial extent, surface-of-revolution measure) |
| `start_run` | reused (F-1034) | refuses on any error-level diagnostic of the catalogue, code 1003 |
| `read_metrics`, `read_project_file` | reused | the motion history and its outcomes |

Why no `define_motion` or `attach_connector`: `define_region` exists because recipes are separate files under `meshes/`
(F-1027). Motions and connectors live in the case, where `edit_case` already writes, validates and journals. A second write
path would duplicate the validation surface that ADR 0932 decided against (its Q1). Q1 below keeps the option open.

## Diagnostic catalogue

Codes follow F-240's digit rule (0xx error, 1xx warning, 2xx info) with a family prefix: MO motions and connectors, CP
coupling and interfaces, MG mesh topology, SD solid supports, TS time step. An error blocks `start_run` (F-1034), and a
warning does not. Each diagnostic carries code, severity, path, region, message and suggestion (F-1032's form).
"Covered" names the existing check or scoped item that already gives it. Such a row is listed for completeness and adds no
item. Every threshold is registered before the run.

### Floating, undriven and over-constrained (item `setup-diagnostics-motion-graph`)

| Code | Sev. | Trigger | Location | Fix hint |
|---|---|---|---|---|
| MO001 | error | a solved DOF with zero inertia (given or derived) and no connector to ground or to another DOF that has inertia: floating | `motions.<n>.dofs` | give `inertia` or `inertia_from`, attach a connector, or make the motion prescribed |
| MO002 | error | a connector names a motion or DOF that does not exist, or a DOF that is not solved | `connectors.<n>.a` / `.b` | the valid names and the nearest three (F-1032's mechanism) |
| MO003 | error | over-constraint: one region moved by two motions, a DOF both prescribed and solved, a fixed region named by a technique as moving, or a rotor zone that is also a moving patch set of the dynamic mesh | the second of the two paths | remove one of the two, or make one motion the parent of the other |
| MO004 | error | the motion's region is not in the mesh, or has no cells or faces | `motions.<n>.region` | valid names (F-1032); an empty selector of a recipe (F-1027) |
| MO005 | error | a rotation axis of zero length, or an axis line that passes outside the region's bounding box enlarged by a registered tolerance; for a sliding technique, an interface that is not a surface of revolution about the axis (F-1023's measure) | `motions.<n>.axis` | the region's centroid and principal axes from the inventory |
| MO006 | error | a technique that cannot take the motion kind (MRF with a solved or time-varying motion, a steady algorithm with a solved motion, a translation on a sliding join) | the technique's key | the techniques that take it (from `list_features`) |
| MO007 | error | a table connector whose table is not monotone in its argument where a speed or position table must be, or has fewer than two points, or whose extrapolation is `refuse` while the initial state lies outside the table | `connectors.<n>.points` | extend the table or set `extrapolation` |
| MO101 | warning | a solved motion whose region has no wet wall (no fluid load) | `motions.<n>.force_patches` | name the wall patches, or treat it as a lumped DOF on purpose |
| MO102 | warning | undriven: a solved DOF with no fluid load, no load connector, a zero initial state and nothing else that moves it; it will stay at rest | `motions.<n>` | add a load, an initial speed or a flow that reaches its walls |
| MO103 | warning | `inertia` and `inertia_from` both given and differing by more than a registered ratio | `motions.<n>.inertia` | keep one |
| MO104 | warning | a solved rotation driven by a load with no limit, brake or speed-dependent resistance: runaway will be found only in the history | `motions.<n>` | add a limit connector if a runaway should stop the run |
| MO201 | info | a connector between two DOFs forms a closed loop of springs with no damper (an undamped internal mode) | the connectors of the loop | add a damper if the mode should decay |

### Uncoupled interfaces and surfaces (item `setup-diagnostics-coupling-surfaces`)

| Code | Sev. | Trigger | Location | Fix hint |
|---|---|---|---|---|
| CP001 | error | an interface or periodic pair whose surfaces do not overlap | the pair | **covered by F-1032** (named here so that the family is complete) |
| CP002 | error | a gap between the two surfaces of an interface pair: the largest normal distance of one surface's points from the other above a registered fraction of the local cell size | `mesh.interfaces.<n>` | the worst point and its distance |
| CP003 | error | rotor and stator overlap: cells of the rotor zone lie beyond the interface surface (radius above the interface radius for a cylinder) or stator cells inside it | `mesh.interfaces.<n>.rotor_zone` | the count and the worst cell |
| CP004 | error | a moving region whose boundary with a region that does not move with it is not part of any interface pair (shared faces or nodes) | `motions.<n>.region` | declare the pair (F-1030); a conformal boundary cannot slide |
| CP005 | error | a wet surface of a coupled solid with no fluid partner: the share of its area left unmapped by F-362's map above a registered limit | the coupling's surface pair | the unmapped area and its bounding box |
| CP006 | error | length unit or scale mismatch between a linked fluid and solid mesh: the coupled surfaces' bounding boxes differ by a factor near a power of ten, or the two sidecars (F-1024) state different units with no `mesh.scale` that reconciles them | the coupling | the factor and the two units |
| CP007 | error | the solid case's rotating axis or origin differs from the motion's beyond a registered tolerance | the coupling, `motions.<n>.axis` | use one axis |
| CP101 | warning | a wall of the moving region is inside a declared coupling's fluid side but not in its surface pair (partly coupled) | the patch | add it or say it is rigid |
| CP102 | warning | the normals of a coupling surface pair point the same way where the fluid and the solid must face each other | the pair | the share of faces affected |

### General 3D mesh topology (item `setup-diagnostics-mesh-topology`)

| Code | Sev. | Trigger | Location | Fix hint |
|---|---|---|---|---|
| MG001 | error | a boundary patch with no condition | `boundaries.<patch>` | **covered**: found at the build (`sim.rs:1538-1549`); F-1032 gives it its code before the run |
| MG002 | error | a region or patch named in the mesh with no cells or faces | the region | remove it or reselect (F-1027) |
| MG003 | error | disconnected cell regions: a face-connected component of cells not joined to the rest by an interface or periodic pair and with no pressure reference of its own | the component's cell count and bounding box | join it, or give it an outlet or a reference pressure |
| MG004 | error | inconsistent face normals on a shell element set or a coupling surface (a shared edge traversed the same way by two faces) | the set | the count, as `surface.rs`'s `misoriented_edges` |
| MG005 | error | a non-manifold or open surface where a closed one is needed (a blade surface given to a mesh-build tool, a region selected by "inside", the wetted surface of a solid that is meant to enclose it) | the surface | free and non-manifold edge counts and their loops (`surface.rs:375-420`) |
| MG006 | warning | duplicated nodes: points within a registered fraction of the local edge length that are not the same node (a crack in the mesh; in a solid it is a part split in two) | the region | the count and the first pairs |
| MG007 | error | an open cell, inconsistent cell orientation or a non-positive volume | the cell | **covered**: `Mesh::validate` through the quality report; F-1032 codes it. This item adds the count of every faulty cell where `validate` stops at the first |
| MG101 | warning | quality limits | | **covered** by F-240 SV011, SV101 to SV104 |

### Solid supports (item `setup-diagnostics-solid-rigid-modes`)

| Code | Sev. | Trigger | Location | Fix hint |
|---|---|---|---|---|
| SD001 | error | a static, transient or harmonic solid model with a rigid-body motion of a connected part not removed by supports, constraints or rigid sets: `check_rigid_body_motions` run before the solve | the part (a node and the node count) and the free motions | add a support, or declare the analysis free-free |
| SD101 | warning | a modal analysis with free rigid modes not declared free-free (the shift is chosen automatically) | the analysis table | declare it |
| SD102 | warning | a solid part not touched by any support, constraint, load or coupling surface | the part | it may be a stray part (MG006) |

### Time step (item `setup-diagnostics-time-step-and-frequencies`, extends F-1033)

| Code | Sev. | Trigger | Location | Fix hint |
|---|---|---|---|---|
| TS101 | warning | rotation per step above F-1033's limit at the largest speed the set-up states (the initial speed, a limit connector's speed, or the torque-balance speed of a table torque against an estimate of the fluid's) | `solver.dt` | the speed used and the `dt` that meets the limit |
| TS102 | warning | fewer steps per period than a registered count for each connector's natural frequency `sqrt(k/I)` | `solver.dt` | the frequency and the `dt` |
| TS103 | warning | the same for the coupled frequency with the fluid's added inertia, and for the lowest mode of a linked solid case | `solver.dt` | as TS102 |
| TS104 | warning | explicit coupling with `dt` above the stability bound of D10 for the rotor's effective inertia (a light rotor in a dense fluid) | `motions.<n>.coupling.scheme` | use `implicit` |
| TS001 | error | `dt` larger than the end time | | **covered** by F-240 SV005 |

## The items

Keys are those of `docs/roadmap/scope/0941.json`. A dependency `new:<key>` is an item of this record. Every item is on
priority line 1 (Q6). Each acceptance begins "Every limit not stated here is registered in the ADR before the run". Each
one ends with the defaults' bits and the goldens, in the style of the acceptance texts of F-1030 and F-1043. No item names
a turbine; the demonstration uses a bladed rotor head as its example case.

### Library: motions, connectors and the technique interface (phase 9)

| Key | Title | Deps |
|---|---|---|
| `region-dof-model-and-linear-connectors` | Solved rigid DOFs with named linear connectors between DOFs and ground or between two DOFs, in the library | F-229 |
| `table-limit-and-brake-connectors` | Table loads against speed, position or time, limits and brakes as connectors | new:region-dof-model-and-linear-connectors |
| `controller-connectors` | Controller connectors: a PI law on a measured DOF and a user expression | new:table-limit-and-brake-connectors |
| `motion-source-to-mesh-technique` | One interface from a motion (prescribed or solved) to the mesh techniques: sliding join and dynamic mesh | F-063, F-229, F-250, F-303, F-711 |
| `solved-rotation-on-sliding-explicit` | A solved rotation drives the sliding rotor zone, explicit coupling | new:region-dof-model-and-linear-connectors, new:motion-source-to-mesh-technique, F-303, F-711 |
| `solved-rotation-implicit-coupling` | Sub-iterated coupling of a solved rotation with Aitken, least squares and added inertia: light rotors in dense fluid | new:solved-rotation-on-sliding-explicit, F-251, F-361, F-350 |
| `inertia-from-solid-region` | Mass, centre of mass and inertia tensor of a solid case's set, and a motion's inertia taken from it | F-386, F-1028 |

### Case tree (phase 9)

| Key | Title | Deps |
|---|---|---|
| `motions-and-connectors-case-keys` | Optional [motions] and [connectors] tables, and [mesh.sliding] motion = | new:solved-rotation-on-sliding-explicit, new:table-limit-and-brake-connectors, F-1030, F-1031 |
| `solved-motion-on-dynamic-mesh-regions` | A named motion drives a dynamic mesh: today's six_dof table as a case of the general model | new:motions-and-connectors-case-keys, new:motion-source-to-mesh-technique, F-244, F-290, F-350 |
| `time-varying-rotating-frame` | A rotating frame whose speed comes from a motion, with the angular-acceleration term | new:motions-and-connectors-case-keys, F-031 |

### Results (phase 6)

| Key | Title | Deps |
|---|---|---|
| `motion-history-and-outcomes` | The motion history as a result, and spin-up, balance speed, overspeed, runaway and oscillation classified from it | new:motions-and-connectors-case-keys |

### Structure (phase 9)

| Key | Title | Deps |
|---|---|---|
| `solid-transient-speed-history-loads` | A speed history on the solid case's transient rotating path: centrifugal, angular-acceleration and Coriolis loads | F-403, F-396, F-499 |
| `flow-speed-history-to-solid-case` | The solid case reads a flow run's motion history | new:motion-history-and-outcomes, new:solid-transient-speed-history-loads |

### MCP and set-up diagnostics (phase 8)

| Key | Title | Deps |
|---|---|---|
| `list-features-motions-and-connectors` | list_features lists motion kinds, connector types and techniques with what each needs | F-1026, new:motions-and-connectors-case-keys |
| `setup-graph-in-validate-case` | validate_case returns the set-up graph of regions, motions, DOFs, connectors, techniques, pairs and couplings | F-1032, F-1023, new:motions-and-connectors-case-keys |
| `setup-diagnostics-motion-graph` | Diagnostics MO: floating, undriven and over-constrained DOFs, dangling connectors, axes that miss their region | new:setup-graph-in-validate-case |
| `setup-diagnostics-coupling-surfaces` | Diagnostics CP: interface gaps and overlaps, moving regions without an interface, unpartnered wet surfaces, unit mismatch | new:setup-graph-in-validate-case, F-1024, F-1030, F-362 |
| `setup-diagnostics-mesh-topology` | Diagnostics MG: empty regions, disconnected cell regions, inconsistent normals, open or non-manifold surfaces, duplicated nodes | F-1032, F-1023 |
| `setup-diagnostics-solid-rigid-modes` | Diagnostic SD: free rigid-body motions of a solid model found before the solve, and declared free-free analyses | F-1032, F-386 |
| `setup-diagnostics-time-step-and-frequencies` | Diagnostics TS: time step against rotation per step, connector and coupled frequencies, explicit stability | new:setup-diagnostics-motion-graph, F-1033 |

### Mesh-build tools (phase 8)

| Key | Title | Deps |
|---|---|---|
| `bladed-rotor-mesh-build-tool` | A mesh-build tool for a bladed rotor head that writes a region-annotated mesh into the project, imported like any other mesh | adr0942:mesh-build-tools, F-1024, F-1027, F-1030, F-1031, new:motions-and-connectors-case-keys |
| `bladed-blade-solid-mesh-build-tool` | A mesh-build tool for the same blade as a solid mesh, with the root and wetted sets the coupling and the inertia need | adr0942:mesh-build-tools, new:bladed-rotor-mesh-build-tool, new:inertia-from-solid-region, F-386, F-1028 |

### Verification, validation and demonstration (phase 9)

| Key | Title | Deps |
|---|---|---|
| `sprung-flap-in-flow-verification` | A torsionally sprung flap in a stream: equilibrium and divergence against the solver's own moment curve | new:solved-motion-on-dynamic-mesh-regions, new:motion-history-and-outcomes |
| `rotor-spin-up-validation` | Validation of a free-running rotor's spin-up against measured data (needs the maintainer: the source) | new:solved-rotation-implicit-coupling, new:motion-history-and-outcomes, F-1046, F-1047 |
| `bladed-rotor-solved-speed-demonstration` | Demonstration: a bladed rotor head driven by a stream against a table resistance, with the structural history | new:bladed-rotor-mesh-build-tool, new:bladed-blade-solid-mesh-build-tool, new:solved-rotation-implicit-coupling, new:motion-history-and-outcomes, new:flow-speed-history-to-solid-case, new:setup-diagnostics-motion-graph, new:setup-diagnostics-coupling-surfaces, F-1046, F-1047 |

The full acceptance texts are in the JSON file; their substance:

- **region-dof-model-and-linear-connectors.** A DOF set per motion (rotation about an axis; translation along an axis), an
  inertia, named springs, dampers and constant loads between a DOF and ground or two DOFs, a lumped DOF with no region; on
  `Body` of F-229 or beside it, F-229's tests unedited. Checks: free spin keeps its speed to round-off; constant torque gives
  `Q t/I` to 1e-12; torsional spring and damper give the damped oscillator's frequency and decrement within registered
  limits; a shaft spring between two inertias gives `sqrt(k (I1 + I2)/(I1 I2))`; energy balance of springs and dampers;
  F-229's existing body runs keep their bits.
- **table-limit-and-brake-connectors.** A table torque `a - b Omega` gives the first-order spin-up of D10 (Pedersen and
  Dahlberg's Eq. 52 form) within a registered limit. A stop reverses or stops the DOF at the stated position with the
  registered restitution, the event in the history. A brake holds a DOF under a load below its torque (stick) and slides
  above it with the friction torque (slip), against the closed form of a block on a friction surface. A table outside its
  range is refused at the first step with `refuse` and held with `hold`.
- **controller-connectors.** A PI law holding a DOF's speed against a step load reaches the setpoint with the closed-form
  response of a first-order plant under PI control; an expression of the measured DOF and t equals the same law to 1e-12;
  output limits with anti-windup as registered.
- **motion-source-to-mesh-technique.** The interface of D3; the sliding join and the dynamic mesh implement it. A prescribed
  constant speed through it gives `step_sliding`'s run bit for bit (annulus and sector). A prescribed angle expression
  `theta(t)` is turned exactly, and the interface mass and GCL limits of F-250 and F-711 hold at a non-uniform speed. The
  existing `six_dof` cases give their bits through the interface.
- **solved-rotation-on-sliding-explicit.** The rotor zone's angle from a solved rotation with the torque on its wall
  patches, the rotor walls at the current speed. Checks: the spin-down, constant-torque and table-torque cases of D10 on
  the annulus pair (symmetry ends) within registered limits that the registration derives from the quasi-steady error and
  the mesh; a rotor with a huge inertia keeps its initial speed and the run equals the prescribed run within a registered
  limit; the mass and GCL limits of F-250 at every step.
- **solved-rotation-implicit-coupling.** The step sub-iterated, with Aitken, F-361's least squares and the added-inertia
  relaxation. Checks: at inertia ratios on both sides of the explicit bound of D10, explicit grows or diverges above it
  (registered control) and implicit converges every step to the tolerance, with iteration counts recorded, and reproduces
  the D10 closed forms. The torsionally sprung rotor's frequency is within a registered limit. A step that does not
  converge stops the run naming the step, with the flow and the motion restored.
- **inertia-from-solid-region.** Mass, centre of mass and inertia tensor of a set: a box, a cylinder and a hollow cylinder
  (Hex8, Tet4, Tet10) against their closed forms to 1e-12 relative (exact for the linear integrands the shape functions span,
  as the registration shows) and the parallel-axis shift; `inertia_from` gives the number the solid case gives.
- **motions-and-connectors-case-keys.** The tables of the data model, `[mesh.sliding] motion =`; a tree run equals the
  library run of the two sliding items to 1e-12; each MO error of the catalogue that the schema can give is a located
  refusal at load (the rest are F-1032's); today's `angular_velocity` cases keep their bits and their case hashes; additive
  schema golden.
- **solved-motion-on-dynamic-mesh-regions.** `dynamic_mesh.region_motion =` with the general connectors; the F-244 piston
  and falling block written in the new form give their runs bit for bit; a hinged flap on the smoothed mesh (F-290) with
  a torsional spring in still fluid oscillates at a frequency within a registered limit of the one the registration
  derives; the six_dof table stays.
- **time-varying-rotating-frame.** `sources.<n>.motion =` for `rotating_frame` (pimple), the frame's speed per step from the
  motion and the term `-dOmega/dt x r` added; a fluid in solid-body rotation in a closed cylinder whose frame spins up
  stays at rest in the laboratory frame within a registered limit; a constant prescribed speed gives today's bits; MRF
  stays steady only and refuses a motion with MO006.
- **motion-history-and-outcomes.** The history file and the metrics; outcomes by registered rules: spin-up time to stated
  fractions, balance speed and its steadiness over a window, overspeed against a limit connector, runaway (net torque
  positive and speed rising at the end with no balance in the table's range), oscillation (period and amplitude of the
  speed); each rule fires on a synthetic history built for it and on none of the others; a run without motions writes
  nothing new.
- **solid-transient-speed-history-loads.** `[transient]` takes a speed history; D6's loads. Checks: the rod of D10 under a
  slow ramp gives `N(r)` at each speed and the root moment under constant `alpha` within registered limits; at a constant
  speed the transient settles to the static centrifugal result within a registered limit; with zero acceleration and no
  Coriolis key the loads equal the static centrifugal pattern; cases without the key keep their bytes.
- **flow-speed-history-to-solid-case.** The solid case names a flow run's motion history; the history read equals the file;
  a history whose axis differs from the solid's rotating axis is refused (CP007); the time base and interpolation are
  registered.
- **list-features-motions-and-connectors.** The catalogue of F-1026 gains the motion kinds, DOFs, connector types with their
  parameters, techniques and the motion kinds each takes; a test fails when an entry is not in the schema.
- **setup-graph-in-validate-case.** The graph field on the seeded cases of the items above; nodes and edges as stated;
  additive.
- **setup-diagnostics-motion-graph**, **setup-diagnostics-coupling-surfaces**, **setup-diagnostics-mesh-topology**,
  **setup-diagnostics-solid-rigid-modes**, **setup-diagnostics-time-step-and-frequencies.** The rows of the catalogue not
  marked covered: each code fires on a seeded case at the expected path with its severity, and on none of the clean ones;
  the shipped examples raise no new error; an error blocks `start_run` through F-1034 and a warning does not; the F-240
  rules keep their results.
- **bladed-rotor-mesh-build-tool.** Blade count, hub and tip radius, chord and twist tables against radius (a flat plate
  of constant chord and zero twist by default), interface radius, domain and sizes, full annulus or one passage with its
  periodic pair. The tool writes the mesh and its sidecar into `meshes/` through the workspace write rule; the case imports
  it by `mesh.file`. Checks: the equivalence (the same case on the built mesh and on that mesh written out and re-imported
  with its regions: equal results to 1e-12, every region's inventory equal); the same parameters give the same bytes; a
  blade surface that is not closed is refused with MG005.
- **bladed-blade-solid-mesh-build-tool.** The same blade as a solid mesh with root and wetted sets; the wetted set and the
  flow mesh's blade patch coincide within a registered distance (CP005 raises nothing); the equivalence check on the solid
  side.
- **sprung-flap-in-flow-verification.** D10's sprung flap: the solved equilibrium angle against the root of the moment
  curve from fixed-angle runs on the same mesh, and the divergence classification against `k - dM/dtheta`; laminar,
  registered Reynolds number.
- **rotor-spin-up-validation.** Against a measured spin-up of a free-running rotor from an open source the registration reads
  (Q3); kind validation; NEEDS the maintainer's approval of the source before it starts.
- **bladed-rotor-solved-speed-demonstration.** A rotor head built by the tool, driven by a stream against a table
  resistance: spin-up to a balance speed, overspeed when the resistance is removed (runaway classified), torque-speed
  oscillation with a shaft spring to a lumped inertia, and the solid transient of the blade under the run's speed history.
  Kind: demonstration, recorded; no validation claim; `validate_case` raises no error on it.

## Dependencies and notes for the lead

- Existing items this record depends on and does not repeat: F-229, F-244, F-251, F-350, F-361 (dynamics and coupling);
  F-063, F-250, F-290, F-303, F-304, F-711 (techniques); F-031 (rotating frame); F-386, F-396, F-403, F-499 (structure);
  F-1023, F-1024, F-1026, F-1027, F-1028, F-1030, F-1031, F-1032, F-1033, F-1034 (regions and MCP); F-1046, F-1047
  (turbulence and BDF2 on sliding, for the wind-driven cases); F-240 (the rule engine).
- Not scoped here, owned elsewhere: rotation with deforming blade walls and the coupled blade on a turning rotor (F-1043,
  F-1044, F-1045); the `[solid]` table of the flow case (F-404) and co-simulation participants (F-444); overset (F-312,
  F-313); F-216's per-region models. F-1045 will need the solved motion of this record when the rotor's speed is not
  prescribed. The lead may add `new:solved-rotation-implicit-coupling` to its deps.
- F-1033's "degrees per step" covers a prescribed rotor. TS101 extends it to a solved one and should be read as a follow-up
  of F-1033, not a duplicate.
- `adr0942:mesh-build-tools` is a placeholder for the build-tool item of ADR 0942 (the retirement of `mesh.generator`),
  scoped beside this record. When its items have keys, the lead maps the placeholder. If ADR 0942 does not scope a
  build-tool item, the two build-tool items here wait for one.
- The priority statement's line 1 names F-1021 to F-1059 by range. These items need that range or text widened (Q6).

## Risks

- **Bit-identity.** Two existing paths are re-expressed: the constant `angular_velocity` and the `six_dof` table. Each must
  give its bits through the new interface. `baseline_hashes`, the case hash tables and the sliding and six-DOF tests run
  unedited.
- **Variable speed on the sliding join.** F-250's interface flux and F-710's coincidences were checked at constant speed. A
  speed that changes every step, and in sub-iterations a pose that is tried and taken back, may land on coincidences in a
  new order. The sliding items check mass and GCL at every step, sub-iterations included.
- **Explicit coupling is unstable for light rotors.** This is expected and is the control of the implicit item. A user who
  ignores TS104 gets a located stop, not a wrong answer.
- **Measured validation may not exist in open form.** Two searches found no tabulated free-running spin-up data (Sources).
  Until Q3 is answered, the solved motion rests on closed forms and the solver's own consistency.
- **The build tool's mesher.** A bladed rotor zone needs an unstructured mesh around the blades. The registration names the
  mesher (rcfd-mesh's tet mesher from a closed surface, `tetmesh.rs`, or the polyhedral dual). Its quality on twisted blades
  is a risk to the demonstration, not to the equivalence check.
- **Golden churn.** The case-key items change the schema golden and the MCP items change the tools list and replies. Every
  such edit only adds entries, and each needs the maintainer's word at its merge.

## Sources read (2026-11-30)

Methods are from the repository's own ADRs and code (named above) and from first principles (D10). The published sources
looked at in this work:

| citation | status | where | finding |
|---|---|---|---|
| T. F. Pedersen and J.-A. Dahlberg, "Modelling of cup anemometry and dynamic overspeeding in average wind speed measurements", Atmospheric Measurement Techniques 17 (2024) 1441-1461, CC BY 4.0: the rotor torque balance and the first-order spin-up of a linear torque model | read | Eq. 5 (`I dw/dt = Q_A - Q_F`), Eq. 41 and 55 (distance constant and torque slope), Eq. 50 to 52 (step response; Eq. 52 the spin-up from standstill); doi:10.5194/amt-17-1441-2024, read at amt.copernicus.org/articles/17/1441/2024/ | agrees with D10's table-torque spin-up; the paper holds no tabulated measured step responses (Barton's distance constants are quoted in its text only), so it gives no validation data |
| Kristensen, Risø R-766 "Cups, props and vanes" (1994) and Kristensen and Frost Hansen, Risø-R-1320 (2002): cup-rotor dynamics and wind-tunnel spin-up from a locked rotor | not obtainable | found by a web search (backend.orbit.dtu.dk/ws/files/152070170/ris_339.pdf and core.ac.uk/download/13771835.pdf among the results); not opened in this work | to be read by `rotor-spin-up-validation` for tabulated data |
| Free-running Savonius start-up time histories | not obtainable | a web search found no open tabulated data; MDPI Energies 18 (2025) 1638 (doi:10.3390/en18071638, CC BY) models start-up and compares with wind-tunnel data, not opened in this work | Q3 |

No vendor documentation was read or is cited.

## Open questions for the maintainer

**Q1. Write tools for motions and connectors.**
- (a) `edit_case` writes them; `list_features` and `validate_case` explain and check them (D8). No new write tool.
- (b) `define_motion` and `attach_connector` tools that write one object each and return the graph with its diagnostics.
- Recommendation: (a). It is taken here on the standing instruction (no default, golden or scope changes); (b) can be
  added later as a convenience.

**Q2. Where the tables live.**
- (a) Top-level `[motions]` and `[connectors]` (physics of regions, beside `boundaries` and `sources`).
- (b) Under `mesh.` beside `mesh.interfaces` (ADR 0932 Q8).
- (c) Inside each technique's table (`mesh.sliding.motion`, `dynamic_mesh.six_dof`), as today.
- Recommendation: (a). A motion is not mesh topology, and one motion can drive more than one technique. Taken here on the
  standing instruction.

**Q3. The measured validation of a free-running rotor.** This needs a data set this work could not obtain, so it is not
taken (rule 6).
- (a) Cup-anemometer spin-up from a locked rotor (the Risø reports), if their tables hold the time histories.
- (b) Savonius start-up, if an open data set is found.
- (c) No measured validation for now: the closed forms of D10, the sprung flap against the solver's own moment curve, and
  the demonstration. `rotor-spin-up-validation` waits.
- Recommendation: (a) is tried first in that item's registration, and (c) holds until a source is read.

**Q4. Severity of the light-rotor warning (TS104).**
- (a) A warning; the run stops with a located message if the explicit coupling diverges.
- (b) An error under `coupling.scheme = "explicit"` above the bound.
- Recommendation: (a). The bound is an estimate, and an error would block runs that are stable in practice. Taken here.

**Q5. The build tool's extent.**
- (a) Full annulus with an option for one blade passage as a sector with its periodic pair (F-1029).
- (b) Full annulus only.
- Recommendation: (a). The sector halves the cost of every check, and the periodic pair is already scoped. Taken here.

**Q6. The priority line.** The brief puts every item on line 1, whose statement names F-1021 to F-1059 by range with a
budget of 60. This changes priority, so it is listed and not taken.
- (a) Widen line 1 to the new range under the same budget.
- (b) Put the library and case items on line 5 (moving meshes, rotors and coupling) and the MCP items on line 3.
- Recommendation: (a). The maintainer's request ties the solved motion to the region set-up of line 1.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): Q1 (a), motions and connectors are written with edit_case, no new write tool; Q2 (a), top-level [motions] and [connectors] tables; Q3, no measured spin-up source has been read: the validation item tries the Risø reports first and rests on the closed forms and the demonstration until a source is read in its own work (rule 6: the item cannot be done on a source it has not read); Q4 (a), TS104 a warning; Q5 (a), full annulus plus an optional passage sector; Q6 (a), line 1 is widened to the new ids under the same budget of 60 (the maintainer asked for these items as real roadmap tickets on 2026-11-30). The lead mapped adr0942:mesh-build-tools to ADR 0942's item.

Items entered: region-dof-model-and-linear-connectors = F-1062, table-limit-and-brake-connectors = F-1063, controller-connectors = F-1064, motion-source-to-mesh-technique = F-1065, solved-rotation-on-sliding-explicit = F-1066, solved-rotation-implicit-coupling = F-1067, inertia-from-solid-region = F-1068, motions-and-connectors-case-keys = F-1069, solved-motion-on-dynamic-mesh-regions = F-1070, time-varying-rotating-frame = F-1071, motion-history-and-outcomes = F-1072, solid-transient-speed-history-loads = F-1073, flow-speed-history-to-solid-case = F-1074, list-features-motions-and-connectors = F-1075, setup-graph-in-validate-case = F-1076, setup-diagnostics-motion-graph = F-1077, setup-diagnostics-coupling-surfaces = F-1078, setup-diagnostics-mesh-topology = F-1079, setup-diagnostics-solid-rigid-modes = F-1080, setup-diagnostics-time-step-and-frequencies = F-1081, bladed-rotor-mesh-build-tool = F-1082, bladed-blade-solid-mesh-build-tool = F-1083, sprung-flap-in-flow-verification = F-1084, rotor-spin-up-validation = F-1085, bladed-rotor-solved-speed-demonstration = F-1086.
