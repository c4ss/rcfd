# The solid case file

A TOML file of its own for a linear solid model of `rcfd-fem` (F-386, [ADR 0438](adr/0438-f386-registration-solid-case-file.md)).
It is not a flow case: the flow reader (`rcfd run`, `Case::load`) refuses it and the solid reader refuses a flow case. It is read
and run by the library function `rcfd_api::solid_case::run_solid_case_file(path, out_dir)`, which writes the `.vtu` and a JSON
report. `rcfd solid <file> [--out <dir>] [--check] [--json]` runs any solid case file through `run_solid_case_any`, with
the same bytes, and the MCP tools `solid_check` and `solid_run` do the same ([ADR 0873](adr/0873-f405-registration-rcfd-solid-and-the-solid-tools.md),
[MCP tools](mcp-tools.md#solid-case-tools)). A case with `[nonlinear]` is run by `run_solid_case_any` too
([below](#the-nonlinear-static-analysis)). A case with one of the two tables of
[reduced parts and superelements](#reduced-parts-and-superelements) is run by `run_solid_case_any(path, out_dir)`, which
runs every solid case file.

In a project, `start_run` (or the Studio) runs any solid case file as a project run (F-1472,
[ADR 1605](adr/1605-f1472-registration-a-project-runs-a-solid-case-of-every-analysis.md)): the files of the case are in the
run's `output` folder, with the bytes `rcfd solid` gives but for the paths in the report. Only a static case also stores its
displacement and stress as fields for the canvas. A cancel ends the solve; the run then has no file, or all of them whole when
the writing had begun. `new_case` writes a solid case into `cases/`, from its text or as a copy, and `start_run` with `new_case` also
runs it (F-1608, [ADR 1695](adr/1695-f1608-registration-new-case-makes-a-solid-case.md)). `edit_case` changes
its settings in the file's own lines (F-1613, [ADR 1696](adr/1696-f1613-registration-edit-case-takes-solid-cases.md)). A file name that leads out of `output` is refused, for a static or modal case it is still taken as given.

Values are SI numbers or unit strings (`"200 GPa"`, `"1 MPa"`, `"7850 kg/m^3"`) checked against the dimension of the key. Named
tables (`[constraints.<name>]` and the like) are processed in ascending order of their names. Every problem (an unknown key, a
wrong type or unit, a missing key or set, a refusal of the model) is reported with its dotted key and line, all problems of a
file together.

The modes of a slender model may not reach the default `tolerance` with `residual_test` = `relative`, because the rounding of
its large stiffnesses is in the residual. After the 200 iterations they are then taken as they are if nothing but rounding is
left and the residual is at most 100 times the tolerance, also a tolerance the case gives. The report then has a sentence under
`warnings`, which `rcfd solid` prints too, with the residual reached and the tolerance asked. Above that the run ends with a message that names `residual_test = "backward"`, which measures the residual against the size of the matrices
([ADR 1607](adr/1607-f1481-registration-a-sound-beam-at-the-rounding-floor-of-the-eigensolver.md)).

## Tables

| Table | Keys |
| --- | --- |
| top level | `title` |
| `[mesh]` | `source` = `generator` (default) or `file`. Generator: `generator` = `box`, `element` = `hex8` / `tet4` / `tet10`, `origin` (3 lengths, default 0), `lengths` (3 lengths), `divisions` (3 integers). File: `file` (a Gmsh `.msh`, relative to the case file), `quadratic` (upgrade Tet4 to Tet10), `prisms` (default `false`; `true` reads a `.msh` of 6- or 15-node prisms as Wedge6 or Wedge15 through `gmsh_solid::read_file_with_prisms`, ADR 1153; read outside the schema), `element_order` = `linear` (default) or `file`, the cells of a `.msh` as the file has them ([below](#a-mesh-file-with-second-order-cells)). Every source: `excluded_sets` (a list of element sets left out of the model, default none; [below](#element-sets-excluded-from-the-model)). Fan blade: `generator` = `fan_blade`, `fan`, `blade`, `divisions` ([below](#the-fan-blade-and-the-centrifugal-load)). Sets of the mesh: `all`; per box face or Gmsh patch a node set and a surface set (`xmin` .. `zmax`, or the physical names); per Gmsh volume group an element set |
| `[node_sets.<name>]` | `by` = `box` (default; `box_min`, `box_max`: the nodes inside the box, bounds inclusive), `cylinder`, `radius_band` or `surface` ([below](#node-sets-by-cylinder-radius-band-or-surface)); `body` = a name or a list: only the nodes of these bodies ([below](#node-sets-of-one-body)) |
| `[materials.<name>]` | `element_set` (default `all`), `youngs_modulus`, `poisson_ratio`, `density` (default 0), `expansion` (default 0), `formulation` = `full` (default) / `bbar` ([below](#the-b-bar-elastic-material)); `kind` = `elastic` (default) or `hyperelastic` with `energy`, `mu`, `kappa`, `c10`, `c01` and `formulation` ([below](#the-hyperelastic-material)) |
| `[constraints.<name>]` | `set` (a node set), `components` (`["x", "y", "z"]` or a part), `value` (length, default 0) |
| `[loads.<name>]` | `kind` = `traction` (`set` a surface set, `traction` 3 pressures), `pressure` (`set`, `pressure`), `nodal_force` (`set` a node set, `force` 3 forces per node), `surface_force` (`set` a surface set, `force` 3 forces, the total; [below](#a-total-force-on-a-surface)), `gravity` (`acceleration`, no set), `centrifugal` (`axis`, `origin`, `speed`, no set) |
| `[analysis]` | `type` = `static` (default) or `modal`; modal: `modes` (default 6), `tolerance` (1e-10), `residual_test` = `relative` / `backward`, `free_free` (default `false`; `true` declares that the free rigid-body modes are meant, so `validate_case` raises no SD101 or SD102; [ADR 1084](adr/1084-f1080-registration-solid-rigid-modes-diagnostic.md)) |
| `[solver]` | static, and the states of `[fatigue.states]`. `method` = `direct` (default) or `cg`; for `cg`: `preconditioner`, `fill_level` (default 1) and `ordering` = `natural` / `node_rcm` (for `ic_fill` only), `tolerance` (1e-10), `max_iterations` (20000) |
| `[output]` | `vtu` (default `result.vtu`), `report` (default `report.json`), `surface` (with `[layout]`: an `.stl` file, [below](#a-part-cut-out-of-a-block-by-its-loads)); empty = not written |
| `[superelements.<name>]` | `file` (a reduced part file, relative to the case file), `set` (the node set of the model the part attaches to); both required |
| `[reduction]` | `interface` (a node set, required), `modes` (fixed-interface modes kept, default 0 = static condensation), `interface_enrichment` (Krylov blocks, default 0 = none), `cutoff` (a plain number in rad/s, default none), `residual_vectors` (default `false`), `load_patterns` (a list of names of loads, default empty), `file` (the part file written, default `part.cms`) |
| `[buckling]` | `factors` (default 2), `tolerance` (1e-10), `residual_test` = `backward` (default) / `relative` ([below](#buckling-pre-stressed-modes-and-rotating-modes)) |
| `[prestressed_modal]` | `modes` (default 6), `tolerance` (1e-10), `residual_test` = `relative` (default) / `backward` |
| `[rotating]` | `axis` (3 numbers, required), `origin` (3 lengths, default 0), `speeds` (rad/s, required, increasing), `modes` (default 4), `tolerance`, `residual_test`, `stress_stiffening` and `spin_softening` (default `true`), `coriolis` (default `false`), `campbell` (`"split"`, on a cyclic case; [below](#viscoelastic-and-creep-materials-fatigue-the-coriolis-option-and-random-vibration)), `orders` (default 1 to 4), `table` (default `campbell.csv`) |
| `[nonlinear]` | `steps` (required), `max_iterations` (20), `residual_tolerance` (1e-10), `energy_tolerance` (1e-10), `max_halvings` (5), `factor` = `envelope` / `supernodal`, `indefinite_tangent` (`false`), `indefinite_retry` (`false`), `formulation` = `full` / `incompatible`, `stabilisation` ([below](#the-nonlinear-static-analysis)); `study` = `static` / `transient`, `step` = `method` / `energy_momentum`, `time_step`, `initial` = `undeformed` / `steady_spin`, `spin_speed`, `spin_origin`, `initial_velocity` ([below](#the-nonlinear-transient-study)) |
| `[mesh_map]` | `kind` = `polar` / `rotate_z` (required), `angle` (degrees, `rotate_z`), `hex20` (default `false`) ([below](#cyclic-modes-harmonic-response-linear-transient-and-model-data)) |
| `[linear_constraints.<name>]` | `set` (node set), `direction` (3 numbers), `value` (length, default 0): `n . u = value` at each node |
| `[flat_faces.<name>]` | `set` (node set, required), `direction` (3 numbers, required), `force` (total, N, default 0 = free): the nodes share one displacement along the direction ([below](#a-face-that-stays-flat-and-moves-freely)) |
| `[rigid_sets.<name>]` | `set` (node set), `reference` (3 lengths); or `element_set` (an element set made rigid) in the place of `set`, with `reference` optional ([below](#a-rigid-element-set)) |
| `[supports.<name>]` | `kind` = `spring` (default; `set` a node set, `component`, `stiffness` N/m per node) / `foundation` (`set` a surface set, `stiffness` Pa/m) |
| `[cyclic]` | `low`, `high` (surface sets, default `ymin`, `ymax`), `axis` (default z), `origin`, `sectors` (required); only with `[cyclic_modal]`, or with `[rotating]` `campbell = "split"` |
| `[properties.<name>]` | `element_set` (required), `formulation` = `full` (default) / `bbar` / `incompatible` |
| `[cyclic_modal]` | `harmonics` (required, increasing, each at most N/2), `modes` (default 2), `tolerance`, `residual_test` |
| `[harmonic]` | `modes` (default 10), `tolerance`, `residual_test`, `damping_ratio` (default 0), `static_correction` (default `true`), `load` = `model` / `mode` with `mode`, `frequencies` (required), `relative_to_mode` (default 0) |
| `[transient]` | `time_step`, `steps` (required), `relative_to_mode`, `method` = `newmark` (`beta`, `gamma`) / `generalised_alpha` (`rho_inf`), `initial` = `rest` / `mode` with `mode`, `amplitude`; `modes`, `tolerance`, `residual_test` |
| `[orthotropic_materials.<name>]` | `element_set` (default `all`), `youngs_moduli`, `poisson_ratios`, `shear_moduli` (3 each, required), `density`, `expansion`, `axes` = `global` / `fixed` with `axis_1`, `axis_2`, `axis_3` ([below](#orthotropic-materials-the-direct-harmonic-solve-and-the-radiated-sound)) |
| `[direct_harmonic]` | `frequencies` (rad/s, required, increasing), `loss_factor` (default 0), `rayleigh_alpha`, `rayleigh_beta`, `threads` |
| `[radiated_sound]` | `set` (surface set), `density`, `sound_speed` (all required); only with `[direct_harmonic]` |
| `[viscoelastic_materials.<name>]` | `element_set`, `youngs_modulus`, `poisson_ratio` (required), `density`, `expansion`, `shear_weights`, `bulk_weights`, `relaxation_times` (required, one per term); only with `[time_stepping]` ([below](#viscoelastic-and-creep-materials-fatigue-the-coriolis-option-and-random-vibration)) |
| `[creep_materials.<name>]` | `element_set`, `youngs_modulus`, `poisson_ratio`, `coefficient`, `stress_exponent` (required), `time_exponent` (default 0), `density`, `expansion`, `activation` (J/mol, optional: the Arrhenius factor); only with `[time_stepping]` |
| `[time_stepping]` | `time_step` (s), `steps` (both required), `max_creep_increment` (default 0 = no limit), `max_halvings` (5), `max_iterations` (20), `residual_tolerance`, `energy_tolerance` (1e-10), `temperature` (K, optional; required with a creep `activation`) |
| `[fatigue]` | `mean_loads`, `alternating_loads` (load names, required, not empty) or, in their place, `[fatigue.states]` with the loads of each state ([below](#fatigue-from-named-load-states)); `frequency` (rad/s, required), `fatigue_strength`, `fatigue_exponent` (required), `endurance`, `mean_stress` = `none` / `goodman` (default) / `gerber` / `soderberg` with `ultimate_strength` or `yield_strength`, `equivalent` = `von_mises` (default) / `max_principal` / `sines` ([below](#the-mean-stress-of-a-fatigue-check)), `design_life`, `fields` (default `false`; `true` writes the life, damage rate and safety factor at the nodes into the `.vtu`); or, beside `[random_vibration]`, `method` = `narrow-band` / `dirlik` with `stress`, `plane_normal`, `fatigue_strength`, `fatigue_exponent` and `table` ([below](#damage-rate-and-life-of-a-random-stress)) |
| `[random_vibration]` | `modes` (6), `tolerance`, `residual_test`, `threads`, `damping_ratio` (required), `static_correction`, `excitation` = `force` / `base` with `direction`, `spectrum_frequencies` (Hz, increasing), `spectrum_values` (both required), `interpolation`, `set` (node set, required), `components`, `quantity`, `refinement`, `stress`, `table` and `stress_table` (file names; the second with `stress = true`), `patterns` (load names) and `correlation` (a matrix) |
| `[mass_properties]` | `sets` (element sets, required, at least one), `axis` (3 numbers, optional), `origin` (3 lengths, default 0), `file` (default `mass_properties.json`) ([below](#mass-centre-of-mass-and-inertia-of-element-sets)) |
| `[load_only.<name>]` | `element_set` (required): its elements carry loads and mass but no stiffness ([below](#load-only-element-sets)) |
| `[shell_sections.<name>]` | `element_set` (required) and either `thickness` with `material`, or `plies` (bottom first, each `{ material, thickness, angle }`, degrees); `orientation` (3 numbers, optional) ([below](#shell-sections)) |
| `[mode_stress]` | `mode` (from 1, required), `speed` (rad/s, with `[rotating]`, required there), and one amplitude: `displacement` (length) with `set` (node set), or `modal_coordinate` (m sqrt(kg)); `vtu` (default `mode_stress.vtu`) ([below](#stress-of-a-mode-at-a-stated-amplitude)) |
| `[damage]` | with `[fatigue.states]`: `blocks.<name>` (`states`, `cycles`, `factors`, `uniform_temperature` or `temperature_file`), `below_endurance` = `same_slope` / `no_damage` (required with an endurance limit), `allowed_sum` (default 1) ([below](#damage-summed-over-blocks-of-different-loads)) |
| `[temperature]` | `reference` (required), and one of `uniform`, `file` (CSV), `cut_out` (`true`: the field of the finished run of `[cut_out]`) or `boundaries.<name>` (`surface` with `temperature`, `flux`, or `film_coefficient` and `gas_temperature`: the case solves for the temperature); `contacts.<name>` (`surfaces`, `resistance`); `materials.<name>` (`temperatures`, `youngs_modulus`, `poisson_ratio`, `expansion`, `conductivity`, and for `[fatigue.states]` `fatigue_strength`, `fatigue_strength_cycles`, `fatigue_exponent`, `endurance`, `ultimate_strength`, `yield_strength`) ([below](#temperature-and-steady-heat-conduction)) |
| `[cut_out]` | `result` (the `.vtu` of a finished static run, required), `surfaces` (the cut faces, required), `distance` (length, default 0.05 of the cell there), `case` (the case file of that run), `temperature` (`false`: leave its temperature out) ([below](#a-cut-out-of-a-finished-run)) |
| `[layout]` | `volume_share` (required), `smallest_wall` (length, at least 3 cells, required), `rounds` (default 80, 10 to 1000), `continue_from` (the `layout.state` of a stopped run), `heat_weight` (with `[temperature]`); `cases.<name>` (`loads` = names of `[loads]` and `layout.forces`, `weight`, default 1), `forces.<name>` (`set` = a node set, `force`, `at`, `moment`), `full.<name>` and `empty.<name>` (`by` = `box`, `cylinder`, `radius_band` or `surface_file` with their keys, `outside`), `mould` (`direction`, required; `sides` 1 or 2, default 2; `draft` in degrees, default 2, 0 to 30) ([below](#a-part-cut-out-of-a-block-by-its-loads)) |
| `[bodies.<name>]` | in the place of `[mesh]`: `file` with `quadratic` or `element_order`, or a box (`element`, `origin`, `lengths`, `divisions`); the sets of a body are named `<name>.<set>` ([below](#several-bodies-ties-and-contact)) |
| `[ties.<name>]` | `surfaces` (two surface sets, required), `method` = `mortar` (default) / `node_to_surface`, `tolerance` (length, default 0.05 of the face size), `interference` (length, default 0) |
| `[contacts.<name>]` | `surfaces` (two surface sets, required), `interference` or `gap` (length, default 0, or an expression of the place), or `table` (CSV), `axis` with `axis_point` ([below](#a-gap-that-depends-on-the-place)), `drawn_distance` (`"count"`; [`"ignore"`](#several-bodies-ties-and-contact) takes the surfaces as lying on each other in the mesh), `penalty` (N/m^3, default 100 E/h), `friction` (coefficient, default 0) ([below](#friction-and-the-stages-of-a-loading)) |
| `[contact_solver]` | `steps` (default 1, in each stage), `stages` (lists of names of loads, default one stage with all), `tolerance` (length, default 1e-6 of the face size), `search_distance` (length), `max_iterations` (30; with friction 200), `sliding` (`"finite"`; [`"small"`](#one-answer-for-bodies-that-slide-little)), `open_start` (default false: a body may touch nothing at the start, [below](#a-body-that-starts-without-touching)), `symmetric_points` (default false: on faces of 10-node tetrahedra 12 points that treat the corners alike, [below](#several-bodies-ties-and-contact)), `condense` (`off`, `on` or `auto`: factor the bodies once and iterate on their contact nodes only, always or where it is estimated to be faster, [ADR 1724](adr/1724-f1643-registration-the-contact-solve-of-a-joint-spends-its-time-in-the-matrix-factor.md); once for the tightening of the preloads, the loads and all states, and again only where the report says why under `contact_condensation.again`, [ADR 1754](adr/1754-f1672-registration-tightening-and-loads-share-one-condensation.md)), `condensed_factor` (`"memory"`; `"file"` keeps the factor of the condensed bodies on the disk, [below](#less-memory-for-condensed-bodies)), `dense_steps` (`"exact"`; `"enough"` ends the steps at the contact unknowns earlier, [below](#where-the-time-of-a-cycle-goes)); with friction and `[fatigue.states]` also `state_path` = `separate` / `cycle` (required), `cycle` (names of all states), `max_passes` (20), `repeat_tolerance` (1e-3), `repeat_judges` (`change`; `change_and_missing`), `change_at` (sets whose own change is told), `repeat_at` (sets that judge in place of the whole model), `repeat_floor` (1e6 Pa) ([below](#fatigue-with-contacts-friction-and-preloads)) |
| `[stress_error]` | `limit` (default 0.1); an empty table is enough: the likely error of the stress, and whether the largest one can be trusted ([below](#how-far-the-stress-can-be-trusted)) |
| `[yielding]` | `materials.<name>` (`yield_strength`, `hardening`, `hardening_rule`), `cycles` (default 1), `cycle_stages` (default all): metal that yields ([below](#metal-that-yields)) |
| `[growth]` | `surface` (a surface set, required), `by` = `von_mises` (default) / `fatigue`, `target` (stress) or `target_safety`, `keep_volume`, `rounds` (30), `even_within` (0.02), `stay` (surface sets), `smallest_radius`, `smallest_wall`, `largest_move`, `smoothing` (lengths), `continue_from`, `[growth.cases.<name>]` with `loads`: the surface moves until its stress is even ([below](#a-surface-that-grows-where-its-stress-is-high)) |

Preconditioners of `method = "cg"`: `block_jacobi` and `ic0` (ADR 0282), `ic_fill` (the default, ADR 0357), `amg` (ADR 0305),
`amg_quadratic` (ADR 0370) and `amg_quadratic_smoothed` (ADR 0375) for Tet10 meshes.

`cg` also takes `[linear_constraints]`, `[rigid_sets]`, `[supports]`, `[flat_faces]` and `[ties]`, with each of these
preconditioners (F-1674, [ADR 1756](adr/1756-f1674-registration-flat-faces-with-the-preconditioned-conjugate-gradients.md)). An unknown
that more than 100 others follow, as the displacement of a flat face, stays out of the preconditioner: it costs a few iterations and no
memory. `[contacts]` and `[preloads]` have a factor of their own and do not take `[solver]`. What the solver refuses of a case, `rcfd solid --check`
refuses too.

`validate_case` warns (SD103, ADR 1597) of a material whose `sqrt(youngs_modulus / density)` is above 3e4 m/s, faster than sound in any solid: a density of 7.85 for steel is g/cm^3, not kg/m^3.

## A mesh file with second-order cells

A Gmsh file may have cells with nodes on their edges: 10-node tetrahedra, 20-node hexahedra. By default a case uses the nodes
at the corners alone and calculates with linear cells, which are stiffer and have flat faces. The case then says so
(F-1651, [ADR 1732](adr/1732-f1651-registration-a-solid-case-says-when-it-leaves-out-nodes-of-its-mesh-file.md)), with the
number of nodes in the file and the number used: `rcfd solid` and `rcfd solid --check` on the error stream and in `warnings`
of `--json`, every report in `warnings`, `solid_check` in `warnings`, `validate_case` as the warning `MG008`, a project run
in the reason of its end.

| Key in `[mesh]` | Cells calculated with |
| --- | --- |
| none | linear, from the corners |
| `quadratic = true` | 10-node tetrahedra with nodes in the middle of straight edges; a warning if those of the file lie elsewhere |
| `element_order = "file"` | the cells of the file as they are, with its own nodes, curved edges included; linear ones stay linear |

`element_order = "file"` reads tetrahedra, hexahedra and prisms and takes neither `quadratic` nor `prisms` beside it. The older
`prisms = true` reads the same cells. Files with 27-node hexahedra, or with linear and second-order cells together, are read
by their corners by default, and the warning says which file would work; `"file"` refuses them. `[bodies.<name>]` has the same
key for its file, and the surfaces inside a body that `[preloads.<name>] surface` names are read with it too.

Cells with curved edges are checked at the points where the calculation evaluates them (amendment 1 of the same record). A cell
folded there or at a node is refused at `mesh.file` with its number, its sets and the position. So is one that keeps less than
10 percent of its shape compared with the same cell with straight edges (with `prisms = true` a warning); below 50 percent the
case warns. A tetrahedron with an edge on a quarter of a circle keeps more than 56 percent, so a mesh with four cells or more
round a circle seldom gets there.

## Example

A cantilever with the root held as beam theory assumes (from `crates/rcfd-api/tests/solid_cases/cantilever_tet10.toml`):

```text
[mesh]
element = "tet10"
lengths = [2.0, 0.1, 0.1]
divisions = [40, 2, 2]

[node_sets.root_n0]
box_min = [-1e-9, -1e-9, 0.049999999]
box_max = [1e-9, 1e-9, 0.050000001]

[materials.steel]
youngs_modulus = "200 GPa"
poisson_ratio = 0.3

[constraints.root_x]
set = "xmin"
components = ["x"]

[constraints.root_n0]
set = "root_n0"
components = ["y", "z"]

[loads.tip]
kind = "traction"
set = "xmax"
traction = [0.0, 0.0, "-100 kPa"]
```

## Outputs

- Static: the `.vtu` of `rcfd_post::solid_output::write_solid_vtu` (displacement, nodal stress, von Mises, principal stresses
  and directions, reactions; element stress). Modal: the mesh with one point array `mode_<k>` per mode.
- Where elements of two materials share a node, the nodal stress is averaged over each material alone, weighted by the element volumes, and
  the arrays and the report show the material whose average has the largest von Mises stress there (the first in the order of the tables if
  equal; [ADR 1333](adr/1333-f1256-registration-nodal-stress-per-material-in-a-static-solid-case.md)). The stress jumps across such an interface;
  the element stress shows both sides. For `[fatigue]` see [below](#fatigue-where-two-materials-meet).
- The report (`format` = `rcfd-solid-report/1`): `mesh` counts, `unknowns`; static: `displacement` (largest magnitude and its
  node, componentwise minimum and maximum), `stress` (largest nodal and element von Mises), `reactions` (per constraint the sum
  of the reaction vectors over its set's nodes, and `total`), `solver` (name, iterations, restarts, relative residual, shift,
  breakdowns); modal: `frequencies` (Hz), `eigenvalues`, `solver` (iterations, shift, residuals); `outputs` (paths written).

### Which material and which body

A case with two or more materials on its elements, or with `[bodies]`, says in the `.vtu` and in the report which cell belongs to what
([ADR 1771](adr/1771-f1687-registration-a-solid-result-names-the-material-and-the-body-of-a-cell.md)). A case with one material and one
mesh, and a case with `[shell_sections]`, has none of this.

- **Cell arrays of the `.vtu`**, whole numbers from 1: `material`; with `[bodies]` also `body`; and `element_set`, if the mesh has a set
  beside `all`, with 0 for a cell in no set.
- **Sets that overlap.** The sets get their numbers from the smallest to the largest, equal ones by name. A set that shares a cell with a
  smaller one is not cut short: it has its own array `element_set:<name>` with 1 inside and 0 outside.
- **The names** are in the `<FieldData>` block of the file: the array `material:steel` holds the number of the material `steel`, and
  `body:<name>` and `element_set:<name>` likewise. The report has the same numbers in the lists `materials` and `bodies` (`number`, `name`,
  `elements`) and in `element_sets` (`numbers` and `own_arrays`).
- **Each entry of `materials` and `bodies`** has `von_mises_max` (`value`, `node`, `position`, and with load states the `state`),
  `element_von_mises_max` (static and nonlinear), and with `[fatigue]` `largest_damage`, `smallest_safety_factor` and
  `smallest_yield_safety_factor`. They come from the stress averaged over the elements of that material alone and from its own strengths.
  A material that cannot be judged alone has `not_judged` with the reason. `[random_vibration]` with `stress` gives
  `rms_von_mises_max`, and `[mode_stress]` has a list `materials` of its own.
- **The values of the whole part name their material**: `von_mises_max_material` and `element_von_mises_max_material` in `stress`, and
  `material` in the three entries of `[fatigue]`.
- **Where a value is of two materials.** Two tables with the same elastic data, density and expansion count as one material at a shared
  node: the value of the whole part there is averaged over both and judged with the smaller of their strengths, and its `material` is
  `a and b`. The entries of `materials` do not mix them.

`rcfd solid` prints a line for each material and body. The stored fields of a project run have the same cell fields, so a surface or a
cut can be coloured by them; the legend shows the numbers.

## Memory and time

A direct solve keeps a factor of the matrix in memory, and for a large part that factor is what the run needs. Its size follows from the
mesh and the constraints alone, so rcfd counts it before it solves (F-1632, [ADR 1713](adr/1713-f1632-registration-a-solid-run-says-its-memory-and-time-before-the-start.md)).

- `rcfd solid <case> --check` and the tools `solid_check` and `start_run` answer with `estimate` when the run needs at least 1 GB, or
  when its time can reach a minute: `memory_bytes`, `free_memory_bytes` (null when the system does not say it), the list
  `factorisations` (what, how large, how often) and `seconds` with its range, half to double. A smaller case gets the same reply as before.
- Every run of `rcfd solid` says on its error stream `expected:` with memory and time before the solve, at every size, and `took:` with the
  most memory it held and its time at the end. With `--json` both are in `cost`. On Windows the memory is asked for only after a run
  of 10 s or more (F-1771).
- A case with `[contacts]` or `[preloads]` gets it at every size, a small one without a time (F-1680,
  [ADR 1764](adr/1764-f1680-registration-the-check-tells-the-memory-of-a-case-with-contact.md)).
- With `[contacts]`, `memory_range_bytes` says how much runs of this kind, measured on Windows, took for such an estimate: 0.6 to 1.0 times it with
  `condense = "on"` (0.5 to 1.0 with cells that have nodes on their edges), 1.0 to 1.5 times it without. The largest of these runs had 78000 unknowns; a larger one can lie outside, with
  `condense` rather below. On Linux the estimate has 0.4 of a factor more, which the system library there keeps in use; that is
  measured in two small runs only. Of 15 later runs on Linux with ten-node cells and `condense`, seven took less than the range says, down to 0.38 times
  the estimate of that time, which still counted the factor of the whole stiffness: a limit that is refused can be enough, and the refusal names one that
  is taken. There is no range with `open_start`, for a layout, or where the heat solution needs the most.
- With `condense` the estimate counts the elimination that the run makes, of the bodies without their contacts, and the dense matrices
  of the contact unknowns, not the factor of the whole stiffness; for `"auto"` it makes the same choice as the run. If the contact nodes
  do not hold a body, which only the run finds out, the whole factor is made and the run needs more (F-1771).
- `condensed_factor` in the estimate says what a run with `condense` needs with the factor in a file and without, and the size of that
  file (F-1810). With `condensed_factor = "file"` there is no `memory_range_bytes`, since no such run was measured for it.
- With `[yielding]` (F-1771, [ADR 1827](adr/1827-f1771-registration-a-run-with-metal-that-yields-takes-less-time-and-says-how-long.md))
  `usual_times` comes from a rule: 6 factorisations for each stage and 1 for each load step, 16 and 4 with cells that have nodes on
  their edges, and 35 for each load step with friction; the range is half to double. The rule was made from counted runs of one model with at most
  12300 unknowns. `usual_seconds_range` goes from the product divided by 2.7 to the product times 2.7, which takes the errors of the
  count and of the speed as independent. That is a guess, and a run can lie outside. `memory_range_bytes` goes from all contacts open to
  all closed, widened by a guess for what is not counted. The report says the real number in `yielding.factorisations`, the log at the
  end of each contact solve with such metal.
- Where the memory cannot be known, `memory_bytes` is null and `why_not` says the reason. A run with `--max-memory` then starts with a
  warning, and the limit still ends it.
- With `condense = "on"`, `condensations` says how often the bodies are condensed: once, and again whenever the temperature changes the
  stiffness from one solve to the next. With `[preloads]` and a table of `youngs_modulus` or `poisson_ratio` that is twice, since the
  sections are tightened at the reference temperature. It costs time and no memory: the first is dropped before the second is made.
- `start_run` asks for the free memory only once the run service is up. In a project with a budget it does not ask; the estimate then says so
  in `free_memory_why` and names what tells it: `solid_check` or `rcfd project estimate`.
- A run that needs more memory than is free says so on its error stream before the solve, and goes on. In a project the line is in the
  run's `log.txt`.
- In a project the runner books this memory. A run that needs more than the whole budget books the whole budget: it starts when no other
  run is active, and it is never refused for its size. A `mem_mb` given with the run is booked instead.
- `rcfd project estimate` and a budget of time use the same numbers.

As an example, a bar of Tet10 with 93 x 23 x 23 nodes has about 147 thousand equations. A real factor of it takes about 1.8 GB, a complex
one about 3.5 GB.

What the numbers do not hold:

- The time is `null` where the number of factorisations is not known before: eigenvalues, `[nonlinear]`, creep. `why` says so, and the
  range of one factorisation is given. The steps of a linear transient run are not counted either.
- The time of a factorisation comes from a trial of the solver's own loops for 0.3 s, with what else the machine does at that moment.
  Building the matrix and ordering it are not in it.
- With `cg` the time is not known. The memory holds the matrices, the preconditioner while it is made, and the vectors; the entry
  `preconditioner` names it. Only the levels of `amg` are not counted, and `iterative` then says so.
- `approximate` is `true` for the harmonic indices of a sector and for superelements.
- What is free is asked once. Other programs can take memory later.

A conduction (`[temperature.boundaries]`) is solved before the loads. Its memory is counted too, in the entry `conduction`. The estimate is
the most that the run needs at any moment, not the sum of its parts.

While it runs, a case with a conduction writes a line for each step of it, and `cg` one when it starts, one when its preconditioner is made,
one for the first iteration, one every 10 s and one at the end. They are on the error stream of `rcfd solid` and in the `log.txt` of a run in
a project.

The default preconditioner `ic_fill` is most of the memory of `cg`: on a large mesh of Tet10 it takes up to three times what the matrix takes. With
`fill_level = 0` it needs less, with `preconditioner = "block_jacobi"` next to nothing, both for more iterations.

**A limit for the memory** (F-1668, [ADR 1750](adr/1750-f1668-registration-a-memory-limit-for-a-solid-run.md)):
`rcfd solid <case> --max-memory 12GB` (or `MB`, `GiB`, `MiB`). The run does not start when its estimate is above the limit, and the
message has both numbers; `--check` says the same. When reading the case and counting come near the limit already, it does not start
either. With a
`memory_range_bytes` it is refused only when the low end is above the limit too, and the message says the range and the smallest limit that lets it start;
otherwise it starts with a warning. While it runs it looks at the memory it holds, at least 20 times a second, and ends itself before
it holds more than the limit. Give it 0.6 GB more than the run needs, since a run that grows fast is ended that much earlier. Both give exit code 9. A run that ended itself keeps nothing of its solve
but the last state that `--checkpoint` saved, from which `--continue-from` goes on.

- In a project: `rcfd-runner start <case> --max-mem-mb 12000`, also with `rerun`. It is `max_mem_mb` in the settings of `run.json`, in units
  of 2^20 bytes, and only for solid cases. The run ends as `failed` with that message. `mem_mb` is another thing: it is what the runner
  books for a run, so that runs side by side fit, and no run is ended for it.
- The limit is for the memory in use by the run. On Windows the system sets aside more than that, up to half as much again.
- On Windows a small PowerShell process reads the number; it ends with the run. Where the number cannot be read, a run with a limit does
  not start.

To need less: `[solver] method = "cg"` for a static case, `[fatigue.states]` with `cg` for fatigue, `[nonlinear] factor = "supernodal"`,
or a coarser mesh.

## The hyperelastic material

A material table with `kind = "hyperelastic"` is a compressible hyperelastic material of `rcfd_fem::mat_hyper` (F-621,
[ADR 0864](adr/0864-f621-registration-case-file-key-for-hyperelastic-materials.md); the energies of
[ADR 0541](adr/0541-f425-registration-hyperelastic-materials-with-the-mean-dilatation-hex8.md)). A material without `kind`
is the isotropic linear elastic material, as before, bit for bit.

- `energy`: `neo_hookean` (default), `W = (mu/2)(Ibar1 - 3) + (kappa/2)(J - 1)^2`, with `mu` and `kappa`; or
  `mooney_rivlin`, `W = c10 (Ibar1 - 3) + c01 (Ibar2 - 3) + (kappa/2)(J - 1)^2`, with `c10`, `c01` and `kappa`.
- `mu`, `kappa`, `c10`, `c01`: pressures (numbers in Pa or unit strings such as `"1 MPa"`), required where they apply, no
  default. `mu` and `kappa` must be positive, `c10 + c01` positive (`c01` may be negative).
- `density` as for the elastic material; `youngs_modulus`, `poisson_ratio` and `expansion` are refused with this kind.
- `formulation`: `full` (default) or `bbar`, the mean-dilatation (B-bar) Hex8 of
  [ADR 0493](adr/0493-f390-registration-hex8-b-bar-and-incompatible-modes.md), the element for a nearly incompressible
  material (`kappa` much larger than `mu`). It is set on every block of the mesh that holds an element of the material's
  element set; each such block must be a Hex8 block held whole by the set (the box generator gives one block).
- Refused, each with its key and line: a key of the other energy or of the other kind (`energy`, `mu`, `kappa`, `c10`
  and `c01` with the elastic kind; `formulation` applies to both kinds), a missing required key, a modulus that is not positive, a value of
  another dimension, and `bbar` on Tet4, Tet10 or the fan blade's elements.

Every analysis of the file is linear: a static or modal analysis (and a reduction or a host case) takes a hyperelastic
material as its small-strain tangent, the isotropic elasticity of the shear modulus `G = mu` (Mooney-Rivlin `2 (c10 +
c01)`) and the bulk modulus `K = kappa` (the linearised material of
[ADR 0555](adr/0555-f620-registration-hyperelastic-materials-on-the-method-step-and-the-linear-paths.md)), so that `E =
9KG/(3K + G)` and `nu = (3K - 2G)/(2(3K + G))`. The finite-strain response is the [nonlinear static analysis](#the-nonlinear-static-analysis)
(F-973).

```text
[materials.rubber]
kind = "hyperelastic"
energy = "neo_hookean"
mu = "1 MPa"
kappa = "1 GPa"
density = 1100.0
formulation = "bbar"
```

## The B-bar elastic material

F-1010 ([ADR 1066](adr/1066-f1010-registration-elastic-bbar-key-without-rf-17.md), after
[ADR 1010](adr/1010-f1010-registration-elastic-material-takes-the-bbar-formulation.md)). The elastic material takes
`formulation` as the hyperelastic one does: `full` (default; a material without the key is read as before, bit for bit)
or `bbar`, the mean-dilatation Hex8 of [ADR 0493](adr/0493-f390-registration-hex8-b-bar-and-incompatible-modes.md), the
element for a nearly incompressible material (`poisson_ratio` near 0.5). It is set on every block of the mesh that holds
an element of the material's element set; each such block must be a Hex8 block held whole by the set. Every linear path
of the file takes the block (static, modal, reduction and host case, and the dynamic analyses: ADR 0493 D4,
[ADR 0525](adr/0525-f588-registration-hex8-formulations-on-the-remaining-linear-paths.md)). Refused, each with its key and
line: `bbar` on Tet4, Tet10 or the fan blade's elements, a value other than `full` or `bbar`, a
`[properties.<name>]` on a block the material already set, and `[nonlinear] formulation = "incompatible"` with a B-bar
material.

```text
[materials.seal]
youngs_modulus = "3 MPa"
poisson_ratio = 0.4999
density = 1100.0
formulation = "bbar"
```


## Node sets by cylinder, radius band or surface

F-1028 ([ADR 0949](adr/0949-f1028-registration-solid-node-sets-by-cylinder-radius-band-and-surface.md)). A node set
chooses its selector by `by`; without it the set is the box of `box_min` and `box_max`, as before. With `d = p - origin`,
`a` the unit vector of `axis`, `h = d . a` and `r` the distance of `p` from the axis (the length of `d - h a`):

- `by = "cylinder"`: the nodes with `r <= radius` and, if `axial = [h0, h1]` is given, `h0 <= h <= h1`. `radius` is
  required and above 0; `h0 < h1`.
- `by = "radius_band"`: the nodes with `r_min <= r <= r_max`; both required, `0 <= r_min < r_max`.
- `by = "surface"`: the nodes of the faces of the surface set `surface` of the mesh (a Gmsh patch, a face of the box, or
  `hub`, `tip`, `pressure`, `suction` of the fan blade), every node of each face, the mid-edge nodes of a quadratic face
  among them.
- `origin` (3 lengths, default the origin) and `axis` (3 numbers, any length but not zero, default `[0, 0, 1]`) are the
  axis of the cylinder and the band, as in the region selectors of mesh recipes.
- Refused, each at its key and line: a key of another selector (`radius` with `by = "box"`, `box_min` with a cylinder),
  a missing or invalid parameter, a selection that takes no node ("selects no node"), a surface set the mesh does not
  hold (with the names it holds), and a name already used by a set of the mesh (a Gmsh patch gives a node set of its own
  name, so a `surface` set of that patch takes another name).

For example, the root of the fan blade (rows of radius `r_hub` and the next), and the nodes of its pressure side:

```toml
[node_sets.root]
by = "radius_band"
r_min = 0.020359375
r_max = 0.027203125

[node_sets.pressure_nodes]
by = "surface"
surface = "pressure"
```

### Node sets of one body

A selector takes the nodes of every body that it meets. `body` keeps those of one body, or of a list of bodies (F-1743,
[ADR 1799](adr/1799-f1743-registration-a-node-set-of-one-body-and-a-step-between-flat-faces.md)). It goes with every `by`:

```text
[node_sets.head_end]
box_min = [0.0999, -1.0, -1.0]
box_max = [0.1001, 1.0, 1.0]
body = "head"                   # or ["head", "bolt"]
```

- The name is that of a table `[bodies.<name>]`, or of an element set of the mesh where one file holds several bodies.
- An unknown name is refused with the names there are, and so is a selection without a node of the body.
- **A surface of one body does it too, without a box:** `by = "surface"` with `surface = "head.xmax"` has the nodes of that face of the
  body `head`. For a body from a mesh file the surface is a group of the file, `head.<group>`. Where such a face exists it is the
  shorter way.

## Element sets excluded from the model

`mesh.excluded_sets` lists element sets that are not part of the model (F-1120,
[ADR 1279](adr/1279-f1120-registration-solid-element-sets-excluded-from-the-model.md)). The mesh file stays as it is.

```text
[mesh]
source = "file"
file = "part.msh"
excluded_sets = ["tip"]
```

- The elements of the sets and the nodes only they use are dropped. What is kept keeps its order and is numbered from 0, so
  the result has the bits of the model meshed without the region, if that mesh has its nodes and elements in the same
  order. A `.msh` file of hexahedra differs by rounding (about 1e-13 relative): the reader starts the cells at the cut from another
  corner when the cut is a boundary, and its patch `defaultFaces` does not hold the cut.
  Node and element numbers in the report and the `.vtu` are those of the reduced mesh.
- Every node, element and surface set is restricted to what is kept. A nodal force or a traction on a set that loses a part
  acts on the rest: the total load is smaller. A `surface_force` puts its whole force on the rest. A face between the excluded and the kept region stays in a surface set only as a
  face of a kept element.
- A material or a `[properties.<name>]` entry on an element set that is excluded whole is left out; it need not be deleted.
- A constraint, load, support or any other key that names a set of which nothing is left is refused with its key and line. So are
  an unknown name, a name given twice and an exclusion of every element, at `mesh.excluded_sets`.
- The key is read outside the schema, so a schema listing and `list_features` do not show it. `validate_case` and `inspect_mesh`
  still list the regions of the whole mesh and give an excluded element set the role `excluded`.

## A total force on a surface

`[loads.<name>] kind = "surface_force"` puts a known force on a surface set, whatever area the mesh gives it (F-1619,
[ADR 1700](adr/1700-f1619-registration-a-load-given-as-a-total-force-on-a-surface-set.md)):

```toml
[loads.bolt]
kind = "surface_force"
set = "seat"
force = ["12 kN", 0.0, 0.0]   # the total, not per node and not per area
```

- It acts as the uniform `traction` force / area. The area is that of the mesh, by the rule of the traction, so the nodal
  forces add up to `force` on a flat or curved face of any solid element.
- The report has `surface_forces.<name>` with `set`, `area`, `centre`, `traction` and `resultant`, the sum of the nodal forces.
  The resultant acts through `centre`. A face that came out too small shows in `area`.
- Every analysis that takes a `traction` takes it, and one that refuses loads refuses it. So do `[analysis] type = "modal"` and
  `[cyclic_modal]`, which use no load, and `[fatigue]` if the load is in neither of its cases. The area is that of the start and the
  direction stays fixed, also with large displacements.
- A set without area is refused at `loads.<name>.set`. Shells have no surface sets.
- The force is uniform over the set. The pressure of a pin in a bearing, larger in the middle than at the edge, is not in it.

## The fan blade and the centrifugal load

Two keys of F-593 ([ADR 0852](adr/0852-f593-registration-fan-blade-and-centrifugal-load-in-the-solid-case-file.md)), as
proposed in [ADR 0505](adr/0505-f593-registration-library-fan-blade-mesher-in-rcfd-fem-builders.md); a case without them
runs as before.

**The mesh source** `[mesh] generator = "fan_blade"` meshes one blade of a fan design with
`rcfd_fem::builders::computer_fan_blade_tet10` (quadratic tetrahedra, the structured split of the fan-blade demonstration):

- `fan`: a table, the fan design `rcfd_mesh::fan_design::ComputerFan` in its own form (plain SI numbers and degrees; every
  field required except `deviation`). Absent: `ComputerFan::default()`, the 120 mm illustration of the parameter schema.
- `blade`: the blade index, default 0; at or above the fan's `n_blades` it is refused.
- `divisions`: `[n_c, n_t, n_s]`, the cells along the chord (at least 2), through the thickness and along the span; default
  `[12, 2, 8]`.
- Sets: the element set `all`; node sets `all`, `hub` and `tip`; surface sets `hub`, `tip`, `pressure` and `suction`.
- Refused: `fan` or `blade` with `generator = "box"` or `source = "file"`; `element`, `origin` or `lengths` with
  `fan_blade`; a fan design that does not read (an unknown key, a wrong type, a missing field) or whose blade does not
  validate.

**The load** `[loads.<name>] kind = "centrifugal"` is the centrifugal load of the whole model turning about an axis:

- `axis`: three numbers, the direction (any length, not zero); required.
- `origin`: three lengths, a point on the axis; default the origin.
- `speed`: the angular speed in rad/s, a plain number (a string with a unit, such as `"2000 rpm"`, is refused); required.
- Refused: a `set`, the keys of other kinds, a zero or non-finite axis, a non-finite speed; `axis`, `origin` and `speed`
  with another kind.

```text
[mesh]
generator = "fan_blade"
blade = 0
divisions = [12, 2, 8]

[materials.pa]
youngs_modulus = 2.5e9
poisson_ratio = 0.38
density = 1300.0

[constraints.hub]
set = "hub"
components = ["x", "y", "z"]

[loads.spin]
kind = "centrifugal"
axis = [0.0, 0.0, 1.0]
speed = 209.43951023931953
```

This is the blade of the demonstration at 2000 rpm; it gives the bits of the same model built by library calls.

## Reduced parts and superelements

Two tables, both off unless given (F-616, [ADR 0785](adr/0785-f616-registration-case-file-keys-for-superelements-and-interface-enrichment.md));
a case without them runs as before, bit for bit.

**A part case** has a `[reduction]` table. Its model is built as any case's and reduced to the node set `interface` by
the fixed-interface reduction of [ADR 0469](adr/0469-f430-registration-substructuring-craig-bampton.md) with `modes`
modes; `interface_enrichment = p` adds `p` Krylov blocks of the interface enrichment of
[ADR 0532](adr/0532-f603-registration-craig-bampton-interface-enrichment.md) (one block is the residual flexibility of
the omitted modes for the inertia load of the constraint modes). Three more keys are optional
([ADR 0797](adr/0797-f889-registration-case-file-keys-of-the-reduction.md)):

- `cutoff` keeps every fixed-interface mode below an angular frequency in rad/s
  ([ADR 0474](adr/0474-f552-registration-craig-bampton-residual-vectors-cutoff.md)) instead of a count: `modes` must then be
  0 or absent. It is a plain number; a string with a unit is refused (`"Hz"` would be read as 1/s).
- `residual_vectors = true` adds the static residual vector of the interior load of the case, the sum of its loads (ADR
  0474). It is refused where that sum has no part outside the interface and the constraints.
- `load_patterns = ["b", "a"]` adds one residual vector per named load, in the order of the list
  ([ADR 0511](adr/0511-f559-registration-craig-bampton-residual-vectors-of-load-patterns.md)). The loads stay loads of the
  model. An unknown name, and a load with no part outside the interface and the constraints, are refused; a vector in the span
  of the modes and the vectors before it is dropped by the reduction.

Nothing is solved: the run writes the part file and a
report with `analysis` = `reduction` and the sizes of the part. `[analysis]`, `[solver]`, `[superelements.<name>]` and
`output.vtu` do not apply and are refused. The constraints of a part must have the value 0.

```text
[mesh]
element = "hex8"
lengths = [0.5, 0.1, 0.08]
divisions = [8, 2, 2]

[materials.steel]
youngs_modulus = 2.1e11
poisson_ratio = 0.3
density = 7850.0

[constraints.clamp]
set = "xmin"
components = ["x", "y", "z"]

[reduction]
interface = "xmax"
modes = 5
interface_enrichment = 1
file = "root.cms"
```

**A host case** names part files in `[superelements.<name>]` tables. Each part is attached to the model at the nodes of
`set` as a superelement ([ADR 0536](adr/0536-f553-registration-reduced-parts-as-superelements.md)): every boundary node of
the part must lie on a node of the set (within 1e-9 of the largest extent of the mesh) and every node of the set must be a
boundary node of the part. The parts are attached in ascending order of their names; the unknowns of the combined model
are the model's, then the generalised coordinates of each part. The loads the part was reduced with act on the combined
model.

```text
[superelements.root]
file = "root.cms"
set = "xmin"
```

- `[analysis] type = "static"` solves the combined model directly (`solver.method` must be `direct`); `type = "modal"`
  gives its lowest modes with the `modes`, `tolerance` and `residual_test` of the table.
- The report has `superelements` (per part: `name`, `file`, `set`, `boundary_unknowns`, `generalised_coordinates`,
  `offset`), `unknowns` of the combined model, and for a static run the `displacement` of the model's own nodes, for a
  modal run `frequencies` and `eigenvalues`. The `.vtu` is the model's mesh with `displacement` or `mode_<k>`.
- Not available in a run with superelements: stresses and reactions, the displacements inside a part, a CG solver, and
  a harmonic analysis (the case file has none). The node sets where parts attach must be free of constraints, and every
  constraint of the model must have the value 0.
- `run_solid_case_file` refuses a case with one of the two tables and names `run_solid_case_any`.

## Buckling, pre-stressed modes and rotating modes

Three tables of F-403 ([ADR 0863](adr/0863-f403-registration-solid-case-buckling-prestress-rotating.md)), each an analysis
built on a pre-stress; at most one per case, and a case without them runs as before, bit for bit. They have a schema of
their own, `rcfd_api::solid_case::intermediate_schema()`, beside `schema()`; a case with one of them is run by
`run_solid_case_any` (`run_solid_case_file` refuses it and names that function). `[analysis]`, `[reduction]` and
`[superelements.<name>]` do not apply with them and are refused.

**`[buckling]`**: the static solve of the case's constraints and loads (with `[solver]`), its pre-stress, then the lowest
positive load factors of linear buckling ([ADR 0390](adr/0390-f395-registration-geometric-stiffness-prestressed-modes-and-buckling.md)):
the loads times `factors[j]` buckle in mode `j`. At least one `[loads.<name>]` is required. The `.vtu` has one point array
`mode_<k>` per factor; the report has `analysis` = `buckling`, `factors`, `exhausted` (the bound below which there is no
further factor, when fewer than asked exist; a load with no compression gives no factor and the bound) and `solver`
(`iterations`, `residuals`, `sturm_shift`, `sturm_counted`).

**`[prestressed_modal]`**: the same pre-stress, then the lowest modes of `K + K_sigma` (ADR 0390). At least one load is
required. The `.vtu` and the report are those of a modal analysis, with `analysis` = `prestressed_modal`.

**`[rotating]`**: the modes of the part spinning about `axis` through `origin` at each speed of `speeds`, in the rotating
frame, with the centrifugal pre-stress (`stress_stiffening`) and the spin-softening mass (`spin_softening`), tracked from
speed to speed by the modal assurance; the crossings with the engine orders `orders` and the losses of stiffness are those
of the Campbell table of [ADR 0403](adr/0403-f396-registration-rotating-part-modes-and-campbell-table.md). Speeds are plain
numbers in rad/s (a string with a unit is refused), at least 0 and strictly increasing. The pre-stress is the centrifugal
load at 1 rad/s of the case's constraints, so `[loads.<name>]` and `output.vtu` are refused. The run writes the table as CSV
(`table`) and the report: `analysis` = `rotating_modal`, `axis`, `origin`, `orders` and `campbell` (the speeds, each track's
frequencies in Hz and modal assurance, the losses of stiffness, the crossings with speed and frequency).

```text
[mesh]
element = "hex8"
origin = [0.0, -0.025, -0.025]
lengths = [1.0, 0.05, 0.05]
divisions = [40, 1, 1]

[materials.steel]
youngs_modulus = 2.0e11
poisson_ratio = 0.0
density = 7850.0

[constraints.a_root]
set = "xmin"
components = ["x", "y", "z"]

[constraints.b_lateral]
set = "all"
components = ["y", "z"]

[rotating]
axis = [0.0, 0.0, 1.0]
speeds = [0.0, 500.0, 1000.0, 2000.0, 4000.0, 7000.0]
modes = 2
```

This is the radial bar of ADR 0403; the files of the checks are under `crates/rcfd-api/tests/solid_cases_si/`.

## Stress of a mode at a stated amplitude

**This is not the stress of a real vibration.** A mode has no size and no sign of its own. `[mode_stress]` (F-1054,
[ADR 1581](adr/1581-f1054-registration-stress-of-a-mode-at-a-stated-amplitude.md)) gives the stress and strain of a free
vibration in one mode *if* it had the amplitude you state. The amplitude is your input. For the response to a load with
damping use `[harmonic]`, `[random_vibration]` or `[fatigue]`.

```toml
[mode_stress]
mode = 1                 # from 1; with [rotating] the track of the Campbell table
speed = 200.0            # with [rotating] only: one of rotating.speeds, a plain number in rad/s
displacement = "1 mm"    # the largest displacement on `set`, or instead: modal_coordinate = 0.01
set = "xmax"
```

It goes with `[analysis] type = "modal"`, `[prestressed_modal]` and `[rotating]`, with or without `coriolis`. The run writes
its other files as without the table, and `mode_stress.vtu` and the entry `mode_stress` of the report.

- **Amplitude and sign.** The report gives the amplitude as stated, the modal coordinate that follows from it, and the node
  and component taken as positive (the largest displacement component on the set). For a complex mode that component is
  real, so phase 0 is the moment at which it peaks. The largest displacement of a node of a complex mode is the longest
  half axis of its ellipse.
- **`alternating_von_mises`** is the von Mises stress of the stress *amplitudes* alone. **`mean_von_mises`** is that of the
  mean state alone: the static stress of the loads with `[prestressed_modal]`, the centrifugal stress at the speed with
  `[rotating]` (also with `stress_stiffening = false`), and none (`null`) for a plain modal analysis. The two are reported
  side by side. Do not add them: the von Mises stress of the sum is another number.
- **Arrays of a real mode:** `displacement`, `strain` (engineering shear), `stress`, `principal_strain`, `principal_stress`
  with their directions, `equivalent_strain`. **Of a complex mode:** `displacement_re` and `displacement_im`,
  `stress_amplitude`, `stress_phase` (degrees), `strain_amplitude`, `strain_phase`, and the largest principal stress over the
  cycle with its direction. Component `k` at time `t` is `amplitude cos(w t + phase)`. With a mean state also `mean_stress`.
  Tensors are in the order xx, yy, zz, xy, yz, zx.
- **`energy`** in the report compares the strain energy, with the parts of springs, pre-stress and speed, against
  `w^2 a^2 / 2`. `relative_difference` rises with the ratio of the largest to the asked eigenvalue: small for a stocky part,
  larger for a very slender one.
- **Refused:** a sector, shells, every other analysis, a temperature field, a mode that grows or decays, a missing, zero or
  second amplitude. The nodal stress at a clamped edge or a sharp corner grows with the mesh.

The table has a schema of its own (`mode_stress_schema`), outside the schema of the file.

## The nonlinear static analysis

The table `[nonlinear]` (F-973, [ADR 0867](adr/0867-f973-registration-solid-case-nonlinear-static-analysis.md)) runs the
load-stepping Newton driver `rcfd_fem::nonlinear::solve` instead of the linear static solve: total Lagrangian solids, the
case's loads (as dead loads) and its prescribed displacements times the load factor, from 0 to 1 in `steps` equal steps, each
solved by Newton's method with the consistent tangent; a failed attempt halves the increment. A hyperelastic material
([above](#the-hyperelastic-material)) is taken at finite strain, the elastic material as St. Venant-Kirchhoff. The table has a
schema of its own, `rcfd_api::solid_case::nonlinear_schema()`, beside `schema()`; a case without it runs as before, bit for
bit. It is run by `run_solid_case_any` (`run_solid_case_file` refuses it and names that function).

- `steps`: the load steps, at least 1; required.
- `max_iterations` (default 20), `residual_tolerance` (1e-10), `energy_tolerance` (1e-10), `max_halvings` (5): the
  tolerances and counts of `NewtonOptions`; the tolerances must be positive and finite.
- `factor`: the factor of the tangent, `envelope` (default, the envelope `L D L^T` after reverse Cuthill-McKee) or
  `supernodal` (the supernodal `L D L^T` after nested dissection).
- `indefinite_tangent`: `true` accepts a regular tangent that is not positive definite (ADR 0694 D2); default `false`, where
  a negative pivot refuses the attempt.
- `indefinite_retry` (F-842, [ADR 1270](adr/1270-f842-registration-inertia-and-retry-in-the-nonlinear-report.md)): `true`
  repeats an attempt that a negative pivot refused once more with the indefinite tangent (ADR 0719), and reports the
  inertia of every accepted increment (below); default `false`. Refused with `indefinite_tangent = true` and with
  `study = "transient"`.
- `formulation`: `full` (default) or `incompatible`, the incompatible-mode Hex8 on every block of the mesh (each must be
  Hex8, and no material may set `formulation = "bbar"`).
- `stabilisation`: with `formulation = "incompatible"`, the rule of the stabilisation of the modes: `off` (default),
  `rest_stress`, `deviatoric` or `linear_stress` (rule L).
- Refused, each with its key and line: an unknown key, a missing `steps`, a value out of range, `stabilisation` with
  `formulation = "full"`, `incompatible` on a mesh that is not all Hex8 or with a B-bar material, and `[analysis]`,
  `[solver]`, `[reduction]`, `[superelements.<name>]` or a table of ADR 0863 in the same case. A failure of the driver
  (an inverted element, a singular tangent after the halvings) is reported at `nonlinear` with the library's text.

The report has `analysis` = `nonlinear_static`, `unknowns`, `displacement` and `reactions` as a static report, `cauchy_stress`,
`solver` (`name` = `newton` and the keys of the table) and `increments`: one object per converged increment, `step`,
`load_factor`, `halvings`, `iterations`, `residuals` and `energies`.

With `indefinite_retry = true` each increment also has `inertia`, the number `nu` of negative eigenvalues of the tangent at
the accepted state (`null` if its factor refuses a pivot), and `retried`, whether the retry accepted it; `solver` has
`indefinite_retry`. An accepted state with `nu > 0` is an equilibrium that is not shown to be stable: the report then has
the list `warnings`, one text for each such increment and for each whose inertia is `null`. `rcfd solid` prints the same.

`cauchy_stress` (F-1011, [ADR 1011](adr/1011-f1011-registration-cauchy-stress-in-the-nonlinear-static-output.md),
[ADR 1256](adr/1256-f1011-registration-landing-the-cauchy-stress-of-the-nonlinear-static-output.md)) is the stress in the
deformed body, `sigma = F S F^T / det F` from the second Piola-Kirchhoff stress `S` of the driver, in the order xx, yy, zz,
xy, yz, zx: `nodes` and `elements` (six numbers each), `nodes_von_mises` and `elements_von_mises`, and the largest of the
last two with their indices (`von_mises_max`, `von_mises_max_node`, `element_von_mises_max`,
`element_von_mises_max_element`). An element's value is the mean over its points, a node's the mean of the values
extrapolated from its elements, both weighted by reference volume. It is `null` (`NaN` in the `.vtu`) for a shell, and at a
node that joins different materials or belongs to no Tet4, Hex8, Tet10 or Hex20. The `.vtu` has the point array
`displacement`, then `cauchy_stress` and `cauchy_von_mises` as point and as cell arrays.

```text
[nonlinear]
steps = 10
factor = "supernodal"
formulation = "incompatible"
stabilisation = "linear_stress"
indefinite_tangent = true
```

These are the keys of the punch block of ADR 0694 (`crates/rcfd-api/tests/solid_cases_si/nonlinear_block16.toml`), which gives
the bits of the same model run by library calls.

## The nonlinear transient study

With `study = "transient"` the table `[nonlinear]` (F-1142,
[ADR 1002](adr/1002-f1142-registration-solid-case-nonlinear-transient-study-and-energy-momentum-step.md)) runs the
nonlinear transient integrator `rcfd_fem::nl_transient::Integrator` of
[ADR 0479](adr/0479-f423-registration-nonlinear-transient-newton-in-newmark-generalised-alpha.md) instead of the
load-stepping driver, through `run_solid_case_any` (or `run_nl_transient` on a built case). The keys are fields of
`[nonlinear]`, so a case without them runs as before, bit for bit.

- `study`: `static` (default, the analysis above) or `transient`.
- `step`: `method` (default, the average-acceleration Newmark step) or `energy_momentum`, the energy-momentum conserving
  midpoint step of [ADR 0514](adr/0514-f570-registration-energy-momentum-conserving-step-for-nonlinear-transient-dynamics.md)
  (isotropic elastic solids of the full formulation only; the library refuses other models at `nonlinear.step`).
- `time_step`: the step in seconds, required, finite and above 0. `steps` is the number of time steps.
- `max_iterations`, `residual_tolerance`, `energy_tolerance`, `factor` and `indefinite_tangent` are the Newton options of
  each step; `max_halvings` the halvings of the time step.
- `initial`: `undeformed` (default): `u = 0` and `v = omega e_z x (X - c) + V`; or `steady_spin`: the steady spin of a
  free, unloaded body about the axis `z` through `c`, solved first by the Newton driver with the centrifugal force of the
  turning frame and the three planes of symmetry through `c` held (ADR 0479 D5), then `v = omega e_z x (X + u - c) + V`.
  The body must be symmetric about those planes; the code does not test it.
- `spin_speed` (`omega`, rad/s, default 0; not 0 with `steady_spin`), `spin_origin` (`c`, three lengths, default the
  origin) and `initial_velocity` (`V`, three numbers in m/s, default zero).
- The loads of the case are held constant over the run. Refused, each with its key and line: the keys above (but `study`)
  with `study` static, a missing or non-positive `time_step`, a `spin_origin` or `initial_velocity` of other than three
  numbers, `steady_spin` without a spin speed or in a case with `[constraints.<name>]` or `[loads.<name>]`, and a plane of
  symmetry that holds no node (at `spin_origin`).

The report has `analysis` = `nonlinear_transient`, `unknowns`, `study` (the keys above and `steady_iterations`), `solver`,
`start` and `end` (`time`, `kinetic_energy`, `strain_energy`, `momentum`, `angular_momentum`) and `increments` (per step
`step`, `halvings`, `iterations`, `residual`). The `.vtu` has the point arrays `displacement` and `velocity` at the end.
The `rcfd solid` command and the MCP tool `solid_run` run such a case, write its files and return its report and the
paths written, with the analysis `nonlinear_transient` (F-1144,
[ADR 1016](adr/1016-f1144-registration-nonlinear-transient-report-in-rcfd-solid-and-solid-run.md)); `rcfd solid --check`
and `solid_check` name it the same way. The text form prints no line per step; the steps are in the report's `increments`.

```text
[nonlinear]
study = "transient"
step = "energy_momentum"
steps = 50
time_step = 0.01
residual_tolerance = 1e-7
initial = "steady_spin"
spin_speed = 6.283185307179586
spin_origin = [0.5, 0.0, 0.0]
initial_velocity = [0.5, 0.25, 0.1]
```

These are the keys of the spinning bar of ADR 0514 (a `[10, 2, 2]` Hex8 box of `1 x 0.02 x 0.02` from `[0, -0.01,
-0.01]`, `E = 2e9`, `nu = 0.3`, `rho = 7850`), which gives the bits of the same bar run by library calls.

## Cyclic modes, harmonic response, linear transient and model data

The tables of the second part of F-403 ([ADR 0866](adr/0866-f403-registration-solid-case-cyclic-harmonic-transient.md)),
checked by `intermediate_schema()` beside `schema()`; a case without them runs as before, bit for bit. The three analyses
are at most one per case, together with `[buckling]`, `[prestressed_modal]` and `[rotating]`, and are run by
`run_solid_case_any` (`run_solid_case_file` refuses them and names that function); `[analysis]`, `[reduction]` and
`[superelements.<name>]` do not apply with them. The model data may also be given to a static or modal case.

**`[mesh_map]`** moves the nodes of the box generator: `polar` reads the box point `(r, phi, z)`, phi in radians, as `(r
cos phi, r sin phi, z)` (the inner radius `mesh.origin[0]` must be positive); `rotate_z` turns it by `angle` degrees about
z. `hex20 = true` upgrades the Hex8 box to Hex20 with every node placed by the map, so a ring sector has curved edges.
Node sets by box select on the moved nodes. Not with a mesh file or the fan blade.

**`[linear_constraints.<name>]`** holds `n_x u_x + n_y u_y + n_z u_z = value` at every node of `set`, with `n` as written
(a skew roller is `direction` the normal of the face); **`[rigid_sets.<name>]`** makes the nodes of `set` follow the
reference point rigidly; **`[supports.<name>]`** adds springs to ground (ADR 0296). They are added after the
`[constraints.<name>]` of the case, and a model with one of them is solved on the library's transformation path.
**`[properties.<name>]`** sets the formulation of the solid blocks of `element_set` (each block whole, and not one with
a property already, such as a hyperelastic `bbar`).

**`[cyclic]`** with **`[cyclic_modal]`**: the sector's modes at each harmonic index of `harmonics` (ADR 0386); an index
above N/2 is refused. The report has `analysis` = `cyclic_modal`, `sectors` and per harmonic `harmonic`, `multiplicity`,
`eigenvalues`, `values`, `frequencies`, `pair_splits`, `residuals`, `iterations`, `shift`; no `.vtu` is written.

**`[harmonic]`**: the steady response by mode superposition (ADR 0391) to the case's loads (`load = "model"`, at least one
load) or to `M phi_mode` of the basis (`load = "mode"`, no load), at each angular frequency of `frequencies` (rad/s, or
multiples of `omega_m` with `relative_to_mode = m`). The `.vtu` has `re_<j>` and `im_<j>` per frequency; the report
`omegas`, the basis `eigenvalues` and `frequencies` and per frequency the `peaks` (largest amplitude, its node, component
and phase).

**`[transient]`**: Newmark or generalised-alpha integration (ADR 0389) of `steps` steps of `time_step` (seconds, or
`omega_m dt` with `relative_to_mode = m`), from rest or from `amplitude` times mode `mode`; the case's loads act with the
factor 1 from `t = 0`. The `.vtu` has the last `displacement` and `velocity`; the report `time_step`, `omega`, and per step
`time`, `kinetic` and `strain` energy and, from a mode, the `modal_coordinate` `q` and `p` of that mode.

```text
[mesh]
element = "hex8"
origin = [0.975, 0.0, -0.05]
lengths = [0.05, 0.5235987755982988, 0.1]
divisions = [1, 6, 1]

[mesh_map]
kind = "polar"
hex20 = true

[materials.steel]
youngs_modulus = 2.0e11
poisson_ratio = 0.0
density = 7850.0

[cyclic]
sectors = 12

[cyclic_modal]
harmonics = [0, 2, 3]
```

This is a twelfth of the thin ring of ADR 0386; the files of the checks are under `crates/rcfd-api/tests/solid_cases_si/`.

## The speed history of the linear transient

`[transient.speed_history]` turns the part of a `[transient]` case with a speed that varies in time
([ADR 1121](adr/1121-f1073-registration-solid-transient-speed-history.md),
[ADR 1296](adr/1296-f1211-registration-pre-stress-and-euler-stiffness-in-the-solid-speed-history.md)). The displacements are
those in the frame that turns with the part.

```text
[transient.speed_history]
times = [0.0, 1.0, 2.0]        # s, increasing; the run lies inside them
speeds = [0.0, 300.0, 300.0]   # rad/s, one per time, linear in between
axis = [0.0, 0.0, 1.0]
origin = [0.0, 0.0, 0.0]       # optional, a point on the axis
coriolis = true                # optional, default false
spin_softening = true          # optional, default false
prestress = true               # optional, default false
```

The centrifugal load and the load of the angular acceleration on the part's own mass are always there. The three optional keys add
terms of the displacement:

| Key | Adds, on the left of the equation |
|---|---|
| `coriolis` | `2 rho omega a x u'` |
| `spin_softening` | `-omega^2 M_perp u`, the growth of the centrifugal load with the displacement away from the axis |
| `prestress` | `omega^2 K_sigma u`, the stiffening by the stress of the centrifugal load, and `rho alpha a x u`, the load of the angular acceleration on the displacement |

`prestress` does not add the spin softening. At constant speed a run with both settles to the static result with the stiffness of
`[rotating]`, `K + omega^2 (K_sigma - M_perp)`; with one of the two only, half of the effect of the speed on the stiffness is missing.

The pre-stress is that of the centrifugal load alone. The other loads of the case act fully, but their stress does not stiffen
the part. `prestress` is refused with shells, `[linear_constraints]`, `[rigid_sets]`, `[supports]`, `[load_only]`, a centrifugal load of
the case's own, `[nonlinear]`, and on a body that its constraints do not hold. The energy `strain` in the report is that of the elastic
stiffness; it does not contain the work of `K_sigma`.

With one of the three keys each step solves an unsymmetric system, which is factored again whenever the speed or its slope changes:
at every step of a ramp, once at constant speed.

### The speed of a flow run

In place of `times` and `speeds` the table can name the motion history that a flow run wrote
([ADR 1300](adr/1300-f1074-registration-solid-case-reads-a-flow-runs-motion-history.md)): a run of the project the case file lies in,
or a file.

```text
[transient.speed_history]
run = "r-20261222T101500-1a2b"           # runs/<id>/output/motions/<motion>.csv of the project
motion = "rotor"

[transient.speed_history]                # or
file = "../flow/out/motions/rotor.csv"   # relative to the case file's folder
motion = "rotor"                         # optional, default the file's name
flow_case = "../flow/case.toml"          # needed when the file is not in the folder of a run
```

- **Time and speed** are the columns `time_s` and `speed_rad_s`, linear between the rows; `t = 0` is the start of both runs. The
  acceleration is the slope of the segment, not the column of the file. The history may be longer than the run, not shorter.
- **Axis and origin** are those of the motion in the case the flow run had; leave `axis` and `origin` out to take them. If they are
  given and differ (more than 1e-6 in angle, or 1e-6 of the part's largest radius off the axis), or the axis points the other way, the
  case is refused as CP007.
- **The run** must have finished, or been cancelled. A run that is queued, running, paused or failed is refused.
- **The report** has `speed_history` with the run, the motion, the file, its hash, its rows and time span, and the motion's axis.

`rcfd solid --check`, `solid_check` and `validate_case` find all of this without a run, except the length when `relative_to_mode` sets the step.

## A rigid element set

`rigid_sets.<name>.element_set` makes a region of the mesh rigid (infinite stiffness; F-1121,
[ADR 1280](adr/1280-f1121-registration-a-rigid-element-set-of-the-solid-case.md)):

```text
[rigid_sets.hub]
element_set = "hub"
```

The nodes of the set's elements follow one reference point, as if a node set of them had been written with `set`; the results
are the same bit for bit. `reference` (3 lengths) names the point; without it the point is the centre of mass of the element
set, which needs a positive density on its elements and Tet4, Tet10, Hex8 or Hex20 elements. The region keeps its material
table: its density gives the region's mass and inertia in the modal, rotating and harmonic analyses; its Young's modulus has
no effect on the result. `set` and `element_set` together are refused.

- The stress in the region is zero in the output and has no meaning.
- **Rotating and pre-stressed analyses.** Without stress a rigid region has no stress stiffening of its own. Its mass acts in full
  (in the load, the inertia and the spin softening), but the rotations of the region miss the term by which a very stiff elastic
  region is stiffened by its own centrifugal load. The two differ there by a share of the square of the speed (ADR 1280,
  Arithmetic 6); for a region that turns noticeably in its modes, use a stiff material instead. The library can add the term
  (`Prestress::with_rigid_sets`, `RotatingOptions::rigid_set_stiffening`; F-1254,
  [ADR 1352](adr/1352-f1254-registration-stress-stiffening-of-a-rigid-set.md)); no key of the case file sets it yet.
- A stiff material in the place of the key: a factor of 1e3 to 1e6 on Young's modulus approaches the rigid result as one over the
  factor. At 1e9 rounding can exceed what is gained, above all where the region is held by a slender part.
- `[transient]` starts from rest or from a mode with rigid sets too
  ([ADR 1334](adr/1334-f1255-registration-transient-solid-case-with-rigid-sets.md)); its `.vtu` and `modal_coordinate` are over the nodes of the mesh.
- Limits of every rigid set, by `set` too: `[nonlinear]` refuses a model with one; a modal run can refuse a rigid region that is held by springs far softer than its material (`K is not
  symmetric`): give the region a lower modulus.
- `validate_case` and `inspect_mesh` give the element set the role `rigid`. The role is by name: another set that lies inside the
  region is still shown as `deformable`. The key is not in a schema listing or `list_features`.
- With [`mesh.excluded_sets`](#element-sets-excluded-from-the-model): the exclusion comes first. A set that is excluded whole is
  refused at `rigid_sets.<name>.element_set`, and `validate_case` reports its two roles (VC260); a set that loses a part is rigid with
  the rest, about the centre of mass of the rest when no `reference` is given (ADR 1284).
- `validate_case` reports VC263 ([ADR 1301](adr/1301-f1118-registration-checks-of-region-participation.md)) at the key of a rigid
  region that shares no node with a deformable element of the structure and that no constraint or support holds, and VC262 at
  `cyclic.low` when an exclusion cuts the pair, or a part of it, off from what holds the model. Both cases build, so only this check says it.

## Orthotropic materials, the direct harmonic solve and the radiated sound

The tables of the first part of F-435 ([ADR 0869](adr/0869-f435-registration-solid-case-orthotropic-direct-harmonic-sound.md)),
checked by `intermediate_schema()` beside `schema()`; a case without them runs as before, bit for bit.

**`[orthotropic_materials.<name>]`** is an orthotropic linear elastic material of `rcfd_fem` (F-409,
[ADR 0452](adr/0452-f409-registration-orthotropic-elasticity-and-temperature-tables.md)) on its element set, added after
the `[materials.<name>]` of the case; a case may have only orthotropic materials. `youngs_moduli` are `E1, E2, E3`,
`poisson_ratios` `nu12, nu13, nu23` and `shear_moduli` `G12, G13, G23`, in material axes; `expansion` the three
coefficients along them. `axes = "global"` (default) takes the global axes; `axes = "fixed"` takes the rows `axis_1`,
`axis_2`, `axis_3` (the material axes in global components, as written: they must be orthonormal and right-handed within
1e-12). Refused, each with its key and line: a missing or short list, an axis row with `global` or missing with `fixed`,
constants that are not positive definite (named by the library: `nu_12`, ...), axes that are not orthonormal, and an
element set that does not exist. The static solve, the recovery and the modal analysis take it; cylindrical axes and
tables against temperature are not in the file yet.

**`[direct_harmonic]`** is the direct harmonic solve of F-412
([ADR 0448](adr/0448-f412-registration-direct-harmonic-complex-ldlt.md)): one complex factorisation per frequency of
`(1 + i eta) K - omega^2 M + i omega (alpha M + beta K)`, for the case's loads at each angular frequency of `frequencies`
(rad/s), with the structural loss factor `loss_factor` on every material and Rayleigh damping `rayleigh_alpha`,
`rayleigh_beta`. An undamped solve at a resonance is refused by the library with the frequency. It is one analysis per
case: with `[analysis]`, a table of ADR 0863 or 0866, `[nonlinear]`, `[reduction]` or `[superelements.<name>]` it is
refused, and it is run by `run_solid_case_any`. The report has `analysis` = `direct_harmonic`, `omegas` and per
frequency the `peaks`; the `.vtu` has `re_<j>` and `im_<j>` per frequency.

**`[radiated_sound]`** adds to it the equivalent radiated power of F-418
([ADR 0468](adr/0468-f418-registration-radiated-power-rayleigh-integral.md)) of the surface set `set`, `(rho c/2) int
|v . n|^2 dS` with the fluid's `density` and `sound_speed` and the velocity `i omega U` of the response; the report's
`radiated_sound` has `set`, `area`, the `note` (a radiation efficiency of one) and per frequency `power` (W) and
`level_db` (re 1e-12 W).

```text
[direct_harmonic]
frequencies = [3964.332298758904, 7928.664597517808, 11892.996896276713]
loss_factor = 0.02

[radiated_sound]
set = "xmax"
density = 1.2
sound_speed = 340.0
```

This is the bar of ADR 0448 with a loss factor of 0.02 at 0.5, 1 and 1.5 times its first frequency, its tip face a
piston; the files of the checks are under `crates/rcfd-api/tests/solid_cases_si/`. The viscoelastic and creep materials,
fatigue, the Coriolis term and random vibration are the second part of F-435
([below](#viscoelastic-and-creep-materials-fatigue-the-coriolis-option-and-random-vibration)).

## Viscoelastic and creep materials, fatigue, the Coriolis option and random vibration

The tables of the second part of F-435 ([ADR 0872](adr/0872-f435-registration-solid-case-viscoelastic-creep-fatigue-random.md)),
checked by `intermediate_schema()` beside `schema()`; a case without them runs as before, bit for bit. `[time_stepping]`,
`[fatigue]`, `[random_vibration]` and `[rotating]` with `coriolis = true` are each one analysis per case: with another
analysis table, `[analysis]`, `[reduction]` or `[superelements.<name>]` they are refused, and they are run by
`run_solid_case_any` (`run_solid_case_file` refuses them and names that function). The one pair is `[fatigue]` with `method`
beside `[random_vibration]`.

**`[viscoelastic_materials.<name>]`** is a Prony series on an isotropic elastic base (F-410,
[ADR 0485](adr/0485-f410-registration-linear-viscoelasticity-prony-series.md)): one term per entry of `shear_weights`,
`bulk_weights` and `relaxation_times` (seconds), the shear modulus relaxing as `G(t) = G_0 (1 - sum g_i + sum g_i
exp(-t/tau_i))` and the bulk modulus likewise. **`[creep_materials.<name>]`** is power-law creep with time hardening, the rate
`A sigma^n t^m` (F-411, [ADR 0489](adr/0489-f411-registration-power-law-creep-time-hardening.md)), with `coefficient` (A),
`stress_exponent` (n) and `time_exponent` (m). With `activation` (Q, J/mol) the coefficient carries the Arrhenius factor,
the rate `A exp(-Q/(R T)) sigma^n t^m` (`Material::creep_arrhenius`, F-581,
[ADR 0558](adr/0558-f581-registration-arrhenius-temperature-factor-for-creep-on-the-time-stepping-driver.md); the key is
F-1014, [ADR 0922](adr/0922-f1014-registration-arrhenius-creep-case-key.md)), at the temperature `T` of
`time_stepping.temperature`, which it requires; an activation that is not positive and finite is refused at its key.
Without `activation` the material is `Material::creep`, as before. Both are added after the orthotropic materials and run only on
`[time_stepping]`; they are refused, each with its key and line, without a required key, with lists of unequal length, with
an element set that does not exist, and where the library refuses a constant.

**`[time_stepping]`** runs the quasi-static time-stepping driver `rcfd_fem::nonlinear::solve_in_time`: the instantaneous
response at `t = 0`, then `steps` steps of `time_step`; the case's loads are dead loads and its constraint values prescribed
displacements, constant in time. `temperature` (K, positive and finite) is the uniform temperature of every point
(`TimeSteppingOptions::temperature`); without it no temperature is set. A sub-step whose equivalent creep-strain increment exceeds `max_creep_increment` (0: no
limit) is halved, at most `max_halvings` times. The report has `analysis` = `time_stepping` and per step end `time`,
`halvings`, `substeps`, `iterations`, `max_creep_increment` and the largest displacement; the `.vtu` has the `displacement`
of the last step end. At constant strain an increment starts at a residual of rounding size, so a relaxation test sets
`energy_tolerance = 1.0` (the residual criterion alone; ADR 0485 arithmetic 6).

**`[fatigue]`** is the stress-life fatigue of F-413 ([ADR 0449](adr/0449-f413-registration-stress-life-rainflow-miner.md))
of two load cases of the model: the mean case, the static solve of the loads `mean_loads`, and the alternating case, the
direct harmonic response at `frequency` (rad/s) to the loads `alternating_loads`. Each case makes a factor of its own, so
`[solver] method = "cg"` is refused here (F-1633,
[ADR 1714](adr/1714-f1633-registration-undamped-alternating-loads-with-a-real-matrix.md)); on a large mesh, and far below the
first natural frequency, use `[fatigue.states]` with `cg`. Below the first mode an undamped alternating case takes the memory of
a static solve with `direct`, above it or with damping twice as much. The stresses are averaged at the nodes;
the Basquin curve (`fatigue_strength`, `fatigue_exponent`, `endurance`), the mean-stress correction and the equivalent
stress give the life at every node. Refused: a request without a mean or an alternating case (or with an empty list), a
load that does not exist, a load in both cases, and the strength of another correction. The report has `analysis` =
`fatigue`, `frequency_hz` and `largest_damage` (node, position, amplitude, mean, equivalent amplitude, life, damage per
cycle and per second, and the safety factor with `design_life`); the `.vtu` has `mean_displacement`, `re_1` and `im_1`.
With `fields = true` (F-533, [ADR 1271](adr/1271-f533-registration-fatigue-fields-of-the-solid-case-file.md)) the `.vtu` also
has the point arrays `life` (cycles; `inf` for an infinite life), `damage_rate` (1/s, 0 for an infinite life) and, with
`design_life`, `safety_factor`, each number that of the library's `FatigueField`; it requires `output.vtu`. A mean stress at
or above the strength of the correction is refused at `fatigue` with the point (the node), the mean and the strength, with
or without the key.

**`coriolis = true` in `[rotating]`** adds the Coriolis matrix of the rotating frame (F-415,
[ADR 0472](adr/0472-f415-registration-coriolis-split-campbell-modal-subspace.md)): at each speed the split modes on the modal
subspace, forward and backward whirl, and the split Campbell table written to `table`. The report has `analysis` =
`rotating_split` and per speed `basis`, `stability`, `loss` and per mode `frequency` (Hz), `omega`, `growth` and `whirl`.
Without the key, `[rotating]` runs as before.

**`campbell = "split"` in `[rotating]`** with `coriolis = true` on a case with `[cyclic]` (and without `[cyclic_modal]`)
is the split Campbell table of the cyclic sector (F-555, [ADR 0481](adr/0481-f555-registration-split-campbell-of-a-cyclic-sector-on-the-modal-subspace.md);
the key is F-1016, [ADR 0920](adr/0920-f1016-registration-case-file-key-split-campbell.md)):
`RotatingSector::split_campbell` over every harmonic index `0` to `N/2` at the speeds. `axis` and `origin` must be those
of `[cyclic]`. The report has `analysis` = `rotating_sector_split`, `sectors`, `harmonics`, `multiplicities` and per
family `harmonic`, `multiplicity`, `unstable` and per speed `basis`, `stability` and `loss`; `table` is the family tables
one after another, each the split Campbell table of the index with the first column `harmonic`. Refused at
`rotating.campbell`: another value, `"split"` without `coriolis = true` and without `[cyclic]`.

**`[random_vibration]`** is the random response by modal superposition of F-417
([ADR 0477](adr/0477-f417-registration-random-vibration-by-modal-superposition.md)): the lowest `modes` modes with the
modal `damping_ratio`, under a one-sided spectrum (`spectrum_frequencies` in Hz, strictly increasing, and
`spectrum_values`, at least 0) of the force pattern of the case's loads (`excitation = "force"`) or of a base acceleration
along `direction` (`excitation = "base"`, no loads). The outputs are the `components` of the nodes of `set` as `quantity`
(displacement, velocity or acceleration; under base excitation the acceleration is absolute). The report has `analysis` =
`random_vibration` and the basis `frequencies`, and with `stress = true` the largest root-mean-square von Mises stress; the
numbers per output are the list `response` (`node`, `component`, `m0`, `rms`, `zero_crossing_rate`;
[ADR 1306](adr/1306-approved-edits-registration-held-test-golden-and-description-edits.md)) and in the file of `table`. No `.vtu` is written. A zero on a `log_log` table is refused at its list with
the index.

The rest is F-565 ([ADR 1278](adr/1278-f565-registration-random-response-in-the-case-file.md)). `table = "random.csv"`
writes one row per output with the columns `node,component,m0,rms,zero_crossing_rate` (the component 0, 1 or 2; the mean square,
the root-mean-square and the zero-crossing rate in Hz of the library's `Moments`). `stress_table = "stress.csv"` with
`stress = true` writes one row per integration point with the columns `point,x,y,z,rms_xx,rms_yy,rms_zz,rms_xy,rms_yz,rms_zx,`
`rms_von_mises,von_mises_rate` (m, Pa, Hz): the root-mean-square stresses and the zero-crossing rate of the von Mises form of the
library's `RandomStress`, each number in a form that reads back to the same bits; the rate is empty at a point without stress.
`patterns = ["a", "b"]` (with `excitation = "force"`) makes each named load a force pattern of its own, every one under the
spectrum of the table, and `correlation = [[1.0, 0.5], [0.5, 1.0]]` gives their constant real correlation in the order of
`patterns`; without `correlation` they are uncorrelated, and without `patterns` the loads act as one pattern. Every load of the case
is in the list once. A matrix of another size, with a diagonal entry other than 1, not symmetric or not positive semi-definite is
refused at `random_vibration.correlation` with the entry (for the last, the index of the pattern at which its Cholesky factor
fails). `[analysis]` with `type = "random"` alone may stand beside the table; the table selects the analysis with or without it.

```text
[random_vibration]
modes = 1
damping_ratio = 0.02
excitation = "force"
spectrum_frequencies = [0.0, 12619.67]
spectrum_values = [1.0, 1.0]
set = "xmax"
components = ["x"]
```

This is the bar of ADR 0477 under a flat force spectrum at its tip; the files of the checks (`visco_relaxation_cube.toml`,
`creep_rotating_bar.toml`, `fatigue_cantilever.toml`, `coriolis_block.toml`, `random_bar_force.toml`) are under
`crates/rcfd-api/tests/solid_cases_si/`. Not in the file yet: temperatures in time and load histories in time, the time-temperature
shift of the Prony material, counted fatigue, complex cross-spectra and a spectrum of its own per pattern.

### Fatigue from named load states

`[fatigue.states]` (F-1628, [ADR 1709](adr/1709-f1628-registration-fatigue-of-a-solid-from-named-load-states.md)) is for a part
that sees two or more loadings in turn, such as push and pull. It takes the place of `mean_loads` and `alternating_loads`:

```text
[fatigue]
frequency = 10.0
fatigue_strength = "900 MPa"
fatigue_exponent = -0.09
ultimate_strength = "600 MPa"
design_life = 1.0e6
fields = true

[fatigue.states]
push = ["weight", "gas"]
pull = ["weight", "inertia"]
rest = ["weight"]
```

- Each state is a list of the names of its loads, at least two states. A load may stand in several states, and an empty list is
  a state without loads. Every load of the case has to be in a state. State names have letters, digits, `_` and `-` only.
- Each state is a static solve with its loads and all constraints. At every node the mean of two states is half the sum of
  their stress tensors and the amplitude half the difference; equivalent stress, mean-stress correction, curve and design life
  are those of `[fatigue]` as above.
- With more than two states every pair is judged at every node. Life, amplitude, mean and damage are those of the pair with the
  largest amplitude after the mean-stress correction; the safety factor is the smallest over all pairs.
- `frequency` (rad/s) is that of one pass through the states. It only gives the damage per second: the states are static, so it
  has no inertia effect.
- `[solver]` is that of a static case. With `direct` one factor serves all states, so a further state costs little more. With
  `cg` each state costs about one static run and needs far less memory; take it for a large mesh.

The report has `analysis` = `fatigue`, `states` (`name`, `loads`, the largest `displacement`, `solver`, `iterations` and `relative_residual` of each), `largest_damage` as
above with the two `states` of its pair, with `design_life` also `smallest_safety_factor` (`node`, `position`, `safety_factor`,
`states`), and the `assumptions`. The `.vtu` has `displacement_<state>` for each state; with `fields = true` also `life`,
`damage_rate`, `safety_factor`, and `state_1` and `state_2`, the pair of the life at the node, counted from 1 in the order of
`states` in the report.

What this does not cover: one pass counts as one cycle of the worst pair, so with three or more states the smaller cycles
inside a pass are missing and the damage can be too low. The stress on the way between two states is not looked at. Where the
principal axes turn between states the result is an estimate, because the mean is one signed equivalent stress and no critical
plane is searched. The states are linear solves: `[nonlinear]` beside them is refused.

### The mean stress of a fatigue check

`equivalent` says how the stress tensors of a cycle become one amplitude and one mean. The amplitude of `von_mises` and `sines`
is the same, the von Mises stress of half the difference; the mean differs:

| `equivalent` | Mean stress |
| --- | --- |
| `von_mises` (default) | the von Mises stress of the mean tensor, with the sign of the sum of its normal stresses |
| `sines` (F-1645, [ADR 1726](adr/1726-f1645-registration-a-mean-stress-of-fatigue-that-does-not-jump-by-the-criterion-of-sines.md)) | the sum of the three normal stresses of the mean tensor |
| `max_principal` | the normal stress of the mean tensor in the direction of the largest alternating principal stress |

- **One pulled or pressed axis** gives the same with `von_mises` and `sines`.
- **Where a part turns from pulled to pressed** the first mean jumps from a large push to a large pull of the same size, and the
  safety factor with it. The second goes through zero without a jump. A mean of pure shear counts fully in the first and not at
  all in the second, as in the tests that G. Sines collected (NACA Technical Note 3495, 1955).
- **Pull from several sides** counts more with `sines`: three equal pulls `p` have the mean `3 p`, where `von_mises` has 0. Near a
  clamped edge, where the stress grows with every finer mesh, the mean can reach the strength of the correction; the run is then
  refused with the node.
- A mean below zero gives no credit with either. `sines` is not for cast iron and other metals with flakes or small cracks, nor for stresses
  above the yield strength.

With `sines` the report has `mean_measure`, in `largest_damage` and `smallest_safety_factor` also both means at that node
(`mean_sum_of_normal_stresses`, `mean_signed_von_mises`), and `nodes_with_larger_signed_mean`: the number of nodes where pull and
push are mixed, so that the mean of `von_mises` is larger in size than the sum. There the two choices give different answers.

**Both measures in one run.** With `[fatigue.states]`, `equivalent = "sines"` and `design_life` the safety is also taken with the signed
von Mises mean, and the lower of both decides. The report has it as `smallest_safety_factor_of_both`, whose `mean_measure` says
which one it was; with `fields = true` the `.vtu` has `safety_factor_von_mises` and `safety_factor_lower` beside `safety_factor`, which
stays that of `sines`. A von Mises mean above the strength gives a factor below 1 and no error.

### Fatigue and yield of a hot part

A state can name `temperature`: it then has the field of [`[temperature]`](#temperature-and-steady-heat-conduction) and its heat
stress, and the strengths can be tables over temperature (F-1640,
[ADR 1721](adr/1721-f1640-registration-fatigue-and-yield-safety-with-strengths-over-temperature.md)):

```text
[fatigue]
frequency = 10.0
fatigue_exponent = -0.09
design_life = 1.0e7
fields = true

[fatigue.states]
hot = ["temperature"]
hot_and_loaded = ["temperature", "pressure"]

[temperature]
reference = 293.15
file = "temperature.csv"

[temperature.materials.alloy]
temperatures = [293.15, 423.15, 573.15]
fatigue_strength = ["130 MPa", "110 MPa", "70 MPa"]
fatigue_strength_cycles = 1.0e7
ultimate_strength = ["440 MPa", "390 MPa", "250 MPa"]
yield_strength = ["370 MPa", "340 MPa", "210 MPa"]
```

- **The heat stress** is part of each state that names `temperature`. With the field in both states, as above, it is mean stress
  alone. With the field in one state it changes with the load, so half of it is amplitude. A state that does not name the field
  lies at `reference` everywhere.
- **The strengths** `fatigue_strength`, `endurance`, `ultimate_strength` and `yield_strength` are linear between the entries. They
  take the place of the number in `[fatigue]` for their material; a material without the column keeps the number, which then
  holds at every temperature. One value without `temperatures` is constant.
- **The cycles of `fatigue_strength`.** Without `fatigue_strength_cycles` the column is `sigma_f` of the curve
  `sigma_a = sigma_f (2 N)^b`, like the number in `[fatigue]`. A data sheet gives a strength at a number of cycles instead, 100 MPa at
  1e7 cycles for example; that is not `sigma_f`. Then write `fatigue_strength_cycles = 1.0e7` in the same table, and rcfd converts
  every entry with the `fatigue_exponent` of the case. The number counts full cycles, not reversals: one cycle has two reversals,
  which is the 2 in the formula. By hand, with `b` = -0.09: `(2 x 1e7)^-0.09` = 0.2202, so `sigma_f` = 100 / 0.2202 = 454 MPa.
  The number in `[fatigue]` is always `sigma_f`.
- **The slope** `fatigue_exponent` can be a column too (F-1658, [ADR 1740](adr/1740-f1658-registration-damage-summed-over-blocks-of-different-loads.md)),
  and `fatigue_strength_cycles` then uses the exponent of the row. A pair of states with different temperatures is judged at both and
  at every row between them, each with its own line, and the shortest life and the lowest safety count. The report names that
  temperature and its `fatigue_exponent`.
- **An `endurance` number** beside a table of `fatigue_strength` or `fatigue_exponent` is refused, because it would hide the fall of the strength. Give it
  as a table too.
- **Two states with different temperatures** pass a node through all temperatures between them. Each strength is the smallest value
  of its table on that way. When the strength falls with temperature, this is the value of the hotter state.
- **Outside a table** nothing is extrapolated: the run is refused before the solve and names the node, its temperature and the state.
- **Safety against yield** needs a `yield_strength` for every material. At each node and in each state it is the yield strength at
  that temperature over the von Mises stress; the smallest over the states counts. The stress is linear elastic, so a value below 1
  says that the node yields and not by how much. Without a temperature field, write `uniform` equal to `reference`.

The `.vtu` gains `temperature` and, with `fields = true`, `yield_safety_factor` beside `safety_factor`. In the report
`largest_damage` and `smallest_safety_factor` also have the `temperature` at which the fatigue strength was taken, `sigma_f`, the
other strengths used and, with `design_life`, `strength_at_design_life`: the amplitude the curve allows there without a mean stress. `smallest_yield_safety_factor` has `node`, `position`, `safety_factor`, `state`,
`temperature`, `yield_strength` and `von_mises`.

With contacts and preloads see [the next section](#fatigue-with-contacts-friction-and-preloads). Not covered: creep, relaxation and the phase
between temperature and stress. Use strengths measured after the time at temperature that the part sees. The estimate of memory and
time does not count the heat solution of the case.

### Fatigue with contacts, friction and preloads

`[fatigue.states]` works in a case with `[bodies]`, `[ties]`, `[contacts]` and `[preloads]`, also with `[temperature]` (F-1656,
[ADR 1737](adr/1737-f1656-registration-fatigue-states-with-contacts-friction-and-preloads.md)). All bodies are judged in one run,
each with the strengths of its material. The bolts are tightened once, then each state is solved with its loads and the
sections locked. With contact the stress is no sum of the stresses of single loads, so `mean_loads` and `alternating_loads` stay
refused there.

Without friction a state depends on its loads only. **With friction the way to it counts**, so the file has to say what is meant:

```text
[contact_solver]
steps = 10
state_path = "cycle"            # or "separate"
cycle = ["fired", "idle"]       # all states, in the order of one pass
```

- **`"separate"`**: each state is reached on its own from the tightened bodies, or from the bodies without load. This is a part
  that is loaded once.
- **`"cycle"`**: the states follow one another in the order of `cycle`, again and again, until they repeat. This is a part in
  service. The two can differ much: in a bar pulled over a rough floor the amplitude is a third smaller at one place, and zero
  instead of an eighth of the pull at another.
- **It repeats** when the stress of no state changes from one pass to the next by more than `repeat_tolerance` (default 1e-3) of the
  largest difference between two states. After each pass from the second on a line tells this change, the node and the state where
  it is largest, the nearest contact, and how many nodes are above the tolerance. A change that falls from pass to pass is a part
  that still creeps; one that goes up and down at one node is a point of a contact that opens and closes.
  The stress can repeat while a body still walks by the same step in every pass: `change` in `passes.contacts` shows that (F-1827, below).
- **Without a repeat after `max_passes`** (default 20) the last pass is written all the same, and the run ends with exit 5. Its
  values are no state of service. The first warning of the report says `NOT REPEATED`, `passes` has `verdict = "not repeated"`, and
  the `.vtu` has the field number `states_not_repeated` with the last change (-1 after a single pass). Friction can carry a part a
  little further in every pass, and there is no cycle then. When the changes fall steadily, the line and `still_missing` give the
  sum of what is to come if they go on so. That is an estimate: in a small case it was three times too low at pass 6 and right to
  12 % from pass 21 to 61. A small last change does not mean that little is missing:
  a cycle that counts as repeated while the estimate is above `repeat_tolerance` has a warning with both numbers. The estimate needs
  three changes, so a cycle that repeats before pass 4 has none and no such warning. The line and
  `no_estimate` then say why nothing could be estimated.
- **What has to be small** is the change of the last pass alone by default. That says little when friction lets a part creep: in two small
  cases that counted as repeated, up to 27 and 112 times the tolerance was still to come. With `repeat_judges = "change_and_missing"`
  the estimate of what is still to come has to be within `repeat_tolerance` too, in three passes one after another, and the changes must
  fall no slower than in the pass before (F-1816,
  [ADR 1872](adr/1872-f1816-registration-a-cycle-repeats-only-when-little-is-missing.md)), or so little slower that the estimate stays
  within the tolerance when it counts on that going on (F-1826). So it ends in pass 6 at the earliest. In the
  same two cases at most 2.3 times the tolerance was then still to come. Changes that do not fall count as if they went on for
  `max_passes` passes. `passes` has the number as `missing`.
- **It is an estimate and no bound.** At the worst tolerance 1.5 times `repeat_tolerance` was still to come in a row of changes where a slow
  part lay under a fast one, and 2.3 times in the press fit. **No rule on the changes sees a node that starts to slide after the end**;
  far more can be to come then. If that is possible in your part, let some more passes run with a smaller `repeat_tolerance` and compare.
- **Why it goes on:** the line of each pass ends with what holds the cycle up, at each place that judges: the change or the estimate that is
  above the limit, the passes in a row that are still to come, or changes that fall slower than before, with the estimate if that goes
  on. In the stream of a run it is `held_up`, a list of `at` and `why`.
- **It can take many passes:** a bar on a rough floor needed 51 for 2e-4, and a press fit of ten-node tetrahedra was not done after 200.
  Raise `max_passes`; a cycle that did not repeat goes on from its file. It stays an estimate, and where a small swing counts,
  `repeat_tolerance` must be smaller as well.
- **The swing and the mean** (F-1826, [ADR 1882](adr/1882-f1826-registration-the-swing-can-judge-that-a-cycle-repeats.md)). With friction
  all states can drift together, and then the swing between them, which sets the amplitude of fatigue, settles long before the mean. Each
  pass tells both: in `swing_of_states` how much the difference of the stress between two states changed, over every pair of states,
  with its node, its states and the share of the nodes above `repeat_tolerance`; in `mean_of_states` how much half their sum changed, as a
  von Mises stress and as the sum of its normal stresses, which `equivalent = "sines"` reads. From the fourth pass on each has `missing`, an
  estimate. Each set of `change_at` and `repeat_at` has the same in `passes.at`.
- **`repeat_on = "swing"`** lets the swing decide when the cycle repeats, in place of the states (`"states"`, the default). Take it with
  `repeat_judges = "change_and_missing"`: the swing can creep too. The end then always has a warning with what the mean still did. A
  life with a mean-stress correction reads that mean. Half the change of the swing is never below the change of the amplitude of
  any pair of states, so it does not matter which pair the life uses.
- **One case, not a rule:** in that press fit, held against its pass 500, the place with the largest swing had 0.02 % of the swing still
  to come after pass 3, and its mean stress 0.7 % of the swing, which took 170 passes to come below 0.1 %. At the worst place of the
  model it was 0.5 % and 1.7 %.
- **Whether a body walks** (F-1827, [ADR 1883](adr/1883-f1827-registration-how-the-sides-of-a-contact-move.md)). Friction can carry a ring
  round its seat or along it by a little in every pass. `passes.contacts.<name>` says for each contact and state how its first side moved
  against the second: the rigid motion that fits best, each point with its area, as `shift` (m) of the told `centre` and `turn` (rad, a vector
  about it). `moved` is the rms of that motion at the points and `rest` that of what it leaves, the elastic movement: where `rest` is
  larger, the surfaces breathe more than they move. `slip` is the largest movement along the surface at a closed point, with the nearest
  node; it is how far the two places lie from each other, not the length of the way. All are since the unloaded start, and `change` has
  the same since the pass before. `state` names the state with the largest change, and `changes` has one value a pass. A change that stays the
  same from pass to pass is a body that walks. The line of a pass tells the contact with the largest change.
- **It decides nothing.** A body that walks by the same step in every pass can have a stress that repeats, and the cycle then counts as
  repeated: look at `change`.
- **On a part of a ring**, as in a quarter model with symmetry planes, a swelling shows as a `shift` along the middle of the arc, since the
  centre of the surface lies off the axis. Points on one line, or on a strip a thousand times longer than wide, give no `turn`: it is
  `null`, with `turn_unknown`, and `rest` then holds the turn too. `left_out` counts points with nothing opposite in the undeformed model.
- **`repeat_at` helps where the place that counts does not creep.** In the bar the place with the largest swing was settled after pass 2,
  the whole model to 2e-4 after about 55. In the press fit all places crept alike: 300 passes at the place with the largest swing, 400 for
  the whole model.
- **A stop** (`--stop-file`, or the cancel of a run of a project) ends after the pass in hand and writes it in the same way, with
  `ended = "stopped"` and exit 7. A second stop ends at once without a result: write the stop file again, or cancel again. A stop
  while the bolts are tightened ends at once, since there is no pass yet.
- **What to do with a cycle that was stopped or did not repeat:** let it go on from its file. Where it has to be used as it is, put a
  margin on the mean stress, in Pa and the same at every node. In one press fit, from pass 8 on, the larger of two numbers was enough:
  6 times the largest movement of the mean at any node since pass 0.4 n, where n is the last pass, and 4 times the estimate for the
  whole model times its largest swing. The numbers of one place alone were far too small for it. This is a working margin from one case
  and no bound ([ADR 1882](adr/1882-f1826-registration-the-swing-can-judge-that-a-cycle-repeats.md), the last note).
- **The change at a place of your own** (F-1817, [ADR 1873](adr/1873-f1817-registration-a-cycle-goes-on-from-its-last-pass.md)):
  `change_at = ["seat", "fillet"]` in `[contact_solver]` names node sets, from `[node_sets]` or from the mesh. Each pass then tells the
  largest change in each of them as well, and `passes.at.<name>` has it with the state, the node, `nodes_above` and the `changes` of all
  passes. For a point take a small box. The cycle still repeats by the whole model.
- **A region that decides** (F-1816): the change of the whole model is held against the largest difference between two states anywhere,
  which can be a peak at an edge that you never read. `repeat_at = ["fillet"]` lets regions decide in place of the whole model: the cycle
  repeats when the change in each of them is within `repeat_tolerance` of the largest difference **in that region**. Names in `repeat_at`
  and `change_at` are node sets (also boxes of `[node_sets]`), element sets or surface sets. An element set has all nodes of its elements,
  so at a joint of two materials the stress of both counts.
- For each region of both lists the line of a pass and `passes.at.<name>` give `change`, the share of the whole model's largest
  difference, and `own_change`, the share of the region's own, which is `swing` in Pa. From pass 4 `missing` is the estimate of what is
  still to come, a share of the own one; changes that do not fall count as if they went on for `max_passes` passes. `judges` says
  whether the region decides, and `passes.judged` lists who decided (`at`) and who was only watched (`watched`).
- **A region that hardly swings** would make every change look large. So a swing below `repeat_floor` counts as `repeat_floor`, and the
  entry of the region then has `floor`. The default of 1e6 Pa (1 MPa) is a choice of this program, made with metals in mind, and not a
  measured limit. For a part in which less than 1 MPa matters, as of plastic or rubber, set it well below the swing that you care about.
- When the regions repeat while the whole model does not, a warning says how much still changes and where. What you read outside of the
  regions can still change then.
- **Going on after the last pass:** a cycle that did not repeat leaves `restart.rcfd` beside its files. Raise `max_passes`, which counts
  the passes of both runs, and run `rcfd solid case.toml --out run2 --continue-from run1/restart.rcfd`
  ([below](#going-on-with-a-cycle-of-load-states)).
- **A state that comes twice in a pass** needs two names with the same loads. `steps` holds for the way to each state; `stages` is
  refused, since the states are the stages.
- **The report** has `contacts`, `contact_steps` and `preloads` in the entry of each state, `ties`, and with `"cycle"` `passes` with
  the `number`, the last `change`, the `verdict`, all `changes`, and for the last one `largest` (state, node, position, contact)
  and `nodes_above`. The `.vtu` has `contact_pressure_<state>` and `contact_status_<state>`.
- **Time.** Each state is a contact solve, and `"cycle"` goes through all of them two times or more.

Not covered: `[nonlinear]` beside the states, tightening in an order, the stress on the way between two states, a coefficient of
friction that changes, wear.

### Damage summed over blocks of different loads

`[fatigue.states]` counts one cycle of the worst pair. A part that sees few hard cycles and many soft ones needs a sum over both
(F-1658, [ADR 1740](adr/1740-f1658-registration-damage-summed-over-blocks-of-different-loads.md)):

```text
[fatigue.states]
loaded = ["press", "temperature"]
rest = ["temperature"]

[damage]
below_endurance = "same_slope"      # required with an endurance limit
allowed_sum = 1.0                   # the default

[damage.blocks.hard]
states = ["loaded", "rest"]
cycles = 2.0e3
factors = { press = 1.5 }
uniform_temperature = 450.0         # or temperature_file = "hard.csv"

[damage.blocks.soft]
states = ["loaded", "rest"]
cycles = 1.0e6
```

- **A block** has two states or more, its `cycles` in one pass through all blocks, `factors` on single loads, and if needed a
  temperature field of its own in place of that of `[temperature]`, for its states that name `temperature`. Every state has to be in
  a block.
- **The sum.** At every node the worst pair of each block gives `cycles / N`, with the strengths at its temperature, and these are
  added. A larger cycle from a state of one block to a state of another is counted once more for each pass, the largest only.
- **`below_endurance`** says whether cycles below the endurance limit count. `"same_slope"` counts them along the same line: after
  larger cycles a metal has no safe limit any more. `"no_damage"` leaves them out, which fits only where no larger cycles come.
- **`allowed_sum`** is the sum at which the life ends. Tests with mixed loads often end below 1, so take it from tests of your
  material if you have them.
- **The report** has `damage` at the worst node: `per_pass`, `passes` (the life), for each of the `blocks` its `share`, `life`,
  `amplitude`, `mean` and `states`, the cycle `between` the blocks or `null`, and `factor_on_loads`. All `[loads]` of all blocks
  times that factor give the allowed sum in one pass; temperature, preload, the `force` of a flat face and given displacements stay as they are. With `[contacts]` there is
  no such factor, and `factor_note` says why. With `fields = true` the `.vtu` gets `damage_per_pass`, `passes` and `damage_<block>`.
- **The states to solve.** A state with a factor or a field of its own is one more state, named `<block>.<state>`. With contacts each
  has its own contact solve. The other entries of the report, such as `largest_damage` and `smallest_safety_factor`, are over all of
  these states: the largest cycle of the whole pass, and no sum.

Not covered: smaller cycles inside a block, more than one cycle between the blocks for each pass, the order of the blocks, and
friction with `state_path = "cycle"`, which is refused.

### Fatigue where two materials meet

A node that joins cells of two materials, at an insert or a liner for example, is judged once for each material (F-1665,
[ADR 1747](adr/1747-f1665-registration-fatigue-at-a-node-where-two-materials-meet.md)), with `[fatigue.states]` and with `mean_loads` and
`alternating_loads`:

- **The stress** is averaged over the cells of that material alone, since the stress jumps across the joint.
- **The strengths** are those of its table in `[temperature.materials]`, at the temperature of the node. The numbers in `[fatigue]`
  hold for every material without a table of its own. Two different materials seldom have the same strength, so give each its
  table; without a temperature field write `uniform` equal to `reference`.
- **The node** shows the shorter life, the higher damage and the lower safety. Fatigue and yield can come from different
  materials at the same node.

If materials share nodes, the entries of the report for the worst places have `material`, and `material_interface` has the number of
shared `nodes`, a `note`, and `same_strengths`: the materials there that use the numbers of `[fatigue]`, if there are two or more.
At the edge where a joint of two materials meets a free surface the stress grows with every finer mesh. A worst node there says
more of the mesh than of the part. Whether the joint itself holds is not judged.

Two material tables with equal elastic data count as one material; where their strengths differ, the smaller one counts.

### Damage rate and life of a random stress

`[fatigue]` with `method` (F-605, [ADR 1537](adr/1537-f605-registration-spectral-fatigue-in-the-solid-case-file.md)) computes the
damage per second and the life at every integration point from the stress of `[random_vibration]`, which it needs in the same
file with `stress = true`:

```text
[fatigue]
method = "dirlik"
stress = "normal"
plane_normal = [0.0, 1.0, 1.0]
fatigue_strength = "900 MPa"
fatigue_exponent = -0.09
```

- `method`: `"narrow-band"`, every cycle an up-crossing with a Rayleigh amplitude, or `"dirlik"`, Dirlik's amplitude density
  from the moments `m0`, `m1`, `m2`, `m4` of the stress, for a response of several modes.
- `stress`: a component (`xx`, `yy`, `zz`, `xy`, `yz`, `zx`) or `normal`, the normal stress on the plane with the normal
  `plane_normal` (any length). `von-mises` is refused: the equivalent stress is not Gaussian, and both methods hold for a
  Gaussian stress only ([ADR 0516](adr/0516-f589-registration-first-and-fourth-spectral-moments-of-a-random-stress-component-for-broadband-fatigue.md)).
- `fatigue_strength` and `fatigue_exponent`: `sigma_f` and `b` of the Basquin curve `sigma_a = sigma_f (2 N)^b` of your
  material, both required. There is no default.
- `table`: the CSV file, `fatigue.csv` without the key, one row per integration point with the columns
  `point,x,y,z,rms,zero_crossing_rate,damage_rate,life` (m, Pa, Hz, 1/s, s) of the chosen stress. `life` is `1/damage_rate`; a
  point where this stress is zero has the rate 0, the life `inf` and no zero-crossing rate.

The report says under `fatigue` what the life rests on: `method`, `stress`, `plane_normal` at unit length, the `curve` as given and
as `N = c S^-m`, the `assumptions`, the number of points, of points without stress, and `largest_damage`. The stress has a zero mean:
there is no mean-stress correction and no endurance limit, so the keys of the two load cases above (`mean_loads`, `mean_stress`,
`endurance`, `equivalent`, `design_life` and the others) are refused beside `method`. The plane is the one given; the file does not look for the
worst one.

## Temperature and steady heat conduction

`[temperature]` (F-1575, [ADR 1669](adr/1669-f1575-registration-temperature-and-steady-conduction-in-the-solid-case-file.md))
puts a temperature field on a static analysis: the body expands with `expansion`, and the stress is that of the strain without
the free expansion. The field is the same everywhere (`uniform`), read from a file, solved by the case itself from its
boundaries, or taken from a finished run ([`[cut_out]`](#a-cut-out-of-a-finished-run)).

```toml
[temperature]
reference = 293.15             # K: no thermal strain at this temperature

[temperature.materials.steel]  # the entry [materials.steel]
temperatures = [300.0, 900.0]
youngs_modulus = [2.1e11, 1.6e11]
expansion = [1.1e-5, 1.4e-5]
conductivity = [45.0, 30.0]

[temperature.boundaries.gas]
surface = "bore"
film_coefficient = 2000.0      # W/(m^2 K)
gas_temperature = 900.0

[temperature.boundaries.coolant]
surface = "outside"
temperature = 350.0
```

- **A file:** `file = "temperature.csv"` with the first line `node,temperature` and every node of the mesh once, from 0 as in
  the `.vtu`, in K. With `quadratic = true` the mid-edge nodes are nodes too.
- **Tables:** linear between the entries. A column that is not given keeps the value of `[materials.<name>]`. `expansion` is the
  local (tangent) coefficient: the strain is its integral from `reference`, which is not the mean coefficient most data sheets
  list. A temperature outside a table is refused; `--check` finds this for `reference` and `uniform`, and the run for every
  other field. `conductivity = [45.0]` or `expansion = [1.2e-5]` without `temperatures` is
  constant; the second stands for `expansion` of `[materials.<name>]`, so give one of the two.
- **The heat solution** is steady. A boundary has a `temperature`, a `flux` (W/m^2 into the body) or a film. A surface without a
  boundary passes no heat. Every material needs a `conductivity`, and every separate part a given temperature, a film, or a
  contact to a part that has one.
- **`[temperature.contacts.<name>]`** with `surfaces = ["a", "b"]` and `resistance` (m^2 K/W) passes heat between two surfaces that
  lie on each other and share no node. Their nodes need not meet; name the finer surface first. It joins the heat alone: the
  parts are not joined mechanically and need their own constraints.
  - `tolerance` (m) says how far apart the surfaces may be, for a joint drawn with a gap. Without it, that is 0.05 of the mean face
    size of the second surface. The gap has no thermal resistance of its own; put it into `resistance`.
  - Every point of the first surface takes the nearest point of the second. The second may be larger: what the first does not
    cover passes no heat. A first surface that goes beyond the second is refused, so give the smaller surface first, or a
    surface set of the part that lies opposite. A larger `tolerance` is no way around that: heat would pass at the edge.
  - A message names how many points are too far apart, the largest distance and its place, for all contacts at once.
- **The report** has `temperature`: `reference`, the smallest and the largest value with their nodes, and for a heat solution
  `heat`: the heat into the body in W per boundary, across each contact from the first surface to the second, `heat_in`, `heat_out`,
  their `relative_difference`, and the number of solves. The `.vtu` has the point array `temperature`.
- **Refused:** every analysis but `[analysis] type = "static"` and [`[fatigue.states]`](#fatigue-and-yield-of-a-hot-part), and `[cyclic]`, `[superelements]`, `[reduction]`, `[load_only]`,
  `[shell_sections]` and `mesh.excluded_sets`.

Not covered: heat in time, radiation, heat sources in the volume, a film that varies over a surface, a resistance that depends on
the contact pressure. The table has a schema of its own (`temperature_schema`), outside the schema of the file.

## A cut-out of a finished run

For the stress in a small detail, mesh a piece of the body around it finely and take the rest from a run that is finished (F-1659,
[ADR 1741](adr/1741-f1659-registration-a-cut-out-of-a-solid-takes-the-displacements-of-a-finished-run.md)). The cut faces of the
piece get the displacements of that run, and every node its temperature if you ask for it.

```text
[mesh]
source = "file"
file = "fillet.msh"
quadratic = true

[cut_out]
result = "../whole/result.vtu"   # relative to this file
surfaces = ["cut"]
case = "../whole/case.toml"

[temperature]
reference = 293.15
cut_out = true
```

- **What the finished run needs:** its `.vtu`, from a static run on tetrahedra or hexahedra, with or without contact. Any run that
  wrote one will do.
- **What you repeat:** the materials, the loads that act on the piece, and the constraints and contacts in it. The cut-out knows
  nothing of them. With `case` the report lists under `left_out` the loads, contacts, ties and preloads of the finished case that are
  not in this one, and which of their sets this mesh has; other values of a material or another `reference` are a warning.
- **Where to cut.** Far enough from the detail that the coarse run is right there, two or three times its size. The report compares
  the stress of both runs in the cells at each cut face, `stress_difference`; above 10 % there is a warning. It is a sign and no
  proof: the detail can also change the stiffness of the whole part, and that is not seen here. Move the cut out and compare.
- **Nodes beside the finished mesh.** The flat faces of a coarse mesh do not follow a round surface. A node of a cut face may lie
  outside by up to `distance`; farther away it is refused with its place. Nodes away from the cut may lie anywhere, such as in a
  fillet that the finished mesh does not have: they take the temperature of the closest place.
- **Bodies.** Each body of the cut-out is looked up in one body of the finished run. Two bodies that a tie joins, or the two sides of
  a preloaded section, share no node: cut them out as two bodies. A contact inside the cut-out is given again, with its table.
- **A node that is also in `[constraints]`**, as on a plane of symmetry, keeps the value there if the finished run agrees.
- **The report** has `cut_out`: the nodes on the cut faces, how many lay outside and how far, and for each surface its `force` (N; with
  that of a constraint at the nodes they share), `stress_difference`, and the largest difference in Pa with its place.
- **Refused:** every analysis but `[analysis] type = "static"`, the tables `[temperature]` refuses, `[preloads]`, `friction` and
  `stages` in the cut-out (the finished run may have them), `[rigid_sets]`, `[linear_constraints]`, `[flat_faces]` and `mesh.excluded_sets`.

Not covered: finished runs with prisms, shells or large rotations, and several load states in one case. The table has a schema of its
own (`cut_out_schema`).

## A part cut out of a block by its loads

Give a block, where it is held, the loads and how much material may stay. `[layout]` finds where the material carries most, so that
the part is as stiff as it can be for its volume (F-1663,
[ADR 1745](adr/1745-f1663-registration-a-part-is-cut-out-of-a-block-by-its-loads.md)). The result is the start of a design and not a
finished part: stress, buckling, fatigue and contact are not looked at.

```toml
[mesh]                              # a box of hex8, the default; sizes in m
lengths = [0.096, 0.048, 0.048]
divisions = [48, 24, 24]

[node_sets.seat]                    # the nodes on the inside of a bearing seat
by = "radius_band"
origin = [0.08, 0.0, 0.024]
axis = [0, 1, 0]
r_min = "8 mm"
r_max = "10 mm"

[materials.steel]
youngs_modulus = "200 GPa"
poisson_ratio = 0.3
density = 7850.0

[constraints.wall]
set = "xmin"
components = ["x", "y", "z"]

[layout]
volume_share = 0.3
smallest_wall = "7 mm"

[layout.forces.pull]
set = "seat"
force = ["2 kN", 0.0, 0.0]

[layout.forces.press]
set = "seat"
force = [0.0, 0.0, "-5 kN"]

[layout.cases.one]                  # loads that act together
loads = ["pull"]

[layout.cases.two]
loads = ["press"]
weight = 2.0

[layout.full.ring]
by = "cylinder"
origin = [0.08, 0.0, 0.024]
axis = [0, 1, 0]
radius = "13 mm"

[layout.empty.shaft]
by = "cylinder"
origin = [0.08, 0.0, 0.024]
axis = [0, 1, 0]
radius = "8 mm"
```

- **The block** may be larger than the part. Where the part must not be, give `[layout.empty.<name>]`; where it must be, such as a
  seat or a flange, `[layout.full.<name>]`. A cell belongs to a place if its centre is in it, and empty wins over full. A place can be
  a closed surface: `by = "surface_file"` with `file` (`.stl` or `.obj`) and `unit`; `outside = true` takes the cells that are not in
  the shape. The cells within half of
  the smallest wall of a loaded node always stay full, and so do those at the nodes of a bolt hole that are held in all directions.
- **`volume_share`** is the volume of the part over that of the block without its empty places. The full places count.
- **Loads** are those of `[loads]`, or total forces on a node set, which act through `at` (default: the middle of the nodes) with a
  `moment` if you give one. Loads that never act at the same time belong in cases of their own. Without `[layout.cases]` all loads
  act together. What is made small is the sum over the cases of `weight` times compliance, the work of the loads in J. A case with
  small forces has a small compliance: raise its `weight` if it matters.
- **`smallest_wall`** also keeps the result from depending on the mesh. It needs 3 cells or more, so it sets the size of the cells.
  The longest edge of a cell may be twice the shortest.
- **Time.** The first line of the run says how many cells and unknowns there are, about how long it takes and how much memory. A line
  for each round has the compliance, the volume, the largest change of a cell and the time left.
- **Stopping.** `layout.state` holds the last round. A run that is stopped, in a project or by `--stop-file`, ends after its round and writes all files; the
  report says so. `continue_from` goes on from the state, with the same numbers as a run that was not stopped. The mesh, places,
  loads, material and `rounds` must be the same.
- **Files.** The `.vtu` has the `density` of each cell, 1 for material and 0 for none, and `density_without_skin`, the same with
  every surface moved inwards. Show the cells above `half_density` of the report to see the part.
- **The report** has `layout`: for each case the compliance of the part and that of the full block, the volume and its share, the
  mass if the material has a `density`, the history of the rounds, and `ended`: `rounds` if all were done, or `stopped`.
- **The part as a surface.** `surface = "part.stl"` in `[output]` writes the part as a closed smooth surface in metres. It has the volume
  of the part, the sides of the block are flat, and places in `[layout.full]` and `[layout.empty]` are cut at their own shape, so a
  bore is round. The file has a region for each node set with a hold or a load, `free` for the surface that the loads have shaped, and
  `fixed` for the rest. `build_mesh` with the family `surface` and `unit = "m"` makes a mesh of tetrahedra from it, whose patches
  have these names. With a mould of one side the surface has no undercut and its least draft is somewhat below that asked; with two
  sides it can have shallow undercuts where the halves meet, so look at `rcfd shape --pull` before a tool is made. Then compute that mesh with the same holds, and with `kind = "surface_force"` for the loads: the layout does not
  look at stress, and its `weighted_compliance` is on the soft side (the part of a test beam is a fifth stiffer). `layout.surface` in the report has the volume, the areas of the regions, and the wall thickness and draft as
  [`rcfd shape`](shape-report.md) gives them. Pieces that carry nothing are left out and closed hollows are counted, each with a
  warning.
- **If `build_mesh` gives up on that surface**, try another edge length. It turns badly shaped triangles by itself and says so in the
  notes of the mesh, but it does not get through every surface.
- **The largest stress** of the part is not looked at by the layout, so read it from the run on that mesh. `[growth]` can stop there
  before its first move, with the end `cell`: a cell of the moved shape would be too bad.
- **A part that is cast** needs a mould that can leave it (F-1664,
  [ADR 1746](adr/1746-f1664-registration-a-part-cut-out-by-its-loads-can-be-cast.md)):

  ```toml
  [layout.mould]
  direction = [0, 0, 1]   # along an axis of the block
  sides = 2               # a half leaves each way; 1: one tool leaves along direction, and the back is flat
  draft = 2.0             # the smallest slope of the walls, degrees
  ```

  No line along `direction` then meets the part in more than one piece. With `sides = 1` the part is solid down to the far side of
  the block. The report has `mould.undercut_cells`, the cells of `[layout.empty]` that the mould cannot leave, such as a hole across
  it: they need a pin, a slide or a drill. It also has `mould.area_without_draft`, the walls on the sides of the block, which are cut
  off there: make the block larger to get rid of them. A layer may move a wall by half a cell at most, so a large draft needs cells
  that are flatter along `direction`. Such a part is less stiff than one without a mould.
- **A hot part** (F-1664, the same record): with `[temperature]`, `reference` and `uniform` or `file`, and the `expansion` of the
  material, the stress that the heat makes counts too. What is made small is then the compliance plus `heat_weight` times twice the
  elastic energy of the heat; not given, `heat_weight` is the sum of the weights of the cases. The forces ask for more material and
  the heat for less, so the part can become lighter than `volume_share`: the report warns of it. `layout.heat` has the energy of the
  heat for the part and for the full block. The temperature is given and does not change with the part, so `boundaries` and
  `cut_out` are refused, and so are material values over temperature. A small energy does not say that the largest stress is small.
- **`carried`** in the report says for each case whether the part reaches from its loads to its supports. If it does not, there is a
  warning, and the compliance means nothing. A small `volume_share` with a large `smallest_wall` can cause it.
- **Near a load, a bolt hole or a support that covers a part of a side**, a wall along the edge of the block can be thinner than
  `smallest_wall`, down to half of it.
- **Refused:** other meshes than a box of `hex8`, more than one material or one that is not elastic, prescribed displacements other
  than 0, gravity and centrifugal loads, and every table but `[mesh]`, `[node_sets]`, `[materials]`, `[constraints]`, `[loads]`,
  `[temperature]` and `[output]`.

Not covered yet: limits on stress, and a mould of more than two parts. The table
has a schema of its own (`layout_schema`).

## Several bodies, ties and contact

Bodies that share no node are joined by a tie or meet in contact (F-1576,
[ADR 1677](adr/1677-f1576-registration-several-bodies-ties-and-contact-in-the-solid-case-file.md)).

```toml
[bodies.shaft]
file = "shaft.msh"
quadratic = true

[bodies.ring]
file = "ring.msh"
quadratic = true

[materials.steel]
element_set = "shaft.all"
youngs_modulus = "210 GPa"
poisson_ratio = 0.3

[materials.aluminium]
element_set = "ring.all"
youngs_modulus = "70 GPa"
poisson_ratio = 0.33

[contacts.fit]
surfaces = ["shaft.outside", "ring.bore"]
interference = 2.0e-5          # m
```

- **Bodies.** The meshes stand side by side in the order of their names, and each keeps its nodes. The element set `all` holds
  every body. One file with several bodies is given as `[mesh]`; ties and contacts work with it too, with the names of its sets.
- **Ties.** `mortar` carries a uniform stress across flat meshes that do not match; `node_to_surface` does not. Name the finer
  surface first. A surface farther away than `tolerance` is refused. Round surfaces need a wide one unless
  `element_order = "file"` gives them curved edges: their facets are flat, so two meshes of
  one cylinder of radius `r` lie up to `h^2/(8 r)` apart, `h` the larger facet around the axis (radius 5 mm, facets of 2 mm: 0.1 mm).
  Give a little more than that.
- **A tie with an `interference`** (F-1737, [ADR 1793](adr/1793-f1737-registration-a-tie-takes-an-interference.md)) is for a joint
  that surely stays closed, as a ring pressed into its seat. The two surfaces are joined, but pushed apart along the normal of the
  first by the overlap; in a round fit this is the difference of the radii, not of the diameters. One linear solve is enough. The
  distance of the drawn surfaces does not count. Along the surface nothing slides: with heat the joint holds a shear that a real fit
  would let go. The report of the tie then has `normal_force`, `mean_pressure`, `largest_pressure`, `smallest_pressure` and
  `tension_share`, the share of the area where the surfaces are pulled and not pressed; the `.vtu` has the point array
  `tie_pressure`. A node with almost no area, as at the tip of a very flat triangle on the edge of the surface, turns a normal force
  into an absurd pressure. The largest and smallest pressure leave out nodes with less than 0.05 of the mean area of their neighbours; `left_out` says how many, and
  the largest force among them. `largest_pressure_inside` and `smallest_pressure_inside` also leave out the outline of the surface. Above a share of 0.02 a warning says so: the joint would open there, and a contact is needed; it also says where the share can be wrong. The first surface
  must not go round an edge. In a ring in a ring the mean pressure and the hoop stress were less than 1 % off the closed form on
  every mesh tried. `tie_pressure` at a single node was 2 % off on curved cells, 14 % on flat facets, and more on facets that do not
  match, most of all with heat or with `node_to_surface`: use `mortar`, and take the mean for a design value.
- **Contacts** carry pressure, and along the surface what [`friction`](#friction-and-the-stages-of-a-loading) allows: nothing
  without the key. The gap is that of the meshes, with `gap` added or `interference` taken off. The displacements are small ones. Name the finer surface first; results
  stand on it. `penalty` changes the number of solves, not the answer: the solve goes on until the overlap is below `tolerance`.
- **Round surfaces with a small gap or interference** need `element_order = "file"` with second-order cells in the mesh file. The
  contact then follows the curved faces. With flat facets, `h` long on a radius `r`, the surface is up to `h^2/(8 r)` off the arc,
  and two meshes that do not match overlap or gape by that much: 0.19 mm for 8 cells on a quarter of radius 40 mm. The faces
  must be those of tetrahedra or hexahedra; those of prisms are refused.
- **A fit by heat** needs no interference: give `[temperature]` and the `expansion` of the materials.
- **A body that nothing holds** is refused by its name. Ties and contacts that are closed at the start hold it; a contact that is
  open at the start does not, and a surface that should just touch may be open by rounding: give it a small `interference`. With
  `open_start` its load brings it to touch ([below](#a-body-that-starts-without-touching)). Without
  friction a ring on a shaft still turns and slides, so it needs constraints for both.
- **The time of a check** (F-1732, [ADR 1788](adr/1788-f1732-registration-the-check-before-a-run-takes-seconds.md)). A check with contacts
  also orders the unknowns, to say what memory and time the run needs. With 87,846 nodes, 14,641 of them on the first surface of a contact, it takes
  about 22 s on a desktop machine, where it took 60 s before. The gain is only there where the search of the contacts dominates:
  many points on the surfaces, or a tie whose `tolerance` is many faces wide. In a case with thick bodies and few contact points most
  of the time is the ordering, and little changes.
- **How the surfaces lie to each other** (F-1694, [ADR 1779](adr/1779-f1694-registration-the-check-says-how-contact-surfaces-lie-to-each-other.md)).
  `rcfd solid <case> --check` prints a line for each contact and each tie: the smallest and the largest gap of the meshes with their
  places (below 0 an overlap; `gap` and `interference` are not in it), the largest and the mean angle from parallel, and how many
  points of each surface lie beyond the outline of the other, with the largest overhang in metres and in mean edges of the faces
  there. `--json` and the tool `solid_check` have it as `contacts` and `ties`, each by name.
  - A point of the **first** surface beyond the outline of the second has nothing opposite and bears nothing.
    With `sliding = "small"` and cells without nodes on their edges the contact takes the part of the faces that lies opposite
    ([below](#one-answer-for-bodies-that-slide-little)), and neither of the next two points applies.
  - **By half a face or more** that is the shape, such as the seat of a bolt head over a clearance hole: the edge of the other
    surface carries there. The line says it, without a warning. The row of points at that edge still loses a part of its
    area, so single pressures in it are not reliable; the mean and the points further in are. A line of nodes in the first mesh
    where the second surface ends cures it.
  - **By less than half a face** most of the area around the point lies on the other surface and is lost, and the points beside
    it bear too much. `outlines do not match` in the `warnings` of the check, the run and its report says it; `--json` has the
    number as `a_little_beside`. Give both surfaces the same outline, or let them differ by half a face or more. The surface
    that ends inside the other goes first.
  - A second surface that is larger is no fault: its number is in the line, without a warning.
  - This is the undeformed mesh. Points that slide beyond the edge under load are told after the run, with another number.
    The numbers can differ: the line of the check counts every point beyond the outline before anything moves, its warning only those
    a little beside, and the one after the run only points that would bear at the solved state and lie at most 5 % of a face beyond
    the edge.
- **The report** has `ties` (rows, largest distance) and `contacts`: per contact the `force` on its first surface (N, a vector), the
  `normal_force`, the largest pressure with its node, the smallest and the largest gap, the number of `closed_nodes` and the penalty;
  the `area` of the first surface, `mean_pressure` (`normal_force` over that whole area, open parts too), `closed_area_share`, and
  `largest_pressure_inside`, the largest one of the points that are not on the outline of the surface;
  `contact_steps` has the solves of each load step. `reactions` of a constraint that shares nodes with a tie hold the force of the
  tie there too.
- **The `.vtu`** has the point arrays `contact_pressure` (Pa), `contact_gap` (m) and `contact_status`: 0 not on the first surface of a
  contact, 1 open, 2 closed, 3 nothing opposite within the search distance.
- **Nodal pressures scatter on round surfaces; forces do not.** The facets of a round surface are flat, also with `quadratic = true`,
  so the pressure is too high at their edges and too low in their middle. In a ring on a shaft with 32 facets on the quarter, the mean
  pressure (`normal_force` over the area) was 0.03 % off the closed form and the worst node 7.4 %. Take `normal_force` and the mean
  for a design value, and `contact_pressure` for where the load sits. Read a single node or `largest_pressure` as good to about
  10 % on such a mesh, and compare two meshes before you rely on a peak. Curved edges (`element_order = "file"`) alone do not
  cure it: on that fit the worst node was still 7.9 % off, or 1.6 %, by nothing but the order in which the file lists the nodes
  of a cell. It was 0.6 % once the two surfaces had the same number of cells along the axis as well as round it.
  **`symmetric_points = true` in `[contact_solver]` cures it** for 10-node tetrahedra with curved edges: 0.65 % on that fit in any
  order of the nodes, and at most 4 % on eight other pairs of meshes that do not match, where the default was up to 18 % off. It
  takes about the same time (F-1667, [ADR 1749](adr/1749-f1667-registration-the-contact-pressure-at-single-nodes-where-the-faces-do-not-match.md)).
  With friction the solve also holds the faces of points at the border of two faces (F-1678, [ADR 1762](adr/1762-f1678-registration-friction-with-symmetric-points-converges.md));
  before, it could stand still there. The report then has `points_between_two_faces`, described below.
  With 8 and 10 coarse cells round the quarter the largest pressure was 17 % high, the mean 0.2 % off.
- **A press fit on a round surface needs the same nodes and faces on both sides, or `drawn_distance = "ignore"`** (F-1736,
  [ADR 1792](adr/1792-f1736-registration-a-press-fit-gives-the-right-pressure.md)). The contact works with the drawn meshes: where flat
  faces of different size lie on one round surface, they cut into each other by up to `h^2 / (8 r)` (`h` the length of a face, `r` the radius), and that comes on top of `interference`. Two thick
  rings of radius 30 mm with 25 µm interference gave 12.7, 4.2 and 1.8 times the pressure of the closed form with 6, 12 and
  24 cells round the quarter; with the same faces on both sides it was 1.10, 1.03 and 1.006 times. When the distance of the meshes
  is more than a tenth of the interference, `--check`, the run and the report warn. Heat that takes most of a fit away makes
  what is left more sensitive to it: 17 times with 12 cells when seven tenths of the fit were gone.
  - `drawn_distance = "ignore"` in `[contacts.<name>]`, with `sliding = "small"`, takes the two surfaces as lying on each other in the
    mesh; `interference` alone is then the overlap. The same rings with cells that do not match gave 1.14, 1.04 and 1.008 times the closed form,
    and 1.06 times at 12 cells with seven tenths of the fit gone.
  - It is for surfaces that are meant to lie on each other. **A gap or a crown that is drawn in the mesh is ignored too.** Give a
    crown as an `interference` by the place instead. `gap` does not go with it. `drawn_distance_left_out` in the report has the largest
    distance left out and its place; look whether it is only that of flat faces, `h^2 / (8 r)`.
  - With `friction` the key was tested on regular faces: a ring held at 0.9 times friction x pressure x area and slid at 1.1 times. With
    `open_start` and with curved edges of cells it is not tested.
  - Judge a fit by `mean_pressure` and by the points inside, not by one point. With cells that do not match single points scatter
    up to twice the closed form even with 24 cells round the quarter, and more where little of the fit is left.
- **With irregular cells on a round surface the holding force by friction can be told too high.** The flat faces lean a little along the
  axis, and the part rides up on them. On the rings above a push of 1.1 times the friction still held with 12 irregular cells round
  the quarter, and after 50 µm of slip the force was 25 to 39 % too high; 9 % with 24 cells that match.
  - **`sliding = "small"` cures it** for four-node tetrahedra and hexahedra of eight nodes (F-1744,
    [ADR 1800](adr/1800-f1744-registration-friction-on-a-round-surface-of-irregular-faces.md)): the same force was 2.2 to 2.7 % too high, as
    with regular cells, and a push of 1.1 times slid. The normals then come from the nodes of the second surface, not from single
    faces.
  - Else a regular mesh of the fit surface, with rows of nodes along the axis, avoids it, or judge by `friction` times `normal_force`
    against the push, with a reserve.
  - **An edge inside a surface** keeps the normals of its faces where they meet under 30 degrees or more. A flatter edge is taken
    as round: the direction of the pressure is then up to half the angle off beside it, and the pressure there 0.3 % at 10 degrees and
    2.3 % at 29. Where such an edge is meant and matters, make each side of it a contact of its own.
- **At the outline of a contact the pressure has no largest value.** Where a surface ends while the bodies beyond it still press on each
  other, or at a sharp edge, the pressure grows without end as the cells get smaller: 7 times the closed form with 12 cells round
  the quarter, 22 times with 24. Use `mean_pressure` and `largest_pressure_inside`. Draw a chamfer, or let the surface go up to the end of
  the part, when the pressure at the edge itself matters.
- **Pressure as force or as stress in the cells.** `mean_pressure` comes from the forces between the bodies, which are in balance with
  the loads. The stress of the cells beside the surface is that of their middle, not of the surface, and four-node cells hold one value
  each. With only a few such cells through a wall it reads markedly too low. The two come together as the cells get smaller.
- **While it runs** (F-1639, [ADR 1720](adr/1720-f1639-registration-a-contact-solve-that-goes-round-in-a-circle.md)) the solve says a
  line for each iteration, in the log of a run and on standard error of `rcfd solid`: load step, augmentation, iteration, relative
  residual, and per contact how many points got another face opposite, closed or opened. A run also has it as the event `solve` in
  its status file. In a solve that goes well the residual falls to 1e-10 or less within some iterations, again after each augmentation.
- **A contact without friction that does not settle** (F-1681, [ADR 1765](adr/1765-f1681-registration-a-contact-solve-that-goes-round-says-where-and-what-to-do.md)).
  The usual cause is a first step that opens or closes too much at once. The solve then begins again from its start with steps that
  end at the lowest energy. When points open and close for some iterations while the residual does not fall, the log says after which
  iteration at the latest (`max_iterations`, 30 by default) that second try begins, and again when it begins. So do not stop a run
  before, and do not lower `max_iterations`: the second try has the same limit. The report has `contact_out_of_circles`, one entry per load step of the
  tightening or `under load`, with the number of `solves_begun_again`.
  - **Several answers near each other:** a point at the border of two faces of the other surface can rest on either, and each gives a
    state in balance. Which one a solve finds depends on its way, also on the number of load steps and also without this
    second try. Where the outlines of the two surfaces nearly match, or one slides a little beyond the other, points at the edge
    can lose the face opposite and bear nothing: on small joints single pressures then differed by up to the largest one.
    **`sliding = "small"` cures it** ([below](#one-answer-for-bodies-that-slide-little)). Where the solve held such points to
    their face, `points_between_two_faces` gives the `number` that would now take another one and the largest change of their `gap`
    in metres; it does not see every such case. A `warnings` entry names the contact where points slid off the edge, or where
    the held faces change the pressure by more than 1 %.
- **If that fails too,** the message names for each contact the place with the largest pressure and the overlap there, and for a
  circle how many points open and close in turn. The pressure is that of a state that is no solution. More load steps
  (`steps = 10`) make the first step smaller, also in the tightening of a preload. Look too at the two surfaces at that place.
- **"Not converged"** names the contacts whose points still change, how many, and some of their places. The last state is written to
  `<name of output.vtu>.not-a-solution.vtu`. It shows where the solve is stuck (`not_a_solution_changing` = 1) and nothing else: its
  displacement is not in equilibrium. A point that goes to and fro between two faces no longer stops a solve. The error also names
  the test that failed, its limit, and what rounding may leave of the residual.
- **Almost no load** (F-1653, [ADR 1734](adr/1734-f1653-registration-a-contact-case-with-almost-no-load-ends-at-the-rounding-of-its-gaps.md)).
  A gap is known to about 1e-16 of the size of a face, and the penalty makes a force of that. Under some hundredths of a newton this
  can be more than 1e-10 of the load. A solve then takes all its iterations and ends if the residual falls no more and is at most
  1e-8. Above that it is refused: use a smaller `penalty`, or a larger load.
- **Refused:** every analysis but `[analysis] type = "static"` and [`[fatigue.states]`](#fatigue-with-contacts-friction-and-preloads), and the tables `[temperature]` refuses; with contacts also `[solver]`
  (the contact has a direct solve of its own), `[rigid_sets]`, `[supports]`, `[linear_constraints]`, `[cyclic]`, `[mesh_map]` and
  `[properties]`.

Not covered: large rotations in contact, rigid targets, ties in modes. On curved faces with 6 or 8 nodes the edge of a
small contact spot is less exact than the pressure (ADR 0551). The tables have a schema of their own (`bodies_schema`).

## A gap that depends on the place

A crowned pin, a tapered fit or a bore out of round by micrometres needs no mesh of its own (F-1660,
[ADR 1742](adr/1742-f1660-registration-a-gap-that-depends-on-the-place-and-a-body-that-starts-open.md)):

```text
[contacts.fit]
surfaces = ["shaft.outside", "ring.bore"]
interference = "20 [um] * (1 - (s / 10 [mm])^2)"   # or gap
axis = [0.0, 0.0, 1.0]                             # only for r, theta and s
axis_point = [0.0, 0.0, 0.005]                     # default: the origin
```

- **The expression** knows `x`, `y`, `z`, and with `axis` also `r` (distance from the axis), `theta` (angle about it in radians, from -pi
  to pi, 0 towards `x`, or towards `y` for an axis along `x`) and `s` (length along it from `axis_point`). Numbers carry units in square
  brackets, and the result must be a length. A plain length works as before.
- **A table** takes its place: `table = "crown.csv"` with one or two of these coordinates as columns and a column `gap` or
  `interference`, units in the header (`s [mm], gap [um]`). It is linear between the rows and has no value outside them.
- The value is taken at the points of the **first** surface, in the undeformed place, and added to what the meshes have.
- **The report** has `given_gap` or `given_interference` with the smallest and the largest value. More than 5 % of the face size is a
  warning: the contact still searches along the surface of the mesh, so such a shape belongs into the mesh.
- A point without a finite value is refused with its place.

## One answer for bodies that slide little

```toml
[contact_solver]
sliding = "small"
```

Every contact point then keeps the place opposite and the normal that it has in the undeformed model (F-1681, [ADR 1765](adr/1765-f1681-registration-a-contact-solve-that-goes-round-says-where-and-what-to-do.md)).
Without friction there is then one answer, whatever the number of load steps. The default, `"finite"`, looks for the place in the
deformed state in every iteration; near an outline or a border of two faces the answer can then depend on the way.

- **For what:** bolted joints, seats and fits whose surfaces slide by at most a fifth of a face. The report has `slid` for each
  contact, with the longest way of a closed point (`length`, m) and the `mean_edge_opposite`, and a warning above that fifth.
- **Outlines need not match with four-node tetrahedra and hexahedra of eight nodes** (F-1699, [ADR 1784](adr/1784-f1699-registration-a-contact-node-beyond-the-outline-carries-what-lies-opposite.md)).
  The faces of the first surface are cut with the opposite ones in the undeformed model, and each node carries the part of its faces
  that lies opposite. A stiff block that hangs over a softer one by any part of a cell then gives the right pressure within 0.2 % at every
  node, also with cells of another size opposite. A node with less than 0.4 of its area opposite takes the pressure of its neighbours.
  The `.vtu` has `contact_covered`, the share of the area of each node that lies opposite, 0 for a node with nothing there. The report has
  `covered_area`, `nodes_partly_covered` and `nodes_with_the_pressure_of_neighbours`, and a note gives both numbers. `area` and `mean_pressure` still count the whole first surface.
  - `contact_pressure` is then the mean over the covered part of the faces round a node, so single nodes scatter less: on two rings
    with a fit, 24 irregular cells round the quarter, the highest node off the outline was 1.11 times the closed form in place of 1.36,
    and 1.34 in place of 2.15 with other cells opposite.
  - The time stays about the same with the same cells on both sides. With other cells opposite two thin rings, where most cells are
    near the contact, took up to twice as long.
  - **Not with ten-node cells.** There a node with a part of its faces beyond the outline still bears nothing, and the row next to it
    too much. Give both surfaces the same outline, or the one that ends inside the other first. A warning gives the number of such
    nodes and says that the outline is not treated; the report has `outline_treated = false`. A rigid block with ten-node cells that hung
    over by 0.25 to 0.75 of a cell gave 0.82 of the right force and a largest pressure 2.8 times too high.
  - A sharp edge of one body on another that gives as well has no largest pressure. It grows as the cells get smaller, as it should.
- **Sloped or stepped surfaces:** a surface that slides along its own slope or over a step is not followed, and the pressures then also
  depend on where the model is held along the joint; with flat surfaces they do not.
- **Not for** surfaces that travel along each other by more than that fifth.
- **Hold every body in every stage** (F-1763, [ADR 1819](adr/1819-f1763-registration-a-loose-body-that-slides-far-ends-the-run.md)).
  Without `friction` nothing holds a ring in a bore along the axis, however large the interference. When such a body goes more than three mean edges of the faces opposite in a
  direction that no constraint, tie, friction or closed contact stops, the run ends. The message names the body, the way and the stage.
  The cure is `friction`, a small load in every stage that presses the body against another one, or one node held in that direction. A body that a
  constraint moves over the same way is not stopped. Below three edges only the warning above comes, and `"finite"` does not look for loose bodies after the start.
- With friction the way of the load matters by nature, so there the option does not promise a single answer.
- **A quick check of an answer:** the same case with `steps = 10`. If single pressures differ, use this option.

## A body that starts without touching

A pin with clearance touches nothing until its load presses it to one side. With

```text
[contact_solver]
open_start = true
```

its load brings it there, and one mesh serves loads in opposite directions. Weak springs hold the body where it is, the case is
solved, the springs are fixed anew to the place reached, and so on. When they carry less than 1e-6 of the load they are taken away and
the case is solved once more. That last solve is the result, so nothing but contacts, ties and constraints holds the body in it.

- **The report** has `open_start`, one entry per solve that needed it: how far each body `moved` (m), the number of `solves`,
  `share_held` (what the springs last carried of the load) and `share_held_in_result`, which is 0. With a preload the first entry is that
  of the tightening, in which the load does not act yet: there the springs stay.
- **Constraints are still needed** for the motions that no contact stops. A pin without friction still turns and slides along its axis.
  It is refused by name, as are a body whose load moves it away from every contact and one that no load moves.
- **With `[fatigue.states]`** each state is brought to touch by its own loads, so two states can lie on opposite sides. The entry of each
  state in the report has its own `open_start`; that of the report itself is the tightening of the preloads.
- **Refused:** `friction` and `stages`, since the result would depend on a path that is not known, `[cut_out]`, and a body on no contact
  surface.
- **It takes time:** the approach is a row of contact solves, each with the whole load, so `steps` does not count, and the estimate of
  memory and time says that it does not know how many. When only one direction matters, moving the mesh into touch is quicker.

## Friction and the stages of a loading

**`friction`** in `[contacts.<name>]` (F-1615,
[ADR 1698](adr/1698-f1615-registration-coulomb-friction-for-the-contacts-of-the-solid-case-file.md)) is the coefficient of Coulomb
friction: a point of the contact sticks until the force along the surface reaches `friction` times the pressing force, and then
slides with that force against its motion. The result depends on the order in which the loads come, so the file can say it:

```text
[contacts.seat]
surfaces = ["plate.bottom", "base.top"]
friction = 0.15

[contact_solver]
stages = [["press"], ["press", "push"], ["press"]]
steps = 10                      # equal load steps in each stage
```

- **Stages.** Each list names what acts at the end of the stage: names of `[loads]`, names of `[constraints]` with a `value` other
  than 0, and `"temperature"`. In a stage each load goes in equal steps from what it was to what it is to be; one that the next
  list leaves out goes back to 0, and `[]` takes all away. Each load must be in some stage. Without `stages` all loads grow
  together. With `[preloads]` the tightening comes before the first stage.
- **Steps.** With friction one step is seldom enough: where the pressure or the direction of the slip changes on the way, take
  more, and compare the result with that of twice as many.
- **An interference** goes on with the first load step, with friction on the way. Where a part has really slipped while it was put
  together, the file does not know.
- **A body that only friction holds** along the surface is taken. If the friction does not suffice, the solve ends with an error that
  names the contact, the stage and the share of the load it reached.
- **The report** has for each contact with friction the `friction_force` on its first surface (N, a vector), `friction_share` (its
  size over what the contact could bear), `sliding_share` (the area that slides over the closed area), `largest_slip` (m) with its
  node, and the `dissipated` work (J); under `stages` the same and the `normal_force` at the end of each stage.
- **`closed_without_friction`** counts the points that closed in a load step at whose start nothing lay opposite within the search
  distance. They bear no friction in that step. If it is not 0, take smaller steps or a larger `search_distance`.
- **The `.vtu`** has also the point arrays `contact_traction` (Pa, along the surface, 3 components), `contact_slip` (m, 3 components)
  and `contact_sliding` (1 where a closed point slides).
- **Held directions.** Where constraints give both sides of the contact the same value in a direction, as on a plane of symmetry,
  nothing slips that way, and friction leaves the direction out: the constraint bears what comes, and `reactions` has it.
- **Rounding.** A thin part that moves far has more rounding in its forces than the usual tolerance of 1e-10: a belt one thousandth of its
  radius thick, turned by 4e-3, had 2e-9. A solve with friction then ends where the residual falls no more, at 1e-8 at the most;
  `solver` has the residual reached. An error "not converged" says what rounding may leave.
- All other results are those at the end of the last stage, and so are the loads told in the report.

Not covered: sliding across many faces, a different coefficient at rest and in motion, friction that depends on speed or
temperature, wear, and heat from friction.

## Preload on a section

**`[preloads.<name>]`** (F-1614, [ADR 1697](adr/1697-f1614-registration-a-preload-on-a-section-of-a-body-in-the-solid-case-file.md))
cuts a body, a bolt for example, at a section and pulls the two sides together with a given force.

```text
[preloads.left]
element_set = "bolt.all"        # the body that is cut
origin = [0.0, 0.0, 0.02]       # m, a point of the plane
normal = [0.0, 0.0, 1.0]        # along the pull
force = 1.0e4                   # N
```

- **Two solves.** First all sections are tightened together, each to its force, without the loads of the case and at the reference
  temperature; an `interference` acts already. Then each section is locked at the length found, and the loads act. The force in
  the body now follows from the stiffness of the parts, and it changes with the load.
  A `value` of `[constraints]` other than 0 is held at 0 in the first solve. So a plane held at the growth that a run with
  `[flat_faces]` found does not give the same bolt force to the last digit: the flat face moved while the bolts were tightened.
- **The section** is a plane, or with `surface` a named surface between elements of the body, as a physical surface inside a volume
  of a `.msh` file. The plane need not follow the mesh: the faces nearest to it are taken, and the choice does not change the
  result. It must cut the body once, into two pieces. The force acts along the normal, so give the plane the direction of the bolt.
- **What must hold the pieces.** While the section is open, each piece needs a tie, a constraint or a contact that is closed at the
  start; else the case is refused by the name of the body. Give a head that should just touch a small `interference`: it does not
  change the preload.
- **Half a bolt**: on a model cut by a symmetry plane, `force` is that of the part in the model. The plane may be held, or grow as one
  of [`[flat_faces]`](#a-face-that-stays-flat-and-moves-freely) that holds the plates and the half bolt together (F-1692).
- **The report** has `preloads`: per name the `preload` found after tightening (N), the `force` under the loads of the case (N), the
  `shortening` of the body (m), and the number of `faces` and the `area` of the section (m^2). All other results are those under load.
- **The `.vtu`** and the node count of the report have the nodes of each section twice, the copies behind all other nodes.
- **Refused:** what `[contacts]` refuses, and a section that shares nodes with a tie, a nodal force, another section, or a constraint or
  a flat face that is not across the normal. The message has the angle between the direction of the face and the plane of the section.

Not covered: tightening one bolt after another, a preload given as a length or an angle, threads, creep and settling.

## Metal that yields

A part may yield in a thin zone once and then bear its load for good: a press fit in a soft metal, a bead, a hot thin wall. An
elastic run only says that the stress is above the yield strength, and it makes the grip of such a fit too high. With `[yielding]`
the metal flows where it has to, over the stages of the loading (F-1738,
[ADR 1794](adr/1794-f1738-registration-metal-that-yields-in-a-solid-case.md)).

```toml
[contacts.fit]
surfaces = ["housing_bore", "ring_outside"]
interference = 4.0e-5

[contact_solver]
sliding = "small"
steps = 5                                        # of each stage; 5 is the default with [yielding]
stages = [[], ["temperature", "gas"], []]        # pressed in; hot and loaded; cold again

[temperature]
reference = 293.15
uniform = 423.15

[temperature.materials.alloy]
temperatures = [293.15, 423.15, 573.15]
youngs_modulus = ["72 GPa", "67 GPa", "57 GPa"]
yield_strength = ["200 MPa", "170 MPa", "90 MPa"]

[yielding]
cycles = 3
cycle_stages = 2                                 # hot, cold, hot, cold, hot, cold

[yielding.materials.alloy]                       # the entry [materials.alloy]
hardening = "1 GPa"
hardening_rule = "kinematic"
```

- **The material.** `yield_strength` is given here, or over temperature as a column of `[temperature.materials.<name>]`; `hardening`,
  the slope of the stress over the plastic strain, likewise. Without `hardening` the metal bears no more than its yield strength.
  The metal yields by the von Mises stress. Materials without an entry stay elastic.
- **Which `hardening_rule`.** Take `"kinematic"` for loads that come and go, such as heating and cooling: metal that yielded in one
  direction then yields earlier in the other, so yielding in turns is seen. Take `"isotropic"` for a load that comes once; over cycles
  it hardens until nothing yields any more, and so calls a part settled that is not.
- **The way counts.** What yields depends on the order of the loads. `stages` names what acts at the end of each stage; `[]` is the part
  without load, with its fits and preloads. An interference is put on in equal shares over the load steps of the first stage. With `[preloads]` the bodies are
  pressed in first, with a hundredth of the preload on the bolts, and then bolted up; the stages follow.
- **Cycles.** The last `cycle_stages` stages are gone through `cycles` times. The verdict in the report is `settled` when the last cycle
  added at most a thousandth of the strain at first yield, `yields_in_every_cycle` when it added at least 0.9 of what the one before
  did (3 cycles or more), else `not_settled_yet`: then take more cycles. With `[cut_out]` the verdict is on the part without the three
  layers of cells next to the cut faces.
- **The report** has `yielding`: for each material the largest plastic strain with its place, and the volume that yielded; for each stage the
  plastic strain it added and the normal force and largest pressure of each contact, so what is left of a fit after the first cycle is
  the normal force of the last cold stage; and the cycles with the verdict. Each cycle says where it added most, in `largest`
  (coordinates, element, nearest node, material, sets), and in `volume_still_yielding` how much volume still added strain. The `.vtu` has the point array `plastic_strain`. Every stress
  is that of the metal that has yielded, so without load it is the rest stress.
- **A part that can not bear its load** has no solution. The run then ends with the stage and the share of its loads that was reached.
- **A piece of a finished run** (`[cut_out]`) may have `stages` here. The name `cut_out` in a stage puts the displacements of the finished run
  on the cut faces; without it they are held where they are undeformed. The finished run is elastic, so cut well outside the metal
  that yields; a warning says when it yields at the cut. What happens in the three layers of cells next to the cut is in `yielding.at_cut`, with a verdict of
  its own; `yielding.verdict` and each `largest` are on the rest ([ADR 1815](adr/1815-f1759-registration-the-verdict-on-cycles-says-where-and-leaves-out-the-cut.md)).
  `added_plastic_strain` of a cycle is still the largest anywhere. `at_cut.over_strain_at_first_yield_beyond_layers` has what the last cycle added
  beyond one to five layers. Where it does not fall to almost nothing, the error of the cut reaches further into the part, or the part
  itself yields: look at the place. An error at the cut that is one cell wide stayed within three layers in the tests, one of two cells did not.
- **The mesh.** Take cells with 10 or 20 nodes. Those with 4 or 8 are too stiff where much of the metal flows, and the limit load and
  the grip come out too high; the report warns. Take several cells across the zone that yields: with irregular cells one layer or two leave the
  rest stress some per cent off (2.6 % on a sphere of the record of F-422).
- **The time.** Each iteration factors the whole matrix, `condense` or not, so a large part takes long: with 86 000 unknowns in
  4-node cells 3 to 4 s for an iteration on 4 threads, 1.2 GB, and about 4 minutes for a fit pressed in, heated and cooled. A stage in which the
  plastic zone grows much takes more iterations; more `steps` make each solve easier. Every solve without friction looks for the
  lowest energy along each of its steps from the start (F-1758, [ADR 1814](adr/1814-f1758-registration-a-contact-solve-with-metal-that-yields-ends-at-the-first-try.md)).
- **Not in the model:** creep, relaxation and ageing, softening over cycles, and growth cycle by cycle (ratchetting), which real metals
  show under a steady load with cycles on top. Aluminium alloys creep and age when they are hot for long, by a rule of thumb above
  about 150 C, and then lose more grip than this says. A verdict after a few cycles says nothing about hundreds of them.
- **Refused:** `[fatigue.states]`, `open_start`, `condense = "on"`, a `force` in `[flat_faces]`, `--checkpoint`, orthotropic materials that
  yield, `[properties]`, and every analysis but the static one.

### An example: press in, bolt up, heat and load, cool down

A steel liner is pressed into an aluminium housing, and a bolt beside them stands between fixed ends. Then the whole is heated to
250 C with 30 MPa in the bore, and cooled again without load, three times. The model is a quarter; of the case file only what
matters here is shown.

```toml
[contacts.fit]
surfaces = ["housing_bore", "liner_rim"]
interference = 1.6e-4                          # on a bore of 20 mm radius

[preloads.bolt]
element_set = "bolt"
surface = "bolt_mid"
force = 150000.0

[loads.gas]
kind = "pressure"
set = "liner_bore"
pressure = "30 MPa"

[contact_solver]
sliding = "small"
stages = [["temperature", "gas"], []]          # after the pressing in and the bolting up, which come by themselves

[temperature]
reference = 293.15
uniform = 523.15

[temperature.materials.housing]
temperatures = [293.15, 423.15, 573.15]        # up to the hottest temperature at least
youngs_modulus = ["72 GPa", "67 GPa", "57 GPa"]
yield_strength = ["200 MPa", "170 MPa", "90 MPa"]

[yielding]
cycles = 3                                     # both stages, three times

[yielding.materials.housing]
hardening = "1 GPa"
hardening_rule = "kinematic"
```

The report has under `yielding.stages`:

| `loads` | `added_plastic_strain` | `contacts.fit.normal_force` |
| --- | --- | --- |
| `press in` | 4.2e-3 | 17 983 N |
| `bolt up` | 3e-7 | 17 983 N |
| `temperature`, `gas` | 7.2e-4 | 11 353 N |
| none | 0 | 15 587 N |
| `temperature`, `gas` | 5e-8 | 11 353 N |
| none | 0 | 15 587 N |
| `temperature`, `gas` | 8e-11 | 11 353 N |
| none | 0 | 15 587 N |

- The pressing in alone makes the housing yield; `materials.housing.yielded_share` says 80 % of its volume at the end.
- The first time hot, it yields a little more. Cold again, 87 % of the force of the fit is left.
- The second and third cycle add nothing that counts, so `verdict` is `settled`: the force stays at 11 353 N hot and 15 587 N cold.
- `preloads.bolt` gives the force of the bolt at the end, 150 000 N as after the tightening: the bolt did not yield.

This says nothing of creep and ageing, which at 250 C take away more of the fit of an aluminium part with time.

## How far the stress can be trusted

The largest stress of a run is a number whether the mesh can give it or not. `[stress_error]` says which
(F-1657, [ADR 1739](adr/1739-f1657-registration-a-solid-result-says-how-far-its-stress-can-be-trusted.md)):

```text
[stress_error]
limit = 0.1     # default: above this share of the stress the cells are too coarse
```

It applies to a static case, also with heat, several bodies, contact and preload, and to `[fatigue]`. Every other analysis refuses it.
Without the table a run gives the same files as before.

- **The likely error** is the difference between the stress of each cell and a smooth stress fitted through its neighbours. The `.vtu`
  has it as `stress_error` (Pa) and `stress_error_relative`, a share of the von Mises stress there. It is large where the mesh should
  be finer.
- **The report** has the entry `stress_error`: `relative_error_of_model` (energy), and for `largest_stress` its node, `likely_error`,
  `relative`, by which share the stress falls within one cell, and `findings`. Each finding also stands in `warnings`:

| Finding | Meaning | What to do |
| --- | --- | --- |
| `inner_edge` | the surface turns inwards by 30 degrees or more without a radius. The stress grows with every finer mesh | model the radius; until then do not use the value |
| `material_edge` | two materials meet at the surface. The stress grows here too | judge the stress a little away from the edge |
| `coarse` | the likely error is above `limit`, or the stress falls by more than 1/3 within a quadratic cell or 1/4 within a linear one | a finer mesh here |

- **With `[fatigue]`** the report judges the largest stress of each state, and `smallest_safety_factor` has the likely error of the
  amplitude and of the mean there and `safety_factor_with_error`, the safety factor with both added to the bad side. It is `null` when
  the mean stress then reaches the strength. It needs `design_life`.
- **It is an estimate and no bound.** On a plate with a hole the true error was 8 to 20 times smaller than the likely one, so it says
  more about whether to trust a value than about how far it is off.
- **Not named:** the edge of a held or a loaded face, the edge of a contact, and a single force. The stress can grow with every finer
  mesh there too; `coarse` is often a sign of it.
- `not_judged` counts nodes for which no error can be given, for example in a plate with one layer of cells. It needs cells whose
  corners lie inside the part.

## A surface that grows where its stress is high

A fillet or the edge of a hole mostly has one highly stressed place, and the material beside it does little. With `[growth]` the
program moves a named surface outwards where its stress is above a target and inwards where it is below, solves again, and goes on
until the stress on it is even (F-1662,
[ADR 1744](adr/1744-f1662-registration-a-surface-grows-where-the-stress-is-high.md)):

```text
[growth]
surface = "fillet"          # a surface set of the mesh (required)
by = "von_mises"            # or "fatigue": the safety factor of [fatigue], which needs design_life
target = "300 MPa"          # with fatigue: target_safety = 1.5. Without it: the mean over the surface
keep_volume = false         # true: the volume of the part stays, in place of a target
rounds = 30
even_within = 0.02          # ends when every place is this near to the target
stay = ["flange"]           # surface sets whose nodes do not move
smallest_radius = "2 mm"    # no limit without the key, as for the two below
smallest_wall = "4 mm"
largest_move = "5 mm"       # from the first mesh
smoothing = "3 mm"          # default: 3 times the mean edge on the surface

[growth.cases.up]           # several cases: the largest stress of each node counts. Without them all loads act together
loads = ["pull"]
[growth.cases.down]
loads = ["push"]
```

A round hole of radius 1 in a wide plate under tension of 2 to 1 so becomes the ellipse of 2 to 1, and the largest stress falls from
5 to 3 times the smaller tension.

- **Where the surface ends** a node slides in the flat face beside it. At a curved face, and at the sets of `stay`, it does not move.
  The nodes inside the part follow smoothly.
- **The limits hold after every round.** Near a place that would break one the surface moves less or not at all, and the rest goes on.
  The radius is that of the sharpest bend, hollow or bulging. The wall is measured square to the face on the other side; a plane of
  symmetry counts as one, so give half the wall there. A first mesh that breaks a limit is refused with the place.
- **How it ends** is `ended` in the report: `even`; `rounds` (all were made); `limits` (they let nothing move); `no_better` (no gain in the
  last 10 rounds); `cell` (a cell would be spoilt: the last good shape is written, and the message names cell and place; mesh the part
  again in that shape to go on); `stopped`. With limits an earlier round can have a lower highest stress than the last one. Then a
  warning says how many `rounds` give that shape.
- **`smoothing`** decides how the surface gets there and hardly where it ends. A larger value is calmer. About the thickness of a thin part
  is a good value.

**The files.** After every round `growth.state` is written, so that a stop loses at most the round at work. `continue_from =
"growth.state"` goes on from it, to the same bits as without the stop; only `rounds` and `even_within` may change then. It tells when the
mesh or a table of the case is another one, but not when the content of a file with temperatures changed. `--stop-file`, and a stop of a
project run, end the run after its round with all files written and exit code 7.

At the end there are also:

- `growth.rcfdmesh`, the mesh in its new shape. A case reads it with `[mesh] source = "file"`. It holds the sets of the case, so leave out
  its `[node_sets]` tables there.
- the `.vtu` on the new shape with `move` (from the first mesh), `over_target` (the value over the target, on the surface), the
  displacement of each case, and `von_mises` or `safety_factor`;
- the report with `growth`: the rounds, the largest and the mean value of each, the smallest radius and wall with their places, the
  largest move and the volume.

**It is not a proof of strength.** The surface is evened out for the loads of this case only, and an even stress is not always the lightest
part. Check the new shape with all loads.

It works on a static case with one mesh of solid cells, with weight, pressure, forces and temperature. It is refused with contacts, ties,
bodies, a cut-out, flat faces, shells, superelements and every other analysis.

## A surface shaped by a few numbers

`[mesh.reshape]` moves named surfaces of the mesh to a new shape and lets the nodes inside follow (F-1573,
[ADR 1757](adr/1757-f1573-registration-a-named-surface-is-reshaped-by-a-few-numbers.md)). The keys are those of the
[flow case](case-schema.md#a-surface-shaped-by-a-few-numbers-meshreshape-f-1573):

```text
[mesh.reshape]
surfaces = ["end"]             # surface sets that take the new shape
slide = ["sides"]              # flat ones whose nodes may move within their plane
counts = [1, 1, 1]             # one control point, which moves the whole surface

[mesh.reshape.numbers.length]
value = "5 mm"
at = [[0, 0, 0]]
move = [[1, 0, 0]]
```

Every other outer face, and the border of two materials, keeps its nodes to the last bit. A
cell counts as spoiled when its Jacobian falls below a tenth of what it was; then the move is spread over more cells, and if that does
not help the case is refused with the cell, its place and the largest share of the move that still works. Node sets chosen by a box
are those of the mesh before the move. It takes volume elements only, and not `[bodies]`, `[ties]` or `[contacts]`.

## Less memory for condensed bodies

With `condense` a run keeps one factor of all bodies from the start to the end, and for a large model that is most of its memory. With

```toml
[contact_solver]
condense = "on"
condensed_factor = "file"
```

it lies in a file instead (F-1810, [ADR 1866](adr/1866-f1810-registration-the-factor-of-condensed-bodies-in-a-file.md)). The results are the
same in every digit.

- What stays in memory: the matrix of the contact unknowns, which grows with the square of their number, its factor in the
  iterations, the stiffness, and the largest working matrix of the factorisation. With large contact surfaces these are the larger part,
  and the key helps less. `rcfd solid CASE --check` says both numbers before a run.
- **The price is time: use the key when memory is short, and not otherwise.** Every iteration reads the file twice. Measured with 125 000
  unknowns while the system kept the file in memory: the most memory of the condensation about halved, and a solve with the factor took up
  to twice as long on Windows (1.85 times) and 1.4 times on Linux. The time of the whole run rises by less, where making the factor and the
  other work of an iteration count. If the system has no memory to spare for the file, the disk decides, and it is slower.
- The file lies in the folder of the results (`--out`), or in the folder for temporary files where there is none. It goes when the run
  ends, also after an error or when the run is stopped. Its name begins with `.rcfd-factor-`; on Linux it has no name while it is used.
- If the disk has less room than the file needs, or a write or a read fails, the run ends with an error that says the folder, the size
  needed and the free space.
- Small parts of the factor stay in memory. The report has the size of both and the seconds of reading, added up over the threads, under
  `contact_condensation.factor_file`.
- Without `condense` the key is refused, and where `"auto"` does not condense it does nothing.

## Stopping and continuing a contact solve

A static case with `[contacts]` can save the state of its solve and go on from it later (F-1661,
[ADR 1743](adr/1743-f1661-registration-a-solid-run-can-be-stopped-and-continued.md)):

    rcfd solid case.toml --out run1 --checkpoint run1/state --stop-file run1/stop
    rcfd solid case.toml --out run2 --checkpoint run2/state --continue-from run1/state

- `--checkpoint <file>` saves every 120 s, at the end of each solve, and when the run is stopped. `--checkpoint-every <n>`
  saves at every `n`-th iteration instead. The file is replaced in one piece, so a run that is killed leaves the last whole one.
- `--stop-file <file>` ends any solid run when that file appears: exit 7, no result, the state saved. A run in rounds, `[layout]` or
  `[growth]`, ends after its round instead, with its files and exit 7.
- `--continue-from <file>` goes on at the iteration where the state was taken. A finished tightening is not solved again. The
  answer is that of a run without a stop. With `condense` the bodies are condensed once more, which takes about as long as one
  iteration without condensing. The iterations allowed and `condense` may differ from those of the first run.
- A file saved before F-1817 does not tell `symmetric_points`. It goes on with a warning, since that choice could not be compared.
- A file saved before `sliding` came (F-1681) goes on as well. With `sliding = "small"` it is refused, since it was made with the
  default.
- A file of another mesh, material, constraint, tie or contact, of other loads or another `steps` is refused and says which.
  Other loads are refused without friction too: a solve that starts from the answer to another load can end in another state of
  equilibrium ([ADR 1752](adr/1752-f1670-registration-a-contact-solve-that-starts-from-a-neighbouring-load.md)). Loads of one part
  that belong together go into one case as `[fatigue.states]`: with `condense` they share the condensed bodies.

The report of a continued run has `continued`: `from`, `load_steps_before` and `iterations_before`. Other cases but the cycle below
refuse `--checkpoint` and `--continue-from`: a linear solve has nothing in between. In a project every run of a static case with
contacts saves its state as `output/restart.rcfd`, also when it is cancelled, and `start_run` with `continue_from` goes on from it.

### Where the time of a cycle goes

With `state_path = "cycle"` each pass ends with a line `cycle: pass <n> made ...` in the log (F-1855, [ADR 1911](adr/1911-f1855-registration-where-the-time-of-a-condensed-load-cycle-goes.md)):
the linear solves, how many of them began with the residual at its limit and no contact point changed, and the steps and factors of the dense
matrix of `condense`. From 10 s on it has the seconds of the dense part, of the passes through the factor of the bodies, of the contact
search, of condensing and of writing; the rest is not named. With `--json` the same numbers of every pass are in `cost.took.passes`, at any
length. They are not in the report.

Where the dense part is most of it, `dense_steps` can help:

```toml
[contact_solver]
condense = "on"
dense_steps = "enough"
```

Each iteration solves at the contact unknowns with steps that go on to 1e-12 of the right-hand side. With `"enough"` they end at 0.03, and at
0.0003 near the end of a contact solve. The contact solve itself ends at the same true residual as before, so the results are as good, but not
the same in the last digits, and it can need more iterations. The default is `"exact"`. Without `condense` the key is refused; where
`"auto"` does not condense it does nothing.

### Going on with a cycle of load states

With `state_path = "cycle"` the two options work from pass to pass (F-1817):

- `--checkpoint <file>` saves the state after every pass. Without it a cycle that ends as not repeated, at `max_passes` or by a stop, writes
  `restart.rcfd` beside its other files. The file is replaced in one piece, so a kill while it is written leaves the last good pass.
- `--continue-from <file>` goes on with the next pass. The result has the bits of a run without a break, on the same machine with the same
  number of threads, also with `condense`. The preloads are tightened and the bodies condensed once more; that is the price. A file whose tightening ended with other
  lengths or forces, by more than 1e-6 of the largest, is refused.
- `max_passes`, `repeat_tolerance`, `repeat_judges`, `repeat_on`, `repeat_at`, `repeat_floor`, `change_at`, `condense`, the iterations allowed, the number of threads, the strengths and the output may be
  others. Another mesh, material, constraint, tie, contact, preload, load, list or order of the states, or another `steps` is refused by name
  before anything is solved.
- **The size of the file** is about 48 bytes for each node, times the number of states plus one: 0.3 GB for a million nodes and five
  states. Each point of a contact adds 24 bytes for each state. The numbers of the tightening are a few bytes. With condensed bodies come 24 bytes for each pair of unknowns that the contacts couple. The dense factor itself is not in the
  file; it is made again. Measured with 890 nodes and two states: 133 kB, and 358 kB with condensed bodies.
- The report has `continued` with `from` and `passes_before`. In a project `start_run` with `continue_from` does the same.

## A face that stays flat and moves freely

**`[flat_faces.<name>]`** (F-1666, [ADR 1748](adr/1748-f1666-registration-a-face-that-stays-flat-and-moves-freely.md)) is for the end of
a slice out of a long part or a row. By symmetry the cut stays flat, but the slice may grow, by heat for example. The nodes of the set
share one unknown displacement along the direction and move freely across it.

```text
[flat_faces.cut]
set = "xmax"                    # a node set
direction = [1.0, 0.0, 0.0]     # of any length
force = 0.0                     # N, the total force along the direction; 0 = free
```

- **Hold the other end** with a constraint across the cut, as on a symmetry plane. The flat face holds the part against no motion along
  the direction.
- **The force** acts in every state of `[fatigue.states]` and in every stage of a contact, not while a preload is tightened. For a
  different force in each state put a load of `[loads]`, a `surface_force` for example, on the same face: it adds to `force`.
- **With `[damage]`** `force` stays as it is: `factors` and `factor_on_loads` are for `[loads]` alone.
- **On half or a quarter of a part** `force` is that of the part in the model.
- **The report** has `flat_faces`, in the entry of each state with `[fatigue.states]`: per name `displacement` (m, along the direction),
  `given_force` and `force` (N). `force` is measured from the solution and equals `given_force` to rounding. It is `null` where a
  tie makes nodes of the face follow nodes off it, so that it can not be told from the force of the tie: often with
  `method = "mortar"`, the default, between meshes that do not match, and with either method where one of the tied bodies goes on
  behind the face. `force_why` then says so, and `force_with_ties` has both together: it equals `given_force` too when nothing else
  holds the face (F-1692, [ADR 1777](adr/1777-f1692-registration-a-preload-section-through-a-flat-face.md)).
- **It goes with** static cases, `[fatigue.states]` and, without a `force`, `[analysis] type = "modal"`; with `[temperature]`, `[bodies]`,
  `[ties]`, `[contacts]`, `[preloads]`, `[linear_constraints]` and `[supports]` where these are taken.
- **The solver** may be `direct` or `cg` with any preconditioner. With `cg` the case takes hardly more memory than with the face held.
- **Refused:** every other analysis, the tables `[temperature]` refuses, `[rigid_sets]`, a face that a constraint or another flat face
  already holds along its direction, and a section of a preload through its nodes whose plane does not hold the direction.

**Several bodies on one plane.** Where bodies end on one plane and each is to move by itself, give each a face of its own, on a node set
with [`body`](#node-sets-of-one-body). Here two plates and the half of a bolt end at `x = 0.1`; the cut of the preload goes through
nodes of that plane, which is taken because the direction of the face lies in the plane of the cut:

```text
[node_sets.lower_end]
box_min = [0.0999, -1.0, -1.0]
box_max = [0.1001, 1.0, 1.0]
body = "lower"

[node_sets.upper_end]
box_min = [0.0999, -1.0, -1.0]
box_max = [0.1001, 1.0, 1.0]
body = "upper"

[node_sets.bolt_end]
box_min = [0.0999, -1.0, -1.0]
box_max = [0.1001, 1.0, 1.0]
body = "bolt"

[flat_faces.lower]
set = "lower_end"
direction = [1.0, 0.0, 0.0]

[flat_faces.upper]
set = "upper_end"
direction = [1.0, 0.0, 0.0]

[flat_faces.bolt]
set = "bolt_end"
direction = [1.0, 0.0, 0.0]

[preloads.bolt]
element_set = "bolt.all"
origin = [0.1, 0.0, 0.02]
normal = [0.0, 0.0, 1.0]
force = 2.0e3
```

- **One face over all bodies** forces them to the same movement. That may be wanted; `--check` and the run say it as a note, and the
  entry of the face in the report has `bodies` and `note`.
- **Do not cut one body into two faces by boxes beside each other.** Each face has a displacement of its own, so the body can get a step
  between them. `--check` and the run warn of two faces on one plane that hold nodes of the same body, and after the run the
  `warnings` of the report say how far they have moved apart, for `[fatigue.states]` in the state where it is most (F-1743).

Not covered: two faces on two bodies that a tie joins, where nothing is said; a face that may also turn, two cuts that move against each other, and large displacements. The slice is kept straight; the
bending moment that takes is not in the report.

## Mass, centre of mass and inertia of element sets

**`[mass_properties]`** (F-1068, [ADR 1028](adr/1028-f1068-registration-set-mass-properties-and-inertia-from.md)) asks for
the mass, the centre of mass and the inertia tensor about the centre of each element set of `sets`, with each element's
material density, integrated with each element's mass rule (exact for Tet4, Hex8 and Tet10 or Hex20 with straight edges).
With `axis` (3 numbers, not zero) the file also gives the moment of inertia about that axis through `origin` by the
parallel-axis rule. `rcfd solid` (and every run through `run_solid_case_any`) writes `file` into the output directory after
the build and before the analysis: `format` = `rcfd-solid-mass-properties/1`, `title`, and per set `set`, `elements`,
`materials` (the material tables on the set), `mass`, `centre`, `inertia` (3 x 3) and, with an axis, `axis`, `origin` and
`inertia_about_axis`. The analysis then runs as without the table; its report is unchanged. A set that does not exist, an
element that is not Tet4, Tet10, Hex8 or Hex20, and a material on the set without a positive density are refused at
`mass_properties.sets`, naming the set or the material (`materials.<name>`), and nothing is written.

```text
[mass_properties]
sets = ["all"]
axis = [0.0, 0.0, 1.0]
origin = [0.05, 0.0, 0.0]
```

The table has a schema of its own (`mass_properties_schema`), outside the schema of the file. The same numbers are what a
motion's `inertia_from = { solid_case, set }` of ADR 0941 takes (the library entry `rcfd_api::inertia_from`), a key of the flow case's
`[motions.<name>]`. Elements that `mesh.excluded_sets` or `[load_only]` takes out of the structure give it nothing; `validate_case`
reports that as VC264, an error when none of the set is left and a warning when a part is missing.

## Load-only element sets

**`[load_only.<name>]`** (F-1122, [ADR 1282](adr/1282-f1122-registration-a-load-only-element-set.md)) makes the elements of
`element_set` non-structural: a fairing, a battery, a payload that is in the mesh for its mass and its surface but must not
stiffen the part.

```text
[load_only.payload]
element_set = "payload"
```

- **No stiffness.** The elements, and the nodes only they have, are taken out before the model is assembled. The report and
  the `.vtu` are those of the mesh that stays, with its own node and element numbers; the report says so under `load_only`,
  with the elements, the connected parts, the mass and the number of shared nodes of each entry.
- **Mass.** The elements still need a material, whose density gives the mass (its stiffness is not used). The mass of each
  connected part is put as point masses on the nodes the part shares with the other elements, in the shares of the diagonal
  of its mass matrix. Gravity, a centrifugal load and the inertia of the dynamic analyses act on it there. The total is
  exact; **the lever arm is not kept**: the moment of the weight about the interface and the rotary inertia of the part are
  lost. Where they matter, give the part its stiffness, or add the moment as a load.
- **Loads.** A `traction`, `pressure`, `surface_force` or `nodal_force` on a set of the part is moved to the shared nodes with its resultant
  force and its moment. If the shared nodes lie on one line, a load with a moment is refused.
- **Refused**: a connected part that shares no node with a deformable element (nodes that only lie at one place are not
  shared); an element in two entries; an element that is not a solid; a `constraints`, `linear_constraints`, `rigid_sets` or
  `supports` set with nodes or faces of the part alone.
- **Analyses**: static, modal, `[buckling]`, `[prestressed_modal]`, `[harmonic]`, `[transient]` and `[direct_harmonic]`. With
  any of `[rotating]`, `[cyclic]`, `[cyclic_modal]`, `[nonlinear]`, `[time_stepping]`, `[fatigue]`, `[random_vibration]`,
  `[radiated_sound]`, `[reduction]` and `[superelements.<name>]` the table is refused.

**With `mesh.excluded_sets`** ([ADR 1285](adr/1285-f1122-registration-load-only-with-excluded-and-rigid-sets.md)) the exclusion
comes first: a load-only set keeps the elements the exclusion leaves, with their mass alone, and the result is that of a mesh
made without the excluded part. A load-only set that is excluded whole, or whose only deformable neighbour is excluded, is
refused at its key.

**With `rigid_sets.<name>.element_set`** ([ADR 1287](adr/1287-f1122-registration-load-only-with-rigid-element-sets.md)): a region with
an element that is load-only is refused at the key of the rigid set. A rigid region beside the part, which shares nodes with
it, carries the part's mass and loads as a rigid body. Its reference, when left out, is the centre of mass of the region's own
elements without the part; the place of the reference does not change the result.

The table has a schema of its own (`load_only_schema`), outside the schema of the file, so a schema listing and
`list_features` do not show it. `validate_case` and `inspect_mesh` give the set the role `load_only`; a set that another
key also makes excluded or rigid is the error `VC260` with every path.

## Shell sections

**`[shell_sections.<name>]`** (F-1040, [ADR 1288](adr/1288-f1040-registration-shell-sections-in-the-solid-case-file.md)) makes
an element set a shell with a thickness and a material, or with a layup.

```text
[shell_sections.skin]
element_set = "skin"                       # a physical surface group of the .msh file
thickness = "2 mm"
material = "steel"

[shell_sections.spar]
element_set = "spar"
plies = [                                  # bottom (-normal side) first
  { material = "ud", thickness = "0.5 mm", angle = 0.0 },
  { material = "ud", thickness = "0.5 mm", angle = 90.0 },
]
orientation = [1.0, 0.0, 0.0]

[constraints.root]
set = "root"
components = ["x", "y", "z"]
rotations = ["x", "y", "z"]                # holds the rotations of shell nodes at zero
```

- **Mesh.** In a Gmsh file the surface groups the sections name become shells ([mesh import](mesh-import.md)); the other
  surface groups stay surface and node sets. A native mesh file already holds its shells. Every shell needs one section, and a
  section takes whole blocks.
- **Materials.** `material` and the plies name a `[materials.<name>]` or, in a ply, also an `[orthotropic_materials.<name>]`.
  Such a material needs no `element_set` and is then used by the sections only. The angle turns the ply's first material axis
  about the shell's normal, from the projection of `orientation` on each facet, or from the element's own first axis without
  it. A layup takes quadrilaterals only. `axes` is refused on an orthotropic material that only plies name.
- **Rotations.** `components` holds translations; a clamped shell edge also needs `rotations`. With `rotations`, `components`
  may be left out.
- **Analyses**: static, modal, `[buckling]`, `[prestressed_modal]` and `[rotating]` (also with `coriolis = true`), with gravity,
  centrifugal and nodal loads. `[harmonic]`, `[transient]`, `[direct_harmonic]`, `[radiated_sound]`, `[fatigue]` (F-982) and
  `[random_vibration]` (F-983) are refused, and so are `[load_only]`, `[nonlinear]`, `[time_stepping]`, `[cyclic]`,
  `[cyclic_modal]`, `[reduction]` and `[superelements.<name>]`.
- **Shells and solids that share nodes are refused**: a solid node has no rotation, so the two need a joint, and the file has
  no key for one. `mesh.excluded_sets` can take the solid out.
- **Output.** The report lists the sections under `shell_sections` (elements, thickness, plies, mass per area). In place of
  `stress` a static report has `shell_resultants`: the largest membrane force, moment and shear force component per length and
  the largest von Mises stress on the two faces, each with its element. For a layup the faces are those of the outer plies;
  `ply_stresses` gives every ply (below). The `reactions` are forces, without the moments.
- **Normals.** The node order of a shell gives its normal, and with it the top and bottom faces, the order of the plies and the
  sense of their angles. `validate_case` reports the set of a section whose normals disagree as the error `MG004`, with the number
  of edges between shells of opposite order (`misoriented_edges`) and the first of them ([ADR
  1299](adr/1299-f1247-registration-shell-normals-in-validate-case.md)). Edges with three shells are not counted, and two sections
  may have opposite normals.
- **What is left out is named** in the report's `warnings` and on the error stream: an `orientation` of a homogeneous section
  (it has no effect), the stress of solid elements in the same static case, and in a project run the field store and the
  stress monitors.

### Ply stresses and failure indices

F-1041, [ADR 1293](adr/1293-f1041-registration-ply-results-in-the-solid-case-file.md). A static analysis writes the stresses of
every ply with `ply_stresses`, and with the strengths of the ply materials the failure indices:

```text
[orthotropic_materials.ud.strengths]       # or [materials.<name>.strengths]; all five, compression as a magnitude
xt = "1500 MPa"                            # tension along the fibre (axis 1)
xc = "1200 MPa"                            # compression along the fibre
yt = "50 MPa"                              # tension across it (axis 2)
yc = "200 MPa"
s = "70 MPa"                               # in-plane shear

[shell_sections.spar]                      # with element_set and plies as above
ply_stresses = true
criteria = ["tsai_wu"]                     # optional: max_stress, tsai_hill, tsai_wu
vtu_plies = [1, 4]                         # optional: the plies with arrays of their own in the .vtu
```

- **Stresses.** `sigma_1` along the fibre, `sigma_2` across it and `tau_12`, at the element's centre and at the bottom and the
  top of each ply. Plies count from 1 at the bottom (the -normal side).
- **Criteria.** Without `criteria` every ply whose material has strengths gets all three. With it, every ply of the section needs
  strengths. Tsai-Wu takes the interaction `F12 = -1/2 sqrt(F11 F22)`; there is no key for another value.
- **The reserve factor** is the factor on all loads at which the ply reaches the criterion: `1/index` for maximum stress,
  `1/sqrt(index)` for Tsai-Hill, and for Tsai-Wu the positive root of `a R^2 + b R = 1` with its quadratic part `a` and its linear part
  `b`. Failure is at an index of 1. Prescribed displacements that are not zero count as loads. Where the stress is zero the
  factor is `null` in the report and NaN in the `.vtu`.
- **Report**: `ply_results` has the extremes of each stress and each criterion (`reserve_factor_min`, `index_max`) with element,
  ply, face, section and element set, over all plies and again ply by ply under `sections`.
- **`.vtu`**, NaN on cells without the ply: `<criterion>_reserve_min` and `<criterion>_critical_ply` over all plies, and for each ply
  `k` that is written `ply_<k>_stress_bottom` and `ply_<k>_stress_top` (3 components) and `ply_<k>_<criterion>_index` and
  `ply_<k>_<criterion>_reserve` (bottom, top). The first 16 plies are written unless `vtu_plies` names others; a warning says how
  many are left out. An empty list writes none.
- In the other analyses `ply_stresses` has no effect, and a warning says so. Interlaminar stresses are not computed.

**`loads.<name>.torque_free = true`** on a centrifugal load adds the force of the first mass moment of a layup
([ADR 0635](adr/0635-f709-registration-the-torque-free-centrifugal-load-of-a-layup-with-a-first-mass-moment.md)). A layup whose
heavier plies lie on one side has its centre of mass off the mid-surface; without the key its load has a small torque about
the axis on facets in planes through the axis, which matters for a part that is free to turn. It is one choice for the model:
every centrifugal load has it or none. `[rotating]` takes no loads and so has no place for it.

The sections, the `strengths` and `torque_free` have a schema of their own (`shell_sections_schema`), outside the schema of the
file, and the feature registry does not have them yet.
