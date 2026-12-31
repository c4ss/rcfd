# ADR 1724: F-1643 registration: a contact solve that factors the linear bodies once

Status: **REGISTERED 2026-12-28, written before any code of F-1643 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1643-contact-condense.md` ([the brief](briefs/f1643-contact-condense.md)). Rules: `docs/process/agent-rules.md`, version 10. It follows [ADR 1720](1720-f1639-registration-a-contact-solve-that-goes-round-in-a-circle.md), which looked at where the time of an iteration goes and repaired the small part.

Size (agent): done; 0; 0; 0; 165513

## The problem

ADR 1720 ranks the parts of an iteration, in words and without a table of times:

| Part of one iteration, several ten thousand unknowns | Share, by ADR 1720 |
|---|---|
| Numbers of the factor | the most by far |
| Order and symbolic phase, when the pattern changed | second |
| Adding up and reducing the matrix | third |
| Search and contact forces | next to nothing |

Each load step has several updates of the contact forces, each update several iterations, and each iteration factors the matrix of all bodies anew. Only the entries at the contact change. The bodies are linear, so the rest of the matrix is the same from the first iteration to the last.

## The design

**D1, the condensed bodies.** After ties and constraints are applied, `K` is split into the unknowns `c` that a contact entry can touch and all others, `i`. `c` holds the nodes of both surfaces of every contact, taken through the ties. With `c` ordered last,

`K_ii = L D L^T`, `S = K_cc - K_ci K_ii^-1 K_ic`.

`S` is what the multifrontal factor leaves when it stops before the first column of `c`. `rcfd-linalg` gets that stop: `CondensedLdlt`, on the kernel of `SupernodalLdlt`, which keeps its bits. `i` is ordered by nested dissection of its own pattern.

**D2, an iteration.** The Newton iteration stays as it is, with its residual `r` on the whole model, its updates and its tests. Only its linear solve changes: with the contact entries `C` of the iteration,

`(S + C) x_c = r_c - K_ci K_ii^-1 r_i`, then `x_i = K_ii^-1 (r_i - K_ic x_c)`.

This is the same linear system, solved in another order. So the residual of the whole model is tested in every iteration, not only at the end of a step.

**D3, fewer dense factors.** With `m` unknowns in `c` a dense factor of `S + C` takes `m^3/3` multiply-adds. A joint of 60 thousand nodes whose whole split face is in contact has `m` about 8700, and `m^3/3` is 2e11. That is as much as a sparse factor of the whole model, so D2 alone would gain nothing there. The proposal did not see this. Therefore the dense factor of an earlier iteration is kept and used as the preconditioner of conjugate gradients on `S + C`. If few contact points changed, `C` differs from the earlier one by a matrix of low rank, and conjugate gradients then need few steps (at most the number of different eigenvalues, in exact arithmetic). A step costs about `2 m^2`. It stops at `1e-12` of the right-hand side. It is given up, and `S + C` factored, after `max(10, m/20)` steps, which together cost at most about 0.3 of a dense factor, or when a direction without positive curvature appears. When the dense factor refuses a pivot, the iteration takes the tangent without its curvature part, as today.

**D4, the choice.** `[contact_solver] condense = "off"` (default, today's bits), `"on"` or `"auto"`; `ContactOptions::condense` in the library. `auto` condenses when `P + 4 m^3/3 < 10 F`, with `P` the multiply-adds of D1 and `F` those of one factor of today, both counted from the patterns before any number is computed. The 4 and the 10 are my guesses of the dense factors and of the iterations; the ladder below reports what they are.

**D5, back to today's way,** with the reason told in the progress line, in the result and in the report:

- `auto` finds no gain, with both numbers;
- `m` is above 20000 (3.2 GB for `S` and its factor);
- `K_ii` refuses a pivot: a body is not held without its contact nodes;
- the total Lagrangian body, the coupled friction of ADR 1698 (its tangent is not symmetric), or a contribution other than the contact.

**D6, once per mesh, material and constraints.** The condensed bodies are kept over the updates, load steps and stages of a solve. A handle in the options keeps them over solves in one process, compared by the bits of `K` and by `c`. The tightening and the loads of a preloaded case have different constraints, so they condense once each. Between two runs of the program nothing is kept; that would be a file of the size of the factor, and is left as a follow-up.

**D7, the progress line.** One line when the bodies are condensed (unknowns, contact unknowns, seconds) or why not. The lines of the iterations stay.

**Published source.** Static condensation of linear bodies to their interface unknowns: Guyan, *AIAA Journal* 3 (1965) 380, known to me and not read again; here it is exact because the problem is static. The partial factor as Schur complement follows from the block elimination above.

## The cases

General ones, made for this. `J` is the joint of ADR 1720: a base and a cover of 20 x 20 x 15 mm, Tet10, meshes that do not match, nut, bolt and head tied beside them, 5 kN of preload, then 2 kN of lift. `B` is base and cover alone: the base held below, the cover held in `x` and `y` on two sides and pressed by 20 MPa on half its top, so that part of the joint opens. `B` has only contact to hold the cover in `z`.

| Case | Cells of the cover and of the base | Nodes, about |
|---|---|---|
| J1 | 3,4,2 and 2,3,2 | 1000 |
| J5, B5 | 7,7,4 and 8,8,4 | 5000 |
| J20, B20 | 12,12,7 and 13,13,7 | 20000 |
| J60, B60 | 18,18,10 and 19,19,10 | 60000 |

Further on small meshes: `P`, a press fit (interference 10 µm, two blocks); `F`, `J1` with friction 0.15 and two stages; `T`, `J1` with the cover tied to a third block. For scale, `G`: the cover and the base as one block of the same number of cells without contact, by the `cg` solver.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S0 | without the key: the existing contact tests and `baseline_hashes`, unedited | pass | rule 3 | pass | exact | unchanged default output |
| S1 | `CondensedLdlt` on sparse matrices with a random kept set: `S` against the dense Schur complement, and its solve against `SupernodalLdlt` | `<= 1e-12` relative | [tolerances.md](../process/tolerances.md), only rounding separates the two | 1e-14 | 100 | code verification |
| S2 | **J1, B5, P, T: displacement, contact force and bolt force with `on` against `off`**, largest difference over the largest value | `<= 1e-8` | tolerances.md, same discrete problem by two routes | 1e-10 | 100 | code verification |
| S3 | F, with friction: the same, and slip | `<= 1e-6` | the default `tolerance` of `[contact_solver]` in [the case file](../solid-case-file.md), 1e-6 of the face size, which is also the accepted miss of a sticking point | 1e-9 | 1000 | code verification |
| S4 | the relative residual on the whole model with which every solve of S2 ends | `<= 1e-10` | tolerances.md, linear solver residual | 1e-11 | 10 | code verification |
| S5 | the second of two loads on one mesh through one handle: no new condensation, and the answer of a fresh solve | 0 new; `<= 1e-8` | as S2 | 0; 1e-10 | exact; 100 | code verification |
| S6 | a body on fewer than three contact nodes, a coupled friction, and `auto` on a small case: today's bits, and the reason told | equal bits, reason there | D5 | equal | exact | code verification |
| S7 | **B60 and J60: time of all matrix work with `on` against `off`** | `<= 0.5` | the lead's target, a few factors and not one per iteration | 0.3 | 1.7 | code verification |
| S8 | **B60 and J60: time of all matrix work with `on`, per condensation, over the mean time of one factor with `off`** | `<= 6` | as S7 | 4 | 1.5 | code verification |
| S9 | peak memory at B20, B60, J20, J60, `on` over `off` | reported | - | about 1 | none (reported) | code verification |
| S10 | the ladder: iterations, dense factors, steps of conjugate gradients, seconds, and G | reported | - | - | none (reported) | code verification |

S7 to S10 are measured once per case with the program on one machine with 4 threads, the two ways one after the other.

**Planted faults,** one patch: the contact entries of the first iteration are kept for all later ones. S2 must fail. By hand, not committed: the sign of one update of `S`; S1 must fail.

**Decision rule.** Done if S0 to S8 hold and the fault is caught. If S1 to S5 miss, the key is not delivered. If S7 or S8 misses, partial, and the numbers say from what size on it pays.

**Not covered.** Contact in time or in modes. Keeping the condensed bodies in a file. More than one contact patch of very different size. A dense factor that uses that `S` has one block per body.

**Runs.** The ladder on the machine of the project, at most 4 threads. The tests with the pull request, on Linux and Windows; at most 1 job hour.

## Amendment 1 (2026-12-28, before the run of the checks it governs)

One small joint had run by hand when this was written (J1 and B1, `on` and `off`). It changes no limit.

- **S6** named a body on fewer than three contact nodes. A contact is between surfaces, and a face has at least three corners that are not in one line, so there is no such body. The row takes in its place thin plates with most nodes at the contact, for which `auto` must decline, and the total Lagrangian body. A body without any contact or constraint fails today as well.
- **B does not open.** It was described as opening on half of its face. In B1 all points stay closed, because the cover is thick. B is thus the case with few changes and J the one with many, whose joint opens under the preload.
- **D5, memory.** Three dense matrices of order `m` are alive at once, not two: `S`, `S + C` and the earlier factor. At `m` 20000 that is 4.8 GB.

## Addendum 1 (2026-12-28): the first condensed cases

Interim. Run by hand with `examples/contact_ladder_f1643.rs` (release build of the code commit `F-1643: condensed bodies in the contact solve`), 4 threads, Windows, one run each, on a machine that others were using too. The seconds are therefore rough. No registered test has run yet, and J60, B60 and G are still to do, so S7 and S8 are open.

| Case | Nodes | Unknowns, at the contact | Iterations | Matrix work `off`, s | Matrix work `on`, s | Ratio | One factor `off`, s | `on` per condensation, in such factors | Peak `off`, `on`, MB |
|---|---|---|---|---|---|---|---|---|---|
| J1 | 890 | 2120, 266 | 28 | 4.5 | 0.36 | 0.08 | 0.16 | 1.1 | 57, 38 |
| J5 | 5026 | 13838, 1478 | 27 | 66 | 9.0 | 0.14 | 2.4 | 1.8 | 415, 310 |
| J20 | 20710 | 59466, 3958 | 35 | 1155 | 154 | 0.13 | 33 | 2.3 | 2425, 2262 |
| B1 | 625 | 1537, 266 | 5 | 0.64 | 0.08 | 0.12 | 0.13 | 0.6 | 45, 32 |
| B5 | 4761 | 13255, 1478 | 3 | 6.6 | 2.0 | 0.31 | 2.2 | 0.9 | 393, 245 |
| B20 | 20445 | 58883, 3958 | 4 | 269 | 25 | 0.09 | 67 | 0.4 | 3367, 1165 |

J condenses twice, for the tightening and for the loads. Of the 154 s of J20, 57 s are the two condensations; the other 97 s are 7 dense factors and 4508 steps of conjugate gradients.

**The answers.** Displacement within 1.5e-14 of today's way, relative to the largest, contact force and bolt force within 2e-14, the same number of iterations and of closed nodes in all six. The limit of S2 is 1e-8. The last residual on the whole model was at most 2.9e-13 in each (S4: 1e-10).

**What this does not show.** Friction, the press fit, the tied block, the second load and the ways back have not run. `S` of about 60 thousand nodes has `m` near 8400, nine times the work of J20 in each dense factor. In J20 a step takes about 20 ms, bounded by memory, so there the steps are likely to weigh more than here.

**Changes of form above,** made with this addendum for the process report: the word for the kind of S7 to S10, the wording of the source of S3, and the size of the reading list, of which a part of `contact.rs` was not read. No limit, check or estimate changed.

## Amendment 2 (2026-12-28, before J60, B60 and G are run): when today's way takes too long

Today's way on J60 and B60 is stopped after two hours each. No limit changes. If the stop ends a run:

- Its time is **reckoned, not measured**, and marked so: the mean time of matrix work per iteration that it managed, times the iterations of the condensed run. In the six cases of addendum 1 both ways had the same number of iterations.
- S7 is judged with that time, and S8 with the mean time of one factor that it managed.
- With fewer than five iterations done, S7 and S8 are not decided for that case, and count as not met.
- Its answer cannot be compared, so S2 says nothing at that size. The residual on the whole model of the condensed run is reported.

The committed fault solves with the first factor alone and no longer tests it against the entries of the iteration, which is what the registered fault says: the contact entries of an earlier iteration are kept. The Newton iteration still tests the residual on the whole model, so I expect it to fail by not converging where many points change (J1), not by a wrong answer.

## Amendment 3 (2026-12-30, after the first run of the tests, before J60, B60, G and the larger friction cases)

[Run 52297630656](https://github.com/c4ss/rcfd/actions/runs/52297630656) (ubuntu-24.04) ended red. What it says is in addendum 2; this changes what the next runs do.

- **S5, a fault of the test.** The last part expects one condensation for another material and found two, because the count also held that of the fresh solve before it. The count is now taken anew before that part. The limit stays.
- **Where the ladder runs.** J60 and B60 may need more memory than this machine has free, and it is not quiet. They run on one ubuntu-24.04 runner (4 threads, 16 GB), all of them in one job, so that both ways see the same machine. The time of an iteration that a stopped run managed is taken from the times of its progress lines, so it holds the assembly too.
- **S9 gets a limit.** ADR 1738 names memory as the second half of the complaint, at about 60 thousand nodes.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S9 | **peak memory of B60 and J60, `on` over `off`**; a stopped run counts with the peak it reached | `<= 1` | the condensed way must fit wherever today's fits | 0.7 | 1.4 | code verification |
| S11 | **friction, F5** (F on the mesh of J5): as S3 | `<= 1e-6` | as S3 | 1e-12 | 1e6 | code verification |
| S12 | friction, F20 with `on`: time and peak memory | reported | - | - | none (reported) | code verification |

If S3 or S11 misses, `condense` is refused with friction, whatever the other rows say. S11 runs with the ladder.

## Addendum 2 (2026-12-30): the tests on Linux

[Run 52297630656](https://github.com/c4ss/rcfd/actions/runs/52297630656), ubuntu-24.04, the tree of `725191366` and a workflow file. It ended red.

| Id | Measured | Limit | Met |
|---|---|---|---|
| S1 | seven matrices of 27 to 729 unknowns, 0 to 414 kept: `S` 2.2e-15, solution 1.2e-15, product 8.9e-16 off at most | 1e-12 | yes |
| S2 | J1, T1, P1, B5: displacement 1.2e-14, contact force 2.1e-14, bolt 5.1e-15 off at most | 1e-8 | yes |
| S3 | F1: displacement 1.1e-14, friction force 1.5e-13, largest slip 2.1e-14 off | 1e-6 | yes |
| S4 | largest last residual of J1, T1, P1, B5 | 1e-10 | yes: 2.9e-13 |
| S5 | second load: no condensation, the bits of a fresh solve; the last part miscounted (amendment 3) | 0; 1e-8 | not decided |
| S6 | thin plates under `auto`, coupled friction, total Lagrangian: equal bits, each with its reason | all | yes |
| S0 | `baseline_hashes` and the case files with bodies, preload, friction and joint pass; seven tests of recorded bits fail | pass | Linux can not decide it |
| Faults | the committed one: S2 fails; the sign of one update of `S`: S1 fails by 0.4 to 0.8 | caught | yes |

**The seven older tests** are `sa_supernodal_f624_bits` of `rcfd-linalg` and, of `rcfd-fem`, `sa_contact_f601_default_bits`, `sa_contact_f615_default_bits`, `sa_contact_project_f604_default_bits`, `sa_newton_f618_default_bits`, `sa_newton_f624_bits` and `sa_newton_reuse_f624`. All seven are rows of part A of `docs/investigations/f1311-linux-gate/skip-list.tsv`: their hashes were recorded on Windows and the gate on Linux skips them. For the first, ADR 1618 (its section on the tests, on main) records the four numbers that Linux gives without this change; they are the four of this run. For the other six the run on Windows decides S0. The singular pivot at node 387 is the recorded outcome of one of their cases and no new failure.

## Addendum 3 (2026-12-30): friction at 5 thousand nodes, by hand

F5 with the ladder program on the machine of the project (Windows, 4 threads, one run each, other programs at work). S11 is judged by the ladder on the runner; this came first.

| | `off` | `on` |
|---|---|---|
| Iterations, tightening and loads in two stages | 178 | 178 |
| Matrix work, s | 396 | 16 |
| Whole run, s | 430 | 44 |
| Peak memory, MB | 451 | 315 |

Displacement 1.3e-14, contact force 4.4e-15, friction force 4.4e-14, largest slip 3.6e-14 and bolt 4.4e-16 apart, relative (limit of S11: 1e-6). 73 % of the closed area slides at the end, so the case is one of real slip. The gain is larger than without friction, because the iterations are many and few points change in each: 19 dense factors served 178 iterations.

## Addendum 4 (2026-12-30): the tests on Windows

[Run 52848965179](https://github.com/c4ss/rcfd/actions/runs/52848965179), windows-latest, green in every step.

| Id | Measured | Limit | Met |
|---|---|---|---|
| S0 | the six tests of recorded bits of `rcfd-fem`, the one of `rcfd-linalg`, all contact tests, the case files with bodies, preload, friction and joint, and `baseline_hashes` | pass | yes |
| S1 | passed | 1e-12 | yes |
| S2 | J1, T1, P1, B5: displacement 1.2e-14, contact force 2.1e-14, bolt 5.1e-15 off at most | 1e-8 | yes |
| S3 | F1: displacement 1.1e-14, friction force 1.5e-13, largest slip 2.1e-14 off | 1e-6 | yes |
| S4 | largest last residual | 1e-10 | yes: 2.9e-13 |
| S5 | second load: no condensation, the same bits as a fresh solve; another material: one | 0 and 1; 1e-8 | yes |
| S6 | thin plates under `auto`, coupled friction, total Lagrangian: equal bits, each with its reason | all | yes |
| Faults | both caught, S2 and S1 fail | caught | yes |

So the change moved none of the recorded bits. Open are the rows of the ladder: S7 to S12.

## Addendum 5 (2026-12-31): the ladder, S7 to S12

[Run 52848965193](https://github.com/c4ss/rcfd/actions/runs/52848965193), one ubuntu-24.04 runner (Xeon Platinum 8573C, 4 threads, 16 GB), all cases in one job, one run each.

| Case, way | Nodes | Whole run, s | Matrix work, s | Of it condensing, s | Iterations with a solve | Factors | Steps of conjugate gradients | Peak, MB |
|---|---|---|---|---|---|---|---|---|
| B60 `off` | 60825 | 4076 | 4068 | - | 11 | 11 sparse | - | 12388 |
| B60 `on` | 60825 | 248 | 241 | 203 | 11 | 1 dense | 136 | 5119 |
| J60 `off`, stopped | 61090 | over 7200 | - | - | 19 done | 19 sparse | - | 11637 reached |
| J60 `on` | 61090 | 1548 | 1529 | 568 | 45 | 5 dense | 11484 | 9692 |
| F5 `off` | 5026 | 472 | 450 | - | 178 | 178 sparse | - | 747 |
| F5 `on` | 5026 | 46 | 21 | 4 | 178 | 19 dense | 7786 | 365 |
| F20 `on` | 20710 | 446 | 352 | 74 | 201 | 19 dense | 20299 | 2489 |
| G60, no contact, `cg` | 62361 | 131 | - | - | - | - | - | 2027 |

**J60 `off` was stopped after two hours,** in its 20th iteration, still in the tightening. By amendments 2 and 3: 19 iterations took 6979 s by the progress lines, 367 s each with the assembly, so 45 iterations are **reckoned, not measured,** at 16500 s.

| Id | Measured | Limit | Met |
|---|---|---|---|
| S7 | B60 0.059; J60 0.093 (reckoned) | 0.5 | yes |
| S8 | per condensation, in factors of today's way: B60 0.65 (one factor 370 s); J60 2.1 (367 s, reckoned) | 6 | yes |
| S9 | B60 0.41; J60 0.83, against the peak that the stopped run had reached | 1 | yes |
| S10 | the table | reported | - |
| S11 | F5: displacement 1.3e-14, contact force 4.4e-15, friction force 4.4e-14, largest slip 3.6e-14, bolt 4.4e-16 apart | 1e-6 | yes |
| S12 | F20 `on`: 446 s, 2489 MB | reported | - |

**The answers at 60 thousand nodes.** B60: displacement 7.2e-15 and contact force 5.6e-15 apart, 1369 closed nodes in both. J60 has no second answer to compare with. In the 21 progress lines that both of its runs wrote, the residuals agree to the four digits shown, except one at the level of rounding (9.1e-15 and 9.6e-15), and the points that changed are the same in number. The last residual of J60 `on` on the whole model is 2.1e-14.

**By the decision rule F-1643 is done:** S0 to S9 and S11 hold and both faults are caught. `condense` may be used with friction, but not with the coupled one, which D5 refuses. The answers with friction were compared up to 5 thousand nodes.

**What stays dear.** In J60 the two condensations are 568 s of 1529 s; most of the other 961 s are the 11484 steps. The memory of J60 has less room than its limit suggests, since 9.7 GB is close to what a machine of 16 GB can give. The cost of an iteration and of a further load is F-1669, ADR 1751.
