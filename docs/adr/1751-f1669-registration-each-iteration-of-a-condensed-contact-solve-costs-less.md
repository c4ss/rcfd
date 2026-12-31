# ADR 1751: F-1669 registration: a further load and each iteration of a condensed contact solve cost less

Status: **REGISTERED 2026-12-31, written before any code of F-1669 and before any run of its checks.** A probe of the code of F-1643 came first; its numbers are below. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1669-contact-cheaper.md` ([the brief](briefs/f1669-contact-cheaper.md)). Rules: `docs/process/agent-rules.md`, version 10. Base: the branch of F-1643 ([ADR 1724](1724-f1643-registration-the-contact-solve-of-a-joint-spends-its-time-in-the-matrix-factor.md)), whose cases and words are used here.

Size (agent): done; 0; 0; 0; 143359

## The problem, measured

The code of F-1643 was run once per case with a clock at each part of an iteration (4 threads, Windows, a machine that others used too). `m` is the number of unknowns at the contacts.

| | J5 | J20 |
|---|---|---|
| `m` | 1478 | 3958 |
| one dense factor | 0.03 s | 0.45 s |
| one step of conjugate gradients | 0.5 ms | 6 to 7 ms |
| so one factor costs so many steps | 54 | about 70 |
| steps in an iteration with many changes | 33 to 72 | 118 to 183 |
| rows of the contact matrix changed since the last factor | 710 to 1086 | 1196 to 2933 |
| those changed by more than 1e-4 of the largest entry | 77 to 312 | 196 to 821 |

In J20 the dense part of 35 iterations took about 36 s, the two condensations 28 s, and the sparse passes before and after the dense part 6 s. In B the contact hardly changes, and 27 steps do for three iterations.

**What follows.** To end the steps when they have cost one factor, the first thing to try, is not enough by itself: in J20 most iterations would make 70 steps in vain and then a factor, 0.9 s in place of 1.0 s. A factor in each iteration would take 0.45 s. The choice must be made before the steps. And 200 to 800 changed rows out of 3958 ask for an update of the old factor by a matrix of low rank, of the order of 0.15 s.

## The design

**D1, the change since the last factor.** With `A0 = S + C0` factored and `A = S + C`, let `R` be the rows in which `C - C0` has an entry above 1e-4 of the largest entry of `C` and `C0`, `d` their number, and `D` the part of `C - C0` on `R x R`.

**D2, three ways, chosen before any work by counts alone:**

| `d` | Way |
|---|---|
| 0 to 60 | conjugate gradients with the factor of `A0`, as today |
| up to `m/4` | conjugate gradients with the inverse of `A0 + D`, exact by the formula of Woodbury: `W = L0^-1 E`, `G = W^T D0^-1 W`, a dense `d x d` system with `I + D G` |
| above | a new factor |

The changes below the threshold are left to the steps. In each way the steps end at 1e-12 of the right-hand side, as today, on the exact `S + C`. They are given up for a new factor after 60 steps, about one factor's cost at both sizes above, or without a positive curvature. **No choice looks at a clock**, so a run repeats itself bit for bit.

**D3, the dense kernels.** The two passes of a solve with the packed factor run on one thread today. They go by blocks of columns, and within a block the rows (forward) or the columns (backward) are shared out among the threads. `W` is made for all its columns at once. The product with `S + C` takes the packed `S` and the few entries of `C`, so `S` is copied for a new factor only.

**D4, a further load with the same bodies.** The handle that keeps the condensed bodies also keeps, from the last solve that used them:

- the dense factor and its contact entries, as the first `A0` of the next solve;
- **without friction**, the displacement at the end of the first Newton solve of each load step, before any update of the contact forces. The next solve with the same contacts starts the first Newton solve of that step there, with its own prescribed values.

**The contact forces are not taken over.** ADR 1743, amendment 1, on the branch of F-1661, found that a solve which starts from the contact forces of another load ends 9e-5 away in the force of a preloaded joint, since the overlap tolerance leaves that open. Here the updates begin from zero as in a fresh solve. Without friction the first Newton solve looks for the lowest point of a convex energy, which does not depend on where it starts. So every later update is the same too, up to the tolerance of the Newton solve. The search of the face opposite a point is not convex, so this is a claim that check L5 tests.

With friction only the dense factor is taken over. A solve that fails from the displacement taken over starts again from its own start.

F-1656 solves its load states through these calls with one handle, so its second state gets D4 without new code. This branch does not hold F-1656; the checks call the solve twice.

**D5, where it applies.** Wherever the bodies are condensed, so nowhere by default.

**Published source.** The formula of Sherman, Morrison and Woodbury: Hager, *SIAM Review* 31 (1989) 221, known to me and not read again; it is checked here against a new factor.

## Checks

Cases of ADR 1724, and one more: `W`, the joint `J` with a given shortening of its bolt (nut held below, head pulled down by 10 µm above) in place of the preload. It needs one solve, opens like `J`, and is what a locked bolt is to a load state.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| L0 | without `condense`: the existing contact tests and `baseline_hashes`, unedited; the tests of F-1643 with it, unedited | pass | rule 3 | pass | exact | unchanged default output |
| L1 | the new dense passes and the update of low rank on matrices of order 50 to 700, against the passes written out plainly and against a new factor | `<= 1e-12`; `<= 1e-9` relative | [tolerances.md](../process/tolerances.md), only rounding separates them; the update loses digits by the condition of `I + D G` | 1e-15; 1e-12 | 1000 | code verification |
| L2 | J1, J5, T1, P1, B5, W1: displacement, contact and bolt force, `on` against `off`; F1: the same and slip | `<= 1e-8`; F1 `<= 1e-6` | S2 and S3 of ADR 1724 | 1e-13 | 1e5 | code verification |
| L3 | the residual on the whole model with which every solve of L2 without friction ends | `<= 1e-10` | S4 of ADR 1724 | 1e-12 | 100 | code verification |
| L4 | J5 with one and with four threads, and twice with four | equal bits | D2, D3 | equal | exact | code verification |
| L5 | **W1, W5 and B5 at 0.75, 1.25 and 0.5 of the first load through one handle, against fresh solves**: displacement and contact force | `<= 1e-8` | S5 of ADR 1724 | 1e-12 | 1e4 | code verification |
| L6 | L5 on W5: iterations of the further load over those of the fresh solve | `< 1` in each | D4 | 0.6 | 1.7 | code verification |
| L7 | F's contacts with friction, a second load through one handle against a fresh solve | `<= 1e-6` | S3 of ADR 1724 | 1e-12 | 1e6 | code verification |
| L8 | **J20: seconds of matrix work without the condensations, new over F-1643** | `<= 0.5` | a choice; the probe says 42 s of which 0.2 s in each of 35 iterations would remain in the dense part | 0.35 | 1.4 | code verification |
| L9 | the same for J5, B5 and B20 | `<= 1.1` | nothing may get worse, with room for a machine that is not quiet | 0.7 | 1.6 | code verification |
| L10 | **W20: all matrix work of the second load at 0.75 through one handle, new over F-1643** | `<= 0.5` | as L8 | 0.25 | 2 | code verification |
| L11 | peak memory of J20, new over F-1643 | `<= 1.05` | D3 takes one copy of `S` away, `W` adds at most `m/4` columns | 0.95 | 1.1 | code verification |
| L12 | each means alone on J20 and W20: the bound of the steps, the passes by blocks, the update of low rank, the further load | reported | - | - | none (reported) | code verification |

L8 to L12 are run by hand with one program each, old and new in turn, three times; the smallest of the three counts for each.

**Planted fault,** committed: the further load also takes the contact forces of the load before. L5 must fail on W1. By hand: the update of low rank leaves out its last row; L1 must fail.

**Decision rule.** Done if L0 to L11 hold and the faults are caught. If L5 misses, D4 keeps the factor alone and the item is partial. If L1 to L4 or L7 miss, nothing is delivered. If L8 or L10 misses, partial, with the numbers.

## Not covered

- The condensation itself, now the larger half of J20. The tightening and the loads of a bolted joint condense twice, with matrices that differ in the few unknowns of the locked section only; that is a follow-up.
- The sparse passes before and after the dense part, 0.2 s in each iteration of J20.
- The limit of 60 thousand nodes: the ladder of F-1643 is still running, with its own code.
- A start from another load across runs of the program: F-1670.

**Runs.** Tests on Linux and Windows, one job each, together about 1 job hour. L8 to L12 by hand on the machine of the project.

## Amendment 1 (2026-12-31, after trials by hand, before any run of the registered checks): two more means

The code of D1 to D4 was tried on J5, F5, J20 and B20. The displacements were within 1.3e-14 of those of F-1643. In J20 the matrix work without the condensations fell to 19.4 s. Of 0.55 s in each iteration, 0.17 s made the change of low rank, 0.2 s were the sparse passes before and after the dense part, and 0.06 to 0.1 s put the contact entries together. No limit changes. Added:

- **D6, the columns of `W` are kept** with the factor. From one iteration to the next the changed rows are nearly the same, and the columns and the products `G` depend on the factor and the row alone. Only rows that are new get a column. When more than `m/2` would be kept, those that are not needed now are dropped.
- **D7, the sparse passes of the condensed bodies** go through the tree of the factor level by level: the parts of a level do not depend on each other, so the threads share them. Within a part they use the dense passes of D3. The order of every sum is fixed, so L4 holds for them too. `SupernodalLdlt`, which today's way uses, is not touched. This was listed under "not covered".

L1 now covers the change of low rank with columns kept from another set of rows, and the solve of the condensed bodies stays under S1 of ADR 1724, limit 1e-12, unedited.

## Addendum 1 (2026-12-31): the first run of L1 to L7, L5 misses and the start is withdrawn

Linux, run 52885074527. L1, L2, L3, L4, L7 and the four tests of F-1643 pass. **L5 misses:** W1 at 1.25 through the handle ends 4.3e-5 away in the displacement and 5.2e-7 in the contact force; the limit is 1e-8. The other eleven comparisons lie below 4e-14 in the displacement and 1.4e-13 in the force. L6 misses too: W5 at 0.5 took 14 iterations in place of 12, the two other loads 8 and 9 in place of 13 and 14.

**Cause of L5.** The same pair was run by hand. Both first Newton solves of W1 at 1.25 end at a residual of 7e-15, so both are states of equilibrium, and they are different ones. The claim of D4 that the first Newton solve has one answer is therefore false on this mesh. D4 itself named the likely reason, the search of the face opposite a point; it has not been proved which point it is.

By the decision rule the displacement is no longer taken over. **D4 keeps the dense factor alone, and the item is partial.** The code of the start is gone, and with it the change of the energy measure. L6 is kept as an ignored test. The committed fault is the same, planted at another line.

`f624_b_g1_g2_supernodal_bits` failed in the same run. Its hash was recorded on Windows, and it stands on the list of tests skipped on Linux (docs/investigations/f1311-linux-gate/skip-list.tsv, line 119). It runs in the Windows job only.

## Amendment 2 (2026-12-31, after one round of L8 to L11 by hand, before the rounds that count): a try before a new factor

One round with the code of amendment 1 gave, matrix work without condensations, old and new: J20 42.5 and 9.2 s; J5 1.41 and 1.05 s; B5 0.09 and 0.17 s; B20 1.36 and 1.70 s. B5 and B20 would miss L9: more than `m/4` rows change once, and D2 then makes a second factor at once, where F-1643 needs 14 and 27 steps in all with the old one.

So with more than `m/4` rows changed the old factor is tried first, for at most 30 steps. After 8 steps the try ends at once when the fall of the residual so far, carried on at the same rate, would not reach 1e-12 within the 30. It still looks at counts and residuals only, never at a clock. No limit changes. L8 to L12 are run anew with this code, three rounds each.

## Addendum 2 (2026-12-31): the second run of the tests, and L8 to L12 by hand

**The tests,** with the code after amendment 2. Linux: [run 52887028012](https://github.com/c4ss/rcfd/actions/runs/52887028012), L0 to L5 and L7 pass, the tests of F-1643 unedited among them. Its step for `rcfd-fem` is red with six tests, all of them hashes recorded on Windows that stand on the list of tests skipped on Linux. Windows: [run 52887079338](https://github.com/c4ss/rcfd/actions/runs/52887079338), green in every step, the recorded hashes among them.

**The seconds,** by hand on the machine of the project (Windows, 4 threads, other programs at work), three rounds, the programs in turn, the smallest of each. W20 is the second load, 0.75 of the first, through one handle.

| Case | Matrix work without condensations, F-1643, s | New, s | Ratio | Condensations, F-1643 and new, s | Peak, F-1643 and new, MB |
|---|---|---|---|---|---|
| J20 | 42.03 | 9.38 | 0.22 | 31.3, 32.3 | 2251, 1400 |
| J5 | 1.58 | 1.00 | 0.63 | 2.2, 2.1 | 307, 240 |
| B20 | 1.42 | 1.02 | 0.72 | 9.6, 8.4 | 1164, 1170 |
| B5 | 0.11 | 0.13 | 1.13 | 0.7, 0.7 | 245, 247 |
| W20 | 17.87 | 4.39 | 0.25 | none | 1414, 1451 |

| Id | Measured | Limit | Met |
|---|---|---|---|
| L0 | pass, the bits recorded on Windows included | pass | yes |
| L1 | passes 1.2e-15; change of low rank 7.4e-14 | 1e-12; 1e-9 | yes |
| L2 | W1, B5, P1 in the new test at most 1.8e-14, W1 with friction 5.6e-15; J1, T1, P1, B5, F1 in the tests of F-1643; J5 by hand 1.0e-14 | 1e-8; 1e-6 | yes |
| L3 | at most 2.9e-13 | 1e-10 | yes |
| L4 | J5 by hand and W5 in the test: one and four threads, and four twice | equal bits | yes |
| L5 | W1, W5, B5 at 0.75, 1.25, 0.5 and 0.5 again | 1e-8 | yes, without the start of D4 |
| L6 | as many iterations as a fresh solve | under 1 | **no**, the start is withdrawn |
| L7 | passed | 1e-6 | yes |
| L8 | J20: 0.22 | 0.5 | yes |
| L9 | J5 0.63, B20 0.72, **B5 1.13** | 1.1 | **no**, B5 by 14 ms |
| L10 | W20: 0.25 | 0.5 | yes |
| L11 | 0.62 | 1.05 | yes |
| Faults | the contact forces taken over: L5 misses in all three cases, up to 1.7e-3; the last row left out: L1 fails; the fault of F-1643: S2 fails | caught | yes |

The committed test of L4 uses W5, the joint without its tightening; J5, as registered, was compared by the files of the program, displacement and `case.vtu`.

**B5** takes one factor and 14 steps in both programs. Where the 14 ms come from has not been looked into.

**L12, each means alone** (a program with switches, not committed), matrix work without condensations in seconds:

| Case | none | steps end at 60 | shared passes | low rank | the factor kept for the next load | all |
|---|---|---|---|---|---|---|
| J20 | 37.9 | 25.5 | 31.7 | 13.5 | 39.3 | 8.6 |
| W20, second load | 16.3 | 12.8 | 13.8 | 6.4 | 19.1 | 4.1 |

"None" is not F-1643 to the letter, since it has the quicker putting together of the contact entries. The change of low rank does most of the work. Keeping the dense factor for the next load shows no gain beyond the noise.

**The fault patch of F-1643** replaced a line that is gone. It now plants the same fault, the old factor alone, at the new line; `solid_case_condensed_f1643.rs` is unedited.

**By the decision rule F-1669 is partial:** L6 and L9 miss.

**What stays.** In J20 the condensations are now 32 of 42 s of matrix work. The tightening and the loads condense separately, though their matrices differ in the few unknowns of the locked section only.
