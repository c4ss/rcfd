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

* **The verdict of `[yielding]` says where, and leaves out a cut.** Each cycle in the report now names the place that yields most and the
  volume that still yields. With `[cut_out]`, `yielding.verdict` no longer counts the three layers of cells next to the cut faces, whose
  displacements come from an elastic run; they have their own verdict in `yielding.at_cut`. Without `[cut_out]` the verdict is the
  same as before.
* **The largest and smallest pressure of a tie with an `interference`** leave out nodes with almost no area. `left_out` in the report
  says how many, and the largest force among them.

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

* **Large solid runs in a project wait for each other.** The runner now books the memory that the factorisation of a solid case needs,
  counted before the run; it was 4 KB per element, far too little for a large part. A run that needs more than the memory budget books
  all of it, so it starts alone and is not refused. Two such runs that started side by side until now run one after the other. To book
  another number, give the run a `mem_mb`.
* **A small solid case can start within a time budget without a question.** In a project with a budget of time, an assistant's
  `start_run` of a solid case always asked you first, because its time was not known. For a static case with a direct solve, for
  fatigue and for the direct harmonic response the time is now estimated before the run. When the upper end of that estimate fits
  your budget, the run starts at once; otherwise it asks as before. Eigenvalue, nonlinear and `cg` runs still ask, since their time
  is not known. To be asked for every run, set a smaller budget.

* **`rcfd solid --check` refuses a temperature outside a table** of `[temperature.materials.<name>]` where the file says it: `uniform`,
  and `reference` for a table with `expansion`. Until now only the run did. The error names `[temperature]` and its line.
* A heat contact (`[temperature.contacts.<name>]`) joins a point that lies beyond the edge of the second surface with the nearest
  point of that edge. Until now it could be a place a little aside, and the distance was then given too large: a contact could be
  refused though it was within its tolerance. Contacts whose points all lie over the second surface keep every bit.
* A solid run with `sliding = "small"` ends when a body without friction that nothing holds has slid over more than three faces. The
  message names the body and the ways to hold it: friction, a small load or one held point. Before, such a run ended with a warning and
  numbers that meant nothing. A body that a constraint moves on purpose is not stopped (F-1763, ADR 1819).

### Added

* `body` in `[node_sets.<name>]` of a solid case takes only the nodes of one body or of a list of bodies, with every selector.
* A solid case with `[flat_faces]` says when two faces on one plane hold nodes of the same body, which can then get a step between them,
  before the run and with the distance after it. It also says when one face forces several bodies to the same movement. See "A face
  that stays flat and moves freely" in [docs/solid-case-file.md](docs/solid-case-file.md).
* Metal that yields in a solid case: `[yielding]` in the case file, with the yield strength and hardening as numbers or over
  temperature, over the stages of a loading with press fits, preloads and heat, and over cycles of them. The report says how much
  yielded and where, what is left of the force of each contact after each stage, and whether the part settles or goes on yielding.
  Each iteration factors the whole matrix, so it suits parts of moderate size. Creep and ageing are not in it (F-1738, ADR 1794).
- A contact solve with metal that yields (`[yielding]`) and without friction ends at its first try. Before, a try of up to 30 iterations
  was lost in many load steps, mostly when a part gets hot. And the log of a contact solve without friction says early that a second try lies
  ahead, and when it begins (F-1758, ADR 1814).
* **`rcfd split` makes two bodies out of one**, along a cylinder, a plane, a closed surface from a file, or several of them at
  once, such as a bore and its floor ([docs/split-a-body.md](docs/split-a-body.md)). Both sides get the same nodes, so a contact
  or a tie can go between them: a pressed-in ring no longer has to be meshed apart. The mesh need not follow the surface, if it is
  of tetrahedra. Cells are moved, cut and repaired, and slivers that are left are named with their place. (F-1770, ADR 1826)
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
* `tolerance` in `[temperature.contacts.<name>]` of a solid case says how far apart the two surfaces may be, for a joint drawn with a
  gap. The message for surfaces that are too far apart says how many points, how far and where.
* `rcfd solid --check` and `solid_check` now find what a run with `[ties]`, `[contacts]`, `[preloads]` or `[temperature]` was only
  refused for after its start: a heat contact with a gap or a shared node, a node with two given temperatures, a part without any, an
  element with two materials or none, and ties that depend on each other. All of them are said at once.
* `rcfd solid --check` and `solid_check` say for each contact and each tie how the two surfaces lie to each other in the mesh: the
  smallest and the largest gap or overlap with the place, how far from parallel they are, and how far one goes beyond the outline
  of the other. Points of the first surface with nothing opposite are a warning, also in the report of the run.
* `rcfd solid --check` and the start of a run are faster for bodies with large contacts, and for ties by nodes and heat contacts with a
  wide `tolerance`. No answer changes.
* `rcfd solid --check` and `solid_check` say the memory of every case with contacts or preloads, also of a small one, and how often
  `condense` condenses the bodies. Where the memory cannot be known they say why. A start that `--max-memory` refuses
  for a case with contacts names the smallest limit that lets it start.
* `[mesh.reshape]` in a case and in the solid case file gives a named surface a new shape by a few numbers, and the mesh inside follows
  without being made again. A study can vary the numbers. Where a move would spoil a cell it is spread over more cells first; if that
  does not help, the message names the cell, its place and the largest share of the move that still works. See "A surface shaped by a
  few numbers" in [docs/case-schema.md](docs/case-schema.md).
* `gap` and `interference` of a contact in the solid case file take an expression of the place, also about an axis, and `table` reads them
  from a CSV file. `[contact_solver] open_start = true` lets the load bring a body to touch that touches nothing at the start, such as a
  pin with clearance. See [docs/solid-case-file.md](docs/solid-case-file.md).
* `[growth]` in the solid case file changes the shape of a part: a named surface moves outwards where its stress is high and inwards where
  it is low, until the stress or the safety against fatigue is even, within limits for the smallest radius, the smallest wall and the
  largest move, and for several load cases together. Every round is saved, and a stopped run goes on from there. See "A surface that grows
  where its stress is high" in [docs/solid-case-file.md](docs/solid-case-file.md).
* `[contact_solver] symmetric_points = true` in the solid case file steadies the contact pressure at single nodes where the faces of two
  bodies of 10-node tetrahedra do not match: on a press fit the worst node was 0.65 % off in place of 8 %. The default stays as it is.
* The report of a solid case has for each contact the `area`, the `mean_pressure` over that whole area, the `closed_area_share` and the
  largest pressure off the outline, and `rcfd solid` prints them. A press fit whose two meshes do not match on a round surface gets a
  warning, since its pressure can be wrong by a multiple. `drawn_distance = "ignore"` in `[contacts.<name>]`, with `sliding = "small"`,
  leaves the distance of the two meshes out, so that such a fit has the interference given and no more.
* `[contact_solver] sliding = "small"` in the solid case file keeps for every contact point the place opposite of the undeformed model.
  Without friction a joint then has one answer, whatever the number of load steps. The default can lose points at an edge where the
  outlines nearly match; the report now warns of them. A contact solve without friction that goes round in a circle begins again by
  itself with shorter steps. With this key and cells without nodes on their edges the outlines need not match: a node of the first
  surface carries the part of its faces that lies opposite, and `contact_covered` in the `.vtu` shows that part. For such a
  contact `contact_pressure` is the mean over the faces round a node, so that single nodes scatter less and the largest pressure is
  lower than in trial versions before; nodes at an edge that hangs over change most. Friction on irregular cells of a round
  surface no longer holds too much there. See
  [docs/solid-case-file.md](docs/solid-case-file.md).
* `[stress_error]` in the solid case file says how far the stress can be trusted: the likely error at every node, and a warning when the
  largest stress stands on an inner edge without a radius, on the edge of a joint of two materials, or in cells that are too coarse.
  With `[fatigue]` also for the smallest safety factor. See "How far the stress can be trusted" in
  [docs/solid-case-file.md](docs/solid-case-file.md).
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
* A load step with friction needs hardly more iterations on a fine mesh than on a coarse one. The answers and the tolerances stay.
  A state saved by `--checkpoint` before this change is refused by `--continue-from`.
* `[ties.<name>]` takes an `interference`, as `[contacts.<name>]` does: a press fit that stays closed in one linear solve. The report
  gives the pressure in the joint and warns when part of it is pulled, where a contact is needed.
* `rcfd solid` writes every iteration of a contact solve to its error stream. A solve that finds no solution says which test failed
  and where, and writes its last state.
* `[cut_out]` in the solid case file: a small piece of a part on a fine mesh takes the displacements of a finished run on its cut faces,
  and with `[temperature] cut_out = true` its temperature. The report compares the stress of both runs at the cut and lists what the
  cut-out leaves out. See "A cut-out of a finished run" in [docs/solid-case-file.md](docs/solid-case-file.md).
* `[layout.mould]` in the solid case file: the part that `[layout]` finds can leave a mould. Give the direction in which it opens,
  one or two sides and the smallest draft (F-1664, ADR 1746).
* `[layout]` takes `[temperature]`, uniform or from a file: the stress of the heat then counts beside the stiffness, and the part can
  become lighter than the volume asked for (F-1664, ADR 1746).
* `[layout]` in the solid case file: a part is cut out of a block by its loads. Give the block, where it is held, the load cases with
  their weights, the share of the volume, the smallest wall, and places that stay full or empty; the run leaves the material where it
  makes the part stiffest. It says the expected time and memory first and a line for each round, and a stopped run can go on. The
  result is the start of a design: stress is not looked at. See "A part cut out of a block by its loads" in
  [docs/solid-case-file.md](docs/solid-case-file.md).
* Fatigue of a hot part: a state of `[fatigue.states]` can name `temperature`, and `[temperature.materials.<name>]` takes the
  fatigue, endurance, ultimate and yield strength as tables. The safety against fatigue and against yield are fields in the `.vtu`,
  with the smallest values in the report. See "Fatigue and yield of a hot part" in
  [docs/solid-case-file.md](docs/solid-case-file.md).
* The result of a solid case with several materials or bodies says which material, body and element set each cell has: whole numbers in
  the `.vtu` with their names in the same file, and the same numbers in the report. The report has the largest stress and the smallest
  safeties of each material and body, and the values of the whole part name their material. A case with one material keeps every byte.
* A face that stays flat and moves freely: `[flat_faces.<name>]` in the solid case file gives a node set one shared displacement along a
  direction, free or under a total force, while its nodes move freely across it. It is the end of a slice out of a long part or a row,
  which until now took two runs and an interpolation. It works in static cases, in the states of `[fatigue.states]` and in modes, with
  heat, ties, contacts and preloads. The report gives the displacement and the force.
* A bolt cut in half by a symmetry plane that may grow: a section of `[preloads]` takes nodes of a `[flat_faces]` whose direction lies in
  the plane of the section. Beside a tie the report says why the force on a flat face is null (`force_why`) and gives it together with
  that of the tie (`force_with_ties`).
* `[solver] method = "cg"` in the solid case file now also takes flat faces, ties, linear constraints, rigid sets and supports,
  with every preconditioner. Until now such a case passed `--check` and stopped at the solve. A flat face or a rigid set
  takes hardly more memory than the same nodes held. `--check` now refuses whatever the run refuses for its solver.
* `fatigue.equivalent = "sines"` in the solid case file: the mean stress of a fatigue check is the sum of the three normal stresses.
  It does not jump where a part turns from pulled to pressed, as the default does. The report names both means at the weakest
  place and counts the nodes where they differ. The default is as before.
* Damage over blocks of different loads: `[damage]` beside `[fatigue.states]` names blocks of states, each with factors on single loads,
  a number of cycles and, if needed, a temperature field of its own. The report gives the damage of one pass, the share of each
  block, the life in passes and the factor on all loads that uses the life up. It works with preloads and contacts too; with contacts there is no such factor.
  `[temperature.materials.<name>]` takes the slope `fatigue_exponent` over temperature.
* Fatigue with contacts, friction and bolt preloads: `[fatigue.states]` now works beside `[bodies]`, `[ties]`, `[contacts]` and
  `[preloads]`, for all bodies in one run. With friction `[contact_solver] state_path` says whether each state is reached on its own or
  the states repeat as in service. With `equivalent = "sines"` a run also gives the safety by the von Mises mean and the lower of both.
* Fatigue where two materials meet: `[fatigue]` and `[fatigue.states]` refused a node that joins cells of different materials, so a part
  with an insert got no result. Each material at such a node now has its own stress and its own strengths, the node shows the lower
  safety, and the report names the material.
* A memory limit for solid runs: `rcfd solid <case> --max-memory 12GB`, and `--max-mem-mb` for `rcfd-runner start` and `rerun`. A run
  that is estimated to need more does not start, and a running one ends itself before it holds more. Both end with exit code 9 and a
  message with both numbers.
* A static solid case with `cg` and its default preconditioner needs less than half the memory at its peak, with the same results.
* `rcfd solid --check`, `solid_check` and `start_run` say how much memory and time a large solid case needs, and a run that needs more
  memory than is free warns before it solves. With `cg` the preconditioner is counted, and a heat conduction before the solve too.
  A conduction and a solve with `cg` now write lines while they run. See "Memory and time" in
  [docs/solid-case-file.md](docs/solid-case-file.md).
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

* A solid part that is exactly as hot as the last entry of a table over temperature is no longer refused as outside the table, which
  rounding could cause (F-1742, ADR 1798).
* **Results change for a start from a run on another mesh of tetrahedra.** Where the neighbours of a tetrahedron lie nearly in one
  plane with it, as at an edge of a body, the slope of the field was wrong without bound and the value put on the new mesh was
  clipped to the highest or lowest one near by. It now takes the slope from more cells. This concerns a restart on another mesh
  (`gradient` and `conservative`), `--interpolate-case` and the coarse start. A steady run converges to the same result from
  either start. In the Rust library `rcfd_post::surfaces::cell_gradients` and what is built on it had errors of any size there.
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
