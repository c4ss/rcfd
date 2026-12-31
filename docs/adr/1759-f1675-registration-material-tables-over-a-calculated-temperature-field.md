# ADR 1759: F-1675 registration: material tables over a calculated temperature field, with every table of equations

Status: **REGISTERED 2026-12-31, written before any code of F-1675 and before any run of its checks.** The table under "The problem" was made with the built program before the change. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1675-table-over-heat](briefs/f1675-table-over-heat.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 8e5f822ea, the solid work together.

Size (agent): partial; 1; 0; 0; 110000

Read: `solid_case/solver.rs`, `temperature.rs`, `fatigue_states.rs`, `states_contact.rs`, `growth.rs` of `rcfd-api`, `mat_ortho.rs`, `mat_table.rs`, `mpc.rs`, `solve.rs` and `preload.rs` of `rcfd-fem`, ADR 1669 and ADR 1756.

## The problem

A case with `[flat_faces]`, `[temperature.boundaries]` and `youngs_modulus` as a table in `[temperature.materials.<name>]` is refused by `--check` and by the run: "a Tabulated material needs the model's temperature field".

**The cause.** Since ADR 1756 D8 the case file asks `check_solver` when the case is built. For a model with linear equations that function also looks at the materials, and a table without a field is an error there. But a calculated field is not in the model yet at that time: the heat is solved when the run begins. The model of a fatigue state never holds the field when it is built, whatever the field comes from; it gets it just before its solve. So the solve would have had the field, and the question came too early.

**All combinations,** with small boxes of four- and ten-node cells, before the change. "Table" is `youngs_modulus` and `expansion` over temperature; "states" is `[fatigue.states]` with a state that names the heat and one that does not. Solvers: `direct` and `cg`, for the calculated field with a table `cg` with each of its six preconditioners. Contacts and preloads have a factor of their own and take no `[solver]`.

| The case has | constant, any field, static or states | table, uniform field, static | table, uniform field, states | table, calculated field, static | table, calculated field, states |
| --- | --- | --- | --- | --- | --- |
| no equations | runs | runs | runs | runs | runs |
| `[flat_faces]` | runs | runs | **refused** | **refused** | **refused** |
| `[linear_constraints]` | runs | runs | **refused** | **refused** | **refused** |
| `[supports]` | runs | runs | **refused** | **refused** | **refused** |
| `[rigid_sets]` | runs | runs | **refused** | **refused** | **refused** |
| `[ties]` | runs | runs | **refused** | **refused** | **refused** |
| `[ties]` and `[flat_faces]` | runs | runs | **refused** | **refused** | **refused** |
| `[preloads]` | runs | runs | runs | runs | runs |
| `[preloads]` and `[flat_faces]` | runs | runs | **refused** | **refused** | **refused** |
| `[contacts]`, also with `[flat_faces]`, `[preloads]`, friction or `open_start` | runs | runs | runs | runs | runs |
| `[flat_faces]` and `[stress_error]` | runs | runs | **refused** | **refused** | **refused** |
| `[flat_faces]` and `[damage]` with a field of its own | | | **refused** | | **refused** |
| `[growth]` (takes no equations) | runs | runs | | runs | |

A refused pair is refused with every solver and both kinds of cells, and by `--check` and the run alike. The four-node case with friction does not converge in the contact iterations, with constants as with tables; that is a coarse mesh and not this gap, and the checks take ten-node cells there. `[layout]` refuses tables and calculated heat. `[cyclic]`, `[superelements]`, `[reduction]`, `[load_only]`, `[shell_sections]` and all analyses but static refuse `[temperature]`. A field from a file or a `[cut_out]` is in the model when it is built, like a uniform one.

**A second gap in the same place.** Where `--check` could know that the run will refuse, it says nothing without linear equations: a `reference` outside a table with `expansion`, and a uniform temperature outside a table. With linear equations it names the reference at `[solver]` instead of `[temperature]`.

## Design

- **D1, a stand-in.** When the case is built and its model has a table but no field yet, the solver is asked about a copy of the model whose nodes all have the reference temperature. The copy lives as long as the question. The question is about the equations and the kind of solver, and no answer of it depends on the values of the field. The solve asks the same function again, with the real field.
- **D2, what is known of the temperatures** is said when the case is built, for every case with `[temperature]`, with contacts too: a reference outside a table with `expansion`, by the function that the solve uses, and a field that is the same at every node and lies outside a table. Both are refused at `temperature`, as the run does.
- **D3.** Nothing else changes: the models that are solved are the same, bit for bit. A case that ran before gives the same files.

## Checks

New file `crates/rcfd-api/tests/solid_case_table_over_heat_f1675.rs`. The preconditioners are the six of the case file; `cg` runs with its default tolerance 1e-10.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A a free flat face on a block with calculated heat across it, a load, and `youngs_modulus`, `poisson_ratio` and `expansion` as tables, against two runs with the face held at two values: by interpolation to the force zero, the displacement of the face and of every node. Tet4 and Tet10, `direct` and `cg` with each preconditioner | 1e-6 of the largest displacement | acceptance criterion of the lead; the problem is linear in the held value | 1e-9 | 1000 | code verification |
| A2 the largest temperature of the free and the held runs | equal | the heat does not depend on the constraints | equal | exact | code verification |
| B a bar held across its length at every node, Poisson's ratio 0, 350 K at one end and 500 K at the other, a flat free face at the hot end: every node moves by `a ((T1 - T0) x + (T2 - T1) x^2 / (2 L))`, with a constant modulus and with one that falls to a half. Tet10, `direct` | 1e-9 of the growth | closed form, exact in this element | 1e-13 | 1e4 | code verification |
| B2 the same with `cg`, each preconditioner | 1e-6 | as B | 1e-9 | 1000 | code verification |
| C every row of the table above, with a uniform, a filed and a calculated field, constants and tables, static and states where they apply, `direct` and `cg`: `--check` and the run both take it | all | acceptance criterion | all | exact | code verification |
| C2 the displacements of each run of C with a calculated field against the same case with that field from a file | 1e-9 of the largest | D1 and D3: the solve is the same | 0 | exact | code verification |
| D a reference outside a table, and a uniform temperature outside it, for no equations, a flat face and a contact, static and states: `--check` and the run refuse both, at `temperature` with its line | all | D2 | all | exact | input refusal |
| E every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

**Planted fault,** a patch: the solver is asked about the model without the stand-in. C must fail.

**Decision rule.** Done when A to E hold on every system the pull request runs on and the fault is caught; partial otherwise.

## Not covered

- A field from a file, a finished run or a heat solution that leaves a table at some nodes: only the run finds that, since it looks at the points inside the cells.
- The temperatures of a single state or block of damage outside a table: found by the run, before or at the solve of that state.
- Heat that depends on the deformation, and tables with the analyses that refuse `[temperature]`.

For the lead: roadmap entries

- F-1675: the proposal is `docs/roadmap/proposals/1759-F-1675.json`, written with the code.

## Addendum 1 (2026-12-31): results

**Hosted,** on 6f1fad1be: runs 52936493259 (Windows) and 52936511860 (Linux), 73 of 73 tests each. These are the new file and ten existing files of the solid case: flat faces, `cg` with equations, temperature (two), strength over temperature, damage, states with contact, growth, cut-out and the error of the stress. So A, A2, B, B2, C, C2 and D hold on both systems.

**By hand** with the built program on Windows, the same cases as in A and B:

| Check | Limit | Largest value |
| --- | --- | --- |
| A, `direct` | 1e-6 | 6.3e-15 |
| A, `cg` with the six preconditioners | 1e-6 | 2.8e-10 |
| B, `direct` | 1e-9 | 6.1e-15 |
| B2, `cg` | 1e-6 | 3.6e-11 |
| C2, 14 of the cases | 1e-9 | 0 |

- **The table again after the change:** of 490 pairs of a check and a run 484 are taken by both. The other 6 are the four-node case with friction.
- **D3:** the `.vtu` of every case that ran before is the same, byte for byte.

**Open:** the whole list (E) and the planted fault have not run yet; the pull request runs both. Until then the item is partial.
