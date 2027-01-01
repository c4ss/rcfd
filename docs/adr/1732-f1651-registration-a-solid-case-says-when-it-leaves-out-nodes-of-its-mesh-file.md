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

## Amendment 1 (2026-12-28): part (2) for the single mesh and part (3), registered before their code

At the lead's word. The hosted runs of part (1) were waiting in the queue and had given no result when this was written.

Size (agent): partial; 1; 0; 1; 100000

- **A1, the key.** `mesh.element_order = "linear"` (the default, what a case does today) or `"file"`: the cells of a `.msh` are taken as the file has them, linear, 10-node tetrahedra, 20-node hexahedra, 6- or 15-node prisms, with the nodes of the file. It is the reader of `mesh.prisms = true`, which keeps working as it is. Read from the raw file outside the schema, as `mesh.prisms`, so no digest changes. Refused, at the key: another value; a source other than a `.msh` file; `mesh.quadratic` or `mesh.prisms` beside `"file"`, since one of the two would be without effect. It works with `[shell_sections]`, whose reader keeps the nodes already.
- **A2, the texts of part (1)** name this key instead of `mesh.prisms = true`. The two assertions of W1 that look for the old text change with it; they are not on main.
- **A3, the measure.** At a point of a cell let `T = J W^-1`, `J` the Jacobian of the map and `W` that of the ideal cell (the regular tetrahedron; the cube; the prism over an equilateral triangle, as high as its side). `q = 3 (det T)^(2/3) / |T|^2` with the sum of squares of the entries: with the singular values `s` of `T` it is the geometric over the arithmetic mean of `s^2`, so 1 for a scaled and turned ideal cell, 0 for a flat one, and it does not depend on the numbering of a tetrahedron. The *shape kept* by the curving is `q` of the cell over `q` of the same cell with straight edges, at the same point; 1 for a straight cell however thin it is, 0 where `det J <= 0`. Of each second-order cell the smallest value over the points of its stiffness and its mass rule counts.
- **A4, what follows.** At a point with `det J <= 0`: an error at `mesh.file`, with the number of such cells, the first one, its element sets, the position of the point and `det J`. Such a mesh ended until now in the solve, with a message that names no cell. Shape kept below 0.1: the same error with `element_order = "file"`; with `mesh.prisms = true`, which must keep working, a warning. Below 0.5: a warning, by the ways of D4 and as `MG008`. The library refuses a mesh with `det J <= 0` at a node already (ADR 0271); its message now also has the position of the cell and says that the nodes of the file fold it.
- **A5, the values 0.1 and 0.5** are choices of this record, from numbers of a script that shares no code with rcfd: a tetrahedron with one edge on an arc of 45, 90 and 110 degrees keeps at least 0.84, 0.57 and 0.40 (three shapes of tetrahedron, arc to either side), and at 110 the worst one folds at a node. Four cells round a circle are the coarsest anyone uses, so a mesh above that gets no warning.
- **A6.** The check applies to cells read from a `.msh`. It covers the curving alone; a straight cell of a bad shape is as bad with linear cells.

**Should the default change?** No solid case of the repository would change: of its `.msh` files only those of F-1039 and F-1042 have second-order cells, and the one case on such a file sets `mesh.prisms = true`. It would change every result of a user's case on a second-order file, which now warns. That is the maintainer's to decide; this record keeps the default.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| K1 `element_order = "file"` on the files of W1, `tet4`, `hex8`, `wedge6` and `wedge15_curved`: nodes and cells of `mesh.prisms = true`; no warning | equal bits | A1 | equal | exact | code verification |
| K2 `element_order = "linear"`: the mesh and the warning of a case without the key | equal | A1 | equal | exact | unchanged default output |
| K3 the refusals of A1, each at its key with its line | all | A1 | all | exact | input refusal |
| G1 a quarter ring, radii 1 and 2, 8 cells round the quarter, Hex20 and Tet10, edges on the arcs: volume against `pi (b^2 - a^2) h / 4` | 1e-5 | the area under a parabola through three points of the arc, by hand: 3.4e-6 | 3.4e-6 | 3 | closed form |
| N1 the same Tet10 file with `quadratic = true`: volume error | above 5e-3 | `1 - sin(d)/d`, d = 11.25 degrees: 6.4e-3 | 6.4e-3 | 1.3 | negative control |
| G2 the ring under internal pressure on its curved bore, ends held, nu 0.3: mean radial displacement of the bore nodes against `p a (1 + nu) ((1 - 2 nu) a^2 + b^2) / (E (b^2 - a^2))` | 0.3 % | second-order cells, 4 through the wall | 0.05 % | 6 | closed form |
| Q1 a tetrahedron with `det J > 0` at all nodes and `< 0` at a point of the stiffness rule, and one at a point of the mass rule alone: error at `mesh.file` with the cell and position, with either key | all | A4 | -0.023; -0.079 | exact | input refusal |
| Q2 shape kept 0.0305 (script): error with `element_order`, warning with `prisms`; 0.4667: warning; 0.5874: nothing | all | A4 | all | exact | input refusal |
| Q3 the measure of the library against the script on the five cells of Q1 and Q2 | 1e-9 | same formula, two codes | 1e-14 | 1e5 | code verification |
| Q4 straight cells, one of them 100 times as long as thick, turned and moved: shape kept 1 | 1e-12 | A3 | 1e-15 | 1e3 | code verification |
| Q5 a cell folded at a node: error with position | all | A4 | all | exact | input refusal |

Planted fault MU2: the check looks at the first point of each rule only; Q1 must fail.

Decision: all met: part (2) for the single mesh and part (3) stand. A miss of G1, K1, K2, Q1 or Q3: not merged. A miss of another: an ignored `*_known_miss`, named.

## Amendment 2 (2026-12-28): part (2) for `[bodies]`, and part (4), registered before their code

Branch `second-order-bodies`, on `contact-friction` 103924cac with part (1) to (3) merged. No run of any part had given a result when this was written.

Size (agent): done; 1; 0; 1; 100000

- **B1, the key.** `[bodies.<name>] element_order` with the values, the meaning, the checks and the refusals of A1 to A4. It stands in the schema of these tables, which is outside the schema of the file. `prisms` is not added there. The warnings of parts (1) and (3) name the table of the body and its key.
- **B2, what the contact does with a curved face.** Read in the code (ADR 0540, 0551): the contactor's points lie on the face with all its nodes, and the point opposite is the closest one on the curved face of the other body. So the geometry follows the arcs, and with corners alone or `mesh.quadratic` the contact is between the facets. The checks measure it. No file of the contact changes.
- **B3, preloads.** The surfaces between elements that `[preloads.<name>] surface` names (ADR 1697) are taken from the file by the new reader too, only in a case with `[preloads]`, for `[mesh]` (either key) and for bodies.
- **B4, not covered.** Contact on the faces of prisms, which the library refuses with the kind of the element. A tie on curved faces is measured here (T1); its integration is over the plane of each face.

**The fit.** The radii and materials of ADR 1677 (0.02, 0.04 and 0.07 m; shaft E 210 GPa, nu 0.3; ring 70 GPa, 0.33; width 5 mm, ends free: plane stress), quarters, but coarse and not matching: 8 cells round the quarter of the shaft and 10 round that of the ring, so that the facets stand up to `r (1 - cos d)` = 0.19 mm off the arc, ten times the interference of 0.02 mm. The second-order edge is off the arc by `r c^2 t^2 (1 - t^2) / 2` with `c = 1 - cos d`: 0.12 um at most and 0.06 um on average for the shaft, 0.05 and 0.03 um for the ring. Closed forms: with `S = (b^2 + a^2)/(b^2 - a^2)/E_s - nu_s/E_s` and `R` the like of the ring with `+ nu_r`, the pressure is `p = i / (b (S + R))` for an interference `i`. A pressure `q` in the bore of the shaft moves its rim out by `u = 2 q a^2 b / (E_s (b^2 - a^2))`; for a clearance `g` the gap is `g - u` while that is positive, and the pressure that of `i = u - g` after.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| C1 interference 0.02 mm, `element_order = "file"`: mean pressure; Tet10 in one file, Tet10 as bodies, Hex20 as bodies | 1 % | half that of P1 of ADR 1677 | 0.2 % from the arcs | 5 | closed form |
| C2 Tet10 in one file against bodies: normal force | 1e-6 | same problem, other numbering | 1e-9 | 1e3 | code verification |
| N2 C1 with `quadratic = true`: mean pressure off, or refused as not converged | above 20 % | mean facet error -0.05 mm against 0.02 mm | above 100 % | 5 | negative control |
| C3 clearance 0.02 mm in the radii of the files, `q` = 100 MPa: every nodal gap against 7.3 um; no force | 0.4 um; 0 | the arcs: 0.17 um at most | 0.2 um | 2 | closed form |
| C4 the same at 300 MPa: mean pressure | 2 % | that of P1 | 0.4 % | 5 | closed form |
| N3 C3 with `quadratic = true`: largest gap error, or refused | above 10 um | the facets | 100 um | 10 | negative control |
| C5 the fit of P3 of ADR 1677 (32 cells round the quarter, both bodies) with `element_order = "file"`: every nodal pressure | 5 % | limit of P3, missed there by the facets at 7.4 % | 1.6 % (its study with arcs) | 3 | closed form |
| D1 a hollow bolt (radii 10 and 20 mm, 8 cells round the quarter) between fixed ends, preload 10 kN on the surface between its halves: area of the section, shortening `P L / (E A)`; `[mesh]` with either key, and as a body; and with a plane | 1e-5 | the arcs, 3.4e-6 (G1) | 3.4e-6 | 3 | closed form |
| N4 D1 with `quadratic = true`: area off | above 5e-3 | N1 | 6.4e-3 | 1.3 | negative control |
| T1 the ring of G2 cut at radius 1.5 into two with 8 and 10 cells round the quarter, tied: mean displacement of the bore | 1 % | tolerance of a tie on round faces, no published one | 0.3 % | 3 | closed form |
| K4 one body with `element_order = "file"` against `[mesh]`: nodes and cells | equal bits | B1 | equal | exact | code verification |
| K5 refusals at `bodies.<name>.element_order`: a box, another value, an Exodus file, `quadratic` beside it; a folded cell at `bodies.<name>.file`; the warning of part (1) at `bodies.<name>.file` with the key of the body in its text | all | B1 | all | exact | input refusal |

Planted fault MU3: the key of a body is not looked at when its file is read; C1 must fail.

Decision: C1 to C4, D1, K4, K5 met: parts (2) and (4) stand. If C1, C3 or C4 is missed, `element_order = "file"` with contacts is refused until the cause is known. A miss of C5 or T1 is an ignored `*_known_miss` and is named in the documentation.

## Amendment 3 (2026-12-30): three inputs of W5 and W6 corrected after runs 52296467267 and 52296471423

W5 and W6 failed in both runs (Windows, Linux) because of their input files. No limit and no code of the item changes.

- **W5, `gmsh_f1039_mixed_v4.1.msh`:** the case is refused, "surface group 'fin' has a face that belongs to no cell". This reader always refused such a file; its shell faces need `[shell_sections]`. The purpose, a linear file with a node outside the solid, is met by a file written in the test: one hexahedron, and a line element to a ninth node.
- **W6, rotating:** `[rotating]` refuses a load. The case now has none.
- **W6, time stepping:** "not converged in 20 iterations (relative residual 6.5e-16, energy ratio 1.3e-5)". With the creep coefficient 1e-30 nothing creeps, so the step starts at its answer and the energy test compares rounding with rounding. The coefficient is now 1e-21, about a thousandth of the elastic strain. A step without creep is then still refused by the solver, which is a defect outside this item (follow-up).

The other twelve cases of W6 had the warning once, and the tetrahedra and hexahedra of W5 had none.

## Amendment 4 (2026-12-30): the miss of C5 and its cause

**C5 is missed:** the worst nodal pressure is 7.9 % off (limit 5 %), the same on Windows and Linux. The mean is 5e-6 off. The limit stays, and C5 is now the ignored `c5_every_nodal_pressure_of_the_fit_with_32_cells_round_the_quarter_known_miss`.

**The cause is faces that do not match along the axis, not the arcs.** The shaft has 2 cells along the axis and the ring 1. The same fit was solved with the program of the trial build 466ed6257 (`mesh.prisms = true`; it gives C5 to all digits printed), with one thing changed at a time:

| Fit, 32 cells round the quarter | Lowest | Highest |
| --- | --- | --- |
| C5: cells along the axis 2 on 1, on the arcs | -7.9 % | +5.3 % |
| flat facets | -10.5 % | +6.2 % |
| cells along the radius halved, on the arcs | -8.0 % | +5.4 % |
| cells along the axis 4 on 2, on the arcs | -8.3 % | +5.9 % |
| contact tolerance 1e-10 m in the place of 2e-9, on the arcs | -9.0 % | +6.4 % |
| the surfaces named the other way round (the coarser first), on the arcs | -4.8 % | +1.7 % |
| **cells along the axis 2 on 2, on the arcs** | -0.5 % | +0.6 % |
| 2 on 2, flat facets | -3.7 % | +4.6 % |
| 1 on 1, on the arcs | -0.4 % | +0.4 % |
| 1 on 2: the coarser first | -16.7 % | +14.5 % |

- The scatter is there with arcs and does not fall with a finer mesh of the same ratio, nor with a tighter contact. It goes when the faces match, and then the arcs bring it from 4.6 % to 0.6 %.
- The worst nodes lie in the middle of the axis, on the border between two faces of the shaft and in the middle of a face of the ring. The likely mechanism is that the contact sums at fixed points of each face of the first surface, without cutting at the borders of the faces opposite. That is not shown.
- The estimate of this record, 1.6 %, came from the table of ADR 1677 amendment 4 ("on the arcs, all else as registered": -1.3 % to +1.6 %). I could not reproduce that row; its rows for faces that match agree with mine. The rerun prints the study in full.

So the statement of that amendment, that a mesh with its nodes on the arcs meets P3, is not confirmed.

**New check C6,** written after its result was known, so it is a guard and not a prediction: C5 with 2 cells along the axis in both bodies, every nodal pressure within 5 %.
## Addendum 1: results of parts (1) to (3), 2026-12-30

Runs on Windows and Linux: 52296467267 and 52296471423 (all checks), 52851293693 and 52851298588 (W5 and W6 again after amendment 3). The runs were of a branch that also holds amendment 2; the check of the pull request runs them on this one. The two systems gave the same numbers to the digits shown. "all" is every case of the check.

| Check | Measured | Limit | Met |
| --- | --- | --- | --- |
| W1 warning with both counts and the key | 7 of 7 files: 225 and 45, 2128 and 351, 141 and 45, 27 and 8 | all | yes |
| W2 `quadratic = true` | a warning for `tet10_curved`, none for the other two | all | yes |
| W3 `prisms = true` | 225, 2128 and 141 nodes, equal bits, no warning | equal | yes |
| W4 the mesh without a key | equal bits, 6 files | equal | yes |
| W5 linear files and a box | no warning, no key `warnings` | none | yes, after amendment 3 |
| W6 report of every analysis | once in each of 14 cases | all | yes, after amendment 3 |
| W7 `rcfd solid`, 12 calls | once in 8, none in the 4 of a linear file, exit 0 | all | yes |
| W8 `rcfd-solid-run` | once in the error stream, the last event and the report; none for a linear file | all | yes |
| W9 `solid_check`, `solid_run`, `validate_case` | once each; none for a linear file | all | yes |
| W10 existing tests, unedited | the neighbouring ones passed; all of them run in the pull request | 0 failed | open |
| K1 the key against `mesh.prisms` | equal bits, 10 files | equal | yes |
| K2 `"linear"` against no key | equal, 8 files | equal | yes |
| K3 refusals of the key | 6 of 6 at the key with its line | all | yes |
| G1 volume of the quarter ring, Hex20; Tet10 | 3.09e-6; 3.09e-6 | 1e-5 | yes |
| N1 the same with straight edges | 6.41e-3 | above 5e-3 | yes |
| G2 displacement of the bore, Hex20; Tet10 | 5.4e-5; 2.4e-4 (straight edges 4.2e-3) | 3e-3 | yes |
| Q1 cells folded at an integration point | refused at `mesh.file` with cell and position, det J -0.0587 and -0.0790, either key | all | yes |
| Q2 shape kept 0.031; 0.467; 0.587 | refused, a warning with `prisms`; warning; nothing | all | yes |
| Q3 the measure against the script | 1e-15 or less off | 1e-9 | yes |
| Q4 thin straight cells | 4e-16 | 1e-12 | yes |
| Q5 a cell folded at a node | refused with cell and position | all | yes |

MU1 and MU2: caught. W1 and Q1, the tests that their patches name, failed in run 52852833117 (Linux). That run held MU1, MU2 and MU3 (amendment 2) in one build; the check of the pull request takes each alone.

Size (actual): partial; 3; 0; 2; 400000

**For the lead: roadmap entries**

> F-1651: partial. A solid case warns when its `.msh` file has more nodes than the calculation uses, and `mesh.element_order = "file"` takes the second-order cells of the file as they are; folded cells are refused with their place. Bodies and curved contact are on the branch `second-order-bodies`.

> The proposal is `docs/roadmap/proposals/1732-F-1651.json`.

> The default stays `"linear"`. A change would touch no solid case of the repository and every user's case on a second-order file without a key; that is the maintainer's to decide.

## Amendment 5 (2026-12-30): amendment 4 was wrong on the study of ADR 1677; what decides C5

The study `p3_study_of_the_nodal_pressures` was run again with its lines shown (runs 52851293693 Windows, 52851298588 Linux). "On the arcs, all else as registered" gave -1.25 % to +1.58 %. **So that row of ADR 1677 amendment 4 is right, and the two sentences of amendment 4 above that doubt it are withdrawn.** C5 has the same fit and gives -7.9 % to +5.3 %.

Run 52855729479 (Linux, a test for this run only) put both meshes through one library call, with penalty 4.5e15 and tolerance 1e-9, and took each body from either:

| Shaft from | Ring from | Lowest | Highest |
| --- | --- | --- | --- |
| study | study | -1.3 % | +1.6 % |
| study | file of C5 | -1.1 % | +1.4 % |
| file of C5 | study | -8.1 % | +5.4 % |
| file of C5 | file of C5 | -7.9 % | +5.3 % |

- The two meshes have the same cells and faces, with nodes at most 0.07 mm apart (inside the walls the study places mid-edge nodes a little differently; that alone does not matter, see amendment 4's program, which gave -8.0 % to +5.4 % with those places). **What differs is the order of the nodes in the cells:** no cell has the same one. It is the order in the first surface that counts.
- The contact sums over a triangle with a rule of nine points that lie closer to one corner than to the others, and the order of the nodes says to which. Where the faces of the two bodies match, any order is good: 0.6 % and 1.0 %. Where they do not, the function summed has kinks inside the triangle, and the error depends on where the points lie.
- So C5 needs both: faces that do not match, and an order that does not suit. The order that suits is chance; a file from a mesh program has any order. With the order of the nodes in the cells of C5 drawn at random the worst node was 8 % off, twice.

That the rule is the cause follows from this and from reading the code; it was not shown by changing the rule. The repair would be to cut the faces at the borders of the faces opposite, or a rule that treats the corners alike with more points. It is F-1667, ADR 1749, in the files of the contact; that item first shows the cause by changing the rule in a trial.

C5 stays a known miss and its limit stays.

## Addendum 2: results of parts (2) for bodies and (4), 2026-12-30

Runs 52296467267 (Windows) and 52296471423 (Linux); C6 in 52851293693 and 52851298588. The two systems gave the same numbers to the digits shown, C2 aside.

| Check | Measured | Limit | Met |
| --- | --- | --- | --- |
| C1 mean pressure: Tet10 in one file; Tet10 bodies; Hex20 bodies | 1.70e-3; 1.70e-3; 1.71e-3 | 1e-2 | yes |
| C2 one file against bodies | 1.2e-12 Windows, 1.6e-13 Linux | 1e-6 | yes |
| N2 C1 with straight edges | 1.32 off | above 0.2 | yes |
| C3 gap; force | 9.7e-8 m; 0 | 4e-7 m; 0 | yes |
| C4 mean pressure after closing | 3.06e-3 | 2e-2 | yes |
| N3 C3 with straight edges | 1.20e-4 m | above 1e-5 m | yes |
| C5 every nodal pressure | 7.92e-2 (mean 4.8e-6) | 5e-2 | **no**, known miss |
| C6 the same with faces that match (a guard, written after its result was known) | 6.01e-3 | 5e-2 | yes |
| D1 area; shortening, four forms | 3.09e-6; 3.10e-6 | 1e-5 | yes |
| N4 D1 with straight edges | 6.41e-3 | above 5e-3 | yes |
| T1 mean displacement of the bore | 2.39e-4 | 1e-2 | yes |
| K4 body against `[mesh]` | equal bits | equal | yes |
| K5 refusals and the warning | all | all | yes |

MU3: C1, the test that its patch names, failed in run 52852833117 (Linux). That run held MU1, MU2 and MU3 in one build, so it does not show that MU3 alone is caught; the check of the pull request takes each alone.

Existing tests: those of bodies, preloads, prisms and shell sections passed in the first two runs; all of them run in the pull request.

By the decision of amendment 2, parts (2) and (4) stand, and C5 is named in [the case file page](../solid-case-file.md). C5 is a registered limit that was missed, so the item is **partial**.

Size (actual): partial; 5; 0; 2; 500000

**For the lead: roadmap entries**

> F-1651: partial, because C5 misses its limit (F-1667, ADR 1749). The proposal `docs/roadmap/proposals/1732-F-1651.json` replaces the partial one of the first pull request.

> ADR 1677 amendment 4 stands: with the nodes on the arcs its mesh is inside the limit of P3. It holds for the order of the nodes of that mesh and not for every file.
