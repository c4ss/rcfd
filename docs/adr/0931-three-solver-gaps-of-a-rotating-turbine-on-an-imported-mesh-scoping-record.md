# ADR 0931: Three solver gaps of a rotating turbine on an imported mesh: shells with layups in the solid case, rotation with a deforming fluid mesh, turbulence on sliding meshes (scoping record)

Status: RECORDED 2026-11-30, a scoping record. It registers no check and enters no item: it states three gaps with their
evidence in the code, proposes twelve items with their dependencies, acceptance texts, phases and lines of the priority
statement, and lists the questions of scope for the maintainer. The lead assigns the F ids and applies the items from
`docs/roadmap/scope/0931.json`; each item's own registration fixes its limits before any code.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead, on branch `scope-0931-solver-gaps` at
main d4770c33. It follows `docs/process/agent-rules.md` (version 6) where they apply to a record (rules 4, 6, 9, 11 and
18); rules 1, 2, 7, 8 and 14 to 17 apply to the registrations of the items, not to this file.

## The maintainer's request

A rotating wind turbine, CFD and FEA, on a mesh the user imports, including a coupled run that shows flutter and the
stress and strain of the blade. The research report `E:/projects/cfd/reports/Flexible mesh import for MCP.md` (outside the
repository; its notes in `E:/projects/cfd/research_notes/Flexible mesh import for MCP/`) separates two kinds of work: the
setup layer (named regions in place of generator names, the MCP tools that inventory and assign them), which ADR 0932
scopes, and solver work that no setup change can supply. The maintainer asked for three of the latter to be scoped here:

1. shells with layups in the solid case file and a mixed surface and volume Gmsh import for them;
2. a rotor zone that turns while its wall surfaces deform, in one run, on an imported mesh;
3. turbulence on sliding meshes.

What this record does not scope: the region inventory, `define_region`, `validate_case` and the replacement of the
generator checks by declared regions (ADR 0932, "the region-setup items of ADR 0932" below); the flutter frequency of a
coupled blade (ADR 0933, scoped beside this one); the `[solid]` table of the flow case (F-404) and the co-simulation
participant hosted by `rcfd serve` (F-444); overset in the case tree (F-312, F-313); MRF on a bladed zone (the
surface-of-revolution rule of `crates/rcfd-api/src/sources.rs`, which the report calls solver work and which remains
unscoped).

## The gaps, with their evidence

Line numbers are those of main d4770c33.

### Gap 1: shells, beams and layups cannot be reached from a solid case file

- The library has them. `crates/rcfd-fem/src/mesh.rs:17-35` lists `Beam2`, `Shell4` and `Shell3` beside the solids, and
  `BlockProperty::Shell`, `BlockProperty::Layup` and `BlockProperty::Beam` (`mesh.rs:345-378`). The laminate
  (`crates/rcfd-fem/src/laminate.rs:1-17`) gives the layup stiffness, ply stresses and failure indices (F-428), the body loads
  and pre-stress of a layup (F-591) and the torque-free centrifugal term (F-709). Shells are on the rotating and cyclic paths
  (F-628, F-647), on the linear dynamic paths as opt-ins (F-630) and in the solid output (F-521).
- The case file does not reach them. The mesh section of `crates/rcfd-api/src/solid_case.rs:181-227` offers `source =
  generator | file`, `generator = box | fan_blade` and `element = hex8 | tet4 | tet10`; the words shell, layup and beam do
  not occur in the schema, and the only `thickness` keys (`solid_case.rs:110`, `:141`) belong to the fan design.
  `docs/solid-case-file.md` documents no shell, beam or layup key.
- The import refuses anything but one solid shape. `solid_case.rs:1189-1208` reads a `.msh` with `rcfd_io::gmsh::read_file`
  into the finite-volume `Mesh` and converts it with `rcfd_fem::convert::from_mesh`, which takes all-tetrahedra or
  all-hexahedra meshes only and refuses prisms and pyramids (`crates/rcfd-fem/src/convert.rs:9-10`, `:113-114`, `:145-166`).
  Surface elements of the file become boundary patches and so surface and node sets, never shell elements.
- Mid-edge nodes are dropped. The Gmsh reader keeps the corner nodes of every element
  (`crates/rcfd-io/src/gmsh.rs:3-4`, `:148-157`: types 11 and 17 map to 4 and 8 corners). Tet10 is reached only by
  `quadratic = true`, which regenerates straight mid-edge nodes (`solid_case.rs:1203-1207`), so a curved quadratic mesh loses
  its curvature.
- The ply angle has no reference the user can give. A ply's angle is measured from the element's first axis `e_1`
  (`laminate.rs:4-6`), and `e_1` lies along the first projected edge of the facet (`crates/rcfd-fem/src/shell.rs:5-7`): it
  depends on the node order the mesher chose, so a layup on an imported blade has no defined fibre direction.
- There is no wedge or pyramid element in `rcfd-fem` (`mesh.rs:17-35`), so a prism cannot be taken even if the importer
  kept it.

Existing items around it, not duplicated here: F-688 (the case key of the shell temperature gradient: it needs a shell in
the case file, so it should follow the shell sections below), F-982 (shells on the linear dynamic paths by default), F-983
(random response and harmonic stress of shells), F-426 (shell and beam joints to solids, partial), F-541 and F-1019/F-1020
(Shell3), F-625 (the Beam2 warping key). Beams in the case file are not scoped here: a beam blade is a reference line with
section tables, not a mesh import (report notes, `wind_turbine_requirements.md`, line 68), and the request names shells.

### Gap 2: a turning rotor zone and a deforming mesh are each refused with the other

- Sliding is bound to two generators. `crates/rcfd-api/src/sim/sliding.rs:31` and `:34` name them, and `:103-109` refuses
  a mesh file and every other generator. Rotation is about `+z` through the origin (`sliding.rs:40`).
- Sliding refuses a dynamic mesh: `sliding.rs:119-121` (these checks run as part of the dynamic-mesh checks,
  `dynmesh.rs:389-390`).
- The two kernels exist apart: the swept-volume GCL of an arbitrary point motion (`crates/rcfd-mesh/src/motion.rs:1-20`),
  the displacement-diffusion smoothing of F-063 and F-290 (`crates/rcfd-fv/src/smoothing.rs:1-14`), and the sliding step
  (`crates/rcfd-fv/src/pimple/moving.rs:13`) with its interface mesh flux (F-250, ADR 0216).
- The smoothing does not support cyclic patches (`smoothing.rs:12`, `:85-86`), which matters for the sector pair.

The report puts this under its tier T3 ("overset or deforming rotating zone"). The combination is what a two-way coupled
blade inside a sliding rotor zone needs; the flutter run of ADR 0933 and the coupled table of F-404 sit on top of it.

### Gap 3: the sliding path refuses turbulence, BDF2 and every model

- `sliding.rs:241` refuses a turbulence model; `:115-118` refuses every time scheme but Euler, with the message of `:92`
  ("transient laminar constant-property piso / pimple with time_scheme = euler, ADR 0637"). `docs/case-schema.md:554-566`
  says the same.
- The library refuses BDF2 on the sliding step: `moving.rs:135` ("`step_sliding` and `replace_mesh` keep refusing BDF2").
  F-345's gap names "BDF2 for step_sliding" as not delivered.
- The incompressible dynamic mesh refuses turbulence and every scheme but Euler as well (`crates/rcfd-api/src/dynmesh.rs:534-540`).
- What exists to build on: transient SST with pimple on a static mesh (F-286); the SST wall treatment already takes the
  tangential speed relative to the wall's boundary velocity (`crates/rcfd-turb/src/sst.rs:381-382`, ADR 0075), so a rotor
  wall moving at `Omega x r` is in its own frame; the wall-treatment catalogue (F-203); BDF2 on the library's ALE step as an
  opt-in (F-345, partial); the ddt Rhie-Chow correction on coupled faces with BDF2 (F-757).

A blade-resolved rotor without turbulence is not a turbine study (report, tier T2: "URANS/DDES"; notes,
`wind_turbine_requirements.md`, line 10: SST is the open practice).

## Design decisions of this record

Each is taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation); none changes a default, a
golden or the scope. Questions that do are under "Open questions for the maintainer".

- **D1. Library first, then the case file, then validation.** Every item that adds a capability to `rcfd-fem` or `rcfd-fv`
  is checked in the library against closed forms; the case-file item that exposes it is checked as "the case file gives the
  bits of the library set-up". This is the pattern of F-386/F-403/F-435.
- **D2. The ply angle gets a user reference.** A section takes an optional reference vector projected onto each facet; the
  ply angle is measured from the projection about the facet normal. Without the reference the angle stays measured from
  `e_1` and every existing result keeps its bits. A facet nearly normal to the reference is refused, not silently given an
  arbitrary axis.
- **D3. Shells come from surface physical groups that the case file names.** The importer does not guess which surface
  groups are shells: a surface group becomes shell elements only when a `[shell_sections]` table names it; the other
  surface groups stay surface and node sets as today. Shells that share nodes with solid elements are refused until a
  joint is declared, since a shell node has rotations a solid node lacks; the joints are F-426's.
- **D4. Mid-edge nodes are taken from the file, matched to their edge by geometry.** Each mid-edge node of a Tet10 or Hex20
  is assigned to the edge whose corner pair it lies between (the nearest edge midpoint of the element), not by a node-order
  table, so the reader depends on no ordering convention that would have to be read from a format description. The order of
  `ElementKind::Tet10` and `Hex20` (`mesh.rs:22-27`) is then filled. A straight-sided file must give the bits of today's
  `quadratic = true` upgrade.
- **D5. The composed motion.** A rotor point moves as `x(t) = O + R(theta(t)) (X - O + d(X, t))`: the displacement `d` is
  given in the rotor frame and the rotation is applied after it. The interface faces of the rotor are held in the rotor frame
  (zero displacement there), so the sliding interface stays a cylinder (or plane) and F-250's rebuild applies unchanged. The
  swept volume of every face is taken from the composed positions by `motion.rs`, which gives the GCL for any motion
  (`motion.rs:1-20`).
- **D6. Frames of a coupled rotor wall.** The structure lives in the rotor frame, as the solid case's `[rotating]` analyses
  do: displacements come in rotor-frame components; the fluid traction is rotated into the rotor frame before it is mapped
  by F-362's weights. The force and moment resultant of the mapped traction is checked against the fluid's.
- **D7. Closed forms for the moving-mesh checks**, derived here from first principles so that each registration can use
  them:
  - *Breathing cylinder.* An inner cylinder of radius `a(t)` in an annulus to `r = b` with symmetry planes at its ends:
    `u_r = a a'/r`, `u_theta = u_z = 0` satisfies continuity, and its vector Laplacian vanishes
    (`d2u/dr2 + (1/r) du/dr - u/r^2 = (2 - 1 - 1) a a'/r^3 = 0`), so it is an exact Navier-Stokes solution with the pressure
    of the unsteady Bernoulli equation. With `rotor_walls = rest` the walls do not drag the fluid round, so the solution
    does not depend on the rotor's angular velocity: a rotating and a non-rotating rotor zone must give the same field.
  - *Added mass of the breathing cylinder.* The kinetic energy of that flow between `a` and `b` is
    `(1/2) rho int_a^b (a a'/r)^2 2 pi r L dr = pi rho L a^2 a'^2 ln(b/a)`, so with the pressure fixed at `r = b` the
    cylinder carries the added mass `m_a = 2 pi rho L a^2 ln(b/a)` for its radial coordinate; on a spring `k` with mass `m`
    the small oscillation has `omega^2 = k/(m + m_a)`.
  - *Decaying free-stream turbulence.* With uniform `k`, `omega` and velocity, the SST production and cross-diffusion
    vanish and the equations reduce to `d omega/dt = -beta omega^2`, `dk/dt = -beta* k omega`, so
    `omega(t) = omega_0/(1 + beta omega_0 t)` and `k(t) = k_0 (1 + beta omega_0 t)^(-beta*/beta)`. On a moving mesh the
    fields must stay uniform and equal those of the same run on a mesh at rest: this is the GCL check of the turbulence
    equations.
- **D8. The validation case of turbulence on a sliding mesh** is an enclosed rotating disc in a stationary housing (a
  rotor-stator cavity) with its moment coefficient, recommended in Q3. Its geometry is axisymmetric, so the same case with
  the rotor zone at rest and a moving-wall condition is a control that separates the sliding error from the model error.
- **D9. Lines and phases.** The structural items are on line 1 of the priority statement (structural solver); the
  moving-mesh and rotor items are on line 4 (moving meshes, rotors and coupling). Every item is in phase 9, where the
  roadmap keeps the structural and rotor items (F-392 to F-428, F-250 to F-304).

## The items

Keys are those of `docs/roadmap/scope/0931.json`; a dependency `new:<key>` is an item of this record, `adr0932:<key>` an
item of ADR 0932 (see "Dependencies on ADR 0932"). Each acceptance begins "Every limit not stated here is registered in the
ADR before the run" and ends with the defaults' bits, as the recent acceptance texts of `docs/roadmap.json` do.

### Gap 1: shells with layups (line 1, phase 9)

| Key | Title | Deps |
|---|---|---|
| `layup-orientation-reference` | A material orientation reference for shell and layup blocks | F-428, F-591 |
| `gmsh-shell-and-solid-import` | Mixed surface and volume Gmsh import into a solid mesh, shells by named group, mid-edge nodes kept | F-013, F-386, F-389, F-392, F-419 |
| `solid-case-shell-sections` | Region-restricted shell sections in the solid case file: thickness or layup, orientation reference, per element set | new:layup-orientation-reference, new:gmsh-shell-and-solid-import, F-403, F-435, F-541, F-647 |
| `solid-case-ply-results` | Ply stresses, failure indices and the layup's centrifugal options in the solid case output | new:solid-case-shell-sections, F-428, F-591, F-709 |
| `fem-wedge-elements` | Six- and fifteen-node wedge elements, so that prism meshes are read; pyramids refused with a located diagnostic | F-389, F-386, new:gmsh-shell-and-solid-import |

**`layup-orientation-reference`.** Every limit not stated here is registered in the ADR before the run. A Shell or Layup
block takes an optional reference vector `r`; on each facet the material axis 1 is the projection of `r` onto the facet
plane and the ply angle is measured from it about the normal; a facet whose normal is within a registered angle of `r` is
refused naming the element. Checks: the layup plate of F-428 meshed again with each facet's node order permuted (every
start node, both directions that keep the normal) gives the displacement within 1e-12 relative and the ply stresses within
1e-10 of the unpermuted mesh when the reference is given; on facets whose first edge lies along `r` the results equal those
without the reference bit for bit; the off-axis coupon of F-428 with the reference turned by theta gives the ply stresses
and the Tsai-Hill failure stress of the coupon at angle theta within 1e-10; without the reference every result keeps its
bits.

**`gmsh-shell-and-solid-import`.** Every limit not stated here is registered in the ADR before the run. A Gmsh 2.x or 4.1
file whose physical groups mix volumes and surfaces is read into a SolidMesh: the volume elements become solid blocks (Tet4,
Tet10, Hex8, Hex20; for Tet10 and Hex20 the file's mid-edge nodes kept, each matched to its edge by geometry), and the
linear triangles and quadrilaterals of the surface groups the caller names become Shell3 and Shell4 blocks with an element
set of the group's name; every other surface group gives surface and node sets as today. Checks: a Tet10 mesh and a Hex20
mesh written by a registered script with displaced (curved) mid-edge nodes read back with every node at the file's
coordinates bit for bit; a straight-sided Tet10 file gives the bits of the Tet4 file read with `quadratic = true`; a plate of
Shell4 and of Shell3 read from a file gives the displacement of the same plate built in the library within 1e-12; shells and
solids that share a point share one node; a quadratic surface element on a shell group, an element outside every physical
group of a named set and a name used in two dimensions are refused naming the group and the count; every file read today
gives the same SolidMesh bit for bit, and the flow reader's Mesh is unchanged (baseline hashes unchanged).

**`solid-case-shell-sections`.** Every limit not stated here is registered in the ADR before the run. Optional tables
`[shell_sections.<name>]` of the solid case file name an element set of a mesh file read by the importer of
`gmsh-shell-and-solid-import`, with either a thickness and a material or a layup (an ordered ply list of material, thickness
and angle in degrees), and the optional orientation reference of `layup-orientation-reference`. The static, modal, buckling,
prestressed modal and rotating analyses and the gravity and centrifugal loads run on them; the linear dynamic, harmonic and
random analyses refuse a shell naming F-982 and F-983. Checks: for each of these analyses a case file gives the bits of the
library set-up of the same model (limit 1e-12 relative, expected identical); the rotating layup strip of F-591 written as a
case file gives its flap frequency within F-591's limit; a shell element set without a section, a section on a solid set or
an unknown set, a non-positive thickness, an unknown ply material, and shells that share nodes with solid elements without
a joint are each refused with the key and the line; a case without the tables gives the bytes it gave before; the solid-case
tests pass unedited, and the schema golden changes only by added entries (additive golden edit).

**`solid-case-ply-results`.** Every limit not stated here is registered in the ADR before the run. A layup section writes,
per element and ply, the stresses in the ply's material axes at the bottom and top of the ply, and, where the ply material
gives strengths, the maximum-stress, Tsai-Hill and Tsai-Wu indices with their reserve factors, in the JSON report (the
extremes with element, ply and set) and as cell data of the .vtu; the torque-free centrifugal term of F-709 is an opt-in key
of the centrifugal load. Checks: the off-axis coupon of F-428 at 15, 30, 45 and 60 degrees written as a case file reports
the ply stresses and the Tsai-Hill failure stress of F-428 within 1e-10; the rotating [0/90]s strip reports the radial
membrane force of F-591 within 1e-8; with the F-709 key the load's torque about the axis is within F-709's limit; strengths
that the named criterion cannot use are refused with the key; a case without these keys gives the bytes it gave before.

**`fem-wedge-elements`** (the recommendation of Q1; replaced if the maintainer chooses otherwise). Every limit not stated
here is registered in the ADR before the run. Wedge6 and Wedge15 elements in `rcfd-fem` with the checks F-389 made for
Hex20, on the reference element and on distorted ones with a registered seed: shape functions sum to 1 and their
derivatives to 0 within 1e-14; analytic derivatives against central differences within 1e-7; the stiffness symmetric within
1e-13 with rank 12 (Wedge6) and 39 (Wedge15) and no force for the six rigid motions within 1e-11; the patch test with all
six strains within 1e-10; a cantilever of wedges swept through the thickness gives the tip deflection of beam theory within
a registered limit. `from_mesh` and the importer of `gmsh-shell-and-solid-import` read prisms into them; a pyramid stays
refused with the element ids and the count; meshes without prisms keep their bits.

### Gap 2: rotation with a deforming mesh (line 4, phase 9)

| Key | Title | Deps |
|---|---|---|
| `sliding-rotor-with-deforming-walls` | Sliding rotor zone whose wall surfaces deform: the composed motion and its GCL in the library | F-250, F-304, F-063, F-290, F-710 |
| `sliding-deforming-rotor-case-key` | Rotation and wall deformation in one flow case on an imported mesh with a declared rotor zone and interface pair | new:sliding-rotor-with-deforming-walls, F-303, F-711, adr0932:declared-rotor-zone-and-interface-pair, adr0932:sliding-on-declared-regions |
| `coupled-wall-on-rotating-rotor` | A structural participant moves the walls of a turning rotor zone: coupled step, frames and the added mass | new:sliding-rotor-with-deforming-walls, F-400, F-401, F-362 |

**`sliding-rotor-with-deforming-walls`.** Every limit not stated here is registered in the ADR before the run. A step of
`rcfd-fv` in which the rotor zone of a sliding interface turns rigidly while points of its wall patches move by a
prescribed displacement in the rotor frame (D5): the rotor interior follows by the smoothing of F-063 and F-290 with the
interface faces held in the rotor frame, and the swept volumes are those of the composed positions. Checks: the swept
volumes sum to every cell's volume change within 1e-12 of its volume; a uniform flow stays uniform within 1e-10 under the
composed motion on the full annulus pair; interface mass conservation within F-250's limit; with zero displacement the step
equals `step_sliding` bit for bit, and with zero angular velocity it equals the deforming-mesh step within 1e-12; the
breathing inner cylinder of D7 (rotor walls at rest) gives `u_r = a a'/r` within a registered limit with and without
rotation, the two runs within a registered limit of each other. The sector pair either passes the same checks or is refused
naming the smoothing's cyclic limit (`smoothing.rs:12`), as the registration fixes before the run. Defaults bit-identical.

**`sliding-deforming-rotor-case-key`.** Every limit not stated here is registered in the ADR before the run. A flow case
runs `[mesh.sliding]` with a dynamic-mesh deformation of the rotor wall patches (a prescribed displacement as an expression
of the rotor-frame position and of t), on an imported mesh whose rotor cell zone, axis and interface pair are declared by
the region-setup items of ADR 0932 and on the full annulus generator; the refusal of `sliding.rs:119-121` is lifted for this
combination only. Checks: a tree run equals the library run of `sliding-rotor-with-deforming-walls` within 1e-12; the
generator case and the same mesh written as a Gmsh file and imported with declared regions give the same result within
1e-12; a prescribed patch outside the rotor zone, a displacement on interface faces and any combination the library item
refused are each refused with the key; a case without the combination gives the bytes it gave before; the schema golden
changes only by added entries.

**`coupled-wall-on-rotating-rotor`.** Every limit not stated here is registered in the ADR before the run. The fluid side
of `coupled_step` (F-400, F-401) runs on the step of `sliding-rotor-with-deforming-walls`, with the frames of D6.
Checks: the breathing cylinder of D7 on a mock spring `k` and mass `m` oscillates at `sqrt(k/(m + m_a))`,
`m_a = 2 pi rho L a^2 ln(b/a)`, within a registered limit with the rotor zone at rest and turning, the two within a
registered limit of each other; the work of the fluid on the wall equals the change of the structure's energy within F-401's
limit; the force and moment resultant of the mapped traction equals the fluid's within 1e-12; a mesh that the deformation
folds stops the coupled step naming the cell, with both participants restored; the existing co-simulation tests pass
unedited.

### Gap 3: turbulence on sliding meshes (line 4, phase 9)

| Key | Title | Deps |
|---|---|---|
| `sst-on-sliding-mesh` | k-omega SST with its wall treatments on the sliding rotor-stator path | F-286, F-303, F-711, F-203, F-043 |
| `bdf2-on-sliding-mesh` | BDF2 on the sliding step and in the case tree | F-345, F-757, F-303 |
| `sst-on-deforming-mesh` | k-omega SST on the deforming-mesh path and on the turning and deforming rotor | F-286, F-290, new:sliding-rotor-with-deforming-walls |
| `turbulent-rotor-stator-cavity-validation` | Validation: an enclosed rotating disc on a sliding mesh with SST against a published moment coefficient | new:sst-on-sliding-mesh, new:bdf2-on-sliding-mesh, adr0932:declared-rotor-zone-and-interface-pair, adr0932:sliding-on-declared-regions |

**`sst-on-sliding-mesh`.** Every limit not stated here is registered in the ADR before the run. `turbulence.model =
k_omega_sst` runs with `[mesh.sliding]` on the full annulus and the sector pair with piso or pimple, lifting the refusal of
`sliding.rs:241` for this model only: k and omega are convected by the flux relative to the mesh with their interface
fluxes on the faces rebuilt every step, the wall distance follows a rule the registration fixes, and the low-Re and
wall-function treatments of F-203 act on rotor walls with the velocity relative to the wall. Checks: the decaying free
stream of D7 stays uniform within 1e-10 on the turning mesh and equals the run on the mesh at rest within 1e-12; the k flux
summed over the interface faces is conservative within F-250's limit; at zero angular velocity the run equals the frozen
join with SST within 1e-12; an axisymmetric rotor on the sliding mesh gives the torque of the same case on a conforming mesh
at rest with a moving-wall condition within a registered multiple of the difference between the two finest conforming
meshes, with the low-Re treatment and with wall functions; other turbulence models stay refused with the key; laminar
sliding runs keep their bits.

**`bdf2-on-sliding-mesh`.** Every limit not stated here is registered in the ADR before the run. `solver.time_scheme =
bdf2` runs with `[mesh.sliding]`, lifting `sliding.rs:115-118` and `moving.rs:135` for BDF2: the three-level time
derivative on the rotor's rigid motion with the old fluxes of two steps projected onto the rebuilt interface faces. This
takes over the part "BDF2 for step_sliding" of F-345's gap. Checks: a uniform flow stays uniform within 1e-10 on the
turning annulus and sector; on a registered laminar rotor case the time error against a reference the registration names
falls by a ratio of at least 3.5 when the step halves (the Euler run is recorded beside it); with `sst-on-sliding-mesh` the
same case runs and its ratio is reported; Euler sliding runs keep their bits.

**`sst-on-deforming-mesh`.** Every limit not stated here is registered in the ADR before the run. `turbulence.model =
k_omega_sst` runs with a dynamic mesh (prescribed motion, rigid or smoothing deformation, piso or pimple), lifting the
refusal of `dynmesh.rs:537-540` for this model, and on the composed step of `sliding-rotor-with-deforming-walls`: the k and
omega equations take the cell volumes of both time levels and the flux relative to the mesh. Checks: the decaying free
stream of D7 stays uniform within 1e-10 and equals the run on the mesh at rest within 1e-12 under the deformations of ADR
0033 G2 and under the composed motion; a channel whose interior points move by a displacement that vanishes on every
boundary (the geometry the flow sees does not change) gives the wall shear of the mesh at rest within a registered limit;
the k-omega SST run on the composed motion of the breathing cylinder keeps the GCL row of the library item; a case without
the model keeps its bits.

**`turbulent-rotor-stator-cavity-validation`.** Every limit not stated here is registered in the ADR before the run. An
enclosed rotating disc in a stationary housing from a published experiment (Q3), meshed outside rcfd, imported from a Gmsh
file with its rotor zone and interface pair declared by the region-setup items of ADR 0932, runs with SST on the sliding
path with BDF2: the disc's moment coefficient agrees with the measured value within the scatter the source reports, read
and located in the registration (a row of kind validation); three meshes give the GCI of the moment coefficient; y+ on the
disc is reported; the same case with the rotor zone at rest and a moving-wall condition is the control, and the two moment
coefficients differ by less than a registered multiple of the GCI.

## Dependencies on ADR 0932

ADR 0932 owns "features check named regions instead of generator names". This record does not scope the declaration of a
rotor cell zone, its axis and origin, or an interface pair on an imported mesh, nor the replacement of `const GENERATOR` in
`sliding.rs`. Three items here need them and name them as two keys of ADR 0932, written before ADR 0932's file existed on
any branch (its branch was at main d4770c33 with no commit when this was written):

- `adr0932:declared-rotor-zone-and-interface-pair`: an imported mesh declares a rotor cell zone, its axis and origin, and a
  pair of interface patches, checked against the mesh;
- `adr0932:sliding-on-declared-regions`: `[mesh.sliding]` runs on declared regions in place of the two generator names,
  with the generators still producing those regions and their runs bit-identical.

When ADR 0932's items have keys, the lead maps these two to them; if ADR 0932 scopes them as one item, both point at it.

## Notes for the lead

- F-688 (the case key of the shell temperature gradient) needs a shell in the case file; its deps could gain
  `solid-case-shell-sections`.
- `bdf2-on-sliding-mesh` takes over "BDF2 for step_sliding" from F-345's gap. Whether it is a new item or a further
  registration of F-345 (rule 13) is the lead's decision; it has an acceptance of its own (the sliding order check), so it is
  proposed as an item.
- `fem-wedge-elements` stands for the recommendation of Q1. If the maintainer chooses (a) it is dropped; if (b) it is
  replaced by "an opt-in split of prisms and pyramids into tetrahedra by the lowest-index diagonal rule", with a check that
  the split is conforming and that a hexahedron-free mesh gives the bits of the split mesh built by hand.
- The end-to-end turbine runs (report tiers T1 to T3) are not items here: T2 needs `sst-on-sliding-mesh`,
  `bdf2-on-sliding-mesh` and ADR 0932; T3 needs the three items of Gap 2, `sst-on-deforming-mesh`, F-404 and ADR 0933.

## Sources

Methods are from the repository's own ADRs (named above) and from first principles (D7). The published sources the items
will need are named here and are to be read by the registrations; this record read none of them, so each is a citation from
memory in the words of rule 4:

- Rotor-stator cavity: J. W. Daily and R. E. Nece, "Chamber dimension effects on induced flow and frictional resistance of
  enclosed rotating disks", Journal of Basic Engineering 82 (1960) 217-232 (from memory): measured moment coefficients in
  four flow regimes, regime IV being turbulent flow with separate boundary layers.
- Turbulent Taylor-Couette torque, the alternative of Q3: D. P. Lathrop, J. Fineberg and H. L. Swinney, "Transition to
  shear-driven turbulence in Couette-Taylor flow", Physical Review A 46 (1992) 6390-6405 (from memory).
- The split of prisms and pyramids into tetrahedra, option (b) of Q1: J. Dompierre, P. Labbe, M.-G. Vallet and R. Camarero,
  "How to subdivide pyramids, prisms and hexahedra into tetrahedra", 8th International Meshing Roundtable (1999) (from
  memory).
- The wedge shape functions of `fem-wedge-elements` are those of the standard serendipity family in any finite element text;
  the registration reads one and locates them.

No vendor documentation was read or is cited. The report's vendor-adjacent links (tutorial pages of commercial or
commercially hosted codes) are not sources for any method here.

## Open questions for the maintainer

**Q1. Prisms and pyramids in a solid mesh.** Today both are refused (`convert.rs:113-114`). Swept thin-walled solids (a
blade skin extruded through its thickness) and CFD-style boundary-layer meshes are prism-heavy; pyramids appear only at
hexahedron-to-tetrahedron transitions.
- (a) Keep refusing, with a diagnostic that counts them and names the element sets. No new element; such meshes stay out.
- (b) An opt-in split into tetrahedra by the lowest-global-index diagonal rule (Dompierre et al.), applied to the whole mesh
  so that shared quadrilateral faces stay conforming (a mixed mesh with hexahedra would need the hexahedra split as well).
  Cheap; thin prisms become poor, stiff tetrahedra in bending.
- (c) Native Wedge6 and Wedge15 elements (`fem-wedge-elements`); pyramids stay refused with the diagnostic of (a).
- Recommendation: (c). It keeps the accuracy of a swept mesh through the thickness, which is the case that matters for a
  blade, at the cost of one element item with the checks Hex20 already has; pyramids are rare enough to refuse.

**Q2. Quadratic surface elements on a shell group** (6-node triangles, 8- and 9-node quadrilaterals). `rcfd-fem` has only
linear shells.
- (a) Refuse them on a shell group, naming the group and the count (the recommendation).
- (b) Take their corner nodes with a warning, as the flow reader does; a curved surface becomes faceted silently in the
  stress.
- (c) Scope quadratic shell elements as further items (larger; not requested).
- Recommendation: (a), written into `gmsh-shell-and-solid-import`.

**Q3. The validation case of turbulence on a sliding mesh.**
- (a) An enclosed rotating disc in a stationary housing, against Daily and Nece's moment coefficients (regime IV). Its
  geometry needs a planar or cylindrical interface around the disc, so it exercises the imported-mesh path of ADR 0932.
- (b) A turbulent Taylor-Couette torque (Lathrop et al.). It fits the annulus generator, so it needs no import, but RANS
  models without curvature terms are known to miss its torque, which would mix a model error into the sliding check.
- (c) NREL Phase VI or MEXICO blade pressures. The real target, but tens of millions of cells in the open practice (report,
  tier table), beyond one registration on the shared machine.
- Recommendation: (a) now, (c) later as part of the turbine tiers.

**Q4. The weekly budget.** Five items go to line 1 and seven to line 4. Line 1's statement puts F-405 first (done) and then
the partial items; line 4's names the fan path and the FAN-01 diagnosis.
- (a) Enter the items on lines 1 and 4 as above, behind the items those lines name first.
- (b) Enter them as a named sub-line of line 4 ("the turbine on an imported mesh") with a budget of its own.
- Recommendation: (a), since the priority statement names no turbine line and the budgets of lines 1 and 4 are the largest.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): Q1 (c), native Wedge6 and Wedge15 with pyramids refused with a located diagnostic; Q2 (a), quadratic surface elements on shell groups are refused; Q3 (a), the rotor-stator cavity against Daily and Nece 1960 now, NREL Phase VI or MEXICO later in the turbine tiers; Q4 (a), the items sit on lines 1 and 4 behind what those lines name first. The lead set the ADR 0932 placeholders to interface-pair-case-key and sliding-on-named-interface, kept the BDF2-on-sliding item as its own item beside F-345, and made F-688 depend on the shell sections item.

Items entered: layup-orientation-reference = F-1038, gmsh-shell-and-solid-import = F-1039, solid-case-shell-sections = F-1040, solid-case-ply-results = F-1041, fem-wedge-elements = F-1042, sliding-rotor-with-deforming-walls = F-1043, sliding-deforming-rotor-case-key = F-1044, coupled-wall-on-rotating-rotor = F-1045, sst-on-sliding-mesh = F-1046, bdf2-on-sliding-mesh = F-1047, sst-on-deforming-mesh = F-1048, turbulent-rotor-stator-cavity-validation = F-1049.
