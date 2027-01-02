# ADR 1739: F-1657 registration: a solid result says how far its stress can be trusted

Status: **REGISTERED 2026-12-30, before any code was written and before any check was run.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under [the rules](../process/agent-rules.md), version 10. Branch `f1657-stress-error`, on `lead-batch49-1230`. The scope is that of ADR 1738.

Acceptance (F-1657): "A solid case writes the likely error of the stress as a point field and gives in the report the relative error of the model and the likely error at the largest stress. In a uniform stress field the error is zero within 1e-10. On a plate with a hole refined three times the reported error at the peak falls from mesh to mesh and covers the true error against the closed form within a registered factor. A re-entrant corner without a radius is named as such on every one of three meshes, and the same corner with a resolved radius is not. A coarse mesh of the hole is named as too coarse, the finest is not. With [fatigue] the smallest safety factor carries the same statement. Results without the key keep every byte. A planted fault is caught."

## What the library has, and what it lacks

`rcfd_fem::estimate` (F-432, [ADR 0478](0478-f432-registration-patch-stress-recovery-and-energy-norm-error-estimate.md)) recovers a smooth stress by element patches and estimates the error in the energy norm. Three things keep it from the parts that need it:

- It refuses a model with a temperature field and a patch across two materials.
- A node on the surface takes the fit of the nearest patch centre. With two bodies in contact that centre can lie in the other body, whose stress is another one.
- It gives the error of an element as an energy, not as a stress at a point.

Its functions, their refusals and their bits stay as they are.

## The key

A table of its own, with a schema of its own as `[temperature]` has, so the lists of settings with stored checksums do not change:

```text
[stress_error]
limit = 0.1     # default: above this share of the stress the place of the largest stress is too coarse
```

An empty table turns it on. It applies to the static analysis (with `[temperature]`, `[bodies]`, `[ties]`, `[contacts]`, `[preloads]`, stages) and to `[fatigue]` with either kind of loads. Every other analysis refuses it by name, and so do `[shell_sections]`, `[superelements]`, `[reduction]`, `[load_only]`, `[cyclic]` and `[mode_stress]`.

## Decisions

- **D1, parts.** The elements fall into parts: those of one material that hang together by common nodes. Each part is recovered alone by the patches of F-432; a face shared with another part counts as surface. So neither a joint of two materials nor a contact is smoothed over. A model of one part gets the recovery of F-432 bit for bit.
- **D2, heat.** The stress sampled is that of the result, without the thermal strain and with the material at the temperature of the point.
- **D3, the likely error at a node, Pa.** In each element the largest von Mises stress, over its nodes, of the difference between the recovered stress and the element's own stress, taken to its nodes as the report does. A node has the largest value of its elements. The von Mises stress of a difference is never smaller than the difference of the von Mises stresses, so the number reads directly beside the stress. The relative value is over the von Mises stress of the node, or over 1 % of the largest in the model where that is more.
- **D4, the model.** The relative error in the energy norm as F-432 defines it, summed over the parts.
- **D5, the place of the largest stress is judged.** Three findings, each with its reason in words:
  - `inner_edge`: an edge on the surface of an element at that node, where the surface turns inwards by 30 degrees or more. The turn is measured between the surface normals at the middle of the edge, so a curved quadratic face counts as curved. There the stress grows with every finer mesh and its value means nothing.
  - `material_edge`: the node lies on the surface and belongs to two different materials. The same holds there.
  - `coarse`: the likely error is above `limit`, or the von Mises stress falls within one cell by more than 1/3 for quadratic cells or 1/4 for linear ones. The two shares are those of the closed form of the hole at the cell sizes that the IIW recommendations give for a notch of radius r: r/4 for quadratic and r/6 for linear cells (Hobbacher, *Recommendations for Fatigue Design of Welded Joints and Components*, effective notch stress): `1 - s(r + h)/s(r)` with `s = 1 + (a/r)^2/2 + 3 (a/r)^4/2` is 0.36 and 0.27.
- **D6, fatigue.** Each state is recovered with its own loads and heat. At the node of the smallest safety factor the error of the amplitude comes from half the difference of the errors of its two states, that of the mean from half their sum, tensor by tensor before a von Mises stress is taken, over the nodes of the elements there. `safety_factor_with_error` is the safety factor with both added to the bad side. With `equivalent = "max_principal"` the tensor norm takes the place of the von Mises stress, and with `"sines"` the mean has the sum of the normal stresses. With mean and alternating loads the same holds with the two parts of the vibration. The place is judged as in D5.
- **D7, where.** Report: `stress_error` with `limit`, `relative_error_of_model`, `largest_stress` (`node`, `position`, `von_mises`, `likely_error`, `relative`, `change_within_cell`, `findings`); for fatigue `states` with these for each state, and `smallest_safety_factor`. `not_judged` counts the nodes of parts in which no patch can be solved, such as a plate with one layer of cells. Each finding also stands in `warnings`. The `.vtu` has `stress_error` (Pa) and `stress_error_relative`; for fatigue the largest over the states.
- **D8.** It is an estimate and no bound. The text of the report says so.
- **D9.** Without the table nothing is computed, and report and `.vtu` keep every byte.

## Checks

New test files `stress_error_f1657.rs` (rcfd-fem) and `solid_case_stress_error_f1657.rs` (rcfd-api), run hosted on Linux and Windows.

The hole: a quarter ring from `a` = 1 to 4 in plane strain, `nu` = 0.3, on its outer edge the displacements of the closed form of Kirsch for tension in one direction. Hex20, two layers, `n` x `n` cells with `n` = 3, 6, 12, 24, radii in a geometric row, so the first cell is 0.59, 0.26, 0.12 and 0.06 of `a`. The closed form gives the von Mises stress at every node.

The corner: an L of width 1 with arms to 3, plane strain, one end on rollers, the other pushed sideways. Sharp: Hex20 with 2, 4 and 8 cells over the width. Round: the same arms round an inner radius of 0.5, 8 cells over the quarter turn, Hex20 on the curve and Hex8 with flat faces.

| Check | Limit | Source | Estimate | Kind |
| --- | --- | --- | --- | --- |
| U1 linear displacement on a moved box, Tet4, Tet10, Hex8, Hex20: largest `stress_error` over the stress, and the error of the model | 1e-10 | acceptance | 1e-13 | exact |
| U2 two materials in a row, one stress; F-432 refuses it | 1e-10 | equilibrium | 1e-13 | exact |
| U3 two boxes side by side with no common node, each with another uniform stress | 1e-10 | D1 | 1e-13 | exact |
| E1 the error of the model on the second mesh of the hole against `energy_error` of F-432 | 1e-12 relative | same definition | 1e-15 | consistency |
| K1 the likely error at the largest stress of the hole, relative: smaller on each finer mesh | falls three times | acceptance | factor 2 to 6 | closed form |
| K2 the true error there over the likely error, on each of the four meshes | 2 | the registered factor of the acceptance | below 1 | closed form |
| K3 the likely error on the finest mesh, relative | 0.05 | half of `limit` | 0.01 | closed form |
| K4 `coarse` | on `n` = 3, not on `n` = 24 | acceptance; the closed form falls within the first cell by 0.52 and 0.11 | as said | closed form |
| C1 `inner_edge` at the sharp corner, all three meshes, turn of 90 degrees | within 1e-9 degrees | acceptance | 0 | exact |
| C2 `inner_edge` on the two round corners | absent | acceptance; flat faces turn by 11 degrees | absent | negative control |
| M1 `material_edge` at a node on the edge of the joint of U2 with two Poisson ratios, and none at a node inside the joint | as said | D5 | as said | exact |
| S1 case file, a block held at one end and pulled sideways: report and field agree; the arrays are in the `.vtu` | 1e-12 relative | D7 | 0 | consistency |
| S2 the same case without the table: report and `.vtu` have the bytes of the run with the table less its entries | all | D9 | all | exact |
| S3 a block held in length and heated evenly; two blocks pressed on each other in contact | 1e-10; 1e-6 | uniform stress; the contact solve | 1e-13; 1e-9 | closed form |
| F1 `[fatigue.states]`, states pulled and at rest, `mean_stress = "none"`: safety over `safety_factor_with_error` against 1 + the relative error of the static run at that node | 1e-9 relative | the amplitude is half the stress, so is its error | 1e-13 | closed form |
| F2 mean and alternating loads with the same tables: the entry is there, and the safety with error is not above the safety | all | D6 | all | sign |
| R1 the table beside a modal analysis, `[nonlinear]` and `[shell_sections]`: refused by name | 3 of 3 | the key | 3 | refusal |

Planted faults: MU1, the turn of an edge counted outwards; C1 must fail. MU2, all elements as one part; U3 must fail.

Decision: all met on Linux and Windows and both faults caught: done, once the checks of the pull request are green. Any miss: not merged as done, no limit changed.

## Not covered

- The edge of a held or a loaded face, the edge of a contact, and a single force: there the stress can grow with every finer mesh as well, and no finding says it. The `coarse` finding often does.
- A bound of the error. The known misses of F-432 stay.
- Wedge cells: the report has no nodal stress for them.
- The fields that a project keeps for the canvas; the `.vtu` has them.
- Several stages: the last state is judged.

## Addendum 1, 2026-12-31: results

Hosted runs of commit 79c22dc98, 16 test files. Windows 52863316756: 89 passed, 0 failed. Linux 52863313273: 88 passed, 1 failed: `d1_default_paths_unchanged` of `sa_estimate_default_bits.rs`. Its hashes were recorded on Windows and it stands in the list of tests that do not hold on Linux (`docs/investigations/f1311-linux-gate/skip-list.tsv`, class A). The full gate leaves it out there, a selected run does not. It calls the static solve, the point stress and the nodal average, none of which this item changes, and it holds on Windows.

A passing test keeps its values out of the log of a hosted run, so the values are from the same tests' code run as a program on one computer (Windows), after the registration and before the hosted runs.

| Check | Value | Limit | Linux, Windows |
| --- | --- | --- | --- |
| U1 linear displacement, four kinds of cells | at most 2.8e-14 | 1e-10 | met |
| U2 two materials in a row | 3.4e-14 | 1e-10 | met |
| U3 two boxes with no common node | 2.7e-15 | 1e-10 | met |
| E1 error of the model against F-432 | 0 | 1e-12 | met |
| K1 likely error at the hole, `n` = 3; 6; 12; 24 | 0.432; 0.174; 0.0379; 0.0064 | falls three times | met |
| K2 true error over likely error | 0.054; 0.048; 0.072; 0.123 | 2 | met |
| K3 likely error on the finest mesh | 0.0064 | 0.05 | met |
| K4 `coarse` | on 3 and 6, not on 12 and 24 | on 3, not on 24 | met |
| C1 the sharp corner, three meshes | 90 degrees, no difference | 1e-9 | met |
| C2 the round corners | no `inner_edge` | absent | met |
| M1 `material_edge` | at the edge of the joint, not inside it | as said | met |
| S1 report against field | 0 | 1e-12 | met |
| S2 the bytes without the table | all equal | all | met |
| S3 heated block; two blocks in contact | 1.3e-14; 6.8e-15 | 1e-10; 1e-6 | met |
| F1 safety over safety with error | 1.1e-16 | 1e-9 | met |
| F2 mean and alternating loads | 15.6 with error, 19.2 without | not above | met |
| R1 refusals by name | 3 of 3 | 3 | met |

What the values say: on the hole the likely error is 8 to 21 times the true one. It is a careful measure of whether the mesh resolves the place, not a measure of how far the value is off. S1 uses quadratic tetrahedra: the box of a case file has no Hex20.

Planted faults (Linux, run 52867164221): both are caught. With the turn counted outwards C1 names an outer edge at the end of the arm instead of the corner; with all elements as one part U3 is off by 1.09. The first fault also turns by 90 degrees, so the angle alone would not have caught it: before the first hosted run C1 got one more condition, that the named edge is the corner.

Open: the other existing tests of solid cases run with the pull request.
