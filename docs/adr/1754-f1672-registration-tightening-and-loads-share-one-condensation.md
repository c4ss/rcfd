# ADR 1754: F-1672 registration: tightening, loads and load states share one condensation

Status: **REGISTERED 2026-12-31, written before any code of F-1672 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1672-one-condensation.md` ([the brief](briefs/f1672-one-condensation.md)). Rules: `docs/process/agent-rules.md`, version 10. Base: the trial branch of the solid items with F-1669 merged in, so F-1643 ([ADR 1724](1724-f1643-registration-the-contact-solve-of-a-joint-spends-its-time-in-the-matrix-factor.md)), F-1656 ([ADR 1737](1737-f1656-registration-fatigue-states-with-contacts-friction-and-preloads.md)) and F-1669 ([ADR 1751](1751-f1669-registration-each-iteration-of-a-condensed-contact-solve-costs-less.md)) are in it.

Size (agent): done; 0; 0; 0; 80672

## The problem, measured

With a preload the bodies are condensed twice, for the tightening and for the loads. In J20 of ADR 1724 (20 thousand nodes) that is 32 s of the 42 s of matrix work that F-1669 left (addendum 2 of ADR 1751).

**Why twice.** The matrices differ in one unknown per section. A section holds pairs of nodes `(q, p)` with `u_p - u_q = s n`. In the tightening `s` is free, and it is carried by one component `a` of the first pair, `p0`. Under load `s` is given. So the tightening has the unknown `u_(p0,a)` more, and with `s` given it moves with `u_(q0,a)`: the change of basis is `u_(p0,a) = u_(q0,a) + s n_a`, not `u_(p0,a) = 0`.

The states of `[fatigue.states]` have the sections locked and the same constraints, so among each other they share the condensation already (D6 of ADR 1724). Only the tightening before them has its own.

## The design

**D1, the unknowns of a section stay with those of the contacts.** `u_(q0,a)` and `u_(p0,a)` of each section are kept in the condensation beside the unknowns that a contact can touch, two more per section. The caller that cuts the bodies names them to the handle that keeps the condensed bodies.

**D2, when a condensation is used again.** Let `T1` and `T2` be the transformations of the constraints, `x = T q + g`, of the solve that condensed and of this one. The condensation is used again when all of this holds:

- the stiffness of the bodies before the constraints has the same bits;
- `T2 = T1 B`, where `B` holds the rows of `T2` at the independent unknowns of `T1`, exactly and not within a tolerance;
- every eliminated unknown of `T1` is one independent unknown of `T2`, alone and with the factor 1, and none of them can be touched by a contact now.

Then `K2 = B^T K1 B`, and with `Bc` the part of `B` at the kept unknowns the condensed matrix is `S2 = Bc^T S1 Bc`. The product with `S2` goes through `S1`, and a dense factor is made from `S2` written into its own place, so **no second dense matrix is held**. With `B` the unit matrix this is what D6 of ADR 1724 does today.

**D3, the dense factor of the solve before** is a start for the next one only when `Bc` is the same. After a tightening the loads make their own, as today.

**D4, otherwise the bodies are condensed again,** and the solve says why: another stiffness (another material, temperature, or the springs of a body that starts open), or other unknowns held. The progress line says it, and the report has it in `contact_condensation` under `again`. Under `reused` it says whether the condensation of an earlier solve was used. Both keys are new in that entry, which is there with `condense` only.

**D5, nothing else changes.** Without `condense` no new code is reached but an empty list.

The saved state of F-1661 holds what became of the condensation, so it holds the two new words too. A file saved before does not continue; none has been in a release.

## Checks

Cases of ADR 1724 (`J`, `F`, `B`, sizes 1, 5 and 20 thousand nodes), and further: `O1`, `J1` whose section has a normal tilted by `[0.1, 0, 1]` over the same layer of faces; `D1`, `J1` with a second nut, bolt and head at `y = 20 mm` and a second preload; `A1`, `J1` with `[fatigue.states]` of three states, without load, with half and with the whole lift. "Old" is the base, commit 770b83060.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| N0 | without `condense`: the contact tests, those of F-1656, F-1660 and F-1661, and `baseline_hashes`; with it, the tests of F-1643 and F-1669; all unedited | pass | rule 3 | pass | exact | unchanged default output |
| N1 | J1, J5, O1, D1: displacement, contact force and bolt force, `on` against `off`, largest difference over the largest value | `<= 1e-8` | S2 of ADR 1724 | 1e-13 | 1e5 | code verification |
| N2 | F1, with friction and two stages: the same and the slip | `<= 1e-6` | S3 of ADR 1724 | 1e-12 | 1e6 | code verification |
| N3 | A1: every nodal value of the states and of the fatigue, `on` against `off` | `<= 1e-7` | the displacement within 1e-8; a stress and a damage lose up to a decade | 1e-11 | 1e4 | code verification |
| N4 | condensations in the whole run of J1, J5, O1, D1, F1 and A1 | 1 | D2; today 2 | 1 | exact | code verification |
| N5 | the last residual on the whole model of every solve of N1 | `<= 1e-10` | S4 of ADR 1724 | 1e-12 | 100 | code verification |
| N6 | J5 with one and with four threads, and twice with four | equal bits | D2 | equal | exact | code verification |
| N7 | through one handle: another material; a side that is freed; J1 with `open_start` | condensed again, the reason told, and `<= 1e-8` from a fresh solve | D4 | yes; 1e-13 | exact; 1e5 | code verification |
| N8 | **J20: seconds of condensing, new over old** | `<= 0.6` | one in place of two, and two more kept unknowns | 0.5 | 1.2 | code verification |
| N9 | **J20: seconds of all matrix work, new over old** | `<= 0.75` | 32 of 42 s condense, half of it goes | 0.62 | 1.2 | code verification |
| N10 | B20, and W20 of ADR 1751 with its second load: seconds of all matrix work of the run, new over old | `<= 1.1` | nothing may get worse, with room for a machine that is not quiet | 1.0 | 1.1 | code verification |
| N11 | **peak memory of J20 and J5, new over old** | `<= 1.05` | D2 holds no second dense matrix; what is held is the stiffness before the constraints in place of that after them | 1.0 | 1.05 | code verification |

N8 to N11 by hand on the machine of the project, 4 threads, old and new in turn, three rounds, the smallest of each counts.

**Planted fault,** committed: under load the unknown `u_(p0,a)` is taken as not moving, in place of moving with `u_(q0,a)`. N1 must fail on J1. By hand: the comparison of the stiffness is left out; N7 must fail.

**Decision rule.** Done if N0 to N11 hold and both faults are caught. If N1 to N3, N5 or N7 misses, nothing is delivered. If N8, N9, N10 or N11 misses, partial, with the numbers.

## Not covered

- A body that starts open: its springs change the matrix from solve to solve, so it is condensed for each, as today, and says so.
- The condensation itself is not faster.
- The 14 ms of L9 of ADR 1751, unless they fall out of the work.

**Runs.** Linux and Windows, one job each. N8 to N11 by hand.

## Amendment 1, 2026-12-31, before any run of the checks

Found while the tests were written; no limit changes.

- **N7, `open_start`:** `J1` has an interference, so no body of it starts open and there are no springs. The case takes a gap of 1 micrometre in place of the interference.
- **A1:** the states name whole loads, so the lift is written as two loads of half the size.

## Amendment 2, 2026-12-31, before the check it concerns gave a number

- **N7, `open_start`:** `J1` with a gap is refused before any solve, since the bolt and the head tied to the open cover have no contact of their own. That is a limit of `open_start` ([ADR 1742](1742-f1660-registration-a-gap-that-depends-on-the-place-and-a-body-that-starts-open.md)) and not of this item. The case becomes `A2` of that record: a block that starts 30 micrometres from a held one, and beside them a post with a preload.

## Addendum 1 (2026-12-31): results

Commit be35e3939. Linux: [run 52898546459](https://github.com/c4ss/rcfd/actions/runs/52898546459); every step is green but that of `rcfd-fem`, red with six tests whose hashes were recorded on Windows and which stand on the list of tests skipped on Linux (docs/investigations/f1311-linux-gate/skip-list.tsv). Windows: [run 52898603498](https://github.com/c4ss/rcfd/actions/runs/52898603498), green in every step, those six among them. No existing test is edited.

The seconds by hand on the machine of the project (Windows, 4 threads, other programs at work), three rounds, old and new in turn, the smallest of each:

| Case | Condensing, old and new, s | Ratio | All matrix work, old and new, s | Ratio | Peak, old and new, MB | Ratio |
|---|---|---|---|---|---|---|
| J20 | 25.8, 14.0 | 0.54 | 34.1, 22.6 | 0.66 | 1401, 1392 | 0.99 |
| J5 | 1.96, 0.89 | 0.45 | 3.01, 1.93 | 0.64 | 244, 243 | 1.00 |
| B20 | 8.1, 8.0 | 0.98 | 9.1, 9.0 | 0.98 | 1170, 1158 | 0.99 |
| W20, both loads | 13.3, 12.9 | 0.97 | 22.5, 21.7 | 0.97 | 1449, 1443 | 1.00 |

| Id | Measured | Limit | Met |
|---|---|---|---|
| N0 | pass; without `condense` the recorded hashes | pass | yes |
| N1 | J1, J5, O1, D1: at most 2.0e-14 | 1e-8 | yes |
| N2 | F1: at most 3.3e-14 | 1e-6 | yes |
| N3 | A1: at most 7.0e-12, the life | 1e-7 | yes |
| N4 | one condensation in each of the six runs | 1 | yes |
| N5 | at most 1.1e-11, J5 | 1e-10 | yes |
| N6 | one and four threads, and four twice | equal bits | yes |
| N7 | another material and the start with springs: "the stiffness of the bodies is another than in the solve before"; a side freed: "other unknowns are held or tied than in the solve before"; displacement at most 4.6e-15 | told; 1e-8 | yes |
| N8 | J20: 0.54 | 0.6 | yes |
| N9 | J20: 0.66 | 0.75 | yes |
| N10 | B20 0.98, W20 0.97 | 1.1 | yes |
| N11 | J20 0.99, J5 1.00 | 1.05 | yes |
| Faults | committed: the solve of J1 with condensed bodies ends in an error, so N1 fails; the stiffness not compared: N7 fails, no condensation where one is due | caught | yes |

By hand, in no registered check: J20 against the run without `condense` 2.0e-14, and F5 6.1e-15.

- **Where the bodies are still condensed again:** a body that starts open. Its springs change the stiffness from solve to solve: 7 condensations in the small case of N7.
- **The fault patch of F-1669** did not apply any more after the merge of the trial branch. It plants the same fault at the new lines; its test is unedited.
- The estimate of memory counts the two unknowns per section. The saved state of F-1661 has the form number 2.
- The 14 ms of L9 of ADR 1751 did not fall out of this work and were not looked at.

**By the decision rule F-1672 is done.**
