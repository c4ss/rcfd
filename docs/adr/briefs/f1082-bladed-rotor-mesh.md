# Brief: F-1082 (lead, 2026-12-24)

Branch: f1082-bladed-rotor-mesh
Items: F-1082
ADR: 1489
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 168315

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's and holds the documents; the agent also read parts of `crates/rcfd-workspace/src/build.rs`, `build/fan.rs`, `meshes.rs`, `crates/rcfd-mesh/src/fan.rs`, `fan_mesh.rs`, `sliding_periodic.rs`, `crates/rcfd-api/src/mesh_interfaces.rs`, `crates/rcfd-io/src/openfoam.rs` and of the tests of F-1069, F-1092 and F-1158, and the bullets on this item in ADR 0942.

## Goal

/goal build_mesh builds a bladed rotor head, full or one passage, with named regions and a sidecar, and a case on that file and on its re-imported copy give the same results.

## Reading list

- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/0941-solved-region-motion-connectors-and-setup-diagnostics-scoping-record.md 54525
- docs/adr/1253-f1096-registration-axial-fan-passage-recipe-landed-on-main.md 30501
- docs/adr/1231-f1092-registration-sector-sliding-on-a-named-interface-pair.md 31401
- docs/adr/0065-wave32a-fan-geometry-mesh.md 17335

## Task

> Next item: F-1082, ADR 1489: "A mesh-build tool for a bladed rotor head that writes a region-annotated mesh into the project, imported like any other mesh"; read the whole entry, notes and dependencies in docs/roadmap.json (F-1031 is partial: say whether its open point touches you), ADRs 0941 and 0942, and any earlier work (git log --all --grep F-1082). It is built on build_mesh (F-1088); check early what the existing axial fan recipe (F-1096) already gives and reuse it instead of writing a second blade mesher. The same K0 test counts the families: do not edit it, prepare the exact text on top of your item 65 text and ask. The tools-list golden may gain only added entries or fields (additive golden edits are pre-approved); Studio inventory rows may be added.
> Rules: brief and registration alone first, every limit and mesh quality limit registered before its run; clean-room; defaults keep their bits; no edit of an existing test, golden or mutation patch; a miss stays on record; all patches checked; at least two mutations; proposal JSON; hand-back with tip and what is not proven.
> New branch f1082-bladed-rotor-mesh in a new worktree from lead-batch20-1223 (if the name exists, add -2); if you need F-1093's code, say so before you stack on it. Locally at most 1 build job and 2 test threads while the machine is above 70 %; heavy runs on a hosted gate branch of your own, at most 2 jobs at a time. No push to main.
