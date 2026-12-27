# Co-simulation with a structural solver: the participant protocol (F-139; ADR 0256)

rcfd can exchange the displacement of a wall and the fluid force on it with a structural solver, step by step, and iterate
the two to agreement within each time step. Status: a library interface (`rcfd_fv::cosim`) whose calls can also be sent
over the solver service (`rcfd_api::cosim_service`, below), so a participant can run in another process. A flow
case can name a wall as the fluid participant (`[cosim]`) and a solid case as the structure (`[solid]`, a library entry); the
coupled run has no command and no MCP tool yet. The decision records and the measured checks are in
`docs/adr/0256-f139-registration-cosimulation-participant.md` (the protocol) and
`docs/adr/0345-f360-registration-cosimulation-over-the-service.md` (the transport).

**Protocol version: `rcfd-cosim/1`** (the calls of this page as carried by the solver service; see
[Versions](#versions)).

This page specifies the protocol: who sends what, in which units and on which mesh, how a coupling step runs, when it is
converged, and what happens when a participant fails. It is for people who want to connect a structural solver or write a
participant in another program. For the moving mesh the fluid side runs on see [dynamic-mesh.md](dynamic-mesh.md); for the
one-way export of loads to a structural deck see [interchange-formats.md](interchange-formats.md); for the JSON-RPC service
that carries the calls see [service-protocol.md](service-protocol.md).

## Participants and coupler

Two participants and a coupler:

* the **fluid** participant owns the flow and its moving mesh. Its interface mesh is the wall patch: wall points and wall
  faces. In the library this is `cosim::FlowWall` (a `PimpleSolver` on a moving mesh);
* the **structure** participant owns the structure. Its interface mesh is a set of nodes. The mock is `cosim::SprungWall`;
  a finite-element solid is `rcfd_post::solid_coupling::StaticSolid` (ADR 0286): the nodes of one surface set of a
  `rcfd_fem` model, `advance` a static solve under the nodal forces, `checkpoint` and `restore` of its time and
  displacement bit for bit. It has no mass, so against an incompressible flow the added-mass ratio is unbounded: it is for
  mock fluids and quasi-static use, not for a flow solver. `SolidInterface::build_map` builds the map from the set's faces,
  and `solve_face_forces` is the same route without a coupled step (face forces of a fluid solved once, in process).
  A solid with mass is `rcfd_post::solid_dynamic::DynamicSolid` (ADR 0410): the same interface, `advance` the transient
  integrator of `rcfd_fem::transient` (Newmark or generalised-alpha, on either path) over one or more sub-steps with the
  nodal forces held (`Integrator::run_with_force`), `checkpoint` and `restore` of the integrator's state and the held
  forces bit for bit, and `elements` for the map builders. It is checked against mock fluids (an added mass on a piston
  wall, a spring) and against the flow (F-401, ADR 0434, under "Limits and gaps"); with Newmark's method a converged coupled step is the implicit step of the coupled system. A
  fluid whose added mass acts per face excites interface patterns that are not uniform, with slopes of the fixed-point
  map of several hundred on that bar; components of the force below the convergence test are then loosely coupled and
  grow from step to step (ADR 0410 amendment 1). On a non-matching interface the transpose of the map loads the solid
  face with weights `w` that differ from the consistent pattern by a self-equilibrated part; the coupled frequency then
  falls as if the added mass hung on a spring of compliance `w^T K^{-1} w - L/(E A)` in series with the tip (the extra
  static compliance; the cross term with the uniform field vanishes exactly). This predicts the measured change within
  `2.4e-3` of itself for faces of 2 x 2 to 8 x 8 elements. At mass ratio 4 the change is `6.3e-3`, `1.8e-3`, `5.4e-4`
  with the projection and `1.9e-3`, `2.5e-4`, `2.8e-5` with the radial basis of support `3 h` (ADR 0412). The
  projection's weights are not symmetric under the square's axis mirrors: each quadrilateral is split into the triangles
  `(0, 1, 2)` and `(0, 2, 3)` of its corner order, and on a Hex8 face all the diagonals are parallel;
* the **coupler** (`cosim::coupled_step`) owns the mapping between the two interface meshes and the iteration. Neither
  participant sees the other's mesh.

Every call carries plain numbers and text. No call hands a reference into one participant to the other, so each call can
be sent as one request and one reply.

## Calls

| Call | To | Carries | Returns |
| --- | --- | --- | --- |
| describe | both, once | | structure: node coordinates. Fluid: wall point coordinates and the points of every wall face. Both in the reference configuration |
| time | both | | the participant's time |
| checkpoint | both | | nothing; the participant keeps its full state at the current time |
| restore | both | | nothing; the participant is at its checkpoint again, bit for bit |
| forces | fluid | | the force of the fluid on every wall face at the participant's time |
| advance | structure | the step `dt`; one force vector per node, held over the step | the displacement of every node at the new time |
| advance | fluid | the step `dt`; one displacement vector per wall point at the new time | the force of the fluid on every wall face at the new time |

In the library these are the traits `Participant` (`name`, `time`, `checkpoint`, `restore`), `Structure`
(`node_coordinates`, `advance`) and `Fluid` (`point_coordinates`, `face_points`, `forces`, `advance`).

Conventions:

* SI units: metres, seconds, newtons. Vectors are in the global axes of the case.
* A **force** is the force of the fluid on the structure: a total per wall face or per node, not a pressure.
* A **displacement** is measured from the reference configuration that `describe` returned, not from the previous step.
* A checkpoint stays valid until the next `checkpoint`. `restore` may be called any number of times.
* After a failed `advance` a participant may be in any state; the coupler restores it.

## Mapping between the two meshes

The meshes need not match. The coupler holds weights `H` from the nodes to the wall points (`cosim::InterfaceMap`):

* **displacement, structure to fluid:** wall point `p` gets `d_p = sum_i H_pi q_i`. Every row of `H` sums to 1, so a rigid
  translation arrives unchanged (a consistent map). A point whose weights do not sum to 1 is refused when the map is
  built: there is no extrapolation and no default for an unmapped point;
* **force, fluid to structure:** each face force goes in equal shares to the face's points, and from each point to the
  nodes with the point's weights. This is the transpose of the displacement map taken to the faces (a face's displacement
  being the mean of its points), so the resultant force and the work are the same on both meshes: `sum_i f_i . q_i = sum_f
  F_f . d_f` for any displacement, to rounding (a conservative map).

`cosim::piecewise_linear_rows` builds `H` for nodes on a line with a linear displacement between them; with one node the
wall is a rigid segment. Any other weights can be passed to `InterfaceMap::new`.

### Weights built from the two interface meshes (F-362; ADR 0263)

Opt-in, `cosim::InterfaceMap::build(nodes, elements, points, face_points, &settings)` (or `cosim::interface_rows` for the
rows alone) builds `H` from the structure's interface mesh (its nodes and **elements**: 1 to 4 node indices each, a point,
a segment, a triangle or a quadrilateral, which is split into two triangles) and the fluid's (wall points and faces). For a
transport this means that `describe` of the structure also returns its elements: `Structure::elements` (a provided method,
empty by default; ADR 0380) is carried by `cosim.describe` and returned by `RemoteStructure::elements`, so the coupler
builds the map from the proxies. Three methods, `cosim::MapMethod`:

* **nearest-element projection** (`MapSettings::projection(max_distance)`): a wall point gets the barycentric weights of
  its nearest point on the nearest structural element. On a curved wall the two meshes are different facetted surfaces and
  a wall point lies off the structural facets (by up to the sagitta `h^2/(8 r)`); the default offset correction then adds
  the smallest correction on the ring of elements around the nearest one that makes the row reproduce the point's own
  coordinates. Some weights become slightly negative. `Projection { correct_offset: false }` keeps the plain weights
  (non-negative, one element), which reproduce translation but not rotation on a curved wall;
* **radial-basis interpolation** (`MapSettings::radial_basis(support, max_distance)`): Wendland's compactly supported
  function `(1 - r/rho)^4 (4 r/rho + 1)` with a polynomial of degree 1 in the directions the nodes span (on a planar
  structure the two in-plane ones, on a line one), solved densely by Cholesky factorisations (no linear-algebra crate). A
  support of three times the longest element edge is the documented choice; the report gives an estimate of the condition
  number of the kernel matrix (about 10 to 100 at that support). Rows are dense (one weight per node): meant for interface
  meshes of up to a few thousand nodes.
* **bilinear projection** (`MapSettings::bilinear_projection(max_distance)`, `MapMethod::BilinearProjection`; F-504,
  ADR 0414): the projection with the same nearest element, offset correction and unmapped policy, but on a quadrilateral
  the nearest point of its bilinear patch (Newton's method from the centre, or the nearest edge point) and the bilinear
  shape functions there instead of the split into two triangles. Its weights keep all eight symmetries of a square face
  (to `1e-15`), equal the bilinear evaluation of ADR 0412 to `1e-15` on flat faces, and give 0.34 to 0.53 of the
  projection's extra compliance on the 3:2 walls of F-502 (frequency change `2.2e-3`, `8.2e-4`, `2.8e-4` for faces of
  2 x 2, 4 x 4, 8 x 8 elements, within `6.6e-4` of the static-compliance prediction). The default projection is unchanged.
  On a face small against its distance from the origin the search ends at the rounding of the coordinates; until F-1437
  ([ADR 1569](adr/1569-f1437-registration-the-bilinear-map-keeps-its-foot-at-the-rounding-floor.md)) such a point could be put on the
  nearest edge instead.

Why the polynomial and the correction: a rigid motion displaces a point by an affine function of its position, and a map
with one weight per (point, node) reproduces every affine function, so every rigid translation and rotation, exactly when
each row sums to 1 **and** reproduces the point's coordinates (`sum_i H_pi x_i = x_p`). The same two properties make the
transposed force map conserve the resultant and the moment (about any point, with each face force acting at the mean of
its points); the work is conserved by the transpose for any weights. Measured (ADR 0263) on a planar and a cylindrical
wall with non-matching meshes: rigid motion and the balances to `1e-15` or better with both methods; without the offset
correction the cylinder's rotation is off by `5e-3` and the moment by `1e-4`.

**Unmapped points.** A wall point farther than `max_distance` (metres, no default: above the largest gap between the two
discretisations of one surface, below the distance to another wall) from the structure is outside it. With
`Unmapped::Refuse` (the default) the build fails with a message naming the point, its coordinates and its distance; with
`Unmapped::Nearest` the point moves with its nearest structural point (translation and resultant still exact, the moment
changes by the force on such points times their offset). `cosim::MapReport` lists every point's distance, the outside
points, the largest coordinate defect (non-zero only where the structure cannot represent a point's offset, for example a
line of nodes and wall points beside it) and the condition estimate.

On the model problem of ADR 0256 the projection gives the piecewise-linear rows (to `1e-16`) and the same frequencies;
the radial basis shifts them by `-5.2e-4` (mode 0) and `+1.9e-4` (mode 1): its displacement between the nodes is smoother.

## One coupling step

Both participants cover the same window `[t, t + dt]`; `dt` is the coupling time step and the coupler's argument. A
participant may take smaller steps of its own inside the window.

1. The coupler checks its settings and that both participants are at the same time, then sends `checkpoint` to both.
2. Predictor: `forces` from the fluid, mapped to the nodes: `f`.
3. Iteration `k`: (from the second on, `restore` both) the structure advances with `f` and returns the node
   displacements; they are mapped to the wall points; the fluid advances with them and returns the face forces; they are
   mapped to the nodes: `ft`. The residual is `r = ft - f`.
4. Converged when `|r| <= tolerance x max(|ft|, force_scale)`, with Euclidean norms over all components of all nodes.
   `force_scale` is a floor in newtons so that a force passing through zero does not demand an impossible relative
   accuracy. The step then stands as it is: the structure moved under `f`, the flow followed that motion, and the flow's
   force is `f` within the tolerance.
5. Otherwise `f` becomes `f + w r` and the iteration repeats, up to `max_iterations`. `w` is a fixed factor or Aitken's
   dynamic factor, `w_k = -w_{k-1} r_{k-1} . (r_k - r_{k-1})/|r_k - r_{k-1}|^2`, restarted every step from its `initial`
   value.
6. At the cap without convergence: with `AtCap::Stop` (the default) both participants are restored and the step is an
   error; with `AtCap::Keep` the last iterate is kept and reported with `converged = false`.

To repeat a finished step (with another `dt`, for instance), send `restore` to both and step again.

With `max_iterations = 1` the step is the loose (explicit) coupling: one pass, the structure advanced with the flow's
force of the previous time.

## Failure

A participant fails when its call returns an error, an array of the wrong length or a non-finite value, or when it
reports a time other than `t + dt` after `advance` (within `1e-9 dt`). The coupler then sends `restore` to both and returns
`cosim::CouplingError` with the participant's name (or `coupler`), the time at the start of the step, the iteration and
the participant's message, for example:

```text
co-simulation: 'structure' at t = 0, iteration 2: injected failure of the structural solver
co-simulation: 'coupler' at t = 0, iteration 5: the coupled iteration did not converge in 5 iterations (...)
```

After an error both participants are at the start of the step, bit for bit, and the caller may retry or stop. Invalid
settings, a non-positive `dt`, a map that does not fit the participants and participants at different times are refused
before anything is touched.

## Over the solver service (`rcfd-cosim/1`)

The calls above can be sent to a participant in another process through the JSON-RPC service
([service-protocol.md](service-protocol.md), version 1.1; ADR 0345). Opt-in: nothing is hosted unless a program asks.

**Hosting.** The program that owns a participant hands it to a `Service` and lets the service listen:

```rust
use rcfd_api::service::{Service, ServiceConfig};

let service = Service::new(ServiceConfig::default());
service.host_structure("structure", move || Ok(Box::new(sprung_wall)))?;   // or host_fluid("fluid", ...)
let server = service.serve_tcp("127.0.0.1:0")?;                            // server.addr is the address
```

The closure builds the participant on a thread of its own, where every call for it is applied, one at a time in the order
the requests arrive (so a participant need not be `Send`; `FlowWall` is not).

**From a case** (F-444, ADR 0380). A case with the optional table `[cosim]` names a moving wall patch as the fluid
participant, and `rcfd serve --cosim <case>` hosts it (under the name `cosim.participant`, default `fluid`) before it
listens:

    rcfd serve --addr 127.0.0.1:7878 --cosim wall.toml

The case is an incompressible `piso` or `pimple` case with nothing else to advance (no turbulence, energy, scalars,
dynamic mesh and so on: each is refused by name). Its mesh is the reference configuration; the flow starts at rest on that
mesh moved by `cosim.initial_displacement` (three numbers per wall point, in the order of `describe`, which only the
coupler can compute when the initial wall comes from the structure, as `H q_0`), and every `advance` moves the wall,
smooths the interior (`cosim.patch` prescribed, `cosim.fixed_patches` fixed, every other patch sliding;
`smoothing_method`, `smoothing_exponent`, `smoothing_tolerance` as `dynamic_mesh.smoothing`) and makes one flow step. The
keys are listed in [case-schema.md](case-schema.md). Without the table nothing changes; `rcfd run` refuses a case with it.
In a program the same is `rcfd_api::cosim_case::host(&service, &case)`, or `fluid_from_case(&case)` for the participant
in-process. On the model problem of ADR 0256 the participant served this way, driven by the mock structure in a third
process, gives the displacements of the in-process run bit for bit over 650 steps.

**With a solid case** (F-404, ADR 0307). The table `[solid]` beside `[cosim]` names a solid case file and its surface set;
`rcfd_api::solid_coupled::run_coupled_file(path)` builds both participants in this process and runs `coupled_step` over the
steps of the solid case's `[transient]`. It returns the displacement of the interface nodes after every step and a report with
the time, the iterations and the residuals of every step. Such a case is not hosted for another structure. Keys:
[case-schema.md](case-schema.md#a-flow-case-coupled-with-a-solid-case-solid-f-404-adr-0307).

**Driving.** `rcfd_api::cosim_service::RemoteStructure` and `RemoteFluid` implement the traits `Structure` and `Fluid` by
sending each call as one request, so the coupler is the same `cosim::coupled_step`, with one or both participants remote:

```rust
use rcfd_api::cosim_service::{RemoteSettings, RemoteStructure};

let mut structure = RemoteStructure::connect(address, "structure", RemoteSettings::default())?;
let step = coupled_step(&mut fluid, &mut structure, &map, dt, &settings)?;
```

**Methods.** One JSON object per line (JSON-RPC 2.0), one reply per request. `participant` is the name the participant is
hosted under, `lease` the number that `cosim.open` returned.

| Method | Parameters | Result |
| --- | --- | --- |
| `cosim.list` | | `{protocol, participants: [{participant, kind, name}]}` |
| `cosim.open` | `participant` | `{protocol, lease, kind, name, time}` |
| `cosim.describe` | `participant`, `lease` | a structure: `{kind, name, nodes}` and `elements` when it gives some; a fluid: `{kind, name, points, faces}` |
| `cosim.time` | `participant`, `lease` | `{time}` |
| `cosim.checkpoint` | `participant`, `lease` | `{time}` |
| `cosim.restore` | `participant`, `lease` | `{time}` |
| `cosim.forces` | `participant`, `lease` (a fluid) | `{forces, time}` |
| `cosim.advance` | `participant`, `lease`, `dt` and, for a structure, `forces`; for a fluid, `displacements` | a structure: `{displacements, time}`; a fluid: `{forces, time}` |

`nodes`, `points`, `forces` and `displacements` are arrays of `[x, y, z]`, `elements` an array of arrays of 1 to 4 node
indices (from 0, into `nodes`), `faces` an array of arrays of point indices
(from 0, into `points`), `time` and `dt` numbers; units and conventions as above. `kind` is `fluid` or `structure`; `name`
is the participant's own name, the one a coupling error carries. `protocol` is `rcfd-cosim/1`. For example:

```text
{"jsonrpc":"2.0","id":7,"method":"cosim.advance","params":{"participant":"structure","lease":1,"dt":0.01,"forces":[[0.012,0,0],[0.024,0,0]]}}
{"jsonrpc":"2.0","id":7,"result":{"displacements":[[0.0029,0,0],[0.0026,0,0]],"time":0.01}}
```

**Numbers.** A real number is a JSON number. rcfd writes the shortest decimal text that reads back as the same binary64
value and reads with a correctly rounding parser, so every finite value crosses bit for bit, and a run with a participant
in another process gives the same bits as the in-process run (ADR 0345). A participant written with another JSON library
keeps this only if that library round-trips binary64. JSON has no text for a non-finite number: a participant that
returns one is answered with the error 1005.

**Errors** (codes of the service): `-32602` a missing or malformed parameter; `1006` no participant of that name; `1002` a
lease that is not the current one, or a call that does not belong to the participant's kind (`cosim.forces` to a
structure); `1005` the participant returned an error, `error.message` being its message unchanged. After a failed
`advance` the service does not restore the participant; the coupler does.

**The lease.** `cosim.open` returns a number that grows with every `open` of that participant, and every other call must
carry the current one. The participant's state and its checkpoint live in the service, not in the connection, so a new
connection finds both; the lease makes sure that a request of an old connection, still waiting in a buffer, is refused
rather than applied after the participant has been restored over the new one. It also means one coupler per participant:
a second `open` takes the participant over.

**A dropped connection.** A proxy whose call meets an input-output error, an end of stream, a time-out
(`RemoteSettings::call_timeout`, default 120 s) or a reply that does not answer the request marks its connection as lost
and returns an error naming the method and the address. From then on every call fails at once, except `restore`, which
connects again once (`connect_timeout`, default 5 s), takes a new lease and restores the participant. Since the coupler
answers a failed call inside the iteration with `restore` on both participants, a connection dropped in the middle of a
step ends the step with the usual located error and both participants at the start of the step, whether the lost request
was never received, was applied, or is still being computed (the `restore` waits behind it):

```text
co-simulation: 'structure' at t = 0, iteration 2: the connection to 127.0.0.1:52144 was lost during cosim.advance: the service closed the connection
```

The caller may then step again over the new connection. If the connection drops between two steps, the next step fails
before its iteration (iteration 0) with nothing advanced and nothing to restore; `reconnect()` on the proxy opens a new
connection. If the participant's process is gone, the reconnection fails and the error says so ("... and the restore
failed: could not connect to ..."); the participant that is still there is restored.

## Why relaxation is needed, and how to choose it

An incompressible fluid answers a wall acceleration at once with a pressure proportional to it: the fluid acts on the
structure as an added mass. If the structure is advanced with a force `f` and the flow then returns `ft`, a change of `f`
changes `ft` by minus half the added-mass to structural-mass ratio (for the pairing used here: a structure advanced with
a constant force, a flow step whose wall velocity is the displacement over the step). So:

* the plain iteration (`w = 1`) diverges when that ratio exceeds 2 for any mode of the wall, whatever the time step. The
  loose coupling grows from step to step for the same reason;
* a fixed factor converges when `w < 2/(1 + ratio/2)` for the largest ratio. `fsi::relaxation_from_added_mass(M, m_a) =
  2M/(2M + m_a)` removes the heaviest mode in one iteration and is a safe start;
* Aitken's factor started from that value adapts to the other modes.
* Opt-in, `fsi::Relaxation::LeastSquares { initial, filter }` (`CouplingSettings::least_squares(initial)`) replaces the
  factor by the least-squares quasi-Newton update of ADR 0261: after a first update relaxed with `initial`, the next force
  is the flow's force corrected by the combination of the step's earlier output differences whose residual differences
  best cancel the current residual (a difference column nearly dependent on newer ones, below `filter` of its norm, is
  dropped; nothing is carried from one step to the next; `fsi::strong_step` refuses it).

Measured on the model problem of ADR 0256 (a sprung wall with six nodes at the end of a channel, mass ratios 4 and 0.5
for its two lowest modes, tolerance `1e-8`): Aitken 7 to 10 iterations per step (mean 8.8); the fixed factor 1/3 takes 30;
the plain iteration multiplies the residual by 2.0 per iteration; the loose coupling passes ten times the initial
amplitude at step 27.

## The fluid participant's force

`FlowWall` returns for every wall face the pressure and viscous load `rho [p_f S_f - nu ((grad u)_f + (grad u)_f^T) .
S_f]` (`sixdof::patch_face_forces`). Its wall pressure is evaluated with the pressure gradient that the moving wall
prescribed to the flow step (`fsi::WallPressure::PrescribedGradient`, ADR 0252), which is second order in the cell size.
The default evaluation of the rigid-body force (`patch_force_moment`) is first order on such a wall (a quarter cell
short); it can be selected with the field `wall_pressure`. The gradient of the last flow step belongs to the
participant's state and is saved and restored with it.

The caller gives `FlowWall` the function that turns wall-point displacements into the positions of all mesh points (the
smoothing). It stays inside the participant.

### A wall on a turning rotor zone

`cosim::RotorWall` (F-1045, ADR 1568; library only, no case key) is the fluid participant whose wall belongs to the rotor of a
sliding pair, which turns as prescribed while the structure moves the wall. The structure lives in the rotor frame: a wall
point `X` of the rotor at angle 0 is at `O + R(theta) (X - O + d)`, so give the displacement `d` in rotor components, and
the forces come back in rotor components, turned by `-theta`. The participant adds no Coriolis or centrifugal force of the
structure. It takes what `motion_mesh::DeformingRotorJoin` takes: the full annulus, implicit Euler, laminar flow.

## Example

```rust
use rcfd_fv::cosim::{coupled_step, piecewise_linear_rows, CouplingSettings, Fluid, FlowWall, InterfaceMap, SprungWall};
use rcfd_fv::fsi::relaxation_from_added_mass;

// flow: a PimpleSolver on the mesh of the initial wall; reference: the undeformed mesh; smooth: wall displacements -> points
let mut fluid = FlowWall::new(flow, "xmin", &reference, rho, nu, Box::new(smooth))?;
let mut structure = SprungWall::new(nodes, [1.0, 0.0, 0.0], masses, springs, initial_displacements)?;
let rows = piecewise_linear_rows(&node_y, &wall_point_y)?;
let map = InterfaceMap::new(rows, node_y.len(), fluid.face_points())?;
let mut settings = CouplingSettings::aitken(relaxation_from_added_mass(wall_mass, added_mass));
settings.force_scale = largest_spring_force;
for _ in 0..steps {
    let step = coupled_step(&mut fluid, &mut structure, &map, dt, &settings)?;
    // step.iterations, step.residuals, step.node_displacements, step.face_forces
}
```

The test file `crates/rcfd-fv/tests/cosim_f139.rs` holds the complete set-up.

## Prescribed mode of the wall (energy method)

`rcfd_post::solid_aerodamp::drive_wall_mode` (F-1050, [ADR 1265](adr/1265-f1050-registration-energy-method-for-a-general-wall-mode.md))
drives a fluid participant without a structure: the wall moves in a mode shape given per wall point, real or complex
(`WallMode`), and the generalised force on that shape and on any further ones is recorded. The first harmonic of the
periodic response gives the added mass, the damping and the work per cycle. With `cosim_case::fluid_from_case` the wall
patch, the fixed patches and the smoothing of the interior are those of the table `[cosim]`. There is no case key or
command for it.

* The implicit Euler step adds a damping ratio `tan(w dt)/2` times the fluid's share of the modal mass. Remove it by the
  extrapolation `2 Z(dt/2) - Z(dt)` of the impedance from two runs.
* Where `nu dt/dy^2` at the wall exceeds about 3, use `solver.consistent_correctors.enabled = true` with `solver.n_outer = 8`
  ([dynamic-mesh.md](dynamic-mesh.md)); the default step diverges there.
* In unbounded fluid the start decays slowly: ask for periodicity within about `1e-4` after five cycles, not `1e-6`.
* For a curved wall that moves along itself, such as a turning cylinder, set `fluid.wall_stress = WallStress::WallVelocity` before
  the first step (F-1246, [ADR 1305](adr/1305-f1246-registration-the-wall-stress-of-a-wall-moving-along-itself.md)). The load then
  takes the velocity gradient along the wall from the wall's points; the default takes it from the wall cell, an error of first
  order in that cell. The flow is the same. On a curved wall that translates or rests keep the default: on a coarse mesh its
  errors partly cancel. The case key is `solver.wall_loads.stress = "wall_velocity"` (F-1271, [case-schema.md](case-schema.md)); it
  also acts on body motions, force reports and the wall shear of the output files. On a mesh whose wall cells the motion skews, add
  `solver.wall_loads.cell_offset = "corrected"` (F-1447): without it a wall that turns gets a false shear that no finer mesh takes away.

## Aerodynamic damping per mode and operating point

`rcfd_post::aerodamp_points::run_points` (F-1052, [ADR 1567](adr/1567-f1052-registration-aerodynamic-damping-per-mode-and-operating-point.md))
runs the energy method over a list of operating points (inflow speed, rotation speed) and modes. At every point it advances the flow
with the wall at rest until the wall forces settle, keeps that state, checks that every mode starts from its bits, and drives
the mode. It works with any fluid participant. `rcfd_api::aerodamp_case::run_case_points` does the same from a flow case with the
table `[cosim]` and the mapped modes of `mode_wall`, and sorts the shapes into the order of the fluid's wall points.

| Result | Meaning |
|---|---|
| `added_mass`, `stiffness`, `damping` | `Q_p/(w^2 q0)`, `-Q_p/q0`, `-Q_q/(w q0)`: the first two are the same force read in two ways, never add both |
| `work_per_cycle` | work of the fluid on the structure, `pi q0 Q_q`; **negative is stable** |
| `work_by_faces` | the same work summed from forces and displacements, without the fit; compare the two |
| `damping_ratio`, `omega_effective` | with the modal mass plus the added mass |
| `step_damping_estimate` | the part of `damping_ratio` that the implicit Euler step adds, about; it is **not** subtracted |
| `step_share_estimate` | that part over `damping_ratio`. **At 0.8, four fifths of the value come from the time step and not from the flow**. It counts the added mass alone and can be too low (0.03 for a true 0.13 in the demonstration of ADR 1575): extrapolate |
| `flagged` | the flow changes the frequency by more than `frequency_tolerance` (default 1 %): do not trust the row, solve the coupled problem |

* A base state that does not settle ends the point; a force that does not repeat within `periodic_tolerance` ends the mode. Both
  messages give the change.
* `with_harmonic_index` makes the shape of a bladed wall whose blade `j` moves with the phase `2 pi k j/N`.
* **Take the damping from the extrapolation, not from a single run.** `rcfd_post::aerodamp_extrapolation::run_point_extrapolated` and
  `rcfd_api::aerodamp_case::run_case_points_extrapolated` (F-1440) drive every mode at `N` and at `2 N` steps per cycle from one
  base state and give `2 Z(2N) - Z(N)`, three times the cost of a single run. `step_share` in their result is the share of the
  damping ratio at `N` steps that came from the time step. What is left is of second order in the step.
* A rotation speed needs a rotating frame in the case (below); `aerodamp_case::flow_at` sets its speed. Without one it is refused.
  There is no command for the driver.

### At a rotation speed

A case with `[cosim]` takes one source, a `rotating_frame` over the whole mesh at constant speed (F-1440,
[ADR 1575](adr/1575-f1440-registration-the-cosimulation-fluid-in-a-rotating-frame.md)):

    [motions.spin]
    kind = "prescribed"
    axis = [0.0, 0.0, 1.0]
    angular_velocity = 200.0

    [sources.frame]
    type = "rotating_frame"
    motion = "spin"
    laboratory_walls = ["casing"]

    [cosim]
    patch = "blades"
    fixed_patches = ["casing", "hub", "inlet", "outlet"]

* **Displacements, mode shapes and loads are in the components of the turning frame**, also over the service. The wall's velocity is
  that of its vibration alone; do not add `W x r`. The flow holds the Coriolis and centrifugal terms of the fluid. Those of the
  structure, and its stiffening by the rotation, belong into the structure or its modes.
* `flow_at` writes the operating point's speed at the frame's key and makes the inflow uniform in the laboratory: in the frame it is
  `U e - W x r`. The inflow must be along the axis. A casing at rest is named in `laboratory_walls`; a wall velocity written by hand
  for one speed is refused when the point has another.
* Set `solver.non_orthogonal_correctors = 1`. The moving wall skews the mesh, and without a corrector the frame's terms do not
  cancel against the pressure on skewed faces: 2 % of the force in ADR 1575, on every grid.
* At speed 0 the frame is left out and the results have the bits of the case without it.
* Refused by name: any other source, a frame on a part of the mesh, a speed that changes in time, a laboratory wall that is not in
  `fixed_patches`, a velocity expression that changes in time or is on a patch that is not fixed, and the table `[solid]`.

## Aeroelastic stability table

`rcfd_post::stability_table::stability_table` (F-1053, [ADR 1577](adr/1577-f1053-registration-aeroelastic-stability-table-and-the-zero-crossing.md))
joins the tracks of a Campbell table (`TrackedMode::of`, `of_whirl`) with the results of `run_points` at the same operating points.
Give the driven mode the name of the `TrackedMode`. `write_beside` writes three files next to the Campbell file, which is not changed:

| File | Content |
|---|---|
| `<stem>_stability.csv` | one row per mode and operating point: frequency, `zeta_s` (yours, else 0 and "not stated"), `zeta_a`, `zeta = zeta_s + zeta_a`, `W`, `k_a`, `w_eff`, marks |
| `<stem>_onset.csv` | per mode, the speeds where `zeta` changes sign; `positive to negative` is the onset of flutter |
| `<stem>_stability.json` | both |

**Use `stability_table_extrapolated` with the results of `run_point_extrapolated` or `run_case_points_extrapolated`** (F-1448,
[ADR 1584](adr/1584-f1448-registration-stability-table-with-the-measured-step-share.md)). It takes three times the flow time and
settles what a single run leaves open: how much of the damping the time step made.

| | Single runs, `stability_table` | Two steps, `stability_table_extrapolated` |
|---|---|---|
| `zeta` | contains the damping of the time step | is without its first order |
| Share of the step | `zeta_step_estimate`, rough | `zeta_step_measured`, and `zeta_step_from` = `measured` in every row |
| Beside `zeta` | `zeta_without_step` | `zeta_single_run`, what the run at `N` steps alone says |
| Mark | `SIGN_FROM_TIME_STEP`: the sign is in doubt | `SINGLE_RUN_HAS_OTHER_SIGN`: `zeta` has the right sign up to the second order of the step |
| Files | as above | the same names with `_extrapolated` |

* **Mark `SIGN_FROM_TIME_STEP`** (single runs)**:** without the estimated damping of the time step the row would have another sign. Do not read it as
  stable or unstable; extrapolate. The onset without that share stands beside the onset.
  The estimate is rough: it reads the whole in-phase force as added mass, which is far too much at a low reduced frequency. A row
  without the mark is no proof either. Never dismiss an onset because its rows are marked or because `zeta_without_step` has none:
  on Theodorsen's pitching section, which has no error of the time step at all, every unstable row is marked.
* An onset is interpolated between two neighbouring points along one speed, with the other one equal, and never beyond them. Refine
  the points around it: the error falls with the square of their distance. A point without a result is not bridged.
* A mode is refused, with the speed, where its tracking breaks (modal assurance not above 0.9), where the part loses its stiffness,
  where the Campbell table lacks the speed, and where the driver ran at another frequency than the track.
* Where both speeds change together, as on the operating line of a turbine or a fan, name the line: `table.along(&Schedule { .. })`
  takes points of the table with a rising parameter of your choice (wind speed, power) and gives the crossings along it, with the
  parameter, both speeds and the frequency there. The points are joined by straight segments: place one at every knee of the line.

## Limits and gaps

* Over the service: one coupler per participant; no authentication or encryption (use the loopback interface or a trusted
  network); only a fluid participant is built from a case (one per `rcfd serve`, the flow alone, the initial wall as a
  list of numbers); a structure is hosted by a program; a call that outlasts the time-out counts as a lost connection; a
  participant process that died is not restarted.
* One wall and two participants. No simultaneous update of several participants.
* The structural solver of the repository (`DynamicSolid`, ADR 0410) has been connected to the flow (F-401, ADR 0434): the
  elastic bar closing a channel of incompressible fluid, `FlowWall` with the prescribed wall gradient, coupled by
  `coupled_step` at mass ratios 0.5 and 4 from a static release. Aitken's factor and the least-squares update converge to
  `1e-6` in 3 iterations per step on the matching wall; on a 3:2 wall with the bilinear projection the least-squares update
  needs 4 to 7 and Aitken's factor 5 to 12, so the least-squares update is the better choice for a non-matching wall; the first
  coupled frequency is the discrete model of the pairing (the Newmark bar with the plug force
  `-m_a (u_{n+1} - 2 u_n + u_{n-1})/dt^2`, a lag of one step) to `4e-7`, and the root of `k L tan(k L) = rho_s L_s/(rho_f
  L_f)` to `1.1e-3` at `T/100`; the fluid's work on the interface is the change of the solid's energy to `5e-6` of it over
  ten periods; the loose coupling grows by about 14 per step at ratio 4. Against a real column the patterns of the force that
  are not uniform have slopes far below 1 (their added mass is that of the local flow, about `rho_f W/pi` per area, not the
  column's), so they stay at rounding on the matching wall (`1e-9` of the force) and decay with the motion on the 3:2 wall
  (at most `9e-4`), unlike the per-face mock of ADR 0410 amendment 1. The fluid mesh of that case follows the axial component of the interface only (`rcfd_post::solid_fsi::ChannelMotion`,
  a straight channel); the coupled pair damps the motion through the lag of the flow step (the energy falls to 0.027 of its
  value in ten periods at ratio 4). The earlier mock structures (`SprungWall`, `StaticSolid`) remain for the protocol's own
  tests.
* Mapping by given weights or by the builders of ADR 0263 (brute-force nearest-element search, dense radial-basis
  rows): no sparse or partitioned radial basis for large meshes, no rotational degrees of freedom of shells or beams, no
  mortar or mass-matrix map; the map is built once on the reference configurations.
* Fixed, Aitken and least-squares updates only (no reuse of earlier steps): no ramping of the load, no extrapolated predictor (the
  predictor is the flow's force at the start of the step).
* The fluid side is the incompressible PISO/PIMPLE step with implicit Euler on a moving mesh, with its limits
  ([dynamic-mesh.md](dynamic-mesh.md)). Side walls that a transverse flow must not cross need the `Symmetry` velocity
  condition; a zero-gradient velocity condition leaves their flux free.
* Tested for a wall moving along its normal with rectangular faces. Heat transfer across the interface is not exchanged.

## Versions

* `rcfd-cosim/1` (ADR 0345, with service protocol 1.1): the calls describe, time, checkpoint, restore, forces and advance
  of ADR 0256 as the methods `cosim.describe`, `cosim.time`, `cosim.checkpoint`, `cosim.restore`, `cosim.forces` and
  `cosim.advance`, with `cosim.list` and `cosim.open` (the lease). Before it the calls existed in-process only
  (`rcfd_fv::cosim`, ADR 0256), unversioned; the in-process traits are unchanged.
* `rcfd-cosim/1`, addition of ADR 0380 (F-444): the member `elements` of the reply of `cosim.describe` for a structure
  that gives elements (`Structure::elements`, a provided method returning none by default), so that the map builders of
  ADR 0263 run on the coupler's side (`InterfaceMap::build` with `RemoteStructure::elements`). A reply without elements is
  unchanged.

A change that an existing participant or coupler would not understand (a renamed member, another unit or sign, a call
with another meaning) gets a new identifier `rcfd-cosim/2`; an added method or an added member of a reply does not.

## Where to go next

* [dynamic-mesh.md](dynamic-mesh.md): the moving-mesh step and the rigid-body coupling.
* [interchange-formats.md](interchange-formats.md): the one-way export of pressure, temperature and heat-flux loads.
* [service-protocol.md](service-protocol.md): the solver service that carries the calls.
