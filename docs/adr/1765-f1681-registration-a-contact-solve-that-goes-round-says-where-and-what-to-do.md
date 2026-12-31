# ADR 1765: F-1681 registration: a contact solve that goes round in a circle says where and what to do, and gets out by itself

Status: **REGISTERED 2026-12-31 in two parts.** Part 1, the message, before any hosted run of its checks. Part 2, the way out, gets its limits in an amendment before its code. Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1681-contact-circle.md` ([the brief](briefs/f1681-contact-circle.md)). Rules: `docs/process/agent-rules.md`, version 10. Base: `5be6e7a62`, the branch `solid-trial-9`. Builds on F-427 ([ADR 0507](0507-f427-registration-frictionless-contact-augmented-lagrangian.md)), F-1639 ([ADR 1720](1720-f1639-registration-a-contact-solve-that-goes-round-in-a-circle.md)) and F-1643 ([ADR 1724](1724-f1643-registration-the-contact-solve-of-a-joint-spends-its-time-in-the-matrix-factor.md)). Source: a complaint of a design session, passed on by the lead.

Size (agent): done; 0; 0; 0; 66034

## The problem

Tightening a bolted joint with contact at the joint and under the heads, no friction, four-node cells, ends before any load in "the active set cycled 4 times in one Newton solve". The message lists node numbers, hundreds of them, and says neither which contact it is nor what to do.

## The case here

A cover of 60 x 20 x 12 mm on a flange, two bolts at its ends whose heads reach 8 mm over it, 20 kN each, interference 1e-7 m, `condense = "on"`. The upper face of the cover has a ridge 0.03 mm high under the edge of each head. All of four-node cells; the meshes do not match.

- It ends in the same message, in the tightening, at the Newton iteration 8.
- **The cause is the size of the first steps.** At the start every point is closed by the interference. The first full Newton step opens most of them, the next closes too many, and so on: no iterate is near enough for the set of closed points to settle. This solve takes every Newton step whole. The solve with friction does not: it ends each step at the lowest energy (ADR 1698), and the 200 circles that it is allowed are for points that change between sticking and sliding.
- In other meshes of the same joint the first step opens **all** points of a body. The matrix is then singular, and the message is one about a pivot. It is the same fault.
- More load steps make the first step smaller. They divide the tightening too. Of 15 meshes and shapes of this joint on which one step failed, `steps = 10` got 13 through and `steps = 3` got 10. So it helps often and not always.
- An edge shared by four faces, far from the contacts, was in the mesh of the complaint. That mesh solves with a flat surface under the heads or with more load steps, so the edge does not stop the solve.

## Part 1: the message

- D1. The error of a circle names for each contact how many of its points open and close in turn, and the point with the largest pressure, with the pressure, the overlap there and the place in the undeformed model. Of the nodes at most 20 are listed, with the number of the others.
- D2. The error of a solve that ends at `max_iterations` has the same point for each contact. It already names the points that still change (ADR 1720). Where only rounding is left it says none of this, since neither surfaces nor steps are to blame.
- D3. Both advise more load steps and a look at the two surfaces at that place.
- D4. The words that were there stay where they were. No number of any solve changes.

The pressures belong to an iterate that is no solution. They point at a place and are no result.

## Checks of part 1

New test file `crates/rcfd-api/tests/solid_case_contact_circle_f1681.rs`, the case above.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| M1 | the circle: each of the three contacts with its number of points; the place under a head lies on the cover below it, with an overlap and a pressure above the mean of 2.1e8 Pa; the advice; length | all; 2000 characters | D1, D3 | all | none | code verification |
| M2 | `max_iterations = 3`: the same without the circle | all; 2000 characters | D2, D3 | all | none | code verification |
| M3 | `steps = 10` solves the case | solved | the advice must hold here | solved | none | solution verification |
| T | the tests that read the old messages, unedited: C1 of ADR 0507, C4 of ADR 1720, N1 and N2 of F-1653, R2 of F-1576 | pass | D4 | pass | none | unchanged default output |

Planted fault: the point with the smallest pressure instead of the largest. M1 or M2 must fail.

## Trial of part 1 (by hand, before any hosted run)

M1: 26, 8 and 8 points open and close in turn, largest pressure 1.06e12 Pa with an overlap of 4.4e-4 m under the edge of the head, 1086 characters. M2: 2.7e9 Pa, 1518 characters. M3: solved.

## Amendment 1, 2026-12-31: part 2, the way out

Written after the trial below and after a first version of the code, not before it as the head of this record promised. No check of this part had run. The limits are so set with knowledge of the trial, and its numbers are given beside them.

### The method

- D5. A solve of the linear body without friction that ends in an error is made once more, from the state at which it began, with the same forces and tolerances. A contribution from outside the contact, which need have no energy, keeps the plain error.
- D6. In the second try each step ends near the lowest point of the energy along it, by the search of ADR 1698. The energy is that of the whole model: elastic bodies, contact, loads, preload and prescribed values, also when the bodies are condensed.
- D7. Where the matrix is singular, since a body touches nothing, each open point with a face opposite gets 1e-6 of its stiffness in the matrix and none in the forces. The step is then much too long. The shares 1e-6, 4e-6, 16e-6, ... are tried until the energy rises, so that the body does not pass through the other one, and the search goes on below that share.
- D8. Points at the border of two target faces: as D1 of [ADR 1762](1762-f1678-registration-friction-with-symmetric-points-converges.md), with or without `symmetric_points`. A point beside the target that is about to come over it gets that face. The faces are held too after three iterations in a row in which only faces changed.
- D9. The log says why the first try ended and that the second begins. The report gets `contact_out_of_circles`: per load step the solves begun again, and the points that would now take another face with the largest change of their gap. If the second try fails, the message is that of part 1 for its last state and says that whole steps did not end either.
- D10. A solve that ends today computes nothing new and keeps its bytes, and its report has no new entry. The saved state of a solve gets a new form, since a second try is resumed as such; checkpoints of the old form are refused.

M1 changes with this: its case is now solved, so the message is read in the log. That test was on no other branch.

### Is the answer the same?

Without friction and with the faces given there is one lowest energy, so one answer. The faces are not given: each point takes one of the other surface, and near a border of two it can take either.

- **On twelve joints that solve today in one load step** ten end with the same closed points.
  - In nine the pressures differ by at most 3e-5 of the largest. That is the tolerance: with a tighter one, tried on three of them, 3e-8 is left; on two more 2e-6 and 1.3e-5 are left.
  - In one, no solve began again, and still they differ by 7e-4: one point was held at a border with ten steps.
  - In two, a solve with ten steps ends in an error today and began again; they differ by 5e-5 and 3e-3.
  - With friction 0.15, where the way matters, three joints differ by up to 2e-4.
- **The second try forced on the same joints** ends within 2e-6 of the plain solve.
- **On the fifteen that fail today** the closed points of one step and of ten are the same too. In ten of them the pressures differ by at most 1e-4. In the others by up to 5e-3, and in all of these but one, one of the two solves had held two or three points to a face where another was as near. It can be either of the two, also the plain one. In the last, no face was held in the end, and still there are two answers 3e-4 apart.

So near a border of two faces there are several states in balance. That holds for the plain solve as well (ADR 1720), whose report stays silent of it, since it keeps its bytes. After a second try the report always says when faces were held, also when no point would take another face at the end. It cannot see a second answer that no hold led to.

### Checks of part 2

In the same test file; the fifteen joints are a cover of 4, 8 or 12 mm on a flange, plain or with a ridge of 0.03, 0.1 or 0.3 mm, on three meshes.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| M1 | as in part 1, read in the log; then solved | all | D9 | all | none | code verification |
| M2 | as in part 1, and that both ways failed | all | D9 | all | none | code verification |
| W1 | the fifteen joints in one load step: solved, and told in log and report; iterations of all solves with the failed tries; closed points against ten load steps; largest difference of pressure and of displacement over the largest value | yes; 80; equal; 1 % | the trial | yes; 63; equal; 0.5 % | none; 17; none; 0.5 % | solution verification |
| B | the contact tests that are there, unedited; three joints that solve today by hand against the program before | pass; equal bytes | D10 | pass | none | unchanged default output |

Second planted fault: the whole step in the second try as well. W1 must fail.

Decision: all met: done. A joint of W1 that does not solve is named with its reason; no limit changes.

## Amendment 2, 2026-12-31: one answer, whatever the way

Written after the measurements by hand below and before any run of its tests. The lead asked for it: a wrong answer without a word is worse than none.

### The cause

The contact looks up in every iteration which face lies opposite a point, in the deformed state. The search takes a point up to 1 % of a face beyond an edge, and a held face up to 2 % (ADR 1720). A point at the outline of its body that slides a little further has no face any more and loses its whole force, though nearly all of its area still lies on the other body. So the state at the end depends on the way: on the load steps, and on when faces were held.

- **Two equal blocks, straight edges, even pressure of 50 MPa**, the upper one slid by 0.05 mm on cells of 3 mm. In one load step a whole row at the edge bears nothing and the next bears 75 to 79 MPa. In ten steps the pressure is even. At 0.07 and 0.1 mm both lose the row.
- **Two blocks with an eccentric load whose outlines miss each other by up to a part of a cell**, one load step against ten:

| Largest mismatch, cells | Cases | Pressure more than 1 % of the largest apart | Largest difference |
| --- | --- | --- | --- |
| 0 | 3 | 0 | 0.4 % |
| 0.01 | 12 | 1 | 94 % |
| 0.03 | 12 | 6 | 100 % |
| 0.3 | 12 | 1 | 39 % |
| 1 | 12 | 1 | 6 % |

So a small mismatch, of the size of the limit of the search, is worse than a large one: with a large one a point has a face or has none, and no small slide changes that. Meshes that nearly match are not safe.

### What does not serve

- **The state of lower energy.** A point without a face is one constraint less, so the state that lost points always has the lower energy.
- **The same limit for the search and for a held face.** The control blocks still gave different pressures for one step and ten.
- **Counting a point at the outline while half of its area lies opposite.** This cured the control blocks for every slide up to 0.8 mm, but other joints still had two answers, now by points that change between two faces.

### The option

- D11. `sliding = "small"` in `[contact_solver]`: every contact point keeps the place opposite and the normal of the undeformed model. The gap is then linear in the displacement, and without friction a solve has a single lowest energy, so a single answer. `"finite"`, the default, searches as before and gives the same numbers. The case file writes and hashes the key only when it is not the default. With the total Lagrangian body it is refused.
- D12. With `"small"` the report says for each contact how far a closed point slid along the other surface and the mean edge of the faces there, and warns above a fifth of that edge.
- D13. The report warns of points that bear nothing though they would lie in the other body by their undeformed places, there at most 5 % of a face beyond its edge, and slid by at most a fifth of a face. With `"finite"` it warns also of points held to a face where another is as near, if their gap would change the pressure by more than 1 % of the largest. This holds for a solve with whole steps too.

The bodies are linear: strains and turns are small, and the forces act on the undeformed shape. Places taken from the undeformed shape belong to the same approximation.

**Limits.** A point that lies more than 1 % of a face beyond the outline in the undeformed model bears nothing, with either value, though most of its area may lie on the other body. With `"small"` that no longer depends on the way, and D13 tells it; the pressure at the nodes beside it is still too high. A point that slides across faces keeps its first place. A surface that is sloped or stepped against its partner and slides along it changes the gap by slide times slope only as far as the normal there says it; an edge of a step is not followed. In such a joint the place along the joint matters too: where the model is held along the joint then changes the pressures, while with flat surfaces it does not. With friction the way matters by nature, and D11 promises no single answer.

A circle in which points change faces ends with the option as well. A circle of points that only open and close is left to part 2.

### Checks of amendment 2

New test file `crates/rcfd-api/tests/solid_case_contact_sliding_f1681.rs`, two blocks of linear tetrahedra. Fifteen cases for U2 to U4: mismatch 0, 0.03 (two patterns), 0.3 and 1 cell, slid by 0, 0.035 and 0.1 mm.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| U1 | the even blocks slid by 0, 0.05, 0.1 and 0.7 mm, one step and ten: all points closed; largest distance from 50 MPa | all; 1e-3 | exact: p = 50 MPa | all; 1e-5 | none; 1e-3 | code verification |
| U2 | one step against ten: points closed in one only; largest pressure difference over the largest pressure | 0; 1e-3 | D11 | 0; 4e-4 | none; 6e-4 | solution verification |
| U2 | the pin at the other end, the same difference | 3 % | flat surfaces | 1 % | 2 % | solution verification |
| U3 | a load larger by 1 %, the same difference | 3 % | the pressure follows the load | 1.5 % | 1.5 % | solution verification |
| U4 | `"finite"`, one step against ten: every case more than 3 % apart is told in one of the two reports; there is such a case | all; 1 | D13 | all; 5 | none | code verification |
| U5 | the way in the report for a slide of 0.1 and 1.5 mm; the warning at the second only | 2 %; yes | D12 | 0.1 %; yes | 1.9 %; none | code verification |
| U6 | `"small"` and no slide: with a mismatch of up to 0.03 of a cell the points beside are told, with straight outlines not | yes; no | D13 | yes; no | none | code verification |
| B2 | the contact tests that are there, unedited; by hand, cases of the default against the program before, byte for byte | pass; equal | D11 | pass | none | unchanged default output |

Planted fault: with `"small"` the places are looked for in the deformed state. U2 must fail.

### Trial of amendment 2 (by hand on Windows, before any hosted run)

- U1: 5e-13. U2: 2.5e-5 against ten steps, no point closed in one only; 0.3 % with the other pin. U3: 1.0 %. U5 and U6 as registered.
- **U4: one case of the fifteen has two answers** with `"finite"`, 81 % apart, not five as estimated: the patterns of the outlines are others than in the table above. A first form of D13 counted only points with a face within 1 % in the undeformed model and missed this case, whose point lies a little further beyond. D13 and U6 above are the form after that.
- `sa_contact.mutation.patch` and `solid_case_joint_f1639.held.mutation.patch` did not apply to the code of part 2 any more. The code was put in another order, so that both apply unedited.

## Amendment 3, 2026-12-31: a checkpoint of the form before goes on

Asked for by the lead, before the hosted run was read. D10 refused checkpoints of the old form. The default search needs nothing that they lack.

- D14. The new form 4 is form 3 with the new numbers at its end: the points of D9 that rest on held faces, for each solve, and the step lengths of a solve that was not at its end. A state of form 3 is read as well, with none of either. A state says nothing of `sliding` when it is the default, so one of form 3 fits; with `sliding = "small"` it is refused as one of another contact.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| U7 | a run of four load steps stopped in the third, its state put into form 3: it goes on, largest pressure difference from the run without a stop over the largest pressure; with `sliding = "small"` it is refused and the message names the key | 1e-10; refused | K1 of ADR 1743; D14 | 1e-13; refused | 1e-10; none | code verification |
| U8 | by hand: three states that the program before wrote (without friction, with friction, ten load steps) go on with this program and with that one: the result files | equal bytes | D14 | equal | none | unchanged default output |

By hand before the hosted run: U8 met for all three states. Against the run without a stop the pressures of each differ by at most 2.4e-13 of the largest, with either program. The default against the program before, 28 cases with one and ten load steps, some with friction: 27 of them solved before, and their result files have equal bytes. So have 24 of the reports; the other three, pairs of blocks with a mismatch of up to 0.03 or 0.3 of a cell, got the new warning and its entry. The last case, a mismatch of up to 0.03 in one load step, ended in an error before and solves now by the second try.

## Addendum 1, 2026-12-31: the hosted runs

Code: `ff1dbb2b8`. Every check of parts 1 and 2 and of the amendments 2 and 3 is met on both systems.

| Run | What | Result |
| --- | --- | --- |
| [53009380761](https://github.com/c4ss/rcfd/actions/runs/53009380761), Windows | 59 test files: the three new ones and those of contact, joints, preload, states and projects | 250 passed, 1 failed, 42 ignored |
| [53012682397](https://github.com/c4ss/rcfd/actions/runs/53012682397), Linux | the new tests; the six patches with planted faults | 13 passed; all six caught |
| [53020158173](https://github.com/c4ss/rcfd/actions/runs/53020158173), Windows | the test that failed in the first run, with the runner built | passed |

- **The failure of the first run** was one of the workflow: `k11_a_cancelled_project_run_is_continued` needs the program `rcfd-runner`, which the workflow had not built, and it stopped at once. The third run built it. It is one run more than the two planned.
- **No existing test was edited**, and none turned red by the new warning.
- U1: 5e-13. U2: at most 2.5e-5 between one step and ten, 0.3 % with the other pin. U3: 1.0 %. U4: one case of fifteen has two answers with `"finite"`, 81 % apart, and it is told. U7: no difference. W1: at most 0.5 % of the largest pressure, up to 63 iterations.
- On a larger bolted joint of a user the option converged in one load step and agreed with ten.

**Decision: done.** Size (actual): done; 0; 0; 0; not measured.
