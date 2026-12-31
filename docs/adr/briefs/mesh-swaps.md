# Brief: F-1509, a run changes to another mesh on the way (lead, 2026-12-27)

Branch: mesh-swaps
Items: F-1509
ADR: 1673
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 138614

The lead gave this work as a message; the agent filed it here. The reading list and its sum are the agent's.

## Goal

/goal F-1509 is registered and its first part compiles on a branch.

## Reading list

- AGENTS.md 1851
- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- docs/adr/0213-f257-registration-prism-layering-and-incompressible-layering.md 37941
- docs/adr/0215-f247-registration-local-remeshing-on-unstructured-tetrahedral-meshes.md 45467
- crates/rcfd-fv/src/pimple/moving.rs 33864

Beyond these: the item and ADR 1661 on the branch engine-example-plan, ADR 1666 on moving-mesh-field-store, the diff of several-wall-motions (F-1554), and the parts of `remesh.rs`, `compressible.rs`, `varden.rs` and `crates/rcfd-post/src/remap.rs` named in the ADR.

## Task

> F-1509 (a run changes to another mesh on the way, and a gap between walls can close), ADR 1673. New local branch mesh-swaps on top of vd-moving-mesh, not pushed until 1524 is in main. Registration first: overlap remap for tetrahedra and other convex cells (pieces: the overlap volume in crates/rcfd-mesh/src/remesh.rs, the exchange of mesh and state in compressible.rs), how the face flux is made divergence-free (mass-consistent) after a change, what conserved quantities and orders are held, how the closed gap is told apart from a mesh error, how the time levels are treated, which solvers take it first. If it is more than two pull requests, split it: first the change of mesh, then the closing gap. Hosted tests only, no edits of existing tests, goldens, mutation patches or baseline_hashes.rs, no new tool. Another agent (branch moving-mesh-field-store) changes the field store so that it can hold a later change of mesh: read its ADR 1666 when it is there. Hand back when the registration is committed and the first part compiles, at most 200 words.
