# ADR 1288: F-1040 registration: shell sections of the solid case file, thickness or layup per element set

Status: **REGISTERED 2026-12-22, written before any code of F-1040 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1040-shell-sections-in-solid-case.md` ([the brief](briefs/f1040-shell-sections-in-solid-case.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch
`f1040-shell-sections-in-solid-case`, base 3e83c0e95 (the fixed commit of every comparison below), scratch folder
`E:/projects/cfd/w49i-work/f1040-shell-sections-in-solid-case-scratch`.

Size (agent): done; 0; 0; 1; 600000

(Done expected. One question: the schema row and the registry entry, held by existing tests, see D9.)

## The acceptance (F-1040, `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. Optional tables [shell_sections.<name>] of the solid case file name an element set of a mesh file read by the importer of gmsh-shell-and-solid-import, with either a thickness and a material or a layup (an ordered ply list of material, thickness and angle in degrees), and the optional orientation reference of layup-orientation-reference. The static, modal, buckling, prestressed modal and rotating analyses and the gravity and centrifugal loads run on them; the linear dynamic, harmonic and random analyses refuse a shell naming F-982 and F-983. Checks: for each of these analyses a case file gives the bits of the library set-up of the same model (limit 1e-12 relative, expected identical); the rotating layup strip of F-591 written as a case file gives its flap frequency within F-591's limit; a shell element set without a section, a section on a solid set or an unknown set, a non-positive thickness, an unknown ply material, and shells that share nodes with solid elements without a joint are each refused with the key and the line; a case without the tables gives the bytes it gave before; the solid-case tests pass unedited, and the schema golden changes only by added entries (additive golden edit).

Clauses: (a1) the tables on the mesh of the F-1039 importer; (a2) thickness and material; (a3) a layup; (a4) the orientation;
(a5) the five analyses equal the library set-up, with gravity and centrifugal loads; (a6) the refusals naming F-982 and F-983;
(a7) the strip of F-591; (a8) the six listed refusals at key and line; (a9) no table, same bytes; (a10) the solid-case tests
unedited and the schema golden at most added to.

## What was read

`crates/rcfd-api/src/solid_case.rs` (parsing, `build_on`, the reports, ADRs 0863, 0866, 0869, 0872 as they stand in it) and
`solid_case/` (`load_only`, `excluded_sets`, `rigid_region`, `mass_props`); `crates/rcfd-io/src/gmsh_solid.rs`;
`crates/rcfd-fem/src/`: `mesh.rs` (`BlockProperty`, `set_shell_orientation`), `laminate.rs`, `shell.rs` (`check_shell_model`,
`model_element_mass`, `stresses`), `loads.rs` (`shell_body_vector`), `model.rs` (`check_elements`), `rotating.rs`;
`crates/rcfd-post/src/solid_output.rs`; `validate_case.rs` and `validate_case/participation.rs`;
[ADR 0502](0502-f591-registration-laminated-shell-body-loads-and-prestress.md) with `sa_laminate_body.rs`,
[ADR 0931](0931-three-solver-gaps-of-a-rotating-turbine-on-an-imported-mesh-scoping-record.md) (D3),
[ADR 0940](0940-f1038-registration-adr-0937-checks-again-with-a-probed-limit.md),
[ADR 0991](0991-f1039-registration-gmsh-shell-and-solid-import.md),
[ADR 1282](1282-f1122-registration-a-load-only-element-set.md). No external source: every formula used is the library's.

Four facts found by reading shape the design:

1. The constraints of the file hold `x`, `y`, `z` only. A shell node has three rotations, and the strip of F-591 is clamped in
   six unknowns with `theta_x = 0` everywhere. Without a key for the rotations a7 cannot be written as a file (D5).
2. A Layup block is taken on Shell4 only (`check_shell_model`), and the model still needs a material on its elements, which no
   linear path of a layup reads: stiffness, mass, body loads and resultants take the plies (D3).
3. The static report averages stresses at nodes with three unknowns and refuses six; the `.vtu` writer takes shells alone but
   not shells beside solids (D7).
4. The importer numbers the shell nodes in the order the elements use them.

## Design

**D1. The table**, read beside the schema and checked by a schema of its own (`shell_sections_schema`), as `[load_only.<name>]`
(ADR 1282 D1) is, for the reason in D9:

    [shell_sections.skin]
    element_set = "skin"                       # required
    thickness = "2 mm"                         # with material: a homogeneous section
    material = "steel"
    [shell_sections.spar]
    element_set = "spar"
    plies = [                                  # or: a layup, bottom ply first
      { material = "ud", thickness = "0.5 mm", angle = 0.0 },     # angle in degrees, all three keys required
      { material = "ud", thickness = "0.5 mm", angle = 90.0 },
    ]
    orientation = [1.0, 0.0, 0.0]              # optional (F-1038): angles from its projection on each facet

**D2. The mesh.** With the table a `.msh` file is read by `gmsh_solid::read_file` (`read_file_with_prisms` with `mesh.prisms`)
with the sets of the sections, in ascending order of the section names, as its shell groups; the other surface groups stay
surface and node sets (ADR 0931 D3). A refusal of the importer that names a shell group is located at the `element_set` of its
section, any other at `mesh.file`. A native mesh file (`.rcfdmesh`) already holds its shell blocks; its sets are taken as
they are. Each section sets the property, and the orientation, of the blocks its set holds; it must hold them whole.

**D3. The materials.** `material` and the plies name a `[materials.<name>]` or an `[orthotropic_materials.<name>]`. A material
that a section names and whose `element_set` is not given in the file is a material of the sections only: it is not put on `all`.
With `element_set` given it is also put there. A homogeneous section takes an isotropic elastic material, a ply an isotropic
elastic or an orthotropic one (its own `axes` do not apply: the angle turns the ply). The set of a homogeneous section gets its
material in the model. The set of a layup gets a stand-in, because the model wants one material per element: the ply's own
material for one isotropic ply, else isotropic with `E1` of the first ply, `nu` = 0 and the mean density. Row L2 shows that it is
not read: the library twin uses steel, as `sa_laminate_body.rs` does.

**D4. The loads and analyses.** Gravity, centrifugal and nodal forces are the loads of today. `[rotating]` with `coriolis = true`
gets `RotatingOptions::shells(true)`, without which the library refuses a shell on the whirl paths (ADR 0561).

**D5. The rotations.** `constraints.<name>.rotations = ["x", "y", "z"]` holds the rotations of the set's nodes about these axes at
zero; `components` may then be left out. Read beside the schema, as `rigid_sets.<name>.element_set` is. Refused on a node that no
shell element has, for another value, for an empty list, and with `value` when `components` is absent.

**D6. With the other keys**, each decided by name:

| Key | Decision |
|---|---|
| `mesh.excluded_sets` | taken: the exclusion comes first, a section of a set excluded whole is left out (as the materials are), and an excluded solid no longer counts for shared nodes; row X1 |
| `rigid_sets.<n>.set`, `.element_set` | taken: the nodes follow with their rotations; by `element_set` a shell set needs `reference`, since its centre of mass is not available (refused at that key today); row X2 |
| `mesh.prisms`, `solver`, `supports`, `linear_constraints` | taken as they are, by the library's own checks |
| `properties`, `materials.<n>.formulation` on a shell set | refused by today's checks at their key |
| `mass_properties` on a shell set | refused by today's check at `mass_properties.sets` |
| `harmonic`, `transient` (with its speed history), `direct_harmonic`, `radiated_sound`, `fatigue` | refused at the table, naming F-982 |
| `random_vibration` (also as `analysis.type = "random"`) | refused at the table, naming F-983 |
| `load_only`, `nonlinear` (static and transient), `time_stepping`, `cyclic`, `cyclic_modal`, `reduction`, `superelements` | refused at the table, naming ADR 1288: not checked with shells from a file |

**D7. The output.** Every report gains `shell_sections`: per section its element set, elements by kind, thickness, plies and mass
per area. The static report's displacement extremes are of the translations; `stress` is replaced by `shell_resultants`: the
largest membrane force, moment and shear force component and the largest von Mises stress on the two faces, each with its
element, from `shell::stresses`. The static `.vtu` is the library's shell file (`solid_vtu_string`); with solid elements beside the
shells it holds the displacement and the rotation. Without the table no byte changes.

**D8. The refusals**, each at its key with its line. At parsing: no `element_set`; both or neither of the two forms; one key of
a pair missing; a thickness that is not positive; a ply without one of its keys; an unknown material name; a name that both
material tables have; a material of another kind; an `orientation` that is not three finite numbers or is zero. At the build, by
the mesh: an unknown set, a set with solid elements, a set that holds a block in part, an element in two sections, a layup on
triangles, an element that also has a material by set, a shell set without a section (at `mesh.file`, also in a file without
any table, where today the run refuses it without a line), a shell node that a solid element has, and a facet the library
refuses (its normal along `orientation`, a degenerate facet).

**D9. The schema and the registry, held.** By reading, a row for `shell_sections` in `schema()` or `intermediate_schema()` changes
digests pinned in `solid_case_nl_transient_f1142.rs` (line 748), `solid_case_nonlinear_default_bits_f973.rs` (line 160),
`solid_node_set_selectors_f1028.rs` (line 611) and `solid_rigid_modes_f1080.rs` (line 14), and an entry in the registry whose name
has "shell" in it is refused by `feature_registry_f1113.rs` (line 294). None may be edited here. So the table is read beside
the schema, no golden and no inventory row changes, and row H1 shows the failures on a scratch copy.

**D10. The region state.** `inspect_mesh` and `validate_case` read the mesh through `SolidCase`, so a set with a section is an
element set there, with the role `deformable`, which is right. `validate_case` would call it "named by no feature" (VC210), which
is wrong: the set of a section is taken as named.

The code is a module `crates/rcfd-api/src/solid_case/shell_sections.rs` with small hunks in `solid_case.rs`, `excluded_sets.rs` and
`validate_case.rs`; no solver file changes. These choices are taken on the maintainer's standing instruction of 2026-11-11
(take the recommendation).

## The models

**Panel** (rows L, X, W): the surface `z = 0.1 x^2` over `[0, 1] x [0, 0.5]`, 8 x 4 cells, its facets plane, written by the test as a
Gmsh 2.2 file with the surface groups `skin` (`x < 0.5`) and `tip`, which share nodes. *Panel T*: thickness sections, steel 8 mm
and aluminium 5 mm, the cells of `tip` cut into two triangles each. *Panel P*: quadrilaterals; `skin` the unsymmetric layup
`[0/30/-45/90]` of four 2 mm plies of the orthotropic material of ADR 0496 with one ply of aluminium in place of the third, with
`orientation = [1, 1, 0]`; `tip` aluminium 5 mm. The root `x = 0` is held in its six unknowns. The library twin is made in the test
by the library alone: `gmsh_solid::read_file` with the groups, `set_block_property`, `set_shell_orientation`, `add_material`,
`add_constraint`, `add_load` and the analysis.

**Strip** (row F): ADR 0502 arithmetic 2 and 3: `[0/90]s`, `L` = 0.1, `W` = 0.02, `t` = 2 mm, 40 x 4 Shell4, root held in six
unknowns, `theta_x = 0` at every node, axis z, speeds 0, `omega_0/2` and `omega_0 = 535.0652 rad/s`, 4 modes, `backward`,
1e-12. Written as a case file with a layup of three plies' worth of angles 0, 90, 90, 0 and `rotations = ["x"]` on `all`.

**Plate with a box** (rows X1, R): a 2 x 2 x 1 Hex8 box and a plate of 4 x 2 Shell4 that shares its edge nodes, as `.msh` and,
where a shell set without a section is wanted, as a native file.

## Checks

The tests are `crates/rcfd-api/tests/solid_case_shell_sections_f1040.rs` and, for `inspect_mesh`,
`crates/rcfd-mcp/tests/shell_sections_roles_f1040.rs`. A "largest relative difference" of a vector is the largest entry of the
difference over the largest entry of the reference; the number of entries with other bits is printed. Tolerance rows are those
of `docs/process/tolerances.md`.

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| L1 | a1, a2, a5 | Panel T, case against library: static under gravity, centrifugal and a nodal force (displacements, reactions); modal (6 eigenvalues and modes); buckling under an edge force (2 factors and modes); pre-stressed modal under gravity and centrifugal (4 eigenvalues and modes); rotating at 0, 20, 40 rad/s (the Campbell eigenvalues and modes); rotating with `coriolis` at the same speeds (the split frequencies): largest relative difference of each | `<= 1e-12` | acceptance of F-1040 | 0 (same calls) | exact | code verification |
| L2 | a1, a3, a4, a5 | Panel P: the same six | `<= 1e-12` | acceptance of F-1040 | 0 (same calls) | exact | code verification |
| L3 | D7 | static, both panels: the bytes of the `.vtu` against `solid_vtu_string` of the library result; the numbers of `displacement`, `reactions` and `shell_resultants` of the report against those computed in the test from the library result, largest relative difference | equal; `<= 1e-12` | D7; tolerances: only rounding separates the two | equal; 0 | exact | code verification |
| F1 | a7 | Strip: the flap frequency of the case's Campbell table at `omega_0/2` and at `omega_0` against the Southwell form `f_0 sqrt(1 + S (Omega/omega_0)^2)`, `S` = 1.1933364, `f_0` = 85.1583 Hz | `<= 2e-2` each | acceptance of F-591, row F1 of ADR 0502 | 9.2e-4, 3.56e-3 | 5 | code verification |
| F2 | a7 | Strip: the same table against `RotatingPart::campbell` of the library twin, largest relative difference of the eigenvalues; the flap track has the largest kinetic share in `u_z` of the four at each speed | `<= 1e-12`; 3 of 3 | acceptance of F-1040 | 0; 3 | exact | code verification |
| R1 | a8 | refused at the key with its line, `.msh` and native where both can hold it: a shell set without a section (native, with a table for another set, and without any table); a section on a solid set (both); on an unknown set (both); thickness 0 and -1 mm; ply thickness 0; an unknown ply material; shells that share nodes with solids (both) | 11 of 11 | acceptance of F-1040 | 11 | exact | code verification |
| R2 | D5, D8 | refused at the key with its line: unknown key; no `element_set`; both forms; neither; thickness without material; material without thickness; a ply without angle; a material name in both tables; an orthotropic material in a homogeneous section; a hyperelastic ply; `orientation` of two numbers; of zeros; along a facet normal; an element in two sections; a set that holds a block in part; a layup on triangles; a second material by set; `rotations` on a solid node; with a wrong value; `value` without `components` | 20 of 20 | D5 and D8 above | 20 | exact | code verification |
| R3 | a6, D6 | refused at the table with its line: `harmonic`, `transient`, `direct_harmonic`, `radiated_sound`, `fatigue` with "F-982" in the message; `random_vibration` with "F-983"; `load_only`, `nonlinear`, `time_stepping`, `cyclic`, `cyclic_modal`, `reduction`, `superelements` | 13 of 13 | acceptance of F-1040; D6 | 13 | exact | code verification |
| X1 | D6 | plate with a box and `mesh.excluded_sets = ["box"]`, a section on the plate and a section and its own material on a second plate that is excluded too: static displacement against the library on the plate alone, compared by node position | `<= 1e-8` | tolerances: same discrete problem by two routes | 1e-12 | 1e4 | code verification |
| X2 | D6 | Panel T with the edge `x = 1` made rigid by `rigid_sets.<n>.set`, and with the set `tip` made rigid by `element_set` and `reference`: static displacements against the library's `Constraint::rigid_set`; without `reference` refused at that key | `<= 1e-12`; refused | as L1 | 0; refused | exact | code verification |
| W1 | D7 | the report of each of the six runs of L1 has `shell_sections` with the elements, thickness and mass per area by hand; that of a box without the table has none | 6 of 6; 0 | D7 | 6; 0 | exact | code verification |
| V1 | D10 | `validate_case` of Panel T: `skin` an element set of the graph in state `mesh` with role `deformable`, no VC210 for the element sets `skin` and `tip`, no error; with `tip` made rigid its role `rigid` | 4 of 4 | the brief ("must not become wrong") | 4 | exact | code verification |
| V2 | D10 | `inspect_mesh` of Panel T: `skin` with 16 elements and role `deformable`; the same file without the table: `skin` is no element set | 2 of 2 | the brief | 2 | exact | code verification |
| D1 | a9, a10 | unedited: `solid_case_nl_transient_f1142`, `solid_case_part2_default_bits_f435`, `solid_case_advanced_default_bits_f435`, `si_solid_case_default_bits`, `si_solid_case_dynamic_default_bits`, `solid_case_nonlinear_default_bits_f973`, `solid_case_hyperelastic_default_bits_f621`, `solid_case_split_campbell_default_bits_f1016`; `solid_nl_transient_f1144` (`rcfd-mcp`) | pass | rule 3 | pass | exact | unchanged default output |
| D2 | a10 | the schema digests, unedited: `solid_node_set_selectors_f1028`, `solid_rigid_modes_f1080` and D1's first file | pass | rule 3 | pass | exact | unchanged default output |
| D3 | a9 | `baseline_hashes`, `case_hashes_w48u`, unedited | pass | rule 3 | pass | exact | unchanged default output |
| D4 | rule 7 | unedited: `rcfd-api`: `sb_solid_case`, `si_solid_case`, `si_solid_case_dynamic`, `solid_case_advanced_f435`, `solid_case_part2_f435`, `solid_case_load_only_f1122`, `solid_case_excluded_sets_f1120`, `solid_case_rigid_region_f1121`, `solid_case_rigid_excluded_f1121`, `solid_case_prisms_f1160`, `solid_case_random_f565`, `solid_case_fatigue_fields_f533`, `solid_case_reduction_keys_f889`, `validate_case_mesh_topology_landing_f1079`, `feature_registry_f1108`, `feature_registry_f1112`, `feature_registry_f1113`; `--lib` of `rcfd-api`; `docs_site` and `solid_cli_f405` (`rcfd-cli`); `solid_tools_f405`, `region_roles_f1117`, `validate_case_f1032` (`rcfd-mcp`) | pass | rule 7 | pass | exact | unchanged default output |
| N1 | a4 | negative control of L2: the same file without `orientation`: largest relative difference of the static displacement from the library with it | `>= 1e-6` | L2, which it controls, times 1e6 | 1e-2 | 1e4 | code verification (negative control) |
| N2 | a7 | negative control of F1: `stress_stiffening = false`, the flap frequency at `omega_0` against the Southwell form | `> 0.2` | row NF1 of ADR 0502 | 0.325 | 1.6 | code verification (negative control) |
| H1 | a10, D9 | on a scratch copy with a row `shell_sections` in `intermediate_schema()`, then also a registry entry: which existing tests fail, by name | at least one, each named | the brief ("find out which existing tests break") | 5 files | 5 | code verification |

No row is a validation: the acceptance claims no agreement with a measured case.

**Mutations** (rule 16), each on a `git archive` copy, made and run once:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | the angle of a ply is taken in radians | L2 |
| MU2 | the plies are put in from the top | L2 |
| MU3 | `orientation` is not passed on | L2 (committed as `solid_case_shell_sections_f1040.mutation.patch`) |
| MU4 | the check of nodes shared with solids is removed | R1 |
| MU5 | `rotations` holds the translation of the same letter | L1 |
| MU6 | `harmonic` is not in the refused tables | R3 |
| MU7 | the sets of the sections are not taken as named in `validate_case` | V1 |

### The registered run

`CARGO_TARGET_DIR` under the scratch folder, `CARGO_BUILD_JOBS=2`, release. Clippy on the new tests first. Built with `--no-run`
(`rcfd-cli`, `rcfd-runner` and `rcfd-mcp` first), then each test once: the two new files, D1 to D4; H1 and the mutations;
`rustfmt --check` on the tracked `.rs` files of `rcfd-api` and `rcfd-mcp`; clippy of both with `--all-targets -- -D warnings`;
`git apply --check` on every tracked `*.mutation.patch`; `scripts/roadmap_proposals.py check`; `scripts/process_report.py --check`.
Then one hosted gate, whose result the lead reads.

## Decision rule

**Done** if every row with a limit holds in the one run with no amendment and each mutation is caught by what it names. An
amendment that only corrects a defective set-up is reported beside the result and leaves the decision to the lead.
**Partial** if a row is missed or a mutation survives; a miss is kept as an ignored `*_known_miss` test. **Todo** if the run
cannot be made. The held rows of D9 are no miss: the acceptance allows an added schema entry and does not ask for one.

## What is not covered

Ply stresses and failure indices (F-1041). A pressure on shells, moments as loads, a shell temperature. A joint of shells to
solids at shared nodes. A layup on Shell3. The other membranes of Shell3 and Shell4. Stresses of solid elements beside shells in
the static output. Warped facets. The tables D6 refuses. The table in the schema listing, the Studio inventory and the registry
(D9).

## Amendment 1 (2026-12-22, before any run)

Written after the code and the tests compile, before the first run. No limit of a quantity changes.

- **A count.** Row R1 says "11 of 11", but the cases it lists are 12 (two each of the native file without a section, the solid
  set, the unknown set, the thickness and the shared nodes; the ply thickness; the ply material). The test asks 12 of 12.
- **One more file.** `crates/rcfd-workspace/src/solid_run.rs` (a project run from the Studio) wrote the static `.vtu` by the library
  call itself and stores cell fields of volume elements, so a static case with shell sections would fail there after its solve.
  It now writes the `.vtu` of D7 and stores no cell fields for such a case. Its test `solid_run_f990` (`rcfd-workspace`,
  unedited) joins D4, and the crate joins the format and clippy checks.
- **Separate targets.** The mutated copies and the copy of H1 are built in target folders of their own (the finding of ADR 1285,
  addendum 1).

## Amendment 2 (2026-12-22, after run 1 of the new tests, before the corrected run)

In run 1 L2 stopped at its modal analysis, after its static part was met with 0 difference: "subspace iteration did not
converge in 200 iterations (tolerance 1e-10); residuals of the wanted pairs: 1.31e-9 ...". No row was compared there, so L2 is
**not met in run 1**. The cause is the set-up of the test: it asks the *relative* residual of 1e-10, which this ADR did not
state, and the first mode of the thin layup panel stalls at 1.3e-9. The strip of F-591 uses the *backward* residual (ADR 0354)
for the same reason.

Correction: L2 asks `residual_test = "backward"` in the modal, pre-stressed and rotating analyses, in the case and in the
library, with the same tolerance. L1 is unchanged. No limit changes and no solver or case code changes. The first form is kept
as the ignored test `l2_run_1_with_the_relative_residual`, which also runs the modal analysis by the library alone, to show
whether the library stops there too.

## Amendment 3 (2026-12-22, after the lints and the mutations of the first head, before the second run of every row)

- **A patch of another item.** `git apply --check` failed for `solid_case_prisms_f1160.mutation.patch`: the hunk of D2 in
  `SolidCase::mesh` had changed the line the patch changes. The branch for the sections now stands before it, as an early
  return with the same calls. Because `solid_case.rs` changed, every row, the lints and the mutations are run once more on
  the new head; both runs are reported.
- **MU4 survived.** With the check of nodes shared with solids removed, R1 still passed. The build then reaches the library's own
  `check_shell_model`, which refuses the same model, and the case puts that refusal at the same key. MU4 stays recorded as
  survived. A mutation not registered above, **MU4b**, is added to show that R1 sees the refusal go: the case's check and its
  call of `check_shell_model` both removed.

## Addendum 1: results (2026-12-22)

Two runs: the first on 7ed3673dd (L2 on cbc98780b, amendment 2), the second of every row on b2f1651c8 (amendment 3). The values
below are those of the second; the rows both runs hold have the same values.

| # | Measured | Limit | Met |
|---|---|---|---|
| L1 | static, modal, buckling, pre-stressed, rotating, rotating with Coriolis: 0 difference, no value with other bits | 1e-12 | yes |
| L2 | the same, 0 difference; in the first run the modal analysis of the test did not converge | 1e-12 | yes, in the corrected run |
| L3 | `.vtu` 28878 and 21792 bytes, equal; 19 numbers of each report, 0 difference | equal; 1e-12 | yes |
| F1 | 9.175e-4 at `omega_0/2`, 3.560e-3 at `omega_0` | 2e-2 | yes |
| F2 | 0 difference; 3 of 3 | 1e-12; 3 of 3 | yes |
| R1 | 12 of 12 (amendment 1) | every case | yes |
| R2 | 20 of 20 | 20 of 20 | yes |
| R3 | 13 of 13 | 13 of 13 | yes |
| X1 | 0 difference at 15 nodes | 1e-8 | yes |
| X2 | 0 and 0; refused without `reference` | 1e-12; refused | yes |
| W1 | 6 of 6 for each panel; no key without the table | 6 of 6; 0 | yes |
| V1 | 4 of 4 | 4 of 4 | yes |
| V2 | 16 elements, `deformable`; no element set without the table | 2 of 2 | yes |
| D1, D2, D3 | all pass, unedited | pass | yes |
| D4 | all pass, unedited, with `solid_run_f990`; `rcfd-api --lib` 167 (5 ignored) | pass | yes |
| N1 | 0.3051 | >= 1e-6 | yes |
| N2 | 0.3252 | > 0.2 | yes |
| H1 | 6 tests in 5 files fail with the schema row; 11 tests in 7 files with the registry entry too | at least one | yes |

Zero difference is what the design expects: the case makes the same library calls. F1 is the row that compares with something
else than the library itself; its values are those ADR 0502 measured.

**H1, the held part** (D9). With a row in `intermediate_schema()`: `feature_registry_f1108.rs`
`a2_every_table_is_a_feature_or_not_a_feature` and `n1_each_wrong_registry_is_refused_naming_its_cause`;
`solid_case_nl_transient_f1142.rs` `s1_schemas_gain_only_the_new_keys`; `solid_case_nonlinear_default_bits_f973.rs`
`s0_schemas_unchanged` (line 166); `solid_node_set_selectors_f1028.rs` `a1_schema_gains_only_the_new_keys`;
`solid_rigid_modes_f1080.rs` `g1_schema_gains_only_the_key` (line 291). With a registry entry as well, `a2` passes and these are
added: `feature_registry_f1112.rs` `n1_wrong_inputs_are_refused`; `feature_registry_f1113.rs` `n1_wrong_inputs_are_refused`,
`z1_group_entries_and_conditions` (it refuses the word "shell"), `z3_features_at_their_default_in_the_solid_files`,
`z4_on_and_off_restores_the_case_text`, `z5_attachments_take_the_set_kind_the_code_looks_up`. Only those files and
`solid_case_load_only_f1122` were run on the copy. So no golden and no inventory row changes.

**Mutations** (scratch copy with a target folder of its own, on b2f1651c8):

| Id | Caught by | As registered |
|---|---|---|
| MU1 | L2 | yes |
| MU2 | L2 | yes |
| MU3 | L2 (static displacement 0.305) | yes |
| MU4 | nothing: **survived** | **no** |
| MU5 | L1 (it stops at a run that fails) | yes |
| MU6 | R3 (12 of 13) | yes |
| MU7 | V1 | yes |
| MU4b (added in amendment 3) | R1 (10 of 12) | not registered |

With MU4 the message is the library's ("node 8 of the shell element 4 is also a node of the solid element 1 ..."), at the same key
and line. The case's own check only adds the count of the nodes and the missing joint to the message.

**Rule 7.** `rustfmt --check` on the tracked `.rs` files of `rcfd-api`, `rcfd-mcp` and `rcfd-workspace`: exit 0. Clippy of the three
with `--all-targets -- -D warnings`: exit 0. `git apply --check`: 383 of 383 patches (382 on the first head, amendment 3).
`process_report.py --check` reports only that `docs/adr/index.md` is not current, which is a file of the lead.

**Not run**: the ignored records of the existing files; the tests of `rcfd-mcp` and `rcfd-cli` with the schema row or the registry
entry; a project run of a shell case through `rcfd-solid-run` (its existing test passes, its two changed lines have no test
of their own). The hosted gate is started after this addendum; its result is the lead's to read.

**Decision by the registered rule: partial**, because MU4 survived. Every row is met, L2 after a corrected set-up, and no clause
of the acceptance is missing.

Size (actual): partial; 0; 0; 2; about 600000 (an estimate, not counted)

## Open questions for the maintainer

1. **The status.** (a) Done: MU4 removes a check that the library repeats, so its survival shows no gap, and MU4b shows that R1
   sees the refusal go; (b) partial, as the rule reads. **Recommendation: (a)**, for the lead or the maintainer to set.
2. **The schema row and the registry entry of `shell_sections`.** They need edits of the 11 tests of H1. (a) Allow them in one step
   with the other tables read beside the schema (question 1 of ADR 1282); (b) for this table alone; (c) leave them out.
   **Recommendation: (a)**, since the same digests change once.

## For the lead: roadmap entries

> Status: partial.

> Gap: No clause of the acceptance is missing. The registered rule gives partial because mutation MU4 (the case's own check of nodes shared with solids removed) survived: the library refuses the same case at the same key and line. The lead can set done. Held: the schema row and the registry entry of shell_sections, which fail existing tests (ADR 1288 H1).

> ADR 1288, 2026-12-22, partial: [shell_sections.<name>] of a solid case gives an element set of shells a thickness and material or a layup with an optional orientation, and constraints.<name>.rotations holds shell rotations; static, modal, buckling, pre-stressed modal and rotating runs (also with coriolis) from a file have the bits of the library set-up for a thickness and a layup panel (limit 1e-12), F-591's rotating strip as a case file gives its flap frequency within 9.2e-4 and 3.6e-3 of the Southwell form (limit 2e-2), and the listed refusals come with key and line (12 of 12, 20 of 20, 13 of 13); a case without the tables keeps its bytes; partial by the registered rule alone, since mutation MU4 survived (6 of 7 caught): the library refuses shared nodes at the same key; the residual measure of one test was corrected by an amendment; the table is read beside the schema, and its schema row and registry entry are held.

## Addendum 2: requests that a shell case drops (registered 2026-12-22, before any run of its checks)

The lead accepted F-1040 as done and asked for this step: a request that a case with shell sections cannot meet must be named,
not dropped. The branch now holds `lead-batch5-1222`.

**What was found by reading, and what is done.** The code around it knows two forms: a key that does not apply is refused at
the key, and a run that says something about its result does so in the report's `warnings` and on the error stream (ADR 1270 D3,
ADR 0873). A key of the file that nothing can use is refused, unless the acceptance allows it; the rest is a warning.

| Request | Before | Now |
|---|---|---|
| `--store-dir` of `rcfd-solid-run`, static case | left out silently | warning. The runner gives the option to every run, so a refusal would stop every shell case of a project |
| the monitors `von_mises_max`, `element_von_mises_max` of `rcfd-solid-run` | not sent, silently | warning |
| the stress of solid elements beside shells, static report and `.vtu` | missing silently (only this ADR said so) | warning |
| `orientation` of a homogeneous section | set, without effect | warning; no refusal, since the acceptance allows the key with either form |
| `axes` of an orthotropic material that only plies name | ignored | refused at the key |
| `mesh.quadratic` with shells | refused at the key by the library | unchanged, now checked |
| F-565 (`random_vibration`, its tables, `patterns`), F-842 (`nonlinear.indefinite_retry`), `fatigue.fields` | refused with their tables (R3) | unchanged |
| `output.vtu` with `[rotating]` | refused, as without shells | unchanged |
| the field store of a modal run | not written, with or without shells (ADR 0840) | unchanged: no matter of shells |
| a section whose set `mesh.excluded_sets` takes out | left out, as the materials are (D6) | unchanged: the exclusion asks for it |

A warning goes into `warnings` of the report. `rcfd solid` also prints it on the error stream and gives it in `--json`;
`rcfd-solid-run` prints its own two and adds them to the reason of its `finish` event. A case without the table has none.

**Checks.** `crates/rcfd-workspace/tests/solid_run_shells_f1040.rs` (S1, S2) and `crates/rcfd-cli/tests/solid_shell_warnings_f1040.rs`
(S3 to S6). Every limit is a count of the design above; kind: code verification; estimates: all met.

| # | Check | Limit |
|---|---|---|
| S1 | the driver on a static shell plate with `--store-dir`: exit 0; the `.vtu` written; no store; `--store-dir` named in the report's `warnings`, on the error stream and in the `finish` reason; the monitors named in all three | 6 of 6 |
| S2 | the same without the option: the monitors named, `--store-dir` not; the solid cantilever of F-990 with the option: a store, no `warnings` and no warning | 2 of 2 |
| S3 | `rcfd solid`: `orientation` on a homogeneous section: one warning naming the key, in the report, in `--json` and on the error stream; without it none | 4 of 4 |
| S4 | `rcfd solid`: the plate with a separate box of 4 Hex8: one warning with "4 elements"; the plate alone none | 2 of 2 |
| S5 | `axes = "global"` of a material of plies alone: refused at the key and its line; with an `element_set` of its own on the box: taken | 2 of 2 |
| S6 | `mesh.quadratic = true` with sections: refused at `mesh.quadratic` and its line | 1 of 1 |
| S7 | unedited: `solid_case_shell_sections_f1040`, `solid_run_f990`, `solid_cli_f405`, `solid_tools_f405`, `shell_sections_roles_f1040`, `solid_case_nl_transient_f1142`, `si_solid_case_default_bits`, `solid_case_part2_default_bits_f435`, `solid_case_advanced_default_bits_f435`, `solid_case_nonlinear_default_bits_f973`, `solid_case_load_only_f1122`, `solid_case_excluded_sets_f1120`, `baseline_hashes`, `docs_site`, `rcfd-api --lib` | pass |

**Mutations**, each in a copy with a target folder of its own: MU8 the store warning is not made (S1; committed as
`solid_run_shells_f1040.mutation.patch`); MU9 no orientation warning (S3); MU10 no warning of the solids (S4); MU11 no refusal
of `axes` (S5); MU12 `rcfd solid` does not pass the warnings on (S3).

**Rule.** The step is done if S1 to S7 hold and MU8 to MU12 are caught. The status of F-1040 is the lead's and does not change.

### Results of addendum 2 (2026-12-22, one run on 9695d6702)

| # | Measured | Met |
|---|---|---|
| S1 | 6 of 6 | yes |
| S2 | 2 of 2 | yes |
| S3 | 4 of 4 | yes |
| S4 | "the stress of the 4 elements that are no shells ..."; the plate alone none | yes |
| S5 | 2 of 2 | yes |
| S6 | 1 of 1 | yes |
| S7 | all pass, unedited; `rcfd-api --lib` 167 (5 ignored) | yes |

Mutations: MU8 caught by S1, MU9 and MU12 by S3, MU10 by S4, MU11 by S5: 5 of 5. `rustfmt --check` and clippy (`--all-targets -- -D
warnings`) of `rcfd-api`, `rcfd-cli` and `rcfd-workspace`: exit 0. `git apply --check`: 389 of 389 patches. By the rule of this
addendum the step is done. No existing test, golden or hash was edited. The addendum closes the gap that addendum 1 named for the
changed lines of `solid_run.rs`. The hosted gate is that of the lead's batch.

Not covered: a way to store the fields of a shell case for a project run (it has the `.vtu` only); the Studio does not show the
warnings of a report in a place of their own as far as this step looked: they stand in the reason of the run's `finish` event.

## Note of the lead (2026-12-22): F-1040 done

The proposal says partial by this registration's rule, because MU4 survived. F-1040 is **done** by
`docs/process/lead-process.md`, "Status by the registered rule": MU4 removes a check that the library repeats at the same key and
line, and MU4b, both checks removed, is caught by R1; amendments 1 and 2 corrected set-ups and no limit; after amendment 3, the
last change of the library, every row was run again; every clause of the acceptance is met. Held for the maintainer: the schema
row and the registry entry of `shell_sections`, with those of the other tables read beside the schema.
