---
type: source
tags: [adr-thread, validate-case, diagnostics, feature-registry, sandbox, mcp]
sources: [adr-thread-feature-registry]
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: validate_case, its codes, the feature registry and the project sandbox

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a, and the row `validate_case` of [docs/mcp-tools.md](../../docs/mcp-tools.md).
**Kind:** ADR thread (registrations with result addenda and lead notes), 28 ADRs, 2026-12-04 to 2026-12-22.
**How read:** [1303](../../docs/adr/1303-f1261-registration-the-solid-case-of-inertia-from-stays-inside-the-project.md) in full except for the ends of its longest lines, and the code table of [1301](../../docs/adr/1301-f1118-registration-checks-of-region-participation.md); the other ADRs by a script-made digest only (its opening, the start of its design, its decision lines, result addenda and lead notes, each cut to a length), so a detail missing here may still be in the ADR.

`validate_case` is a project tool that checks a flow or solid case without running it and without writing anything. It returns the resolved settings, each marked as written in the file, a default or derived, and a list of diagnostics with a code, a severity, the key, and where it can the nearest valid names. `list_features` says what can be switched on and what it needs. Both read one table, the feature registry.

## Current state

- **Done in `docs/roadmap.json`:** `validate_case` (F-1032), the rotor rules (F-1033), the mesh topology codes (F-1079), the rigid-body codes (F-1080), the registry's requirements and conflicts (F-1116), the set-up graph (F-1076), region roles (F-1117), `mesh.exclude` (F-1119), `list_features` (F-1026, F-1114, F-1075).
- **Done once the hosted gate passes** (the roadmap file still says todo): F-1248 (MG007, ADR 1298), F-1118 and F-1250 (VC261 to VC265 and a false VC200, ADR 1301). F-1261 (the sandbox of `inertia_from`, ADR 1303) is not in the roadmap file at all, and part of its row Q1 stays open until the lead enters it.
- **F-1247 (MG004) is done** by the lead note in ADR 1299: the maintainer dropped the clause on coupling surfaces on 2026-12-22. The roadmap file still says todo.
- **F-1111 is partial** (the registry's entries for mesh motion, interfaces and coupling): one requirement of the mixing plane needs an edit of an existing test, and the coupled case is not in the schema.

### The codes

| Code | Severity | Says | ADR |
|---|---|---|---|
| VC100, VC101 | error | the case schema; the semantic checks | 1007, 1018 |
| VC110, VC120 | error | the mesh cannot be built; the simulation cannot be set up | 1007 |
| VC200, VC220 | warning at `boundaries.<name>`, else error | a region the mesh does not have; a region of another kind | 1007 |
| VC210, VC230 | info; warning | a region no feature names; a cyclic pair that does not overlap | 1007 |
| VC240, VC250 | error | a requirement of a switched-on feature fails; two features conflict | 1078 |
| VC260 | error | two features give one region different roles | 1276 |
| VC261 | error | a periodic, interface, mixing-plane, solid or coupling entry whose region is wholly excluded | 1301 |
| VC262 | error | a cyclic pair on a part that an exclusion cuts off from what holds the model | 1301 |
| VC263 | error | a rigid region with no deformable neighbour that nothing holds | 1301 |
| VC264 | error or warning | a solved motion's inertia taken from excluded or load-only elements; warning when only some are | 1301 |
| VC265 | error | a boundary entry or a source on an excluded zone | 1301 |
| VS100, VS110 | error | the solid case cannot be read; cannot be built | 1007 |
| MG002 | error | a named region with no members | 1082 |
| MG003 | error | a separate piece of the mesh with no pressure reference of its own | 1082 |
| MG004 | error | shells of one section with inconsistent normals | 1299 |
| MG005 | error | an element set whose skin is not a closed surface | 1082 |
| MG006 | warning | duplicated nodes | 1082 |
| MG007 | error | how many cells of a refused mesh file are faulty, and the first five | 1298 |
| SD001, SD101, SD102 | error, warning, warning | a free rigid motion of a part; free modes not declared by `analysis.free_free`; a part nothing touches | 1252 |
| RP101 | error | no length unit known, or an extent outside 1e-3 m to 1e3 m, without `mesh.scale` | 1083 |
| RP102 to RP105 | warning | rotation axis or sign not written; a speed that looks like rpm read as rad/s (tip speed above 102 m/s); a uniform vector off a sector's axis; a sliding step over 5 degrees | 1083 |

The setup rules of F-240 keep their own ids (`SV...`, `MT101`). Codes for motions (MO, F-1077) and for coupling (CP, F-1078) are planned in ADR 0941 and are todo.

- **The set-up graph.** The reply has `setup_graph`: regions, motions, connectors, techniques, pairs and linked solid cases as nodes, and what moves, drives, loads, joins or couples them as edges. It equals the expected graph on 26 of 26 seeded cases (ADR 1272). A graph that does not fit the page is cut from the end and says how much is `omitted`.
- **Region roles.** One function gives each region its role: `fluid`, `solid`, `porous` or `excluded` in a flow case, `deformable`, `rigid`, `excluded` or `load_only` in a solid case. `validate_case` and `inspect_mesh` both show it (ADR 1276).
- **Leaving a zone out of the flow.** `[mesh.exclude] zones` removes the cells before the run and makes the cut faces a wall patch with the zone's name. It is refused together with sliding, overset, adaptation, `dynamic_mesh` and co-simulation (ADR 1281).

### What the project sandbox covers

- **In `validate_case` and in a run with a sandbox set:** ADR 1303 closes `motions.<n>.inertia_from.solid_case` and, in that solid case, `mesh.file` and `superelements.<n>.file`. Before it, six of nine seeded cases ran with a file from outside the project, and one error text quoted a word of the refused file. Now 9 of 9 are refused with VC120 (in the service, 1003) at the key, with no content of the file.
- **How a path is judged:** by where it leads. `..` is allowed while it stays inside, a link is judged by its target, and network and device paths are refused by name.
- **A project run has no sandbox.** `start_run` starts the process `rcfd run`, "which sets no sandbox for any key" (ADR 1303). So a key that `validate_case` refuses for leading outside is not refused by the run itself. A follow-up item is proposed.
- **Three writes are open:** `solid_run` does not check `mass_properties.file`, `random_vibration.table` and `random_vibration.stress_table`. A follow-up item is proposed.
- **Also open:** a link inside the folder of a mesh recipe is followed; `restart.from` and `restart.source_case` are not checked in the library.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0989](../../docs/adr/0989-f1026-registration-list-features-catalogue-of-region-features.md) | 2026-12-04 | registration | F-1026 | `list_features` | partial (two amendments) | 0995, 0997 |
| [0995](../../docs/adr/0995-f1026-registration-adr-0989-checks-run-again-after-build-mesh.md) | 2026-12-04 | registration (re-run) | F-1026 | ADR 0989 run again | partial (one set-up miss) | 0997 |
| [0997](../../docs/adr/0997-f1026-registration-adr-0995-checks-run-again-unamended.md) | 2026-12-05 | registration (re-run) | F-1026 | ADR 0995 run again | done; 36 entries |  |
| [1007](../../docs/adr/1007-f1032-registration-validate-case-resolved-spec-and-coded-diagnostics.md) | 2026-12-05 | registration | F-1032 | `validate_case` | partial: four seeds were refused by the case read first | 1018 |
| [1018](../../docs/adr/1018-f1032-registration-validate-case-checks-with-corrected-seeds.md) | 2026-12-05 | registration (re-run) | F-1032 | ADR 1007 with corrected seeds | done; 18 of 18 seeded pairs |  |
| [1055](../../docs/adr/1055-f1114-registration-list-features-returns-every-registry-feature.md) | 2026-12-05 | registration | F-1114 | `list_features` from the whole registry | see 1059 | 1059 |
| [1059](../../docs/adr/1059-f1114-registration-adr-1055-checks-run-again-unamended.md) | 2026-12-05 | registration (re-run) | F-1114 | ADR 1055 run again | done; 69 features | 1254 |
| [1254](../../docs/adr/1254-f1114-registration-list-features-landing-on-todays-main.md) | 2026-12-21 | registration (landing) | F-1114 | The same on today's main | done |  |
| [1077](../../docs/adr/1077-f1079-registration-validate-case-mesh-topology.md) | 2026-12-05 | registration | F-1079 | MG002, MG003, MG005, MG006 | partial: three expectations were wrong | 1082 |
| [1082](../../docs/adr/1082-f1079-registration-mesh-topology-checks-with-corrected-expectations.md) | 2026-12-05 | registration (re-run) | F-1079 | ADR 1077 with corrected expectations | done | 1251 |
| [1251](../../docs/adr/1251-f1079-registration-landing-of-the-mesh-topology-diagnostics.md) | 2026-12-21 | registration (landing) | F-1079 | The same on today's main | done; 9 of 9 mutations caught |  |
| [1078](../../docs/adr/1078-f1116-registration-validate-case-feature-rules.md) | 2026-12-05 | registration | F-1116 | VC240 and VC250 from the registry | done; 14 of 14 seeded pairs |  |
| [1083](../../docs/adr/1083-f1033-registration-rotor-plausibility-rules.md) | 2026-12-05 | registration | F-1033 | RP101 to RP105 | partial: one mutation not caught | 1089 |
| [1089](../../docs/adr/1089-f1033-registration-mu4-with-a-seed-that-separates-it.md) | 2026-12-05 | registration (re-run) | F-1033 | A seed that separates it | done |  |
| [1084](../../docs/adr/1084-f1080-registration-solid-rigid-modes-diagnostic.md) | 2026-12-05 | registration | F-1080 | SD001, SD101, SD102 | stopped before code for the maintainer's answer | 1252 |
| [1252](../../docs/adr/1252-f1080-registration-solid-rigid-modes-diagnostic-on-todays-main.md) | 2026-12-21 | registration (landing) | F-1080 | ADR 1084 on today's main | done; 7 of 7 mutations caught |  |
| [1261](../../docs/adr/1261-f1076-registration-setup-graph-in-validate-case.md) | 2026-12-21 | registration | F-1076 | The set-up graph | done as proposed, after two corrections of the code | 1267, 1272 |
| [1267](../../docs/adr/1267-f1076-registration-set-up-graph-one-run-on-the-merged-code.md) | 2026-12-21 | registration (re-run) | F-1076 | One run on the merged code | partial: two existing tests failed on a seed of F-1080 | 1272 |
| [1272](../../docs/adr/1272-f1076-registration-set-up-graph-one-run-on-the-fixed-base.md) | 2026-12-21 | registration (re-run) | F-1076 | One run on the fixed base | done |  |
| [1266](../../docs/adr/1266-f1111-registration-registry-mesh-motion-interfaces-and-coupling.md) | 2026-12-21 | registration | F-1111 | Mesh motion, interfaces and coupling in the registry | partial; 135 conditions, 270 of 270 seeds |  |
| [1275](../../docs/adr/1275-f1075-registration-motions-connectors-and-techniques-in-list-features.md) | 2026-12-21 | registration | F-1075 | Motions, connectors and techniques in `list_features` | partial (a lint in the new test) | 1277 |
| [1277](../../docs/adr/1277-f1075-registration-adr-1275-checks-run-again-unamended.md) | 2026-12-21 | registration (re-run) | F-1075 | ADR 1275 run again | done |  |
| [1276](../../docs/adr/1276-f1117-registration-region-roles-per-physics.md) | 2026-12-21 | registration | F-1117 | Region roles, VC260 | done; 209 regions, 0 differences |  |
| [1281](../../docs/adr/1281-f1119-registration-flow-zone-excluded.md) | 2026-12-22 | registration | F-1119 | `mesh.exclude` | done (lead note); the reduced box equals the box built without the zone |  |
| [1298](../../docs/adr/1298-f1248-registration-validate-case-counts-every-faulty-cell.md) | 2026-12-22 | registration | F-1248 | MG007 | done by its rule; roadmap still todo |  |
| [1299](../../docs/adr/1299-f1247-registration-shell-normals-in-validate-case.md) | 2026-12-22 | registration | F-1247 | MG004 | done (lead note, after the maintainer dropped a clause) |  |
| [1301](../../docs/adr/1301-f1118-registration-checks-of-region-participation.md) | 2026-12-22 | registration | F-1118, F-1250 | VC261 to VC265; a false VC200 at `rotor_walls` | done by its rule; 17 of 17 seeds, 0 of 17 counterparts |  |
| [1303](../../docs/adr/1303-f1261-registration-the-solid-case-of-inertia-from-stays-inside-the-project.md) | 2026-12-22 | registration | F-1261 | The solid case of `inertia_from` stays inside the project | every row met but part of Q1 |  |

## Key numbers and limits

- **No false alarms on the shipped cases:** the 13 examples and the 16 generator meshes give no MG code (ADR 1251), and no new error from `validate_case` that `rcfd validate` does not also give (ADR 1018).
- **Pages** stay under 36 000 bytes; the largest measured is 35 999 (ADR 1272).
- **`list_features`** gives 73 features at ADR 1277, with the motion kinds, seven connector types and three techniques on the first page.

> [!warning] Contradiction — codes the tool description does not name
> `docs/mcp-tools.md` and the `validate_case` tool description do not name MG004, VC240, VC250 or VC261 to VC265, and the tool description does not name MG007 (the page does). ADRs 1298, 1299 and 1301 hold these texts back because they change a golden file that waits for the maintainer.

## Open questions

- F-1034 (todo): binding a case revision to its validation, so that `start_run` needs a clean check.
- F-1077, F-1078 (todo): the MO and CP codes.
- The two follow-ups of ADR 1303: files `solid_run` writes, and a sandbox for project runs.
- ADR 1301 leaves it to the lead that coupling pairs are checked only in a set-up file's own check, which `validate_case` does not call.

## Related

- [[adr-thread-feature-registry]]: the registry of features, their regions, settings and conditions.
- [[doc-mcp-tools]], [[adr-thread-mcp-tools]], [[mcp]], [[rcfd-mcp]], [[located-error]], [[rcfd-api]]
- [[adr-thread-mesh-recipes-and-build-mesh]], [[adr-thread-mesh-file-readers]], [[adr-thread-solved-motion-and-connectors]]
- [[case-file]], [[doc-case-schema]], [[setup-rules]], [[solid-case-file]], [[adr-thread-structural-case-file-and-fan-blade]], [[adr-thread-studio-engine-entry-points]]
- [[roadmap-claude-and-the-mcp-server]]
