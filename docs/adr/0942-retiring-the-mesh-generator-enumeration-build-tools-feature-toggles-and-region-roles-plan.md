# ADR 0942: Retiring the mesh generator enumeration: mesh-build tools, cases on mesh files, a feature registry with toggles, region roles per physics and analysis selection (plan)

Status: **PROPOSED 2026-11-30 (scoping only).** No code, no test and no check is written or registered here. The items are
proposed in `docs/roadmap/scope/0942.json`; the lead gives them F ids and enters them. Each item's registration fixes its
limits and checks before its code (rules 1, 2, 14 and 15 of [agent-rules.md](../process/agent-rules.md), version 6). Read on
branch `scope-0942-retire-generator-enum` at main 37bf9f69, with the merges of F-1025 (ADR 0936) and F-1038 (ADR 0937) on
the lead's local main read for their status.

Parents and siblings: [ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md) (named
regions and region set-up from the MCP server, F-1021 to F-1037), which this plan extends and reconciles with by new items,
never by editing it; [ADR 0931](0931-three-solver-gaps-of-a-rotating-turbine-on-an-imported-mesh-scoping-record.md)
(F-1038 to F-1049) and [ADR 0933](0933-frequency-domain-flutter-milestone-plan.md) (F-1050 to F-1059), whose items it does
not repeat; ADR 0941 (solved region motion, connectors and set-up diagnostics, scoped beside this plan on branch
`scope-0941-solved-region-motion`), whose build-tool items depend on this plan's item `mesh-build-tools` by the key
`adr0942:mesh-build-tools`; [ADR 0173](0173-workspace-layer-between-the-project-folder-the-mcp-server-and-the-studio.md)
D8 (b), the mesh recipe format, which this plan's build recipes complete for generated meshes.

## The maintainer's instruction

Of 2026-11-30, in the maintainer's words: "Okay we need to move to completely kill the enum system and have an LLM setup that
requires specific meshes to be imported and built through LLM harnesses and enable features through toggling on/off and maybe
some features of the mesh can ghost through CFD or have infinite stress resistance if needed, or an analysis is purely CFD
instead FEA and vice versa. Each feature we have built should not be made redundant, but applied strategically."

Read as five requirements: (R1) no case names a generator: a case references meshes by file only, built or imported, with
named regions; (R2) every generator survives as a mesh-build recipe that the LLM harness calls through the MCP server; (R3)
every built feature is a named feature switched on or off per case and attached to regions; (R4) a region has a role per
physics: it may be absent from the flow ("ghost") or infinitely stiff in the structure ("infinite stress resistance");
(R5) one project with one set of meshes runs CFD only, FEA only or coupled by a toggle. "Not made redundant" is read as: no
generator, feature or check is deleted; each is reached through the new layer.

## Problem, with evidence

ADR 0932 found that "which generator built the mesh" leaked into feature checks, tool templates and the Studio's view logic,
and scoped imported meshes to reach the same features by named regions. It kept generators as producers of named regions
(its section "Data model", layer 3). The maintainer now asks for the enumeration to leave the case contract altogether. The
places that read it, at 37bf9f69:

1. **The case schema.** `mesh.source` is `generator | file` and `mesh.generator` an enumeration of 16 names
   (`crates/rcfd-api/src/schema.rs:66-80`), with the nested `mesh.fan` of the fan passage (`schema.rs:69`,
   `crates/rcfd-api/src/fan_case.rs:24`). Generator-only options sit beside them: `r_interface` and `sector_angle`
   (`schema.rs:121`, `:128`), `grading` and `periodic_x/y/z` (`schema.rs:172-189`), `wall_layers` and its layer keys
   (`schema.rs:224` on), `mesh.box_3d.section` (`schema.rs:288-299`).
2. **The dispatch.** `build_untransformed_mesh` reads a file or matches the generator name and falls through to "unknown
   generator" (`crates/rcfd-api/src/sim.rs:694-725`, `:919-939`); `check_mesh_options` refuses each generator-only option
   with any other generator (`sim.rs:425-489`).
3. **Features that test the name.** Sliding: `const GENERATOR` and `const SECTOR_GENERATOR`
   (`crates/rcfd-api/src/sim/sliding.rs:31`, `:34`), refusals at `sliding.rs:102-109`, `:130-142`, the sector branch at
   `:196`, and the two generator blocks of `sliding_blocks` (`sim.rs:670-674`). Adaptation: `const GENERATORS: [&str; 3] =
   ["cavity_2d", "box_2d", "box_3d"]` and the base lattice built from generator settings
   (`crates/rcfd-api/src/sim/adapt.rs:28`, `:116-123`, `:331` on). Layering: "layering needs mesh.generator = box_3d"
   (`crates/rcfd-api/src/dynmesh.rs:391-399`, `:617-626`) and the bit-for-bit check that the stack's mesh is the case's
   mesh (`dynmesh.rs:740-760`). The coarse pre-solve: `COARSENABLE` and the refusal of a mesh file
   (`crates/rcfd-api/src/init.rs:39`, `:69-80`, `:92-93`). Refine by 2: `count_keys` by generator name and the refusal of a
   mesh file (`crates/rcfd-api/src/refine.rs:16-27`, `:101-113`). Cell estimates by generator
   (`crates/rcfd-api/src/mesh_preview.rs:119`, `:135-160`; `crates/rcfd-workspace/src/plan.rs:94-103`).
4. **The project and MCP layer.** The Studio's flow category tests `mesh.generator == "axial_fan_sector"`
   (`crates/rcfd-workspace/src/view.rs:1085-1086`); the only template is `lid_driven_cavity`, a `cavity_2d` text
   (`crates/rcfd-workspace/src/templates.rs:5`); `build_case_mesh` reports `{source: "generator", generator}`
   (`crates/rcfd-workspace/src/meshes.rs:267-273`); `check_case_mesh` and `refine_case_mesh` describe generator meshes
   (`crates/rcfd-mcp/src/project.rs:283`, `:371`); the session tool `load_mesh` is "instead of a generator"
   (`crates/rcfd-mcp/src/lib.rs:120-121`).
5. **The solid case.** `mesh.source = generator | file` and `generator = box | fan_blade`
   (`crates/rcfd-api/src/solid_case.rs:186-191`), the checks at `solid_case.rs:841-883`, the build at `:1187-1229`, and
   `[mesh_map]` "applies to the box generator only" (`solid_case.rs:3570-3571`). A mesh file must be Gmsh `.msh`
   (`solid_case.rs:1190-1199`), read through the flow reader, which keeps corner nodes only.
6. **The benchmark registry** has its own generator vocabulary, `MeshRecipe.generator` (`crates/rcfd-io/src/cases.rs:16-18`),
   dispatched over `cavity_2d`, `channel`, `box` and `backward_step` (`cases.rs:108-198`); `backward_step` exists only
   there.
7. **Shipped cases.** `cases/` holds 12 folders: 11 TOML case files, of which `crates/rcfd-workspace/src/examples.rs:75`
   compiles 10 into `new_case`'s examples (plus `cases/cavity/adapt_re100.toml`), all on generators, and 6 registry
   `case.json` files; the example projects `example-projects/quick-start` and `example-projects/axial-fan` hold generator
   cases too.

Two constraints decide the migration. **The legacy texts cannot stop being read.** `crates/rcfd-api/tests/baseline_hashes.rs`
runs inline generator cases (`baseline_hashes.rs:15-30`) and five files of `cases/` (`:148-173`); it is never edited or
re-recorded (rule 3). `crates/rcfd-api/tests/case_hashes_w48u.rs:1-5` records, for every case file of `cases/`,
`example-projects/`, the fixtures and the TOML blocks of `docs/`, the settings hash, the written text and the mesh's content
hash; a legacy file that stopped parsing would change its row. So the library keeps reading a generator case for as long as
those tables hold one, and "retired from the case contract" means: no tool writes the form, the project layer refuses it,
and the library reads it only through a translation that runs the same build code. **A round trip must be exact.** The
container of F-015 already stores a mesh "topology exact" with coordinates as raw IEEE-754 bits
(`crates/rcfd-io/src/container.rs:1-14`, `:173-252`), and `Mesh` is fully determined by its topology
(`crates/rcfd-mesh/src/mesh.rs:153-162`), so a generator's mesh can be written and read back bit for bit; the OpenFOAM
writer is text and Gmsh has no writer here, and neither carries the solid mesh's mid-edge nodes or sets.

What is reused, not replaced: the three readers and the region model of ADR 0932; F-1027's recipe format; F-1029's and
F-1030's pair keys, which already compare a generator's mesh written to a file with the generator; F-1031's sliding on a
named interface; F-240's rule engine (`crates/rcfd-api/src/rules.rs:1-16`, 21 rules in `crates/rcfd-api/rules/setup_rules.json`);
the existing switches (`energy.enabled`, `multiphase.enabled`, `particles.enabled`, `dynamic_mesh.enabled`,
`electric.enabled`, `phase_change.enabled`, `turbulence.model`, the named tables); the CHT solids on a cell zone
(`crates/rcfd-api/src/cht.rs:77-89`), porous sources on a cell zone, F-216's regions (`crates/rcfd-api/src/regions.rs:1-5`);
the solid case's rigid sets of ADR 0866 (`solid_case.rs:2993-3000`, `:3191`; `docs/solid-case-file.md:39`); F-404's
coupled entry.

## Target architecture

**A1. Cases reference meshes by file only.** A flow or solid case names `mesh.source = "file"` and `mesh.file`, a file of
the project's `meshes/` that was either imported (`import_mesh`, with the sidecar of F-1024) or built (`build_mesh`, A2),
or an F-1027 recipe over one of them. The regions are the mesh's named patches, zones and sets (ADR 0932's inventory).

**A2. Generators become build recipes behind one tool.** A project tool `build_mesh {family, params, name}` runs a family's
build code, which is today's generator code called unchanged as a library function, and writes
`meshes/<name>.rcfdmesh` and `meshes/<name>.recipe.json`. The recipe is F-1027's format with a first step of kind `build`
(family, every parameter with defaults materialised and tagged, the rcfd version): ADR 0173 D8 (b) for generated meshes.
One tool with a family list, not one tool per generator, follows the guidance the research report cites (a few workflow
tools, valid names listed, actionable errors; Anthropic, "Writing effective tools for agents", as cited in
`research_notes/Flexible mesh import for MCP/llm_tool_design.md`, section 1). `verify = true` rebuilds a file from its recipe
and compares the bytes (reproducibility). Families: the 2-D blocks, the annulus and pipe family, the rotor-stator pair, the
box with its layer stack, the axial fan passage, the solid box and fan blade, the registry's recipes. ADR 0941's bladed
rotor head and blade are further families of the same tool.

**A3. A native mesh file.** `.rcfdmesh`, in the F-015 container: the finite-volume `Mesh` by `mesh_to_bytes`, optionally an
`rcfd_fem` solid mesh (node bits, element blocks with mid-edge nodes, node, element and surface sets), node sets of the
flow mesh, the **provided structures** a build records (a lattice for adaptation, a layer stack for layering, the two
interface blocks of a rotor-stator pair, the counts of the recipe) and the recipe. Features that today test a generator
name test a provided structure instead: sliding needs an interface pair (F-1031), layering a layer stack, adaptation a
lattice, refine and the coarse pre-solve a recipe with counts.

**A4. Generator-only options are placed, not dropped.** Build options of their family: `wall_layers` and its layer keys,
`grading`, `core_fraction`, `ramp_*`, `throat_height`, `exit_height`, `r_interface`, `isotropic_interface`, `sector_angle`,
`box_3d.section`, `mesh_map`, every key of `mesh.fan`, the solid box and blade keys. Region features that work on any mesh:
periodic pairs (`periodic_x/y/z` and the sector pairs become pairs carried in the file, or `mesh.periodic_pairs` of F-1029
on an imported mesh), interface pairs (F-1030), sliding (F-1031 and the sector item here), the mixing plane (already by patch
name). Features on a provided structure: layering, adaptation, refine and the coarse pre-solve. Generator-only options on
*imported* meshes stay deferred, as ADR 0932's answer to its question 7 says.

**A5. The feature registry.** A data file in the format of `setup_rules.json` lists every feature of the flow case, the
solid case and the set-up (A7): its name, case kind, **switch** (the existing key or table and the value or absence that
means off, equal to today's default by a test against the schemas), **attachment** (the key that names its region and the
region kinds it takes), **requirements** and **conflicts** as F-240 conditions over the resolved settings and the mesh
context, the existing check that enforces each (the registry adds no refusal of its own: the code's check stays the
authority), and its validation status with roadmap ids. No new switch key is added where one exists, so a toggle is an edit
of today's keys and keeps their bits. `list_features` (F-1026) reads it; `set_feature` writes a toggle through `edit_case`'s
rule and F-1034's revisions; `validate_case` (F-1032) evaluates requirements and conflicts against the region inventory.

**A6. Region roles per physics, derived.** A region's role is a function of the features that name it, never a second
stored truth:

| Physics | Role | Expressed by | Status |
|---|---|---|---|
| flow | fluid | default; also how a region "ghosts through": the flow passes through its cells | exists |
| flow | solid (CHT) | `solids.<n>` with `zone = cell_zone` | exists (F-051) |
| flow | porous | `sources.<n>.type = porous` on the zone | exists (F-031) |
| flow | excluded (void) | a new exclusion key: cells removed before the run, the cut faces a named patch | `cfd-excluded-region` |
| solid | deformable | default | exists |
| solid | rigid (infinite stiffness) | a rigid set of ADR 0866 over the region, by a new key or by hand | `fea-rigid-region` |
| solid | excluded | a new exclusion key: elements dropped | `fea-excluded-region` |
| solid | load-only | a new key: no stiffness, mass lumped onto the shared nodes | `fea-load-only-region` |

Two roles in one physics for one region is an error. The checks the instruction names (an excluded region that is the only
path of a coupling; a rigid region with a solved motion and no inertia, which ADR 0941's `inertia-from-solid-region`
supplies) are `participation-checks`; ADR 0941's set-up graph and its MO, CP, MG, SD and TS diagnostics are not duplicated.

**A7. Analysis selection by a toggle.** A small set-up file `cases/<name>.setup.toml` with its own schema names the
project's meshes it uses, a flow case and a solid case, `analysis.mode = cfd | fea | coupled`, and the coupling pairs for
coupled. Both case schemas keep every key: a flow case or solid case still runs alone exactly as today; the set-up adds the
binding and the mode. Mode `cfd` gives the bytes of the flow case run directly, `fea` those of the solid case, `coupled`
hands both and the pairs to F-404's entry. This is ADR 0932's answer to its question 2 (linked files with a coupling
section) with the link written down once.

**A8. The harness gate.** In a project with the mesh gate on (new projects), `start_run` refuses a case or set-up whose meshes
are not built or imported files of `meshes/` with a recipe or import sidecar, or whose revision is not validated (F-1034).
The workflow for an LLM client: `build_mesh` or `import_mesh` → `inspect_mesh` (F-1023) → `define_region` (F-1027) and the
pair keys → `list_features` → `set_feature` → `validate_case` → `start_run`.

## Migration order and its equivalence checks

The equivalence check of every family item, **E1 to E3**: for each generator of the family and each case of the
inventory that uses it (the files `case_hashes_w48u.rs` reads, the inline cases of `baseline_hashes.rs`, read and not
edited, and registered cases covering every option): E1, the mesh written by the build tool and read back equals the
generator's mesh in memory (content hash, the bits of every coordinate, each patch's kind, start, size, periodic partner and
rotation, each zone); E2, derived geometry equal bit for bit; E3, the case run with `mesh.file` naming the built file gives
the field and face-flux bits of the generator path after the registered iterations, hashed as `baseline_hashes.rs` does.
Bits are expected wherever the generator path gives bits; a difference is a known miss with a diagnosis, never a tolerance
(rule 2), and the family stays disabled in the translator until E1 to E3 pass. For the rotor-stator pair, E1 and E2 compare
F-1030's joined mesh with the generator's, and E3 the frozen and sliding runs.

| Stage | Items | Removes or refuses anything? |
|---|---|---|
| M0 file and tool | `native-mesh-file`, `mesh-build-tools` (cavity_2d as the first family, with E1 to E3), `inspect-mesh-lists-recipe-and-structures` | no |
| M1 families | `build-recipes-2d-blocks`, `build-recipes-annulus-and-pipe`, `build-recipe-box-3d-and-layering`, `build-recipe-axial-fan-sector`, `build-recipes-solid-box-and-fan-blade`, `build-recipes-benchmark-registry`; after F-1029, F-1030, F-1031 and `sector-sliding-on-named-interface`: `build-recipes-rotor-stator` | no |
| M2 features on structures | `adapt-on-built-lattice-meshes`, `refine-and-coarse-by-recipe`, `studio-flow-category-by-regions`, `studies-over-build-parameters` | no |
| M3 translation | `legacy-case-translator` (per family, enabled only after its E1 to E3), `generator-deprecation-diagnostics` (warnings only), `shipped-examples-on-built-meshes`, `template-and-example-projects-on-built-meshes` (counterparts beside the legacy files) | no |
| M4 gate and retirement | `run-requires-built-or-imported-mesh` (new projects), then `retire-generator-from-case-contract` | project-mode writes of the generator form refused; waits for the maintainer's word |

Nothing is removed before its equivalence check passes, and no generator code is deleted at any stage: the legacy read path
and the build tool call the same functions. Streams that run beside M0 to M4: the registry (`feature-registry`, the five
group items, `list-features-reads-registry`, `feature-toggle-tool`, `feature-rules-in-validate-case`); the roles
(`region-roles-derived`, `participation-checks`, the four role items); the analysis selection (`analysis-setup-document`,
`analysis-mode-run`, `coupled-entry-from-setup`). `harness-end-to-end-eval` closes all of them.

**Schema and golden changes, named.** Additive, each waiting for the maintainer's word at its merge under the class of rule 3:
the project tools-list golden `tools_list_project_f270.json` gains `build_mesh`, `migrate_case`, `set_feature` and the
set-up argument of the run tools; the CLI help gains the translation subcommand and the set-up argument; the schema gains the
exclusion, rigid and load-only keys and the set-up schema; the case hash table gains rows for the new example files; reply
goldens gain fields (`inspect_mesh`, `list_meshes`, the deprecation warning). Not additive, each waiting for the
maintainer's word: switching `new_case`'s examples and the project-mode template to the built counterparts (it changes what
an existing call writes), turning the mesh gate on in existing projects, refusing generator writes in project mode, and the
schema doc text of `mesh.generator`. `baseline_hashes.rs` is never changed by any item.

## Items

Forty items, each meant as one registration; keys are proposals, the lead gives the F ids. Every item is on priority line 1
(the instruction places this work with F-1021 to F-1059). Phases are the roadmap's phase headings (1 mesh data and IO, 7
settings tree and API, 8 the assistant and the MCP server, 9 advanced physics). The acceptance texts, written so that a
registration can make them measurable, are in the JSON file; each states that every limit not stated is registered before
the run and that defaults keep their bits.

| Phase | Key | Depends on |
|---|---|---|
| 1 | `native-mesh-file` | F-015, F-386, F-010 |
| 8 | `mesh-build-tools` | F-272, F-273, F-275, F-1027, new:native-mesh-file |
| 8 | `inspect-mesh-lists-recipe-and-structures` | F-1023, new:mesh-build-tools |
| 1 | `build-recipes-2d-blocks` | new:mesh-build-tools |
| 1 | `build-recipes-annulus-and-pipe` | new:mesh-build-tools |
| 9 | `sector-sliding-on-named-interface` | F-1031, F-1029, F-711 |
| 1 | `build-recipes-rotor-stator` | new:mesh-build-tools, F-1030, F-1031, new:sector-sliding-on-named-interface |
| 9 | `build-recipe-box-3d-and-layering` | new:mesh-build-tools, F-259 |
| 7 | `adapt-on-built-lattice-meshes` | new:build-recipes-2d-blocks, new:build-recipe-box-3d-and-layering, F-342 |
| 1 | `build-recipe-axial-fan-sector` | new:mesh-build-tools |
| 9 | `build-recipes-solid-box-and-fan-blade` | new:mesh-build-tools, F-593, F-403 |
| 1 | `build-recipes-benchmark-registry` | new:mesh-build-tools, F-006 |
| 7 | `refine-and-coarse-by-recipe` | new:mesh-build-tools, new:build-recipes-2d-blocks, new:build-recipes-annulus-and-pipe |
| 8 | `studio-flow-category-by-regions` | new:build-recipe-axial-fan-sector, F-976 |
| 7 | `studies-over-build-parameters` | new:mesh-build-tools, new:build-recipes-2d-blocks |
| 7 | `legacy-case-translator` | new:mesh-build-tools and the five family items of stage M1 before the rotor-stator pair |
| 7 | `generator-deprecation-diagnostics` | new:legacy-case-translator, F-1032 |
| 7 | `shipped-examples-on-built-meshes` | new:legacy-case-translator, new:build-recipes-benchmark-registry |
| 8 | `template-and-example-projects-on-built-meshes` | new:shipped-examples-on-built-meshes |
| 8 | `run-requires-built-or-imported-mesh` | F-1034, F-1024, new:mesh-build-tools, new:generator-deprecation-diagnostics |
| 7 | `retire-generator-from-case-contract` | every item of stages M1 to M3 and the gate |
| 7 | `feature-registry` | F-240, F-005, F-386 |
| 7 | `registry-group-flow-models` | new:feature-registry |
| 7 | `registry-group-flow-zone-features` | new:feature-registry |
| 9 | `registry-group-mesh-motion-and-coupling` | new:feature-registry, F-1029, F-1030 |
| 9 | `registry-group-solid-analyses` | new:feature-registry, F-403, F-435 |
| 9 | `registry-group-solid-model-data` | new:feature-registry, F-403 |
| 8 | `list-features-reads-registry` | F-1026, new:feature-registry |
| 8 | `feature-toggle-tool` | new:list-features-reads-registry, F-1032, F-1034 |
| 8 | `feature-rules-in-validate-case` | new:feature-registry, F-1032, F-1023 |
| 7 | `region-roles-derived` | new:feature-registry, F-1023, F-216 |
| 8 | `participation-checks` | new:region-roles-derived, new:analysis-setup-document, adr0941:inertia-from-solid-region |
| 9 | `cfd-excluded-region` | new:region-roles-derived, F-010, F-231 |
| 9 | `fea-excluded-region` | new:region-roles-derived, F-386 |
| 9 | `fea-rigid-region` | new:region-roles-derived, F-403 |
| 9 | `fea-load-only-region` | new:region-roles-derived, F-386, F-403 |
| 7 | `analysis-setup-document` | F-386, F-1032, new:native-mesh-file |
| 8 | `analysis-mode-run` | new:analysis-setup-document, F-271, F-1034 |
| 9 | `coupled-entry-from-setup` | F-404, new:analysis-mode-run |
| 8 | `harness-end-to-end-eval` | new:retire-generator-from-case-contract, new:feature-toggle-tool, new:feature-rules-in-validate-case, new:participation-checks, new:analysis-mode-run, F-1022, F-1027, F-1032, F-1034 |

The substance of the acceptances that a short title does not show:

- **native-mesh-file.** Every generator's mesh at its schema defaults and the solid box and blade meshes round-trip bit
  for bit, derived geometry included; newer major versions and truncated files are refused with a located message; files
  without the magic keep their `content_hash` through today's readers.
- **mesh-build-tools.** The tool (the key ADR 0941 depends on), the recipe with materialised defaults, `verify`, refusals
  that list valid names and keep the generator's message text, and the first family `cavity_2d` with E1 to E3. Size one:
  the infrastructure and one family; the others are their own items.
- **The family items.** E1 to E3 on every case of the inventory that uses the family, with each generator-only option as a
  build parameter. The rotor-stator item writes the two blocks unjoined, with the rotor zone, the interface patches and,
  for the sector, both pairs, and returns the `mesh.interfaces` and `mesh.periodic_pairs` entries a case needs.
- **adapt, layering, refine, coarse.** Each accepts a built mesh by its provided structure (lattice, layer stack, recipe
  counts); generator cases keep their results and refusal texts; the adaptive cavity case and the refined meshes equal the
  generator path bit for bit.
- **legacy-case-translator.** Library, `rcfd` subcommand and project tool `migrate_case`; comments and every other key kept;
  enabled per family after its equivalence; translated runs equal the originals' bits; the in-memory legacy read stays.
- **shipped-examples-on-built-meshes, template-and-example-projects-on-built-meshes.** Counterparts beside the legacy files,
  each with the legacy run's bits; the legacy files stay as the inputs of the hash tables; the listing switch waits for the
  maintainer.
- **retire-generator-from-case-contract.** Project-mode writes of the generator form refused; a test lists every reader of
  `mesh.generator` and fails on a new one outside the legacy translation; no generator code deleted. Done only with the
  maintainer's word on the refusal; partial without it.
- **feature-registry and the five group items.** The registry is data; a test ties every switch's off value to the
  schema's default; each group shows, on seeded cases, that its rules fire exactly where the existing check refuses, and
  that toggling on then off returns the case text byte for byte.
- **feature-toggle-tool.** `set_feature` writes the registry's keys through `edit_case`'s rule with one journal line and one
  revision; refusals list valid region names and the nearest three.
- **region-roles-derived and participation-checks.** Roles reported, never stored twice; the checks of A6 with stable codes,
  at least two seeded cases per code and a correct counterpart that does not raise it.
- **cfd-excluded-region.** A box with an inner block excluded gives the mesh and the run (within 1e-12 relative) of the same
  box built without it; the cut faces become a patch that `boundaries` must condition.
- **fea-excluded-region, fea-rigid-region, fea-load-only-region.** Excluded: the bits of the model meshed without the
  region. Rigid: the bits of the same case with a hand-written `[rigid_sets]` table, and a verification that raising the
  region's Young's modulus by 1e3, 1e6 and 1e9 approaches the rigid result within registered limits. Load-only: the static
  tip load and first frequency of a bar with the block's mass at its tip, against the closed form.
- **analysis-setup-document, analysis-mode-run, coupled-entry-from-setup.** Mode `cfd` and `fea` reproduce the direct runs'
  bytes; mode `coupled` reproduces F-404's piston of ADR 0304 bit for bit; switching modes is one key.
- **harness-end-to-end-eval.** A scripted client completes the registered tasks through the tools only, with the bits of
  hand-made cases; a model client's tool calls, errors, tokens and outcomes are recorded as a baseline with no pass limit,
  as F-1022 records its scores.

## Changes to the items of ADR 0932 (by new items, not by editing ADR 0932)

| ADR 0932 item | Change | How |
|---|---|---|
| F-1027 (recipes, `define_region`) | the recipe gains a first step of kind `build` | `mesh-build-tools` extends the format additively; F-1027's acceptance stands |
| F-1029, F-1030 | unchanged; they are the equivalence checks of the sector and rotor-stator generators | `build-recipes-rotor-stator` depends on them |
| F-1031 (sliding on a named interface) | its clause "the sector form stays generator-only unless the registration extends it" is superseded | `sector-sliding-on-named-interface` |
| F-1026 (`list_features`) | its "one table" is the feature registry | `list-features-reads-registry`; if F-1026 is not yet issued, the lead may add `new:feature-registry` to its deps |
| F-1032 (`validate_case`) | gains the registry's rules, roles and deprecation warnings | `feature-rules-in-validate-case`, `participation-checks`, `generator-deprecation-diagnostics` |
| F-1034 (revisions and run gate) | the gate also checks the mesh's provenance | `run-requires-built-or-imported-mesh` |
| ADR 0932 data model, layer 3 ("a generator is one producer of named regions") | generators produce region-annotated files through `build_mesh`; no feature checks a generator name | this plan's A2 and A3 |
| ADR 0932 question 7 (generator-only options on imported meshes deferred) | stands for imported meshes; on built meshes the options are build parameters | A4 |
| ADR 0932 question 2 (linked flow and solid files with a coupling section) | realised by the set-up file | `analysis-setup-document` |
| ADR 0932 "left out": the Studio's category by region, templates beyond the cavity | now scoped | `studio-flow-category-by-regions`, `template-and-example-projects-on-built-meshes` |

Decision R0 of ADR 0932 (the role layer takes no name under F-216's `regions`) holds: roles are derived (A6) and the new keys
are exclusion and rigidity keys of the cases, not entries of `regions`. The items of ADRs 0931 and 0933 are unchanged; the
shell sections of F-1040 enter the registry with that item.

## Risks

- **Bit-identity of the round trip.** A generator whose code computes geometry other than through `Mesh::from_topology`, or
  that leaves state outside the mesh (the sliding blocks, the layer stack, the adaptation lattice), would break E2 or E3.
  The provided structures exist for that reason, and each family records the miss rather than a tolerance.
- **Two paths to one mesh.** For as long as legacy texts are read, the generator path and the build tool must stay one
  function; a test of `retire-generator-from-case-contract` lists every reader of `mesh.generator`.
- **The hash tables pin the legacy files.** The examples cannot be rewritten in place (their rows would change), so
  counterparts live beside them, and `cases/` holds both forms until the maintainer decides otherwise.
- **Golden churn.** Several items change the project tools list and reply goldens; each change adds only, but the switch of
  the examples and template, the gate in existing projects and the refusal of generator writes change existing behaviour and
  wait for the maintainer.
- **The registry can drift from the code.** It cites the check that enforces each rule and is tested against seeded cases;
  it never becomes a second authority.
- **Role semantics are new physics.** "Excluded" changes the domain, "load-only" the structural model; each has a
  verification against a mesh or model built without the region or a closed form, not only a bits check.
- **Session mode has no project folder.** The session tool `create_case` keeps the legacy cavity text; only project mode moves
  to built meshes.
- **Scale.** Forty items on line 1, whose budget of 60 registrations a week is shared with F-1021 to F-1059 and ADR 0941.

## Open questions for the maintainer

Each with options and a recommendation. Under the standing instruction the lead takes the recommendation; questions 1, 11,
12, 13 and 14 touch hash tables, goldens, existing behaviour or priority, and rule 6 lists them rather than taking them in the
ADR.

1. **The legacy generator form.** (a) A translator, and the library keeps reading legacy texts through the build code for
   as long as `baseline_hashes.rs` and the case hash tables hold them; project-mode writes are refused after the examples
   move (recommended: it meets "kill the enum" for every client without touching a hash table); (b) refuse legacy texts
   everywhere after a deprecation period, which needs `baseline_hashes.rs` and the case hash tables changed; (c) keep the
   generator as an equal input form.
2. **Built meshes materialised or rebuilt.** (a) The tool writes the mesh file and its recipe, and `verify` checks the
   recipe reproduces the bytes (recommended: the run reads what was inspected and validated); (b) `mesh.file` names the
   recipe and the mesh is rebuilt at each run; (c) both.
3. **The file format.** (a) A native `.rcfdmesh` in the F-015 container (recommended: exact, carries the solid mesh, sets and
   provided structures); (b) the OpenFOAM writer (text, no solid mesh); (c) a Gmsh writer (none exists; mid-edge nodes are
   dropped by the reader).
4. **Tool shape.** (a) One `build_mesh` with a family list (recommended, after the guidance the report cites); (b) one tool
   per family.
5. **Registry form.** (a) A data file in the F-240 format that cites the enforcing checks (recommended); (b) a table in
   code; (c) generated from the schema alone, without requirements.
6. **Toggles.** (a) `set_feature` writes today's switch keys (recommended: no new key, bits kept); (b) a new
   `features.<name>.enabled` key per feature, which duplicates the switches and changes the schema.
7. **Where roles live.** (a) Derived from the features, with new keys only for exclusion, rigidity and load-only
   (recommended: one truth); (b) a stored role table per region; (c) roles only in the set-up file.
8. **What "load-only" means.** (a) Non-structural mass: no stiffness, mass lumped onto the nodes shared with deformable
   regions, surface loads mapped to them (recommended); (b) a surface-load carrier without mass; (c) both as two roles.
9. **What "ghost" means in the flow.** (a) Two roles: `fluid` for a region the flow passes through and `excluded` for a void
   cut out (recommended); (b) one ghost role that keeps the cells as fluid; (c) cells kept but frozen, which needs a masked
   solver and is not scoped.
10. **Analysis selection.** (a) The set-up file with mode, case links and coupling pairs (recommended: one toggle, both
    schemas untouched, ADR 0932's question 2 kept); (b) F-404's `[solid]` table and a run argument; (c) one unified case.
11. **The mesh gate in existing projects.** (a) On for new projects only; existing projects get the warning until the
    maintainer turns it on (recommended); (b) on everywhere at once, which refuses the generator cases of every existing
    project.
12. **The shipped examples and the template.** (a) Built counterparts beside the legacy files, the listing switched after
    their checks pass and on the maintainer's word (recommended); (b) rewritten in place, which changes rows of the case hash
    table.
13. **The schema's doc text of `mesh.generator`.** (a) The documentation pages say "read for old cases" now and the schema
    text waits for the maintainer (recommended); (b) change the schema text with the retirement item.
14. **Priority.** The statement of 2026-11-30 names F-1021 to F-1059 for line 1. (a) Widen line 1 to the items of ADRs 0941
    and 0942 with its budget of 60 (recommended, as ADR 0941's question asks for its items); (b) a budget of their own; (c)
    line 3 (Claude and the MCP server) for the tool items.
15. **The benchmark registry's recipes.** (a) Included as build families (recommended: `backward_step` exists only there);
    (b) left as the registry's internal vocabulary.

## Sources read (2026-11-30)

| citation | status | where | finding |
|---|---|---|---|
| The research report `E:/projects/cfd/reports/Flexible mesh import for MCP.md` (outside the repository): the enum-bound places, the tool surface, the risks | read | the whole report | agrees with the code at 37bf9f69; its line numbers were checked and are given here as read |
| Its notes `research_notes/Flexible mesh import for MCP/rcfd_current_state.md` and `llm_tool_design.md` section 1 (the guidance on few workflow tools, valid names and actionable errors, and the MCP tool, task and elicitation pages as the notes cite them) | read | sections 1 to 8 and section 1 | used only as the notes cite them; no Anthropic or MCP page was fetched for this plan |
| The code and documents cited by path and line above | read | at 37bf9f69 | as stated |
| ADRs 0931, 0932, 0933, 0941 (branch), 0866, 0173 | read | their items, decisions and answers | as stated |

No commercial vendor documentation is a source of this plan or of any item it proposes (rule 4).

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): Q1 (a), a translator plus permanent in-memory reading of the old generator form, so `baseline_hashes.rs` and `case_hashes_w48u.rs` stay unchanged; Q2 (a) file plus recipe with a verify rebuild; Q3 (a) native `.rcfdmesh` in the F-015 container; Q4 (a) one build_mesh tool; Q5 (a) the registry as an F-240-format data file; Q6 (a) set_feature writes today's switch keys; Q7 (a); Q8 (a) load-only is non-structural mass; Q9 (a) `fluid` and `excluded`; Q10 (a) a set-up file; Q11 (a) the mesh gate for new projects only; Q12 (a) counterparts beside the old files, the listing switched only on the maintainer's word; Q13, the schema doc text of mesh.generator waits for the maintainer's word at that merge; Q14 (a), line 1 widened; Q15 (a). Every golden, schema or hash-table edit an item names still needs the maintainer's word at its merge; the retirement item stays partial without it. F-1026 now depends on the feature registry.

Items entered: native-mesh-file = F-1087, mesh-build-tools = F-1088, inspect-mesh-lists-recipe-and-structures = F-1089, build-recipes-2d-blocks = F-1090, build-recipes-annulus-and-pipe = F-1091, sector-sliding-on-named-interface = F-1092, build-recipes-rotor-stator = F-1093, build-recipe-box-3d-and-layering = F-1094, adapt-on-built-lattice-meshes = F-1095, build-recipe-axial-fan-sector = F-1096, build-recipes-solid-box-and-fan-blade = F-1097, build-recipes-benchmark-registry = F-1098, refine-and-coarse-by-recipe = F-1099, studio-flow-category-by-regions = F-1100, studies-over-build-parameters = F-1101, legacy-case-translator = F-1102, generator-deprecation-diagnostics = F-1103, shipped-examples-on-built-meshes = F-1104, template-and-example-projects-on-built-meshes = F-1105, run-requires-built-or-imported-mesh = F-1106, retire-generator-from-case-contract = F-1107, feature-registry = F-1108, registry-group-flow-models = F-1109, registry-group-flow-zone-features = F-1110, registry-group-mesh-motion-and-coupling = F-1111, registry-group-solid-analyses = F-1112, registry-group-solid-model-data = F-1113, list-features-reads-registry = F-1114, feature-toggle-tool = F-1115, feature-rules-in-validate-case = F-1116, region-roles-derived = F-1117, participation-checks = F-1118, cfd-excluded-region = F-1119, fea-excluded-region = F-1120, fea-rigid-region = F-1121, fea-load-only-region = F-1122, analysis-setup-document = F-1123, analysis-mode-run = F-1124, coupled-entry-from-setup = F-1125, harness-end-to-end-eval = F-1126.
