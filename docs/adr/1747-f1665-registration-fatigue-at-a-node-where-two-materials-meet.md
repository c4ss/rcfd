# ADR 1747: F-1665 registration: fatigue at a node where two materials meet

Status: **REGISTERED 2026-12-30, written before any code of F-1665 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1665-fatigue-two-materials](briefs/f1665-fatigue-two-materials.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 2937a67f1, the branch of F-1640 and F-1645 merged with that of F-1628, F-1633 and F-1645 on 63609d721 of the main branch.

Size (agent): done; 0; 0; 0; 250000

Read: the files of the brief's reading list.

## What is missing

`[fatigue]` and `[fatigue.states]` average the stress over all cells at a node, and that average refuses a node whose cells have different materials. So a part with an insert, a liner or a joined layer gets no fatigue result at all. The static report has averaged over each material alone since F-1256 (ADR 1333).

## Design

- **D1, a place.** What is judged is a place: a node with one of the materials that meet there. A node inside a material is one place. Each place has the stress averaged over the cells of its material alone, by the rule of `nodal_average_per_material`. The first places are the nodes in their order, each with its first material in the order of the tables; the further materials follow after them. So a part without a shared node has the places, the order and the bits of before.
- **D2, equal materials stay one.** Entries of the model with equal elastic data count as one material, as in ADR 1333. Where two of them with different strengths meet, the place takes the smaller of each strength, as D6 of ADR 1721 says for them.
- **D3, the strengths.** With `[temperature.materials]` each place has the strengths of its own material at the temperature of the node. The numbers of `[fatigue]` hold for every material without a table of its own, as before. For two different materials that is seldom meant, so the report names the materials that share the numbers (D6). A refusal would stop parts whose user has the weaker value in the file on purpose.
- **D4, a node.** Life, damage, amplitude, mean and pair of states at a node are those of its place with the shorter life, and with equal lives that with the larger amplitude after the correction. The safety factor is the smallest over its places, and so is the safety against yield; each of the three may come from another material.
- **D5, where.** `[fatigue.states]`, with and without `[temperature]`, and `mean_loads` with `alternating_loads`. `[fatigue]` beside `[random_vibration]` works at the integration points and never had the refusal.
- **D6, the report.** Only if two different materials share a node: `largest_damage`, `smallest_safety_factor` and `smallest_yield_safety_factor` get `material`, the name of its table; and `material_interface` has `nodes`, the number of shared nodes, `note`, that the stress at the edge where a joint of two materials meets a free surface grows with every finer mesh, so that a worst node there says more of the mesh than of the part, and `same_strengths`, the materials at such nodes that use the numbers of `[fatigue]`, if there are two or more. The entries of F-1645 are those of the place of their entry.
- **D7, the text of an error.** A refusal at a place, such as a mean at the strength of the correction, names the node and, at a shared node, the material.
- **D8, the library.** `recover::nodal_average_by_material` gives for each node the index of each material with its average; `nodal_average_per_material` is the same without the index. `nodal_average` keeps its refusal, since it gives one value. No schema changes, so no constant of a test moves.

ADR 1721 says in D6 that this refusal stays. Its amendment 3 of today points here.

## Closed forms

The body is 2 by 1 by 1, 4 by 2 by 2 Hex8, material `a` for `x < 1` and `b` beyond, 9 shared nodes at `x = 1`, Poisson ratio 0. `E` 2.0e11 and 7.0e10 Pa. The curve is that of ADR 1721, `b` = -0.09, design life 1e6, `S = sigma_f (2e6)^b`, Goodman: the factor on the whole stress between 0 and `s` is `S/(s/2 + S s/(2 s_u))`.

- **Side by side.** Held at `ymin` along `y`; each half is pulled along `y` with `E_i e`, `e` = 5e-4: 100 MPa in `a` and 35 MPa in `b`, a uniform strain that the elements hold exactly. Strengths `sigma_f`, `s_u`, `s_y`: 900, 600, 400 MPa and 250, 300, 150 MPa. Safety factor 3.47 in `a` and 3.16 in `b`; against yield 4.00 and 4.29. So `b` decides on fatigue with the smaller stress, and `a` on yield, at the same node.
- **In a row, cooled.** All six sides held along their normals, cooled by 100 K, expansions 1.0e-5 and 2.0e-5 per K. Along `x` both have the stress `100 K (c_a + c_b)/(1/E_a + 1/E_b)` with halves of equal length; along `y` and `z` each has `E_i c_i 100 K`. Displacement linear in each half, so exact. States: with and without the temperature.

## Checks

New files `crates/rcfd-api/tests/solid_case_fatigue_two_materials_f1665.rs` and `crates/rcfd-fem/tests/nodal_materials_f1665.rs`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A side by side, `[fatigue.states]` with a table for each material: life, safety factor and yield safety at every node, at a shared node the lower of both materials; the strengths, the material and the node of the three report entries | 1e-9 relative; `b`, `b`, `a` | closed form, exact in the elements; rounding of the solve | 1e-12 | 1000 | closed form |
| B in a row and cooled, tables over temperature: as A | 1e-9 relative | closed form | 1e-12 | 1000 | closed form |
| C side by side, `mean_loads` and `alternating_loads` at 1e-3 rad/s with the numbers of `[fatigue]`: amplitude of the worst node, life and safety factor at every node | 1e-9 relative | closed form; the inertia is a part of 1e-14 | 1e-12 | 1000 | closed form |
| D side by side with `sines`: both means of the two entries are those of the material of the entry | 1e-9 relative | F-1645, one pulled axis: both are `s/2` | 1e-12 | 1000 | closed form |
| E two tables of equal data against one table over the whole body: every array of the `.vtu`; the report has no new entry | 1e-10 relative | acceptance criterion | equal | exact | code verification |
| F `material_interface`: 9 nodes; `same_strengths` = `a`, `b` in C and absent in A | met | D6 | met | exact | code verification |
| G `mean_stress` with a strength of `b` below its mean: refused, with a shared node and `b` in the text | an error with both | D7 | met | exact | input refusal |
| H a body of two materials with no shared node, and one of one material: the report has no new entry | met | D1, D6 | met | exact | unchanged default output |
| I `nodal_average_by_material` against `nodal_average` of each element set, on a distorted mesh; without the index the bits of `nodal_average_per_material` | 1e-14 relative; the bits | D8 | 1e-16 | 100 | code verification |
| J every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Planted fault: every place takes the strengths of the first material at its node. A must fail. Committed as a patch.

## Decision rule

**done** when A to J hold in the pull request on every system it runs on and the planted fault is caught; **partial** otherwise.

## Not covered

- The place itself: whether a stress at the edge of a joint can be trusted is F-1657.
- The strength of the joint: a crack or a loosening between both materials. Each material is judged alone.
- Contacts and preloads: F-1656 takes the places over.
- Residual stress of the joining, unless the case has it as a load or a temperature.

For the lead: roadmap entries

- F-1665: the proposal is `docs/roadmap/proposals/1747-F-1665.json`; its status holds only after A to J and the planted fault have run.

## Results 1 (2026-12-30, Windows, hosted run 52859981171, 18 test files by name)

101 tests passed, 8 are ignored in the source and 1 failed. The planted fault was caught.

| Check | Result |
| --- | --- |
| A | holds: largest difference 1.0e-14; `b`, `b`, `a` |
| B | holds: 4.2e-14 |
| C | holds: 7.9e-14 |
| D | holds: 1.5e-15 |
| E | holds: every array has the same bits |
| F, G, I | hold; I with 0 difference on 18 shared nodes |
| H | **failed**, by the test: see below |
| J | the 16 other files of the run passed; the whole list runs in the pull request |

**H.** The test file also held the values of the body with a gap against the values by hand, which the table does not ask. It took for the nodes at x = 1 the lower of both materials, as in A. In this body the halves stand apart, and those nine nodes are of the left half alone. The program gave the value of the left material, which is right. The test now says so; no limit and no code of the program changed. The part of H that the table names, no new entry in the report, comes after this in the test and has not run yet.

## Results 2 (2026-12-31, Windows, hosted run 52863181332, the two new test files)

All 8 tests passed, H with its part on the report too: a body of two materials without a shared node, and one of a single material, have no new entry. So A to I hold on Windows. Linux and the whole test list (J) are left to the pull request.

## Amendment 1, 2027-01-01, after the run joined with F-1687, before the next one: a name that another item gives

E and H ask that the report has no new entry where no two different materials share a node. F-1687 ([ADR 1771](1771-f1687-registration-a-solid-result-names-the-material-and-the-body-of-a-cell.md)) is on main since, and names the material of the largest damage and of the smallest safety factors in every case with more than one material. Run 53114428025 had both items, and E and H failed on that name.

The test now asks for what this item adds: no `material_interface`, no name in a case of one material, and the name of one of the two materials in a case of two. The limit of E for the arrays was met and stays. No code of the program changed.
