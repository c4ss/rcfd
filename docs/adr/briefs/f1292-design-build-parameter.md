# Brief: F-1292 (the lead's message of 2026-12-22)

The lead gave this work by message; the agent filed it here word for word before the registration. The lead gave no size: the fifth value is
the sum of the reading list, which the agent wrote; the others are open.

Branch: f1292-design-build-parameter
Items: F-1292
ADR: 1371
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): not given; not given; not given; not given; 200383

## Goal

/goal Meet that acceptance. It serves the project's goal, a 120 mm axial computer fan designed through this loop, so one registered check is a small fan passage whose build parameters (for example blade angle or chord) are design variables over at least two generations, with a mesh of its own for each candidate, equal to the generator path bit for bit; a candidate whose mesh does not build or fails the mesh checks is recorded as failed by name and never scored; a ledger entry names the recipe and the mesh hash, so that a design can be built again from the ledger alone. Say what happens with disk space for many meshes and what may be cleaned up.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1355-f1101-registration-a-study-over-a-build-parameter.md 22130
- docs/design-loop.md 57384
- crates/rcfd-api/src/study/variant.rs 6886
- crates/rcfd-workspace/src/build/variant.rs 6597
- crates/rcfd-api/src/design/case_eval.rs 13519
- crates/rcfd-workspace/src/design.rs 53079
- crates/rcfd-api/src/design/study_ledger.rs 10688
- crates/rcfd-api/src/design/store.rs 14061

## The message

Its first two paragraphs are about F-1101, F-1254 and the scratch folders of both.

> F-1101 at 52b616a47 is accepted: done, goes into batch 16 after F-1099. F-1254 at be73de692 is in batch 15, whose gate runs; the five digests are with the maintainer.
> Clean up: delete the target folders and scratch copies in f1254-...-scratch and f1101-...-scratch by their literal paths, keeping logs, patches and f1254's held worktree.
> Next, write only: F-1292 "The design loop varies a build parameter", deps F-1101, ADR 1371, branch and worktree f1292-design-build-parameter off your F-1101 tip, with the acceptance of your follow-up in 1355-F-1101.json.
> /goal Meet that acceptance. It serves the project's goal, a 120 mm axial computer fan designed through this loop, so one registered check is a small fan passage whose build parameters (for example blade angle or chord) are design variables over at least two generations, with a mesh of its own for each candidate, equal to the generator path bit for bit; a candidate whose mesh does not build or fails the mesh checks is recorded as failed by name and never scored; a ledger entry names the recipe and the mesh hash, so that a design can be built again from the ledger alone. Say what happens with disk space for many meshes and what may be cleaned up.
> Order: brief filed with my words, registration alone before code, then code, tests with negative controls, mutation patches. No edits of existing tests or goldens; exact text to me if needed. No build until my word. No push.

## The acceptance

From `docs/roadmap/proposals/1355-F-1101.json`, the follow-up `design-loop-build-parameter`:

> Every limit not stated here is registered in the ADR before the run. A parameter target of a design study may be recipe:<mesh>.<param>; each candidate's mesh file is built through the builder interface of F-1101 (study::VariantMeshes) and named in the candidate's case, in process and in the --set entries of its run on the project's runner, which a repeated call adopts as today; a candidate whose mesh is not built is a failed evaluation that names the mesh file and the parameter, and is never run on another mesh; a design study of the cavity over nx on built meshes gives, per candidate, the bits of the same study over mesh.nx on the generator path. Studies without such a target keep their entries, stores and results byte for byte; baseline_hashes.rs and the case and mesh hash tables pass unedited.
