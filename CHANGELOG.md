# Changelog

What changed in each release of rcfd, newest first, written for people who use it. Each release has its version and date, and
groups its changes as Added, Changed, Deprecated, Removed, Fixed and Security, followed by Known limitations where a release has
them. Changes merged since the last release are under Unreleased.

Before 1.0 a minor version (0.1 to 0.2) may break command-line options, case files, MCP tools, the service protocol, the UDF ABI,
the Python functions, output formats or default numerical results; a patch version (0.1.0 to 0.1.1) does not.

[docs/releasing.md](docs/releasing.md) says what a version number promises and how a release is made.
[docs/ROADMAP.md](docs/ROADMAP.md) holds the full per-item record, and `docs/adr/` holds the decision records.

## Unreleased

### Changed

* **The memory told for `condense`** counts the working arrays of the contact iterations in full, and so is somewhat higher where the
  contact surfaces are large.
* **The memory told for `condense`** is that of the factor the run makes, no longer that of the whole stiffness with the dense matrices on
  top, which was much too high for large models. Every run of `rcfd solid` now says what it expects of memory and time before the
  solve, and at the end what it took; `--json` has both in `cost`.
* **The estimate of a case with `[yielding]`** counts friction and cells with nodes on their edges, and its time range is 7 times wide
  instead of 16. Its memory now includes the state of the metal and all copies of the matrix, and has a range from open to closed
  contacts. `yielding.factorisations` in the report and a line in the log say how many factorisations the run made.
* **Results change for flows beside a symmetry plane.** `solver.component_diagonal` is now `"corrected"` when a case does not
  write it; it was `"averaged"`. This concerns the segregated solvers (`simple`, `simplec`, `piso`, `pimple`, also with variable
  density, sliding, moving, adapted or overset meshes) in cases with a boundary of `velocity = "symmetry"`, `"partial_slip"`,
  `"shear"` or `"marangoni"`. The old default slowed the flow along such a boundary as if it were partly a wall. How much a result
  moves depends on how fine the cells beside the boundary are: about 1e-5 in a packed bed between symmetry planes, 1e-6 on the
  outer edge of a plate at high speed, but 20 percent of the velocity in a one-cell-deep sliding annulus and 73 percent of the
  bulk velocity in a turbulent half channel. Cases without such a boundary keep every bit.
  * To repeat an old result, write `component_diagonal = "averaged"` under `[solver]`. The run then has the old settings hash too.
  * Every settings hash of a case that does not write the key changes, also where the result does not.
  * `rcfd study` refuses to go on with a study begun before this change, unless its base case writes the old value. A design study
    in a project runs its variants anew and does not take over runs made before the change, also where the old value is written.
  * A run continued from an older restart file goes on with the new setting; the restart report then names the new value and says
    that the file does not name one.
  * `[mesh.adapt]`, `[mesh.overset]` and the consistent pressure correctors now work with `"corrected"`, the last also on periodic
    patches and moving meshes. Their key `solver.consistent_correctors.component_diagonal` is `true` when it is not written; a
    written `false` beside `"corrected"` is an error.
* **`rcfd solid` refuses `[solver] method = "cg"` beside `[fatigue]` with `mean_loads` and `alternating_loads`.** Such a file ran
  until now, but the key had no effect: both cases were solved with a factor. The error names the key and its line.
  * To get the old result, remove the key or write `method = "direct"`; every number stays the same.
  * To use `cg` for fatigue, name the load states under `[fatigue.states]`; each state is then a static solve that follows
    `[solver]`.
* **Results change for flows beside a tilted or curved symmetry plane.** No fluid passes such a plane any more. Before, a boundary of
  `velocity = "symmetry"`, `"shear"`, `"partial_slip"` or `"marangoni"` was tight only where it lay along a coordinate axis; through
  any other part of it fluid could leave or enter, and the run could still finish as converged. A channel turned by 45 degrees lost
  1.9 percent of its flow. `solver.oblique_symmetry` is now `"closed"` when a case does not write it; it was `"open"`. This concerns
  `simple`, `simplec`, `piso`, `pimple` and the variable-density solver. Cases whose symmetry planes all lie along the axes keep every bit.
  * To repeat an old result, write `oblique_symmetry = "open"` under `[solver]`. The run then warns (SV308) and names the open planes.
  * The settings hash of a case that does not write the key stays the same although its result can change. Run cases with a tilted
    plane anew, and do not continue a study that was begun before this change.
  * `algorithm = "coupled"` refuses a tilted plane, as before; the message now names `solver.oblique_symmetry`.

### Added

* **`condensed_factor = "file"` in `[contact_solver]`** keeps the largest part of the memory of a run with `condense` in a file on the
  disk. The results are the same in every digit, and the run takes longer. The file goes when the run ends, also after an error or when
  the run is stopped. The check says the memory with it and without it.
* `solver.symmetry_face_value = "face_centre"` for `simple` and `simplec`: on tetrahedra a symmetry plane takes the speed, the turbulence
  quantities, the temperature and scalars at the centre of its face, not in front of the cell centre. The default is unchanged (F-1762, ADR 1818).
* `rcfd post <results folder> --along <points>` shows where along a duct the total pressure is lost, from a run that has ended. It cuts
  the duct square to a smooth line through your points and gives for each cut the total pressure weighted with the mass flow, the
  flow, and how much flows back; `--against` compares with another run at the same places. The line may run through a solid part
  in the duct, such as a stem. The project tool `sample_field` and
  `rcfd project sample` give the same with `line: {points, mean: "flow"}`. See "Where along a duct the total pressure is lost" in
  [docs/run-control.md](docs/run-control.md).
* `build_mesh` with the family `surface`, and `rcfd project build-mesh`, take STEP and IGES files (`.step`, `.stp`, `.igs`, `.iges`) and
  turn them into triangles with the Gmsh that you have installed. rcfd neither contains nor downloads Gmsh. The unit comes from the
  file, and the recipe names Gmsh's version. IGES files with curved faces are mostly refused as open. See "STEP and IGES files" in
  [docs/meshing.md](docs/meshing.md).
* `build_mesh` with the family `surface` makes a coarse surface finer where it crosses itself, in place of an error about Steiner points
  after a minute. The reply says so in `surface.refined`; if there is still no mesh, the message names the place. An input that
  crosses itself is refused with the place. Surfaces that gave a mesh before give the same one.
* **The coupled solver on meshes one cell deep.** With `solver.algorithm = "coupled"`, `solver.coupled_schur = "row_sum"` lets a flow
  settle that diverges today in cells taller than about 1.34 times their length at a large viscosity. The converged flow is the
  same, the number of iterations changes. The default, `"diagonal"`, keeps every bit.
* A solid case can have several bodies: `[bodies.<name>]` in the place of `[mesh]`, joined by `[ties.<name>]` or pressed together by
  `[contacts.<name>]`, with an interference or a gap. `[preloads.<name>]` tightens a section of a body, a bolt for example, to a force
  and locks it under the loads. See "Several bodies, ties and contact" and "Preload on a section" in
  [docs/solid-case-file.md](docs/solid-case-file.md).
* Friction in these contacts: `friction` is one coefficient of Coulomb friction, and `[contact_solver] stages` gives the order of the
  loads. The report names the friction force, the share that slides and the largest slip.
* `rcfd solid` writes every iteration of a contact solve to its error stream. A solve that finds no solution says which test failed
  and where, and writes its last state.
* Fatigue of a hot part: a state of `[fatigue.states]` can name `temperature`, and `[temperature.materials.<name>]` takes the
  fatigue, endurance, ultimate and yield strength as tables. The safety against fatigue and against yield are fields in the `.vtu`,
  with the smallest values in the report. See "Fatigue and yield of a hot part" in
  [docs/solid-case-file.md](docs/solid-case-file.md).
* The result of a solid case with several materials or bodies says which material, body and element set each cell has: whole numbers in
  the `.vtu` with their names in the same file, and the same numbers in the report. The report has the largest stress and the smallest
  safeties of each material and body, and the values of the whole part name their material. A case with one material keeps every byte.
* `fatigue.equivalent = "sines"` in the solid case file: the mean stress of a fatigue check is the sum of the three normal stresses.
  It does not jump where a part turns from pulled to pressed, as the default does. The report names both means at the weakest
  place and counts the nodes where they differ. The default is as before.
* A design study can vary the numbers of a Gmsh script, and can keep limits on the shape: a constraint may be the extent, the area,
  the volume or the thickness of a candidate's surface. A shape that breaks such a limit is recorded with the measured value and
  costs no run. The script is a `.geo` file of the mesh family `surface`. A Gmsh script can start any program, so none runs until
  you allow its folder in `RCFD_GMSH_SCRIPTS`. See [docs/meshing.md](docs/meshing.md) and [docs/design-loop.md](docs/design-loop.md).

## 0.1.0 - not yet released

The first release. Everything in it is new.

rcfd is early-stage software. It has not been validated for engineering decisions, must not be used for safety-critical work, and
comes with no warranty. Of the 1505 roadmap items, 879 are done, 335 partly done and 291 not started; a partly done item works for some
cases and its roadmap note states the gap.

### Fixed

* The report `heat_flow` of a gas (`fluid.density = "ideal_gas"` or `"real_gas"`) was wrong at walls of slanted cells such as tetrahedra,
  while the run itself was right. In two measured cases on coarse tetrahedra it was 7.7 and 25 percent off; other meshes can differ more or
  less. It is now the heat of the energy equation. This holds for `solver.convection = "linear_upwind"`, the default, and the TVD schemes.
  The printed value changes on such meshes; on boxes of bricks no bit does (F-1741).
* **Results change for a start from a run on another mesh of tetrahedra.** Where the neighbours of a tetrahedron lie nearly in one
  plane with it, as at an edge of a body, the slope of the field was wrong without bound and the value put on the new mesh was
  clipped to the highest or lowest one near by. It now takes the slope from more cells. This concerns a restart on another mesh
  (`gradient` and `conservative`), `--interpolate-case` and the coarse start. A steady run converges to the same result from
  either start. In the Rust library `rcfd_post::surfaces::cell_gradients` and what is built on it had errors of any size there.
* The check of a case no longer sends users with a mesh of tetrahedra to `turbulence.convection = "tvd_van_leer"`. On such meshes
  this and the other limited schemes ran away within a few iterations. For a mesh from a file the fix of rule SV309 is now
  `"upwind"`, and the message of a run that ran away on tetrahedra names it. The schemes themselves are unchanged (F-1764).
* A run that diverged no longer ends with exit code 0 or 5 as if it had finished. Runs with variable density, and runs in which a
  temperature or a scalar was no longer finite while velocity and pressure still were, could end as `finished`, `converged` or
  `not_converged`; they now end as `diverged` with exit code 6 and a message that names the cause. The same holds for the service,
  the MCP tools, studies and chains. A step limit or a stop at the very step that failed no longer hides it. Runs whose numbers
  are all finite are the same as before (F-1650).

### Added

* Variable-density, free-surface and compressible runs whose speed, temperature, density or mass error explodes but stays finite now
  give a warning and say so at their end. `solver.value_range_guard = "stop"` ends such a run as `diverged` with exit code 6. The
  default changes neither results nor exit codes (F-1652).
* A finite-volume solver for incompressible and compressible flow on unstructured meshes, with a range of turbulence models, heat
  transfer, species transport and one-way coupled particle tracking.
* Mesh import and export in common formats, a mesh quality check, and VTK output.
* The `rcfd` command-line tool, a JSON-RPC solver service, and an MCP server through which an AI assistant can set up, run and read
  cases.
* A Python package that drives the command-line tool (no wheel; see `docs/python.md`) and sandboxed WebAssembly user functions
  (`docs/udf-abi.md`).
* For the computer-fan target, the parts that do not need a converged fan solve: parametric blade geometry and sector meshes,
  tolerance tools, a reduced-order fan performance model, rotor-dynamics checks and a design ledger that keeps every variant.
* For the new desktop application (Studio), its libraries, tested without a window: the project folder format, a background run
  service and a time-series store. (The wgpu render core and the Claude Code bridge library `rcfd-claude` of the egui Studio were
  removed with it, F-449 and F-838.)
* Tutorials that the test suite executes, a validation data pack with fetch scripts and checksums, and a suite of about 7,500 tests
  whose numeric limits were written down before each run.

### Known limitations

* The FAN-01 reference fan does not reach its operating point. The steady rotating-frame solve stalls, the comparison with the
  measured fan misses, and the cause has not been found ([fan milestone](docs/milestone-fan.md)). No fan prediction in this
  release is validated against measurement.
* Fan noise: the FW-H solver, the tonal estimate and the broadband proxies exist, but none is validated.
* The structural solver (`docs/structural-solver.md`) is new: many of its roadmap items are partly done and none is validated
  against measurement.
* Sliding-mesh transient solves run from a case file, laminar or with k-omega SST, but no rotor-stator interaction is
  validated against measurement.
* The old desktop app is frozen and the new one has no window yet.
* The CUDA backend is optional and off by default. Without a GPU, the GPU tests skip and count as passed.
* The project's own test gate, the full check of a commit, runs on `main` in CI on Windows, not before each merge. Linux is checked by CI (build, clippy,
  unit tests); macOS is not checked.
* The Rust crates are not published and their library API may change in any release.
