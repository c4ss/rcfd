# Brief: F-1101 (the lead's message of 2026-12-22)

The lead gave this work by message; the agent filed it here word for word before the registration. The lead gave no size: the fifth value is
the sum of the reading list, which the agent wrote; the others are open.

Branch: f1101-study-build-parameter
Items: F-1101
ADR: 1355
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): not given; not given; not given; not given; 108028

## Goal

/goal Read the item's full acceptance in docs/roadmap.json and meet it: a study names recipe:<mesh>.<param> as a variable, each variant builds its mesh file through build_mesh and names it, and studies without such a variable keep their bytes. Failed builds of a variant must be reported by name and never reuse another variant's mesh; check that with a negative control.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1343-f1099-registration-refine-coarse-pre-solve-and-cell-estimates-from-the-build-recipe.md 23902
- docs/studies.md 3798
- crates/rcfd-api/src/study.rs 33507
- crates/rcfd-workspace/src/build.rs 24445
- crates/rcfd-workspace/src/build/refined.rs 6337

## The message

Its first paragraph is about F-1254 (ADR 1352).

> F-1254 is accepted as written; the held key branch with the "schema less the three keys equals today's" check is the right form. I ask the maintainer for the five digests once your run has the new values and the scratch copy has proven them. Note in the ADR that part B of ADR 1307 (f1307-held-main-keys), if approved, may move the same digests: whichever lands second records its values on top of the first, and says so. You are in the build queue behind F-1284 and F-1260; I give the word.
> Next, write only: F-1101 "Parameter studies and design variants that vary a build parameter rebuild the mesh file per variant", ADR 1355, branch and worktree f1101-study-build-parameter off be2bcb4f1 with f1099-refine-built-mesh ea92c45a3 merged first (--no-ff; that branch rebuilds a mesh from its recipe, reuse its code instead of a second path).
> /goal Read the item's full acceptance in docs/roadmap.json and meet it: a study names recipe:<mesh>.<param> as a variable, each variant builds its mesh file through build_mesh and names it, and studies without such a variable keep their bytes. Failed builds of a variant must be reported by name and never reuse another variant's mesh; check that with a negative control.
> Order: brief filed with my words, registration alone before code, then code, tests, mutation patches. Do not compile or run. No edits of existing tests, goldens or baseline_hashes; name any you would need. No push.
