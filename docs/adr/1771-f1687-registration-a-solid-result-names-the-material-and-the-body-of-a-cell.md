# ADR 1771: F-1687 registration: a solid result names the material and the body of a cell

Status: **REGISTERED 2026-12-31, written before any code of F-1687 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1687-material-in-results](briefs/f1687-material-in-results.md). Rules: [agent-rules.md](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 10. Base: 1533e37b8 of the main branch.

Size (agent): done; 0; 0; 1; 200000

## What is missing

Neither the `.vtu` nor `report.json` of a solid case says which material a cell has. The report gives one largest stress and one smallest safety for the whole part. In a part of a strong and a weak material the reader guesses the material from the place, and a high stress in the strong one is easily judged by the strength of the weak one.

**Is a reported value mixed from two materials?** Read in the code of the base:

- Static: no. A shared node shows the average of one material, that with the largest von Mises stress (ADR 1333). It does not say which one.
- `[fatigue]` and `[fatigue.states]`: a node that two different materials share is refused, so nothing is mixed there. F-1665 (ADR 1747, not on main yet) lifts the refusal and judges each material alone.
- **In both, one exception.** Two tables with the same elastic data, density and expansion count as one material at a shared node. The stress is averaged over both, and in `[fatigue.states]` the node takes the smaller of each strength. So two alloys with one modulus and different strengths are mixed there. D4 gives the value of each table alone.
- `[nonlinear]`: no. A node between different materials has no nodal stress (`null`); the values of the cells are there.
- `[mode_stress]`: as static, that with the largest alternating von Mises stress.
- `[random_vibration]`: no. It works at integration points, each inside one cell.

## Design

**D1, when.** The additions are made when the case has two or more materials on its elements, or `[bodies]`. A case with one material and no named bodies has nothing to confuse; its files stay the same to the last byte, which existing records hold. Cases with `[shell_sections]` stay as they are too: two existing tests compare the bytes of such cases with two sections. They are open question 1.

**D2, the cell arrays**, `Int32`, after the arrays that are there:

- `material`: the number of the material, from 1, in the order `materials`, `orthotropic_materials`, `viscoelastic_materials`, `creep_materials`, each by name. An element has exactly one material, or the case is refused.
- `body`, with `[bodies]`: the number of the body, from 1, by name.
- `element_set`, if the mesh has a set beside `all` (and beside `<body>.all`): the number of the set, from 1, by name; 0 for a cell in none of them.

**D3, sets that overlap**, by the rule of D2 of ADR 1699. The sets are taken from the smallest to the largest, equal ones by name. One that shares no cell with those taken before gets a number. One that meets an earlier set is not cut short: it has an array of its own, `element_set:<name>`, 1 inside and 0 outside.

**D4, the names in the `.vtu`.** Before the piece stands `<FieldData>` with one integer for each name: `Name="material:steel"` holds the number of steel, and likewise `body:<name>` and `element_set:<name>`. ParaView lists such arrays, any XML reader finds them, and they can be read by eye. An array of type `String` would be the other way of the VTK format; its text form is a list of character codes and some readers refuse it.

The additions are put into the finished text, so everything else keeps its bytes by construction.

**D5, the report.** `materials`, a list in the order of the numbers: `number`, `name`, `element_set`, `elements`. `bodies` the same with the names of its `materials`, and `element_sets`: `numbers` by name and `own_arrays`. To the entries of materials and bodies come, where the analysis has them:

- `von_mises_max`: `value`, `node`, `position`, and the `state` for `[fatigue.states]`. It is the nodal stress averaged over the elements of that table alone.
- `element_von_mises_max`: `value`, `element` (static and nonlinear).
- `smallest_safety_factor`, `largest_damage`, `smallest_yield_safety_factor`: as the entries of these names for the whole part, with the stress and the strengths of that table alone.

For `mean_loads` with `alternating_loads` the largest von Mises stress is that of the mean loads and says so (`state` = `mean_loads`). For `[random_vibration]` with stress there is `rms_von_mises_max` and, with `fatigue.method`, `largest_damage`, each with its `point`. For `[mode_stress]` its own entry gets `materials` with the largest alternating von Mises stress.

**D6, the entries for the whole part** get `material`: `stress` as `von_mises_max_material` and `element_von_mises_max_material`, the entries of D5 as `material`. Where the value is the average over tables of equal data it is `"a and b"`, as in ADR 1747.

**D7, a refusal of one material** does not end a run that ends today: the entry then has `not_judged` with the reason.

**D8, beside it.** `rcfd solid` prints a line for each material with its largest stress and smallest safeties. The field store of a project run, which the windows and the probes of Studio read, gets the same cell fields `material`, `body` and `element_set`, so a surface or a cut can be coloured by them and a probe tells the number. The legend shows the number, not the name: a follow-up.

## Closed forms

Hooke's law with a Poisson ratio of 0, exact in the elements. **Side by side:** the body 2 by 1 by 1 of ADR 1333, `a` for `x < 1` with 2.0e11 Pa, `b` with 7.0e10 Pa, stretched along `y` by 1e-6: 2.0e5 and 7.0e4 Pa. **Two bodies** pulled by 100 and 35 MPa, with `sigma_f`, `s_u`, `s_y` of 900, 600, 400 and 250, 300, 150 MPa, `b` = -0.09, design life 1e6, `S = sigma_f (2e6)^b`, Goodman between 0 and `s`: `S/(s/2 + S s/(2 s_u))`; against yield `s_y/s`. By the arithmetic of ADR 1747: 3.47 and 3.16, 4.00 and 4.29. So fatigue is decided in the material with the smaller stress, and yield in the other one.

## Checks

New files `solid_case_materials_f1687.rs` (rcfd-api), `solid_store_materials_f1687.rs` (rcfd-workspace), `solid_materials_f1687.rs` (rcfd-cli) and `cell_labels_f1687.rs` (rcfd-io).

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A side by side: `material` of each cell against the place of its nodes in the file; the names from the file and from the report | equal | D2, D4 | equal | exact | code verification |
| B the file of A without the additions | the bytes of `solid_vtu_string` | rule 3 | equal | exact | unchanged default output |
| C four sets, two of them overlapping: numbers and own arrays | those of D3 by hand | D3 | equal | exact | code verification |
| D `[bodies]`: `body` of each cell, no set `<body>.all` | equal | D2 | equal | exact | code verification |
| E side by side, static: largest stress of each material, nodes and cells; the name in `stress`; the names exchanged | 1e-9 relative; `a`, then `b` | closed form, rounding of the solve | 1e-12 | 1000 | closed form |
| F two bodies, `[fatigue.states]` with strengths: both safeties and the largest stress with its state, for each material and body; the whole part names `b` for fatigue and `a` for yield | 1e-9 relative | closed form | 1e-12 | 1000 | closed form |
| G two bodies, `mean_loads` and `alternating_loads` at 1e-3 rad/s: safety of each material | 1e-9 relative | closed form; the inertia is a part of 1e-14 | 1e-12 | 1000 | closed form |
| H one body, two tables of equal data and different strengths: each has the safety of its own strength; the whole part says `a and b` at a shared node | 1e-9 relative | closed form | 1e-12 | 1000 | closed form |
| I `[nonlinear]`, `[random_vibration]`, modal with `[mode_stress]`: the largest over the materials is the value of the whole part, at the same place, and its material is the one named | equal | D5, D6 | equal | exact | code verification |
| J one material without bodies: no new entry and no new array | none | D1 | none | exact | unchanged default output |
| K the store: `material` and `body` as in the file; the eleven fields of before with their bits | equal | D8 | equal | exact | code verification |
| L the lines of `rcfd solid`: two for A, none for one material | equal | D8 | equal | exact | code verification |
| M names with `<`, `&` and quotes; a taken name and a wrong length refused | read back; refused | D4 | equal | exact | code verification |
| N every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Planted fault, committed as a patch: every material is judged with the strengths of the first one, the mistake of the complaint. F must fail.

## Decision rule

**done** when A to N hold in the hosted runs and the pull request and the planted fault is caught; **partial** otherwise.

## Not covered

- Cases with `[shell_sections]` (open question 1).
- A case with one material and several element sets has no `element_set`: existing records hold the bytes of such a file.
- `stress_table` and `fatigue.table` of `[random_vibration]` have no column for the material.
- The names in the legend and the probe of Studio.
- The last state of a contact solve that found no solution, and the file of a reduced part.
- The strength of the joint between two materials.

## Open questions for the maintainer

1. Shall cases with `[shell_sections]` get the same arrays and entries? It changes recorded digests of `crates/rcfd-api/tests/solid_case_ply_results_default_bits_f1041.rs` and a comparison of bytes in `crates/rcfd-api/tests/solid_case_shell_sections_f1040.rs`. (a) Yes, with new digests; (b) no, they stay as they are; the report lists the sections, but no cell array has them. Recommended: (a), as an item of its own, since a layup has several materials in one cell and needs its own rule.

## Addendum 1, 2026-12-31: a change of the cases of F and G, before any hosted run

`[bodies]` is refused beside `[fatigue]` on the base, which the registration missed. So F and G run on two bars in one mesh that share no node, with the same stresses, strengths, closed forms and limits. That is one case for each material, and none for a body with strengths. The largest stress of each body is checked with a static case in D, by the same limit of 1e-9. The code fills the entries of a body and of a material by the same function.

## Addendum 2, 2026-12-31: results

| Check | Result |
| --- | --- |
| A, B, C, D, J, K, L, M | hold, all exact |
| E | 1.2e-15 or less off, limit 1e-9 |
| F, on two bars of one mesh | 1.7e-15 or less off, limit 1e-9; the smallest fatigue safety of the part names the weak material, the smallest yield safety the strong one |
| G | 3.7e-14 or less off, limit 1e-9 |
| H | 1.3e-15 or less off, limit 1e-9 |
| I | holds, exact |
| N, on Linux (run 52981430736) | 371 of 379 tests pass; the 8 others are records of Windows, listed in `docs/investigations/f1311-linux-gate/skip-list.tsv`, and a run by name does not skip them |
| N, on Windows (run 52987014260) | 372 of 372 tests pass, among them the 8 records |

N covers the tests of solid cases of `rcfd-api`, `rcfd-workspace`, `rcfd-cli` and `rcfd-mcp`, not the whole gate.

The planted fault was run as a program on Windows, not as a hosted mutation run: F and H fail with it, F with a fatigue safety of 9.9 instead of 3.2 for the weak material.

Does a value mix two materials at a shared node? A static or load-state result does not: the stress there is the average over the cells of one material. A nonlinear result has no value at such a node, and random vibration works by cell. The exception is two tables with the same elastic data, density and expansion. They count as one material there, so a fatigue result of the whole part takes the average over both and the smaller strength. It now says `a and b`, and the entries of `materials` have each alone (check H).

On the branch of the load states with contact (F-1679, not merged), different materials may share nodes under `[fatigue]`, and bodies may have strengths. The branch `f1687-on-trial` joins both, with three more cases. They hold when run as a program: bodies with strengths of their own 1e-9, bodies in contact 1e-4, different materials with shared nodes 1e-9. No hosted run has tested that branch.

Decision: **partial**, by the rule above: N has run on the tests of solid cases only, and the planted fault has not been caught in a hosted run.

For the lead: roadmap entries

> F-1687 is not in the roadmap yet. The proposal with its note, its gap and three follow-ups is `docs/roadmap/proposals/1771-F-1687.json`, status partial.

> Follow-ups: material-with-shell-sections (needs the answer to open question 1), names-in-the-legend, material-in-tables.

## Addendum 3, 2026-12-31: the kind of four checks

The table of checks calls four rows "closed form", which is their source and not one of the four kinds of agent rules, rule 14. Their kind is code verification; no limit changes. The brief is `docs/adr/briefs/f1687-material-in-results.md`; the total of its reading list was rounded and is now the sum.

| Id | Kind |
| --- | --- |
| E side by side, static: largest stress of each material, nodes and cells; the name in `stress`; the names exchanged | code verification |
| F two bodies, `[fatigue.states]` with strengths: both safeties and the largest stress with its state, for each material and body; the whole part names `b` for fatigue and `a` for yield | code verification |
| G two bodies, `mean_loads` and `alternating_loads` at 1e-3 rad/s: safety of each material | code verification |
| H one body, two tables of equal data and different strengths: each has the safety of its own strength; the whole part says `a and b` at a shared node | code verification |
