# ADR 1756: F-1674 registration: flat faces and other linear equations with the preconditioned conjugate gradients

Status: **REGISTERED 2026-12-31, written before any code of F-1674 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1674-flat-faces-cg](briefs/f1674-flat-faces-cg.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: ef729ca4d, the solid work together.

Size (agent): partial; 1; 0; 0; 250000

Read: `mpc.rs`, `solve.rs` and `constraint.rs` of `rcfd-fem`, `precond.rs` and `amg_elastic.rs` of `rcfd-linalg`, `solid_case/cost.rs` and `solid_case/flat_faces.rs` of `rcfd-api`, ADR 0296 and ADR 1748.

## The problem

- A solid case with `[flat_faces]` and `[solver] method = "cg"` passes `--check`, is run, and stops at the solve: the preconditioned conjugate gradients refuse every model with linear equations (ADR 0296). The same holds for `[linear_constraints]`, `[rigid_sets]`, `[supports]`, `[ties]` and `[preloads]`.
- With the default preconditioner `--check` says about six times the memory of the same case with the face held. The nodes of a face share one unknown, so its row has an entry at every node near the face. An incomplete factor of level 1 joins all of them to each other: a dense block.

## Design

The unknowns are `u = T q + g` as in ADR 0296, and `K_r = T^T K T`.

- **D1, a wide unknown** is one that more than 100 unknowns of the mesh follow (a column of `T` with more than 100 entries besides its own): the shared displacement of a flat face, or the six motions of a rigid set. The master node of a tie has far fewer followers and stays an ordinary unknown.
- **D2, the border.** The entries of `K_r` that join a wide unknown to an ordinary one are taken out of the matrix and kept as rows of their own. The product with `K_r` is that of the rest plus that of the border, so it stays exact, and with it the residual on which the solve ends. The entries among wide unknowns stay in the rest.
- **D3, the preconditioner** is made from the rest. There a wide unknown meets no node, so nothing is filled in. What is left is the matrix of the same case with the wide unknowns held, plus these unknowns by themselves. The preconditioner is symmetric and positive definite as before. It does not know the coupling, which costs a few iterations for each wide unknown and no memory.
- **D4, blocks.** The rows of a node are one block (block Jacobi, `node_rcm`, multigrid) where they have the same pattern, and blocks of their own where not. The six motions of a rigid set are one block. The multigrid takes the rigid motions of the nodes, and of the reference point for these six.
- **D5, memory.** `T^T K T` is formed without a copy of `K T` for the rows of `K` whose unknown follows one other or none; the values are added in the same order, so no bit changes. Of `K` only the rows at the unknowns that take part in an equation are kept during the solve, for the reactions.
- **D6, a body that can still move.** The direct solver finds this in its factor. Conjugate gradients do not. So the solve first looks whether a rigid motion of the parts and of the reference points goes with all equations and springs, and refuses it with the error of the models without linear equations. The limit is that of ADR 0275, 1e-10. Models with more than 1200 such motions are not looked at.
- **D7, who gets it.** `StaticOptions` has a new switch, off by default: without it the library refuses as before, which existing tests hold. A solid case file switches it on for every static solve with `cg` whose model has linear equations.
- **D8, `--check` and the run ask one function.** `rcfd_fem::solve::check_solver` holds the refusals of a solver for a model. The static solve asks it first, and so does the case file when it is built, for each static solve of the case; it says the refusal at `[solver]`. A refusal added there later is in both.
- **D9, the estimate** counts the preconditioner from the same rest and the same blocks as the solve, by the same functions.

## Checks

New files `crates/rcfd-api/tests/solid_case_cg_equations_f1674.rs` and `crates/rcfd-fem/tests/sa_cg_equations_f1674.rs`. The preconditioners are the six of the case file; `ic_fill` at the levels 0, 1 and 2, in both orderings. `cg` runs with its default tolerance 1e-10.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A a flat free face on a hot block of Tet10 of two materials, each preconditioner against the direct solver: displacement at every node, displacement of the face, stress | 1e-6 of the largest value | acceptance criterion: equal to the direct solver | 1e-9 | 1000 | code verification |
| A2 the force found on that face | 1e-6 of the force of the held face | as A | 1e-9 | 1000 | code verification |
| B the same with an oblique direction and a given force, and with two faces that share an edge | as A | as A | 1e-9 | 1000 | code verification |
| C the entries of the incomplete factor and the estimate of the memory, a flat face against the same face held, on a block of at least 20 000 unknowns, each preconditioner but the multigrid, whose memory is not estimated | 1.15 | acceptance criterion of the lead | 1.02 | 1.1 | comparison |
| C2 the entries that `--check` says against those that the solve tells | equal | D9 | equal | exact | code verification |
| D the iterations of the same pair, each preconditioner | 1.25 times those of the held face plus 10 for each face | D3: a few for each wide unknown | 1.0 and 4 | 2 | comparison |
| E `[fatigue.states]` with heat, a load and a flat face: each state against the direct solver | 1e-6 of the largest value | as A | 1e-9 | 1000 | code verification |
| F every pair of a solver (direct and the six) and a table of linear equations (flat faces, `[linear_constraints]`, `[supports]`, `[ties]`, `[rigid_sets]`, `[preloads]`, flat faces with each of the others that they go with), and shells with one of them: the check and the run accept or refuse together, with the same key | all | acceptance criterion | all | exact | input refusal |
| F2 where the run of F accepts, against the direct solver | 1e-6 of the largest displacement | as A | 1e-9 | 1000 | code verification |
| G a model that a flat face, a rigid set or a spring leaves free to move is refused with `RigidBodyMotionFree`, and the same model with the missing plane is not | all | D6 | all | exact | input refusal |
| H the library without the switch refuses as before | the same error | D7 | the same | exact | unchanged default |
| I every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

**Planted faults,** a patch each: (1) no unknown counts as wide: C must fail. (2) the border is left out of one side of the product: A must fail. (3) the case file does not ask `check_solver`: F must fail.

**Decision rule.** Done when A to I hold on every system the pull request runs on and the three faults are caught; partial otherwise.

## Not covered

- Contact solves. They have a direct factor and do not read `[solver]`.
- Modes and the other analyses with a factor of their own.
- A preconditioner that knows the coupling of a wide unknown.
- The sparse factor of ADR 0447 with linear equations; the case file does not offer it.

For the lead: roadmap entries

- F-1674: the proposal is `docs/roadmap/proposals/1756-F-1674.json`, written with the code.

## Amendment 1 (2026-12-31, before any run of the checks)

Small runs of the built program showed the following. No limit changes.

- **`[preloads]` were wrongly named in "The problem".** A case file with `[preloads]` or `[contacts]` refuses `[solver]` when it is read, also in `--check`, since these solves have a factor of their own. That stays. In check F the pairs with `[preloads]` are refused by both, at `preloads`.
- **D5, the room of the reduced matrix.** Its lists grew by doubling and were copied while the whole matrix was still there. They now start with the room of the whole matrix.

## Amendment 2 (2026-12-31, after the first hosted runs)

Runs 52908447138 (Linux) and 52908426828 (Windows). Check B failed on both: its **direct** solve was refused before `cg` was reached, with "constraint 467 closes a chain on itself". The other checks passed and the three planted faults were caught at their own assertions. No limit changes and no case is taken away; one is added.

- **The cause is older than this item (ADR 1748 D3).** The rows of a flat face came before those of the ties. At a node that a tie makes follow another, both on an oblique face, the row of the face had made one component depend on the node's other two. The tie's row for one of those two then found its own unknown in that expression. A face with a direction along one axis can not do this, since its rows hold one component only.
- **D3, changed for oblique directions:** the rows of a face whose direction has more than one component now come after those of the ties. First come the nodes that follow no other, and each further node comes after the nodes of the face that it follows, by a tie or by another flat face; a row that says nothing new by then is dropped as before. The node that takes the force is one that follows nothing, if there is one. For a direction along an axis the order is as it was.
- **What it can change:** a case with an oblique face that ran before gives the same solution up to rounding, not the same bits.
- **Seen while at it, not changed:** with a tie between meshes that do not match, an oblique face and edges held across it, the entry `force` is `null`, as D10 says. The displacement is given.

- **B, one case more:** two faces that share an edge where one is oblique, on the same tied bodies. With the first form of this change, which only put all nodes that follow others last, this case was still refused.

A small program ran these before the next hosted run: the three cases of B, two oblique faces with an edge, another oblique direction, and two of them with meshes that do not match. In each, the displacement and stress with every preconditioner of B lie within 1.1e-8 of the direct solve (limit 1e-6), and in the direct solves the force, where it is not `null`, is the given one to 1e-6 N.

## Results 1 (2026-12-31)

**After amendment 2,** at bce93e23f: runs 52919413528 (Windows) and 52919416450 (Linux) by name, the whole of `solid_case_cg_equations_f1674` and of `solid_case_flat_face_f1666`. All 16 tests passed on both systems, so B holds with its three cases, and A, C, C2, D, E, F and F2 hold too. The slowest is C and D, 82 s and 102 s. These runs keep no output of a test that passes, so no values are given for them.

**Before it,** at 149fe6115: runs 52908426828 and 52908447138, 68 test binaries. Only B failed on Windows. On Linux B failed, and two tests that are in the list of known differences of ADR 1311. G and H, which are in the library, passed there and their code has not changed since. The largest difference from the direct solve in A was 2.3e-9 (limit 1e-6). The three planted faults were caught there at their own assertions; they were not run again after amendment 2, and their patches still apply.

**Check I is open:** after amendment 2 only the two binaries above have run. The pull request runs the whole list.
