# ADR 1339: F-1024 registration: dropped elements counted for the Fluent, CGNS and Exodus II readers

Status: **REGISTERED 2026-12-22, written before any code of this ADR and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/audit-gaps-1222.md` ([the brief](briefs/audit-gaps-1222.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `audit-gaps-1222`, base 7e7b98342, scratch folder
`E:/projects/cfd/w49i-work/audit-gaps-scratch`.

Size (agent): done; 0; 0; 0; 90000

## What is missing

F-1024 asks that `import_mesh` gives a warning for "every element the reader dropped (counted)" and names no format.
[ADR 0990](0990-f1024-registration-import-mesh-length-unit-sidecar-and-warnings.md) counts them for Gmsh files (question 1, option (a)); this ADR does what its option (b) asked, for the
formats `import_mesh` reads today, CGNS included (F-1232 came later).

## What each reader does (read in the code, before this text)

| Reader | Elements it cannot use | So |
|---|---|---|
| Fluent | a face with no cell on either side: refused in a boundary zone, **dropped in silence** in an interior zone. Cells that section 12 declares beyond the last cell a face names: **dropped in silence** | counted |
| CGNS | BAR, NODE and higher-order types: refused. A face element that is a face of no cell and that no `BC_t` names: **dropped in silence** | counted |
| Exodus II | an element block of another type: refused. Edge blocks and face blocks (`num_ed_blk`, `num_fa_blk`): only their variables are named in a note | counted |
| CalculiX | every `*ELEMENT` type it does not read, and a 2D element on no face: refused | shown by a check |
| OpenFOAM | a polyMesh holds faces and cells only; faces that no patch covers: to be refused (not yet seen run) | shown by a check |

Nodes used by no element are not elements; they keep their notes.

## Design

**D1.** Each of the three readers gives its counts, by kind, beside the mesh: a new field `dropped` in the Fluent and Exodus reports, and new functions that return the counts for CGNS and
for the `.msh` family. The existing functions keep their signatures, meshes, notes and errors.

**D2.** `import_mesh` adds the warning code ADR 0990 has, `dropped_elements`, with `elements`, `by_type` and `message`; `type` is a word for these formats (Gmsh keeps its number).
It goes into the result and the sidecar, as the others do. It appears only when the count is above zero, so the output for a file without dropped elements does not change.

## Checks

New test files `crates/rcfd-workspace/tests/dropped_elements_f1024.rs` and, for Exodus II, one new sample made by a new script beside the others.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| D-F | Fluent, a sample with 2 faces on no cell in an interior zone and 3 cells no face names: the warning in the result and in the sidecar | exactly 2 and 3, 5 in all | the acceptance | holds | exact | code verification |
| D-C | CGNS, 1 TRI_3 and 1 QUAD_4 on no cell face, and 1 QUAD_4 that is a cell face | exactly 2 | the acceptance | holds | exact | code verification |
| D-E | Exodus II, 3 edge-block and 2 face-block elements | exactly 3 and 2, 5 in all | the acceptance | holds | exact | code verification |
| K | the same three files without the dropped elements: no such warning, and the same mesh (`content_hash`) as with them | as stated | D1, D2 | holds | exact | code verification |
| R | refusals, each an error that names the element or the type, nothing written: CalculiX B31, T3D2, C3D10, C3D20, S6, MASS and an S4 on no face; Exodus II SPHERE, BAR2, SHELL4, WEDGE6; CGNS BAR_2 and NODE; Fluent a wall face on no cell; OpenFOAM a face covered by no patch | 15 of 15 | the gap ("refuses instead of dropping") | 14 or 15 | none | code verification |
| U | `import_mesh` on every sample of `crates/rcfd-io/tests/data` that it accepts: result and sidecar on the base code against this code | equal byte for byte | the lead: additive | equal | exact | unchanged default output |
| G | goldens that hold an `import_mesh` result or its schema: named, and their tests run | none edited, all pass | the lead | pass | exact | unchanged default output |
| X | the existing tests `import_units_f1024`, `calculix_import_f1037`, `exodus_import_f1036`, `cgns_import_f1232` and those of `rcfd-io`, unedited | pass | defaults | pass | exact | unchanged default output |
| M1 | mutation: the Fluent count of faces left out, committed as `dropped_elements_f1024.mutation.patch` | D-F fails | the rules | caught | exact | code verification |
| M2 | mutation in the scratch folder: CGNS counts every face element | D-C fails | the rules | caught | exact | code verification |
| Q | `rustfmt --check`, clippy of both crates with `-D warnings`, `docs_site`, `process_report.py --check` | clean but for generated pages | the rules | clean | exact | code verification |

**Decision rule.** F-1024 is done if every row but Q holds. If a reader in row R turns out to drop instead of refuse, the row is missed and recorded; a count is then added only by an amendment.

**Not covered**: elements in a file that a CalculiX deck names with `*INCLUDE` (the reader notes the keyword and does not open the file, so it has no count); `inspect_mesh` and `rcfd convert`,
which give no warnings; zones and sets that could not be read.
