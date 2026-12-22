---
type: source
tags: [adr-thread, structural, fem, case-file, shells, mesh-import]
sources: [doc-solid-case-file, doc-roadmap-json]
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: the solid case file, its regions, meshes and shell sections (December 2026)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a; statuses from `docs/roadmap.json`.
**Kind:** ADR thread (registrations with result addenda), 2026-11-30 to 2026-12-22.
**How read:** 1279, 1280, 1282, 1287, 1288 and 1293 were read in full, 1284 but for its last lines and 1285 up to the last rows of its second addendum. 0937 to 1255 were read by a script-made digest only; for them only outcomes are given.

What a named region of a [[solid-case-file]] can be: a node set by geometry, an element set that is left out, made rigid or kept as load only, or a shell section. And which Gmsh meshes the file reads.

## Current state

- **Four ways to use an element set.** Left out of the model: `mesh.excluded_sets` (F-1120, **partial**). Rigid: `[rigid_sets.<name>] element_set` (F-1121 done). Mass and load without stiffness: `[load_only.<name>]` (F-1122 done). Shell: `[shell_sections.<name>]` (F-1040 done).
- **The order:** exclusion comes first; a set that is both rigid and excluded is refused.
- **Ply results** of layered shells: `ply_stresses`, failure criteria, one `.vtu` per ply and `[strengths]` (F-1041 done).
- **Node sets** by box, cylinder, radius band or named surface (F-1028 done after three registrations).
- **Gmsh meshes:** a file that mixes volumes and named surface groups gives solid blocks and shells with the file's mid-edge nodes (F-1039 done); prisms are read with `mesh.prisms = true` (F-1042 and F-1160 done), pyramids are refused with their ids and count.
- **A set-up file for an analysis:** `cases/<name>.setup.toml` names the project's meshes, a flow case and a solid case, and the mode `cfd`, `fea` or `coupled`; diagnostics SU100 to SU150 (F-1123 done).
- **An orientation reference** for shell and layup blocks: ply angles are measured from its projection on each facet (F-1038 done).

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0937](../../docs/adr/0937-f1038-registration-a-material-orientation-reference-for-shell-and-layup-blocks.md) | 2026-11-30 | registration | F-1038 | A material orientation reference for shells and layups | partial: the limit on permuted facets missed | 0940 |
| [0940](../../docs/adr/0940-f1038-registration-adr-0937-checks-again-with-a-probed-limit.md) | 2026-11-30 | registration, repeat | F-1038 | The same checks with a limit probed on the element's own node-order spread | done |  |
| [0949](../../docs/adr/0949-f1028-registration-solid-node-sets-by-cylinder-radius-band-and-surface.md) | 2026-11-30 | registration | F-1028 | Node sets by cylinder, radius band or named surface | partial: a comparison missed on its set-up | 1001 |
| [0991](../../docs/adr/0991-f1039-registration-gmsh-shell-and-solid-import.md) | 2026-12-04 | registration | F-1039 | A Gmsh file of volumes and surfaces read into a solid mesh | partial: one count corrected before the code | 0993 |
| [0993](../../docs/adr/0993-f1039-registration-adr-0991-checks-run-unamended.md) | 2026-12-04 | registration, repeat | F-1039 | The same checks unamended | done |  |
| [1000](../../docs/adr/1000-f1042-registration-wedge6-and-wedge15-elements.md) | 2026-12-05 | registration | F-1042 | Wedge6 and Wedge15 elements, prisms read by an opt-in entry | done |  |
| [1001](../../docs/adr/1001-f1028-registration-adr-0949-checks-run-again-unamended.md) | 2026-12-05 | registration, repeat | F-1028 | The checks of ADR 0949 again | partial: a miscount in the registration | 1005 |
| [1005](../../docs/adr/1005-f1028-registration-k2-set-up-count-corrected.md) | 2026-12-05 | registration, repeat | F-1028 | That count corrected | done |  |
| [1060](../../docs/adr/1060-f1042-registration-adr-1000-checks-run-again-unamended.md) | 2026-12-05 | registration | F-1042 | The checks of ADR 1000 again, unamended | partial only by the wording of how one mutation must be caught | 1064 |
| [1064](../../docs/adr/1064-f1042-registration-m8-run-again-with-caught-defined.md) | 2026-12-05 | registration | F-1042 | One mutation run again, with "caught" defined | done: that mutation caught as defined |  |
| [1079](../../docs/adr/1079-f1123-registration-analysis-setup-file.md) | 2026-12-05 | registration | F-1123 | An analysis set-up file, its reader and its checks | done |  |
| [1153](../../docs/adr/1153-f1160-registration-solid-case-key-for-prism-meshes.md) | 2026-12-16 | registration | F-1160 | The case key that reads prism meshes | done |  |
| [1255](../../docs/adr/1255-f1157-registration-landing-the-type-13-refusal-text.md) | 2026-12-21 | registration, landing | F-1157 | The refusal text for prisms, without its run of spaces | done |  |
| [1279](../../docs/adr/1279-f1120-registration-solid-element-sets-excluded-from-the-model.md) | 2026-12-22 | registration | F-1120 | Element sets excluded from the model | partial: the bits are missed on Gmsh hexahedra |  |
| [1280](../../docs/adr/1280-f1121-registration-a-rigid-element-set-of-the-solid-case.md) | 2026-12-22 | registration | F-1121 | A rigid element set | partial by its own rule | 1284 |
| [1282](../../docs/adr/1282-f1122-registration-a-load-only-element-set.md) | 2026-12-22 | registration | F-1122 | A load-only element set | done |  |
| [1284](../../docs/adr/1284-f1121-registration-adr-1280-checks-run-again-with-the-role-and-the-exclusion.md) | 2026-12-22 | registration, repeat | F-1121 | The rigid set again, with its role and the exclusion | done |  |
| [1285](../../docs/adr/1285-f1122-registration-load-only-with-excluded-and-rigid-sets.md) | 2026-12-22 | registration | F-1122 | Load-only sets beside excluded and rigid sets | done: met in a corrected second run |  |
| [1287](../../docs/adr/1287-f1122-registration-load-only-with-rigid-element-sets.md) | 2026-12-22 | registration | F-1122 | A rigid region that shares load-only elements | done: now refused |  |
| [1288](../../docs/adr/1288-f1040-registration-shell-sections-in-the-solid-case-file.md) | 2026-12-22 | registration | F-1040 | Shell sections in the case file | done |  |
| [1293](../../docs/adr/1293-f1041-registration-ply-results-in-the-solid-case-file.md) | 2026-12-22 | registration | F-1041 | Ply results in the case file | done |  |

## Key numbers and limits

From the ADRs read in full or nearly so:

- **Excluded sets** (ADR 1279): bits equal a hand-made mesh without the set on Hex8, Tet10, Hex20 and a two-block mesh. On a Gmsh file of hexahedra 324 of 351 displacement values and 6 of 6 frequencies differ, by about 1e-13: the mesh conversion starts the cells at the cut from another corner when the cut is a boundary. That is the known miss which keeps F-1120 partial. Its row in the schema and the feature registry waits for the maintainer.
- **Rigid sets** (ADR 1284): the result files are byte-equal to a hand-written table. A stiff elastic region approaches the rigid one at first order: distances 8.264e-3, 8.265e-6 and 7.8e-8 at stiffness ratios of 1e3, 1e6 and 1e9. Without `reference` the reference point is the centre of mass.
- **What a rigid set leaves out:** it carries no stress stiffening. In a rotating, pre-stressed or buckling analysis its rotations therefore differ from the limit of a very stiff body: for a box on springs spinning at 10 rad/s the eigenvalue of the turn about the axis is 1389.47 instead of 1489.45 s^-2, about 7 % less (ADR 1280).
- **Load-only sets** (ADR 1282): a bar with a load-only tip block meets the static solution to 2.7e-14 (limit 1e-9) and the first frequency to 5.2e-6 (691.14543 against 691.14183 Hz, limit 1e-3). The total mass is exact; the lever arm of the removed stiffness is not kept.
- **Together** (ADRs 1285, 1287): 24 of 24 results equal in the corrected run; the first run had stopped after 3 of 24 at an eigensolver tolerance. A rigid region that shares load-only elements ran silently before ADR 1287, without all or part of the rigid set; it is refused now.
- **Shell sections** (ADR 1288): the case equals the library with 0 difference; the flapping strip is within 9.2e-4 and 3.6e-3 of its closed forms (limit 2e-2). One mutation, MU4, survived.
- **Ply results** (ADR 1293): the coupon's stresses within 5.7e-14 and the Tsai-Hill index within 7.5e-14 (limit 1e-10); 22 of 22 refusals, 8 of 8 mutations.

## Open questions

- **Older limits found while checking rigid sets** (ADRs 1280 and 1284): `[transient]` refuses every rigid set; a static run refuses nodal averaging where materials meet; soft supports on a rigid set are refused. Proposed follow-ups: the geometric stiffness of a rigid set, rigid sets in the transient, the static stress where materials meet.
- **Shells** run in static, modal, buckling, pre-stressed and rotating analyses only; the other analyses are refused (F-982 todo, F-983 partial), and so are shells that share nodes with solids ([[doc-solid-case-file]]).
- F-1118 (todo) plans the remaining checks of region participation across flow and solid; the diagnostics that exist (VC260 to VC265) are on [[adr-thread-validate-case-diagnostics]].

## Related

- [[solid-case-file]], [[doc-solid-case-file]], [[structural-solver]], [[rcfd-fem]], [[rcfd-io]], [[roadmap-structural-solver]]
- [[adr-thread-solid-case-analyses-and-materials]], [[adr-thread-structural-case-file-and-fan-blade]], [[adr-thread-structural-beams-shells]]
- [[adr-thread-structural-basic-tier]], [[adr-thread-structural-verification-elements]], [[adr-thread-structural-plan]]
- [[adr-thread-mesh-file-readers]], [[adr-thread-mesh-recipes-and-build-mesh]], [[adr-thread-validate-case-diagnostics]]
