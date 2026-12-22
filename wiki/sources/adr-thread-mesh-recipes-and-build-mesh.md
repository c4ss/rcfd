---
type: source
tags: [adr-thread, mesh, build-mesh, recipe, native-mesh, mcp]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: mesh recipes, build_mesh, inspect_mesh, define_region and the native mesh file

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a, [docs/mcp-tools.md](../../docs/mcp-tools.md) (the rows `build_mesh`, `inspect_mesh`, `define_region`, `list_meshes`) and the section on `.rcfdmesh` of [docs/mesh-import.md](../../docs/mesh-import.md).
**Kind:** ADR thread (registrations with result addenda and lead notes), 25 ADRs, 2026-11-30 to 2026-12-22.
**How read:** no ADR of this page was read in full. 1253 and 1257 were read in long extracts, cut at the end; the other 23 by a script-made digest only (its opening, the start of its design, its decision lines, result addenda and lead notes, each cut to a length), so a detail missing here may still be in the ADR.

A case used to name a generator (`mesh.generator`) and rcfd built the mesh inside the run. ADR 0942 plans to retire that: a mesh is built once by a tool, stored with the recipe that made it, and named by the case as a file. Regions are added by recipe steps, not by editing the mesh. The readers for meshes made elsewhere are on [[adr-thread-mesh-file-readers]].

## Current state

- **Three files.** `meshes/<name>.rcfdmesh` is the mesh in rcfd's own format; `meshes/<name>.recipe.json` is the recipe; a case names either as `mesh.file` with `mesh.source = "file"`. A **region recipe** (made by `define_region`) can be named by a case. A **build recipe** (made by `build_mesh`) cannot yet: the case names the built `.rcfdmesh` (ADR 0988 Q2, option (a)).
- **The native file** (F-1087 done, ADR 0944) is the checksummed container of F-015 with a `meta` section `rcfd-mesh` 1.0 and optional sections for the finite-volume mesh, node sets, the solid mesh, the provided structures and the recipe. Coordinates are raw IEEE-754 bits; 16 generators, the solid boxes and the fan blade came back with 0 differences. A flow case recognises it by its first bytes, a solid case by its extension.
- **`build_mesh`** (F-1088 done, ADR 0996) takes `family`, `params` and `name`, runs today's generator unchanged, and writes the mesh and a recipe in which every parameter is stored with its value and whether it was a default. It never replaces a file. `verify` rebuilds the file from its recipe and compares the bytes.
- **The families at d9f1af34a** ([docs/mcp-tools.md](../../docs/mcp-tools.md)):

| Group | Families | Item |
|---|---|---|
| 2-D blocks | `cavity_2d`, `box_2d`, `channel_2d`, `channel_2d_interface`, `wedge_2d`, `nozzle_2d` | F-1088; the last five F-1090 |
| Annulus and pipe | `cylinder_ogrid`, `annulus_3d`, `annulus_3d_interface`, `annulus_3d_stage`, `annulus_3d_sector`, `pipe_sweep` | F-1091 |
| Benchmark registry | `registry_cavity_2d`, `registry_channel`, `registry_box`, `registry_backward_step` | F-1098 |
| Solid | `box`, `fan_blade` | F-1097 |
| Fan passage | `axial_fan_sector` | F-1096 |

- **F-1090 and F-1096: done once the hosted gate passes.** Both landed on 2026-12-22 (ADRs 1257 and 1253) with every local check met; `docs/roadmap.json` still says todo. ADR 1257 has one miss in its record: a list of changed files that left out two files of the old branch. The lead's note calls it a defect of the set-up, outside the acceptance.
- **Not a family yet:** `annulus_3d_cylindrical_interface` and its sector form (F-1093, todo) and `box_3d` (F-1094, todo). So a sliding rotor still needs the generator or an imported mesh with `[mesh.interfaces]` ([[adr-thread-sliding-mesh-rotor-stator]]).
- **`inspect_mesh`** (F-1023 done, ADR 0945) lists the regions of a mesh with their measures and suggested roles, and writes nothing. The suggestions are right on 25 of 29 regions of the evaluation set. For a native file it also gives `mesh_origin`, the recipe and the provided structures (F-1089 done, ADR 1065), and it reads solid-only files (F-1158 done, ADR 1092). With `case` it gives the role of every region ([[adr-thread-validate-case-diagnostics]]).
- **`define_region`** (F-1027 done, ADR 0946) appends one step to a recipe: a cell zone by cylinder, radius band, box or union, or a split of a patch by radius band, plane side or adjacent zone. An empty selection or a name in use is refused at its JSON pointer and nothing is written.
- **Periodic pairs on a file** (F-1029 done, ADR 1025): `[mesh.periodic_pairs.<name>]` with `a`, `b`, `type` pairs two patches of a mesh file or recipe. On the annulus sector the steady run has the generator's bits.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0942](../../docs/adr/0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) | 2026-11-30 | scoping record | F-1087 to F-1107 | How to retire `mesh.generator` | plan entered; one `build_mesh` tool, a native file, the old form still read |  |
| [0944](../../docs/adr/0944-f1087-registration-native-mesh-file-in-the-f015-container.md) | 2026-11-30 | registration | F-1087 | A native mesh file | done |  |
| [0946](../../docs/adr/0946-f1027-registration-mesh-recipes-and-define-region.md) | 2026-11-30 | registration | F-1027 | Recipes with region steps, and `define_region` | done |  |
| [0938](../../docs/adr/0938-f1023-registration-inspect-mesh-region-inventory.md) | 2026-11-30 | registration | F-1023 | `inspect_mesh`, the region inventory | partial | 0945 |
| [0945](../../docs/adr/0945-f1023-registration-adr-0938-checks-run-unamended.md) | 2026-11-30 | registration (re-run) | F-1023 | ADR 0938 run again unamended | done |  |
| [0988](../../docs/adr/0988-f1088-registration-build-mesh-tool-and-the-cavity-2d-family.md) | 2026-12-04 | registration | F-1088 | `build_mesh` and the family `cavity_2d` | partial (set-up defects) | 0994, 0996 |
| [0994](../../docs/adr/0994-f1088-registration-adr-0988-checks-run-again-unamended.md) | 2026-12-04 | registration (re-run) | F-1088 | ADR 0988 run again | partial (one comparison against a moving commit) | 0996 |
| [0996](../../docs/adr/0996-f1088-registration-n1-against-fixed-commits.md) | 2026-12-04 | registration (re-run) | F-1088 | The remaining check run again | done; 18 cavity cases with 0 differences, 11 runs with the same bits |  |
| [0999](../../docs/adr/0999-f1090-registration-build-recipes-of-the-2d-block-family.md) | 2026-12-05 | registration | F-1090 | The 2-D block families | stopped before any code for the maintainer's answer | 1257 |
| [1257](../../docs/adr/1257-f1090-registration-landing-of-the-2d-block-families-on-main.md) | 2026-12-21 | registration | F-1090 | ADR 0999 landed on today's main | done once the hosted gate passes (lead note); 0 differences on 29 cases |  |
| [1008](../../docs/adr/1008-f1091-registration-build-recipes-of-the-annulus-and-pipe-family.md) | 2026-12-05 | registration | F-1091 | Annulus and pipe families | partial | 1014 |
| [1014](../../docs/adr/1014-f1091-registration-adr-1008-checks-run-again-unamended.md) | 2026-12-05 | registration (re-run) | F-1091 | ADR 1008 run again | done; 12 cases, 10 runs |  |
| [1012](../../docs/adr/1012-f1097-registration-build-recipes-of-the-solid-box-and-fan-blade.md) | 2026-12-05 | registration | F-1097 | Solid `box` and `fan_blade` | partial | 1017, 1019 |
| [1017](../../docs/adr/1017-f1097-registration-adr-1012-checks-run-again-unamended.md) | 2026-12-05 | registration (re-run) | F-1097 | ADR 1012 run again | partial (a Windows file error) | 1019 |
| [1019](../../docs/adr/1019-f1097-registration-d1-run-again.md) | 2026-12-05 | registration (re-run) | F-1097 | ADR 1012 run again | done; 40 cases, 39 runs |  |
| [1020](../../docs/adr/1020-f1098-registration-build-recipes-of-the-benchmark-registry.md) | 2026-12-05 | registration | F-1098 | The benchmark registry's meshes | done; 8 pairs |  |
| [1029](../../docs/adr/1029-f1096-registration-build-recipe-of-the-axial-fan-passage.md) | 2026-12-05 | registration | F-1096 | The axial fan passage | done on its old base; its roadmap entry "is not to be applied" | 1253 |
| [1253](../../docs/adr/1253-f1096-registration-axial-fan-passage-recipe-landed-on-main.md) | 2026-12-21 | registration | F-1096 | ADR 1029 landed on today's main | done if the hosted gate has 0 failures; 12 cases with 0 differences, 12 equal runs of 60 iterations |  |
| [1003](../../docs/adr/1003-f1089-registration-inspect-mesh-recipe-and-provided-structures.md) | 2026-12-05 | registration | F-1089 | Recipe and provided structures in `inspect_mesh` | partial | 1065 |
| [1065](../../docs/adr/1065-f1089-registration-adr-1003-checks-run-again-unamended.md) | 2026-12-05 | registration (re-run) | F-1089 | ADR 1003 run again | done |  |
| [1074](../../docs/adr/1074-f1158-registration-inspect-mesh-on-every-build-family-and-solid-only-files.md) | 2026-12-05 | registration | F-1158 | `inspect_mesh` on every family and on solid-only files | done on its base | 1088 |
| [1088](../../docs/adr/1088-f1158-registration-inspect-mesh-on-every-build-family-of-main.md) | 2026-12-05 | registration | F-1158 | The same on main | partial (one check needed an amendment) | 1092 |
| [1092](../../docs/adr/1092-f1158-registration-p2-run-again-unamended.md) | 2026-12-05 | registration (re-run) | F-1158 | That check run again | done |  |
| [1021](../../docs/adr/1021-f1029-registration-mesh-periodic-pairs-case-key.md) | 2026-12-05 | registration | F-1029 | `mesh.periodic_pairs` | partial (two amendments of the format check) | 1025 |
| [1025](../../docs/adr/1025-f1029-registration-adr-1021-checks-run-again-unamended.md) | 2026-12-05 | registration (re-run) | F-1029 | ADR 1021 run again | done |  |

## Key numbers and limits

- **Fan passage quality is not improved by the recipe.** The default `h_slit` passage of `axial_fan_sector` (138 192 cells) has skewness 7.57 and non-orthogonality 73.4 degrees, against the rule limits of 4 (SV102) and 70 degrees (SV101). The shipped C-grid example has 79.7 degrees and skewness 0.63. ADR 1253 proposes two follow-up items for this. See [[fan-passage-mesh]].
- **`axial_fan_sector` stores** the seam pair `seam_lo` / `seam_hi` with its rotation, the cell zone `rotor`, and `provided/fan_sector` with the blade count and the sector angle as bits.
- **A page of `inspect_mesh`** stays under 36 000 bytes and gives `next_offset`.
- **A build is refused** for an unknown family, an unknown parameter or a value the generator refuses, with error 1003 at a JSON pointer (`/family`, `/params/<key>`) and the generator's own text.

> [!warning] Contradiction — tool description and tool
> The `build_mesh` tool description still says "the build family: cavity_2d" (`crates/rcfd-mcp/src/project.rs:329`), while the tool takes 19 families. ADR 1257 records that the maintainer decided to change the description later, for all families together. An assistant that reads only the description will not find the other 18. `docs/mcp-tools.md` lists them all.

> [!warning] Contradiction — "No command writes the file yet"
> `docs/mesh-import.md` ends its section on `.rcfdmesh` with "No command writes the file yet: the mesh-build tool is F-1088". F-1088 is done and `build_mesh` writes it (ADR 0996). The ADR is newer.

## Open questions

- F-1099 (todo): `refine_case_mesh`, the coarse pre-solve and cell estimates do not work from a recipe yet.
- F-1095 (todo): `[mesh.adapt]` on a built mesh from its recorded lattice.
- F-1103 and F-1107 (todo): the deprecation warning for `mesh.generator`, then its removal from what the project tools write.

## Related

- [[mesh-generators]], [[fan-passage-mesh]], [[mcp]], [[rcfd-mcp]], [[rcfd-io]], [[rcfd-mesh]]
- [[adr-thread-mesh-file-readers]], [[adr-thread-validate-case-diagnostics]], [[adr-thread-mcp-tools]]
- [[adr-thread-early-meshing]] (the generators themselves), [[mesh-quality]], [[adr-thread-mesh-adaptation]]
- [[doc-mcp-tools]], [[doc-mesh-import]]
- [[roadmap-meshing-and-mesh-formats]], [[roadmap-claude-and-the-mcp-server]]
