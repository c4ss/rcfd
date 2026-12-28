# ADR 1732: F-1651 registration: a solid case uses the second-order cells of its mesh file, and says when it does not

Status: **REGISTERED 2026-12-28, written before any code of F-1651 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's task of 2026-12-28 and under [the rules](../process/agent-rules.md), version 10. There is no brief; the lead gave the task as a message. Branch `solid-second-order`. Base: 4b0ade3cd (`lead-batch41-1227`, on its way to main).

Size (agent): partial; 2; 0; 0; 300000

Acceptance of the item, as given: (1) a warning, on by default, in the check, the run, the report and the MCP reply when a mesh file holds more nodes than are used, with both counts and what to set; (2) a setting that takes the file's second-order cells as they are, for the single mesh and for each body; (3) checks of volume and skew at the integration points of curved cells, with a located error; (4) what contact, press fit, preload and surface loads do on curved faces, measured against a closed form. The default stays as it is.

**This registration covers part (1) alone.** Parts (2) to (4) are registered by amendments of their own before their code; the item stays partial until then.

## What was read and found

A solid case reads a `.msh` file with the reader of the flow case, which keeps the corner nodes of every volume cell, and converts the result. A file of 10-node tetrahedra is so calculated with 4-node ones and a file of 20- or 27-node hexahedra with 8-node ones, without a word. `mesh.quadratic = true` then puts nodes in the middle of straight edges, also where the file has them on a curved surface.

Other sources do not lose nodes silently: the Exodus and CalculiX readers refuse second-order cells, the native mesh file keeps the solid mesh it was given, and a case with `[shell_sections]` reads through `gmsh_solid`, which keeps the file's mid-edge nodes.

**A setting that takes the file's nodes exists, under a name that does not say so.** `mesh.prisms = true` (ADR 1153) reads through `gmsh_solid::read_file_with_prisms`, which gives Tet10 and Hex20 with the file's nodes as well as wedges. Part (1) names it, because it is the way that works today; part (2) gives the ability a name of its own.

## Design

- **D1, the count.** `gmsh_solid::read_file_linear(path)` gives the mesh of `gmsh::read_file(path)`, by the same call on the same parsed file, and what it left out: the number of distinct nodes of the volume cells, the number of those that are corners, the number of cells of each Gmsh type, and the largest distance of a mid-edge node of a type 11 or 17 cell from the middle of the nearest edge of its cell, over the length of that edge. Nothing is reported for a file whose volume cells are all linear. Nodes of no volume cell (points, curves, surfaces of the geometry) are not counted: they are not part of the solid and a warning of them would be wrong.
- **D2, when it warns.** Without `mesh.quadratic`: whenever something is left out, at `mesh.file`. With `mesh.quadratic = true`: only if a mid-edge node of the file lies more than 1e-6 of its edge from the middle, at `mesh.quadratic`; else the calculation has the file's nodes but for rounding. With `mesh.prisms = true` nothing is left out.
- **D3, the text.** Both counts, how many cells of which kind are calculated as what, and the key to set. Where no key helps (27-node hexahedra, linear and second-order cells in one file) it says so and says which file would work.
- **D4, where.** `SolidSetup` gets `mesh_warnings`, a list of diagnostics (key, line, message). From it: the list `warnings` of the report of every analysis; the error stream of `rcfd solid` and `rcfd solid --check`, and `warnings` of their `--json`; the error stream of `rcfd-solid-run` and the reason of its last event; `warnings` of `solid_check`; and the code `MG008`, severity warning, of `validate_case`. The report of a run that couples a flow with a solid case has it too. A case without such a warning gets no new key anywhere.
- **D5.** No mesh, no result and no exit code changes. No tool list changes.

## Checks

New tests only, run hosted on Windows and Linux. The files are those of F-1039 in `crates/rcfd-io/tests/data` and one 27-node hexahedron written by the test. Counts of nodes, corners and the largest offsets were taken from the files by a script that shares no code with rcfd: `tet10_curved` 225 and 45, 0.0338; `gmsh_tet10` 2128 and 351, 4e-15; `hex20_curved` 141 and 45, 0.0338; `tet10_straight` 225 and 45, 0.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| W1 each of the four files (formats 2.2 and 4.1 where both exist) and the 27-node hexahedron (27 and 8): one warning at `mesh.file`, with its line, both counts and the key or, for the last, that none helps | all | acceptance (1) | all | exact | behaviour |
| W2 `quadratic = true`: a warning at that key for `tet10_curved`, none for `tet10_straight` and `gmsh_tet10` | all | D2; rounding of 17 printed digits is 1e-15, of single precision 1e-7 | 0.034 against 1e-6 against 4e-15 | 3e4; 2e8 | behaviour |
| W3 `prisms = true`: no warning, and the model has the nodes of the file, counted and by the bits of every coordinate | equal | the text of W1 must be true | equal | exact | code verification |
| W4 the mesh without either key: nodes and cells of `from_mesh(gmsh::read_file)` | equal bits | the default stays | equal | exact | unchanged default output |
| W5 linear files (`tet4`, `hex8`, `mixed` with points of its own outside the solid) and a generated box: no warning, no key `warnings` in the report | none | D4 | none | exact | negative control |
| W6 the report of a static, modal, buckling, prestressed, rotating, harmonic, direct harmonic, transient, nonlinear, nonlinear transient and time stepping analysis, of a reduction and of a case with a superelement: the warning once | all | D4 | all | exact | behaviour |
| W7 `rcfd solid`, `--check`, each with and without `--json`: the warning once, exit 0; a linear file: no `warnings` in the reply of `--check` | all | acceptance (1) | all | exact | behaviour |
| W8 `rcfd-solid-run`: error stream, last event, report | all | acceptance (1) | all | exact | behaviour |
| W9 `solid_check`, `solid_run`, `validate_case` (`MG008`, `ok` true); a linear file: neither | all | acceptance (1) | all | exact | behaviour |
| W10 the existing tests, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Planted fault MU1: the count of the nodes in the file takes the corners only; W1 must fail.

Decision: all met: part (1) stands, the item is partial. A miss of any check: part (1) is not merged, no limit changed.

## Not covered

Parts (2) to (4). Second-order files that the flow case reads: its cells have flat faces by construction. `inspect_mesh`, which describes a file and not what a case makes of it.
