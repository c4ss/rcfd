# ADR 1832: F-1776 registration: a warning for a surface that lost faces to another group of the file

Status: **REGISTERED 2027-01-01, written before any code of F-1776 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 9900b228d of main.

Size (agent): done; 0; 0; 0; 60000

Read: `common.rs` and `gmsh.rs` of `rcfd-io`, `solid_case.rs` and `sim.rs` of `rcfd-api`, `convert.rs` of `rcfd-fem`.

## The problem

A mesh file may put a face into several surface groups. In rcfd a face outside is in one patch. `build_mesh_keeping` gives it to the group whose first face comes first in the file; every later group goes without it, and nobody is told. Example, a box: `inlet` has the sides x = 0, x = 1 and y = 0, `outer` the sides y = 0 and y = 1. With `inlet` first, `outer` is the side y = 1 alone. A pressure on `outer` then acts on half the area the file says, a force on `outer` is that of half the surface, and the run ends without a word. A group that loses all its faces does not exist, which shows only if the case names it.

The readers of Gmsh, CalculiX and Exodus files all go through this function.

## Design

- **D1.** `build_mesh_keeping` counts, for each group, the outside faces it lost and the groups that have them. The mesh is the same to the last bit.
- **D2.** The count comes with the mesh through the readers' reports, as their notes do. No existing function changes its result; those who ask get more.
- **D3, the warning**, one line for each group that lost faces: the name of the set, how many faces it has and how many it lacks, and the groups that took them with their numbers. Example: `surface 'outer' of box.msh has 32 of its 64 faces: 32 are in 'inlet', which comes first in the file`.
- **D4, where.** In `rcfd check` and in the `warnings` of the report, for solid and flow cases, and in the notes of `import_mesh`. If the case names the set, the line also gives the key that does. All groups are told, named or not, because a set that lacks faces can also be read from the picture.
- **D5.** A face that is twice in the same group is no loss. A face between cells is not counted: it can be in several groups today.
- **D6.** No tool text, schema or key changes. An existing test whose golden text holds the whole report is not expected to change, since no mesh file of the repository has such a face (check C); if one does, the lead is asked.

## Checks

New test files `lost_faces_f1776.rs` in `rcfd-io` and `rcfd-api`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A the box of the example as Gmsh 4.1, as Gmsh 2.2 with the face listed once for each group, and as an Exodus file with two side sets: group, numbers and takers | exact: 32 of 64, 32 in `inlet` | the file | exact | exact | code verification |
| B a group that lost all faces; one that lost faces to two groups; a face twice in one group | told with 0 faces; both takers with their numbers; not told | D3, D5 | exact | exact | code verification |
| C every mesh file in the tests of the repository: groups told | none | counted by hand for the 28 files of Gmsh 4.1: none | 0 | exact | unchanged result |
| D a solid and a flow case on the box, against the code before: fields and report | equal to the last bit but for the warning | D1 | exact | exact | unchanged result |
| E the same cases with `rcfd check` | the line of D3, with the key that names `outer` | D4 | met | exact | code verification |
| F every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Planted faults: the taker is the group itself (A must fail); a face twice in one group counts as lost (B must fail).

**Decision rule.** Done when A to F hold on every system the pull request runs on and the faults are caught; partial otherwise.

## The second part: a question to the maintainer

Should a set have all the faces that the file gives it? Solid cases could do it, because a surface set there is a list of faces and a face can be in several. In the example a pressure on `outer` would then act on twice the area as today. That is what the file says, but it changes the result of a case that runs today without a change in the case. A flow case cannot do it: a face there has one boundary condition.

Recommended: the warning first. Then, if the maintainer agrees, the full reading for solid cases. Nothing of it is built here.

## Not covered

- Fluent and CGNS files, where a face is in one zone by the format or by their own readers.
- Sets of nodes or cells.

For the lead: roadmap entries

- F-1776: proposal `docs/roadmap/proposals/1832-F-1776.json`, with the first code.
