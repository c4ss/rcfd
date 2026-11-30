# ADR 0932: scoping proposal: named mesh regions, not generator names, as the contract between an imported mesh, the features and the MCP server

Status: **proposed 2026-11-30** (scoping only; no code, no test and no check is registered here). Read at main d4770c33 on
branch `scope-0932-region-setup-mcp`. The items are proposed in
[docs/roadmap/scope/0932.json](../roadmap/scope/0932.json); the lead gives them F ids and enters them. Each item's
registration fixes its limits and checks before its code (rules 1, 14 and 15 of
[agent-rules.md](../process/agent-rules.md), version 6).

Sources: the research report `E:/projects/cfd/reports/Flexible mesh import for MCP.md` (outside the repository) and its notes
`research_notes/Flexible mesh import for MCP/`, read in full; the code and documents cited below, read at d4770c33. The report's
sources are open-source project documentation, open format descriptions and papers; no commercial vendor documentation is a
source of this ADR or of any item it proposes (rule 4). Where the report marks a statement as its own inference, this ADR says
so or checks it against the code.

Parents: [ADR 0173](0173-workspace-layer-between-the-project-folder-the-mcp-server-and-the-studio.md) (the workspace layer;
its D8 (b), the mesh recipe format, deferred), [ADR 0187](0187-adr-0173-amendment-3-f272-registration-mesh-set-up-from-the-mcp-server.md)
(F-272, mesh set-up from the MCP server), ADR 0036 (F-216, per-region model sets), ADR 0031 D6 (F-240, the setup rule engine),
ADR 0637 and ADR 0646 (F-303 and F-711, sliding in the case tree), ADR 0048 D7 (no HDF5). Sibling scoping:
ADR 0931 (solver gaps: shells in the solid case, rotation with a deforming mesh, turbulence on sliding meshes), whose items this
ADR depends on and does not repeat.

## Problem

The maintainer tried to set up a rotating wind turbine, CFD and FEA, from an imported mesh, and the set-up did not fit. No
transcript exists; the following is read from the code, not a reproduced error. The case tree is mostly keyed by name already
(`boundaries.<patch>`, `sources.<name>` with `zone = "cell_zone"`); what locks an imported rotor out is that features are
switched on by the name of the generator that built the mesh, and that the region names an imported mesh carries cannot be
inspected, created or paired.

1. **The generator list is closed.** `mesh.source` is `generator` or `file`, and `mesh.generator` is an enumeration of 16
   names (`crates/rcfd-api/src/schema.rs:72-80`). `build_mesh` dispatches on them (`crates/rcfd-api/src/sim.rs:688-691`,
   `sim.rs:919` for `axial_fan_sector`).
2. **Features check the generator name.** `[mesh.sliding]` holds `const GENERATOR = "annulus_3d_cylindrical_interface"` and
   `const SECTOR_GENERATOR` (`crates/rcfd-api/src/sim/sliding.rs:31` and `:34`) and refuses a mesh file and every other
   generator (`sliding.rs:103-109`). The rotor and stator are built as two generator blocks (`sim.rs:670-674`,
   `sliding_blocks`) and joined by `SlidingInterface::cylindrical(a, "outer", b, "inner", [0; 3], +z, ...)`
   (`sliding.rs:196-207`): nothing can hand an imported mesh's two blocks to that join. `periodic_x/y/z` are generator options
   (`schema.rs:178-189`), `refine_case_mesh` counts generator cells only (`crates/rcfd-api/src/refine.rs:1-16`), the Studio's
   flow category recognises turbomachinery by `mesh.generator = axial_fan_sector`
   (`crates/rcfd-workspace/src/view.rs:1085-1086`), and the one case template is `lid_driven_cavity`
   (`crates/rcfd-workspace/src/templates.rs:5`).
3. **Periodicity does not survive a Gmsh import.** The mesh has `set_periodic` and `set_periodic_rotation`
   (`crates/rcfd-mesh/src/mesh.rs:688` and `:706`), but no case key calls them on a mesh file, and the Gmsh reader has no
   `$Periodic` handling (a grep of `crates/rcfd-io/src/gmsh.rs` for "periodic" finds nothing). The Fluent reader refuses
   periodic zones (`docs/mesh-import.md:52-54`).
4. **Region kinds are guessed silently.** A patch's kind comes from its name (`guess_kind`,
   `crates/rcfd-io/src/common.rs:131-146`: "wall", "inlet", ...); unnamed Gmsh entities become `entity_<dim>_<tag>`
   (`gmsh.rs:437`). Neither is reported to the client as a guess.
5. **Regions cannot be made after import.** The solid case selects node sets by a box only (`node_sets`,
   `crates/rcfd-api/src/solid_case.rs:473`); the flow case's `regions` and sources select cells by box, cell zone or register;
   no selector by cylinder or radius band exists and no patch can be split.
6. **The client is not told which names are valid or what was defaulted.** `Diagnostic` is `{path, line, message}`
   (`crates/rcfd-api/src/case.rs:18-25`), without a code or a list of valid names. The F-240 engine
   (`crates/rcfd-api/src/rules.rs`, 21 rules in `rules/setup_rules.json`) evaluates over the resolved settings, so defaults are
   visible, but not marked as defaults, and its mesh context is the quality report alone (`rules.rs:1-16`, `:798-800`).
7. **The solid side reads one format.** The solid case reads a Gmsh `.msh` through the flow mesh and
   `rcfd_fem::convert::from_mesh` (`solid_case.rs:1200-1202`); `rcfd_mesh::Mesh` carries patches, cell zones and face zones
   (`mesh.rs:676-757`) and no node sets.

What works and is reused: three readers (Gmsh, OpenFOAM, Fluent) give one `Mesh` with named patches and zones;
`sources.*.zone = "cell_zone"` already attaches `rotating_frame`, `mrf` and `actuator_disk` to an imported zone; `import_mesh`,
`check_case_mesh` and `preview_mesh` exist in project mode (F-272); `tools/list` already carries `readOnlyHint`,
`destructiveHint` and the access class of every tool (`docs/mcp-tools.md:15-17`; the golden's annotations), so the report's
"tool annotations" step reduces to giving each new tool its class.

### The existing top-level `regions` section

The report could not say what it holds. It is F-216's per-region model assignment (`crates/rcfd-api/src/regions.rs:1-5`,
schema at `regions.rs:24-47`, registered at `schema.rs:1988`): `regions.<name>` with `zone = all | box | cell_zone |
register`, the selection's parameters, and `turbulence = model | laminar`. It is a physics assignment over a cell selection,
used by F-216 (partial). It is not an inventory of the mesh and has no face or node regions. **Decision R0 (taken here, on the
maintainer's standing instruction of 2026-11-11 to take the recommendation): the role layer does not extend `regions` and takes
no name under it.** Region creation lives in mesh recipes (below), pairs in `mesh.periodic_pairs` and `mesh.interfaces`, and
physics stays where it is (`boundaries`, `sources`, `regions` of F-216). Options considered: (a) extend `regions` with face and
node kinds, which mixes a physics table with mesh topology and changes the meaning of F-216's key; (b) a distinct name
(recommended); (c) rename `regions`, which changes the schema golden and every case using it.

### The two documentation mismatches

- `docs/mcp-tools.md:204-205` says `--project` adds 38 tools and lists 59. The project golden
  (`crates/rcfd-mcp/tests/golden/tools_list_project_f270.json`) holds 76 descriptors: the 37 of the default list and 39
  project tools; `SESSION_ONLY` hides 16 (`crates/rcfd-mcp/src/lib.rs:41`), so project mode lists 60 by this count.
- F-118's title says "HDF5 .cas.h5 mesh only", while the reader refuses HDF5 (`crates/rcfd-io/src/fluent.rs:651`) and
  `docs/mesh-import.md:54` and `:58` say so.

## Data model

Three layers, of which only the third is in case files.

1. **Region inventory (derived, never stored in a case).** Computed from a built mesh: every cell zone, patch, face zone and
   (new) node set, each with kind, name, the integer tag where the format has one (the tag is the key and the name the label;
   a name used in two dimensions is reported), dimension, counts, area or volume, centroid, bounding box, the normal of a
   planar patch, radial extent and the surface-of-revolution measure about a given axis (the MRF check's measure,
   `crates/rcfd-api/src/sources.rs:479-490`, exposed as a query), and adjacency (zones a patch bounds, zone-to-zone
   interfaces). `import_mesh` keeps a copy in a sidecar `meshes/<name>.import.json` with the length unit and the import
   warnings.
2. **Intrinsic kind and suggestions.** The inventory reports `guess_kind`'s result as a suggestion with its evidence (the
   name matched, the planar normal, the surface-of-revolution measure, the radial extent), never as a fact, and never applies
   it (open decision 4).
3. **Roles are references by name.** A region's role is the set of features that name it: `boundaries.<patch>`,
   `sources.<n>.cell_zone`, `regions.<n>.cell_zone` (F-216), the new `mesh.periodic_pairs.<name>` {a, b, type, origin, axis,
   angle or offset, tolerance} and `mesh.interfaces.<name>` {rotor_zone, rotor_patch, stator_patch, origin, axis}, and
   `[mesh.sliding] interface = <name>`; on the solid side, the solid case's sets. A generator is one producer of named regions:
   the two annulus generators provide their rotor zone and interface pair under fixed names, so a feature checks "the mesh
   provides an interface pair", not "the generator is X".

**Selectors and recipes (ADR 0173 D8 (b), the format half).** A recipe `meshes/<name>.recipe.json` names a source mesh of
`meshes/` (path and hash) and an ordered list of steps; the first step kinds are region definitions: a cell zone by cylinder,
radius band, box or union of zones, and a patch split by radius band, plane side or adjacency to a cell zone. `mesh.file` may
name a recipe (the folder contract already says `meshes/` holds "mesh files or recipes referenced by cases",
`docs/ui-restart-plan.md:101`), so no case key is added for it, and the run record's `mesh_hash` covers recipe and source. The
surface-to-volume steps of D8 (b) stay open; they are later step kinds of the same format. On the solid side, node sets gain the
same selectors in the solid case itself (`node_sets.<n>.by`), since the solid case already owns its node sets.

## Tool surface (project mode)

| Tool | Status | Item |
|---|---|---|
| `inspect_mesh` | new, read | the inventory, paged under the 36 000-byte budget, with suggested roles and their evidence |
| `import_mesh` | extended | optional `length_unit` (default `unknown`), sidecar, warnings; existing fields unchanged |
| `list_features` | new, read | the features that attach to regions, the region kinds and mesh properties each needs, valid variants, validation status |
| `define_region` | new, write_files | appends one recipe step through the workspace write rule, with a journal line |
| `read_project_file` / `edit_case` | reused | the whole-document read and patch the report calls `get_case_spec` / `edit_case` |
| `validate_case` | new, read | resolved spec with each value tagged `file`, `default` or `derived`; coded, located diagnostics with valid names and the nearest matches |
| `start_run` | extended | validates the revision it starts; refuses on an error-level diagnostic |

Every change to the tool list changes the goldens `tools_list_project_f270.json` (and, for `start_run`'s reply,
`start_run_project_f1002.json`). Each such edit only adds entries or fields; each item says so, and each needs the
maintainer's approval through the class of additive golden edits (rule 3) as the lead re-records it. No item touches
`baseline_hashes.rs`.

## Items

Seventeen items, each meant as one registration. Keys are proposals; the lead gives the F ids. Common to every item: every new
key is optional, a case or call without it takes exactly today's code path and keeps its bits and its case hash, and a
generator mesh gives identical results. Limits not stated are registered before the run.

| Phase | Key | Line | Depends on |
|---|---|---|---|
| 0 | `doc-counts-and-hdf5-claim` | 2 | F-275, F-118 |
| 0 | `region-role-eval-set` | 2 | F-272 |
| 1 | `inspect-mesh-tool` | 2 | F-272, F-275, new:region-role-eval-set |
| 1 | `import-mesh-length-unit-and-warnings` | 2 | F-272, new:inspect-mesh-tool |
| 1 | `gmsh-periodic-import` | 2 | F-013, F-107 |
| 1 | `list-features-tool` | 2 | F-275, F-240 |
| 2 | `mesh-recipe-region-selectors` | 2 | F-272, F-273, new:inspect-mesh-tool |
| 2 | `solid-node-set-selectors` | 1 | F-386, F-435 |
| 2 | `periodic-pair-case-key` | 2 | F-107, new:gmsh-periodic-import |
| 2 | `interface-pair-case-key` | 4 | F-114, F-126, new:mesh-recipe-region-selectors |
| 2 | `sliding-on-named-interface` | 4 | F-303, new:interface-pair-case-key |
| 3 | `validate-case-tool` | 2 | F-240, F-275, new:inspect-mesh-tool, new:list-features-tool |
| 3 | `turbine-plausibility-rules` | 2 | new:validate-case-tool, new:import-mesh-length-unit-and-warnings |
| 3 | `case-revisions-and-run-gate` | 2 | F-271, F-273, new:validate-case-tool |
| 3 | `mcp-tasks-optional` | 2 | F-271, new:case-revisions-and-run-gate |
| 4 | `exodus-classic-reader` | 2 | F-013, F-386, new:inspect-mesh-tool |
| 4 | `calculix-inp-reader` | 2 | F-386, new:exodus-classic-reader |

The acceptance texts are in the JSON file; their substance:

- **doc-counts-and-hdf5-claim.** `docs/mcp-tools.md` states the counts the golden and `SESSION_ONLY` give (39 added, 60
  listed at d4770c33 by this ADR's count; the registration recounts), a test fails when they drift, and the proposal file asks
  the lead to retitle F-118 so that it no longer claims `.cas.h5`. No golden, schema or solver output changes.
- **region-role-eval-set.** At least four meshes with ground-truth role files: a rotor sector with a rotational periodic pair
  and a blade wall; a 360-degree rotor-stator pair; a solid blade with root and wetted node sets; a CAD-style export with
  `entity_<dim>_<tag>` names. Made from rcfd's generators, its OpenFOAM writer or hand-written files (no third-party geometry
  without a named licence). A scorer prints per-region correct, wrong and missing counts. Baselines (the name guess now,
  `inspect_mesh`'s suggestions when delivered) are recorded with no pass limit, since no published figure exists for this
  task; the report found benchmarks in the field disagree (88.2 percent against 42.3 percent for one system on two sets).
- **inspect-mesh-tool.** The inventory above; counts, areas and volumes equal the mesh's own sums to 1e-12 relative on the
  eval set; suggestions scored; nothing written; one tool added.
- **import-mesh-length-unit-and-warnings.** `length_unit` (m, cm, mm, in, unknown; default unknown), the sidecar, warnings for
  a Gmsh file without physical groups, untagged MSH2 elements, dropped elements, a name in two dimensions and fallback
  names. `mesh.scale` keeps its meaning and nothing writes it from the unit (open decision 3).
- **gmsh-periodic-import.** `$Periodic` of MSH 2.2 and 4.1, ASCII and binary, into `set_periodic` or `set_periodic_rotation`
  with axis, origin and angle recovered from the affine matrix; an unmappable pair is noted, never dropped silently; files
  without the section keep their `content_hash`. Source: the Gmsh reference manual's file-format chapter, read and located.
- **list-features-tool.** A catalogue built from `case_schema()`, the solid schema and one table; a test fails when a path
  or an enumeration differs from the schema.
- **mesh-recipe-region-selectors.** The recipe format, its build and the `define_region` tool; on the eval set's unnamed
  export, selectors recreate the named mesh's rotor zone and interface patches cell for cell and face for face.
- **solid-node-set-selectors.** `node_sets.<n>.by = box | cylinder | radius_band | surface`, default `box`.
- **periodic-pair-case-key.** `mesh.periodic_pairs.<name>` on a mesh file or recipe; a pair that does not match is refused
  before the run with the worst mismatch and its place; the `annulus_3d_sector` mesh written without its pair and paired by the
  key reproduces the generator's geometry to 1e-12 and its run within a registered limit. F-746's implicit mode applies to
  these pairs unchanged.
- **interface-pair-case-key.** Splits a mesh with two disconnected blocks by `rotor_zone` and joins the two patches with the
  frozen join the generator uses, including ADR 0112's 70-degree refusal; the generator's blocks written to one file and joined
  by the key reproduce the generator's mesh and frozen run.
- **sliding-on-named-interface.** `[mesh.sliding] interface = <name>`; the `GENERATOR` checks become "the mesh provides an
  interface pair"; a generator case keeps its results and its refusal messages byte for byte; the file form reproduces the
  generator's sliding run over at least one full cell pitch within a registered limit. Laminar, as F-303; turbulence on
  sliding meshes is ADR 0931's.
- **validate-case-tool.** Resolved spec with source tags; every existing diagnostic (Case checks, F-240 rules, the mesh
  build, `solid_check`) coded and located; missing-region references with the valid names and the nearest three by edit
  distance; unassigned regions; dimension mismatches; pairs that do not overlap. Built on F-240: the mesh context gains the
  region names additively and no existing rule's result changes. At least 10 seeded broken cases.
- **turbine-plausibility-rules.** In the F-240 format: unknown or implausible length unit (error only for a mesh with a
  sidecar and a case without an explicit `mesh.scale`), rotation axis and sign not set explicitly, rpm read as rad/s, a sector
  with gravity or inflow off its axis, degrees per step over a limit from a source the registration reads (the report cites
  arXiv 2305.03840 for 5 degrees). No turbine-specific key.
- **case-revisions-and-run-gate.** Each accepted write keeps the case bytes as an immutable revision named by the hash the
  journal records; validation binds to the revision; `start_run` refuses a revision with an error-level diagnostic; a case
  that starts today with none starts with the same bytes, the reply gaining one field. (`edit_case` already refuses an invalid
  edit, `crates/rcfd-workspace/src/write.rs:147-163`, so "a failed patch never overwrites the last valid one" holds today.)
- **mcp-tasks-optional.** The MCP tasks utility as an option for `start_run` and waits; without it, today's results byte for
  byte (open decision 6).
- **exodus-classic-reader.** netCDF classic and 64-bit-offset Exodus II: element blocks, side sets and node sets, linear tets
  and hexes; netCDF-4 (HDF5) refused naming ADR 0048 D7; node sets carried by `Mesh` (empty by default and outside
  `content_hash` when empty) and passed to `rcfd_fem`; a cantilever sample reproduces the Gmsh result to 1e-12. Sources: the
  netCDF classic format specification and the SEACAS Exodus II description.
- **calculix-inp-reader.** `*NODE`, `*ELEMENT` (C3D4, C3D8), `*NSET`, `*ELSET` with `GENERATE`, `*SURFACE`; other keywords
  listed as not read. Source: the CalculiX ccx user manual (open-source project documentation); no commercial solver manual.

CGNS stays blocked on ADR 0048 D7 (F-014 and F-103 keep their gaps). Not scoped here, because ADR 0931 or existing items own
them: shells, laminates and layups in the solid case, prism handling and Gmsh mid-edge nodes in `from_mesh` (ADR 0931 or a
later scope), rotation with a deforming mesh and turbulence on sliding meshes (ADR 0931), and coupling (F-404, F-444, F-434).
Also left out: generator options such as `wall_layers` on imported meshes (open decision 7), the Studio's flow category by
region, case templates beyond the cavity, MRF on a bladed zone (a limit of the absolute-formulation MRF, solver work), and
overset (F-312, F-313).

## Phases

- **Phase 0**: the eval set and the documentation fixes. The decision part of Stage 0 is this ADR.
- **Phase 1**: read-only inventory, `length_unit`, Gmsh periodic pairs, the feature catalogue. No solver change.
- **Phase 2**: features check what the mesh provides; recipes and selectors; pair keys; sliding on a named interface.
- **Phase 3**: `validate_case`, plausibility rules, revisions and the run gate, optional tasks.
- **Phase 4**: the Exodus II and CalculiX readers.
- After these (not scoped here): ADR 0931's shells and sliding turbulence, then F-404, F-444 and F-434 for coupling. The
  turbine's tiers of the report map as: T0 needs nothing here beyond phase 1; T1 needs phases 1 to 3 and F-404; T2 also
  needs the sliding items and ADR 0931; T3 needs overset and two-way coupling.

## Priority line

Line 2 (Claude and the MCP server) for every item but three. `solid-node-set-selectors` is a key of the solid case file and
sits on line 1 (structural solver), with F-386, F-403 and F-435. `interface-pair-case-key` and `sliding-on-named-interface`
change the dispatch of rotor-stator meshes and sit on line 4 (moving meshes, rotors and coupling), with F-126, F-303 and
F-711. The readers would fall under "Meshing and mesh formats" in `scripts/roadmap_progress.py`, a category the priority
statement does not name and so has no budget; they are put on line 2 because they serve the import workflow of the MCP
server (open question 9).

## Risks

- **Bit-identity.** The sliding and periodic items touch the dispatch of generator paths. Each generator must emit the same
  mesh and take the same branch: `baseline_hashes`, the case hash tables and the existing sliding tests run unchanged, and the
  refusal messages of generator cases keep their bytes.
- **Two blocks from one file.** The sliding join works on two separate block meshes; an imported rotor-stator mesh is one
  file. Splitting by cell zone is new library work in `interface-pair-case-key`; a mesh whose two blocks share nodes on the
  interface (conformal) is a different case and is refused, not joined.
- **Validation is missing.** No turbine or pump benchmark has been run with rotating sources; a run that works is not
  evidence of correctness. `list_features` reports validation status for this reason.
- **Suggestions can be confidently wrong.** They stay suggestions with evidence; the eval set measures them.
- **MCP tasks are experimental** and client support varies; `start_run` and `wait_run` remain the path every client has.
- **Golden churn.** Six items change the tools-list golden; each adds only. If the maintainer treats an added property of an
  existing tool's input schema (`import_mesh`, `start_run`) as more than additive, those two items wait for that answer.
- **Units.** A wrong unit gives a mesh a thousand times too large without an error today; the plausibility rule only fires for
  meshes imported with the new sidecar, so older projects are not protected.

## Open questions for the maintainer

The report's seven decisions, each scoped here with its recommendation (taken on the maintainer's standing instruction of
2026-11-11, take the recommendation; none changes a default result, a golden beyond additive entries, or a hash table):

1. **Where the role layer lives.** (a) Extend the existing settings tree; (b) a new versioned case document. Recommended (a):
   the tree is already schema-validated, name-keyed and covered by hashes, and a second format doubles the validation
   surface.
2. **Flow and solid cases.** (a) One unified case; (b) linked files with a coupling section. Recommended (b): it is the F-404
   path and leaves both schemas untouched.
3. **`length_unit` on import.** (a) Required for new imports, reported `unknown` until set, existing cases keep `mesh.scale`
   semantics; (b) optional with no rule; (c) written into `mesh.scale` by the importer. Recommended (a).
4. **Suggested roles.** (a) Always confirmed by the user before use; (b) applied automatically. Recommended (a).
5. **Readers.** (a) Exodus II and `.inp` before CGNS and HDF5; (b) wait for HDF5. Recommended (a).
6. **MCP tasks.** (a) Optional now, with `start_run` kept as the fallback; (b) not yet. Recommended (a).
7. **Generator-only options on imported meshes** (`wall_layers`, `grading`, ...). (a) Defer until after T1; (b) now, as
   recipe steps. Recommended (a).

Questions raised by the code read:

8. **The name of the pair keys.** (a) `mesh.periodic_pairs` and `mesh.interfaces`, beside `[mesh.sliding]` (recommended:
   they are mesh topology and sit with it); (b) under the F-216 `regions` table (refused by R0 above); (c) recipe steps only.
9. **The readers' line.** (a) Line 2, as the MCP import workflow (recommended); (b) give "Meshing and mesh formats" a budget;
   (c) line 1, since they feed the solid case. This changes priority, so it is listed and not taken.
10. **A recipe as `mesh.file`.** (a) `mesh.file` may name a `.recipe.json`, no new key (recommended); (b) a new key
    `mesh.recipe`. (a) adds no schema key; (b) is more explicit to a reader of the case.
11. **Locked fields.** The report suggests that fields the user stated can be locked against repair loops. (a) Not now, the
    journal's who-and-why is enough to review (recommended); (b) a `locks` list per case revision.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): Q1 to Q7 at the recommended options as scoped (extend the settings tree; linked flow and solid files; length_unit reported unknown until set, mesh.scale unchanged; suggested roles always confirmed; Exodus and .inp before CGNS; MCP tasks optional with start_run as the fallback; generator-only options on imported meshes deferred until after T1); Q8 mesh.periodic_pairs and mesh.interfaces; Q9 the readers on line 2 (Claude and the MCP server) as recommended, which the maintainer may still move; Q10 a recipe as mesh.file; Q11 no locked fields now. The lead set the phases to the roadmap's phases (the ADR's stage numbers are stages, not phases). Every additive golden edit named in the items still needs the maintainer's word at its merge.

Items entered: doc-counts-and-hdf5-claim = F-1021, region-role-eval-set = F-1022, inspect-mesh-tool = F-1023, import-mesh-length-unit-and-warnings = F-1024, gmsh-periodic-import = F-1025, list-features-tool = F-1026, mesh-recipe-region-selectors = F-1027, solid-node-set-selectors = F-1028, periodic-pair-case-key = F-1029, interface-pair-case-key = F-1030, sliding-on-named-interface = F-1031, validate-case-tool = F-1032, turbine-plausibility-rules = F-1033, case-revisions-and-run-gate = F-1034, mcp-tasks-optional = F-1035, exodus-classic-reader = F-1036, calculix-inp-reader = F-1037.
