# ADR 1414: F-1332 registration: SV306 from the growth of the pressure mode itself

REGISTERED 2026-12-23, written before any code of F-1332 and before any run of its checks. Brief: `docs/adr/briefs/f1332-sv306-from-the-mode.md` ([the brief](briefs/f1332-sv306-from-the-mode.md)). Rules: `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Deps: F-1316.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Branch `f1332-sv306-from-the-mode` on 5de2d407e. Scratch folder `E:/projects/cfd/w49i-work/f1332-sv306-from-the-mode-scratch`.

Size (agent): partial; 1; 3; 1; 400000

This registers **stage 1**, a measurement without product code. Stage 2, the rule itself, is registered by an amendment, and only if stage 1 separates the cases.

## What was read

- **ADR 0084**: one outer iteration of steady `simplec`, linearised, has a real negative eigenvalue on sheared meshes. Its mode is nearly all pressure and flips its sign every iteration. In the Stokes limit it is still there. In doubly periodic boxes its factor is 0.992 at 57.5 degrees, 1.061 at 60, 1.238 at 65 and 1.443 at 70; from the initial state 1.0586 and 1.4411 at 60 and 70. A run grows by the same factor within 1 %.
- **ADR 1377**: the default passage grows by 1.02777 per iteration from its own converged state. A smaller `alpha_p`, `face_flux` or a second corrector each stop it.
- **ADR 1393**: SV306 as it is now. By its own words fitted, not explained. The behaviour of the cases below comes from its records.
- **ADR 1403**: with `component_diagonal = "averaged"` a symmetry plane leaves a velocity residual that stands. That is another cause. A held-out ramp under a symmetry plane therefore uses `corrected` here.
- **ADR 1408** (F-1335, being written by another agent): a proof when a power iteration may stop early. It needs the start vector's part along any dangerous mode. This stage does not use it.

## The quantity

Take a copy of the solver after `k0` ordinary iterations of the run. Hold its face flux, face viscosity, body force, driver and lagged wall terms fixed, use the first-order upwind scheme, and restore the flux after every iteration. Then one iteration maps the state `x = (u, p)` of all cells to the next one by an **affine** map `F(x) = T x + c`: the momentum matrices depend on the flux and the viscosity only, and everything else in `SimpleSolver::iterate` is linear in `u` and `p`. So `T v = F(v) - F(0)`, exactly, at any size of `v`, and no line of the solver has to change.

`T` is not the whole Jacobian of ADR 0084: how the convecting flux answers to the state is left out. The mode exists in the Stokes limit, where that part vanishes, so it should not matter for it.

The mode has a negative factor. A power iteration would converge like the ratio of two factors that lie close together, one near +1 (the slow, smooth part of every solution) and one near -1. The **Arnoldi method** (W. E. Arnoldi 1951, cited from memory; derived here) avoids that. Orthonormal vectors `q_1 ... q_(m+1)` with `T Q_m = Q_(m+1) H` are built by Gram and Schmidt, done twice; an eigenpair `H_m y = theta y` gives `T (Q_m y) - theta Q_m y = h_(m+1,m) y_m q_(m+1)`, so the residual of each estimate is known. Eigenvalues at the ends of the spectrum are found first, and the mode sits at the negative end.

- Inner product: `sum V_c (u.u + p^2 / s^2)`, with `s` the ratio of the pressure part to the velocity part of `T q_0`. The eigenvalues do not depend on it.
- Start vector: velocity zero, pressure a sum of three cosines over the bounding box plus a fixed pseudo-random part of a tenth.
- **`g`** is the largest `|theta|` among the `theta` with negative real part and `|Im| <= 0.2 |Re|`: a period of two iterations, near enough. 0 if there is none.
- **Verdict**: warned if `g >= 1`. This is the condition for growth itself. There is no number to fit.

**Two forms**, fixed now: **E1** with `k0 = 1` and `m = 28`, and **E10** with `k0 = 10` and `m = 19`. Both cost 29 iterations of the run. E1 is the one that counts. If E1 fails on the design set and E10 does not, E10 is taken to the held-out set instead, and the report says so. No third form is tried.

For the record `g` is also printed after 10, 15, 20, 40 and 60 vectors, with the residual, the largest `|theta|` of any sign, and the linearity defect `|T(2v) - 2 T v| / |2 T v|`.

The linear solves of the copy go to a relative 1e-9 in this stage, so that their error is not part of the answer. That costs more per iteration than the run's own solves. The time is reported for these and for the run's own tolerances.

## The sets

"Grows" and "settles" of the design set are taken from ADR 1377 and ADR 1393 and are not run again.

**P, 19 cases that must be warned.** "Passage" is `cases/axial_fan_sector` with every `mesh.fan` key at its default (138192 cells).

1. The passage; capped; `n_mid = 1`; `n_mid = 1` and capped; `trunc_te = 0.03` (G, C, G1, C1, T of ADR 1377).
2. The passage with `alpha_u = 0.7` (K7), and with `simple`, 0.7 and 0.3 (K6).
3. The passage at viscosity 0.0025 (S5). Its residual stands at 2.17e-2; whether that is this mode is not known. It is run once with `face_flux`, 1000 iterations: if that settles, S5 is a case of this mode, else it leaves the set and is named.
4. Ramps under a fixed wall: 55 degrees at 0.5 and 1; 60 degrees at 0.5 and 1.
5. Ramps under a symmetry plane, as in ADR 1393: 58 and 60 degrees at 0.1, 0.2 and 0.5.
6. The channel sheared by 60 degrees at viscosity 0.001. ADR 0084 found that such a channel also blows up from its start through velocity modes, so it may stand here for another reason.

**N, 34 cases that must be silent.** The 20 shipped `simplec` cases; the coarse sector at 0.04, 0.08 and 0.2; ramps under a fixed wall of 45 degrees at 0.05, 0.1, 0.2, 0.5 and 1, of 55 degrees at 0.05, 0.1 and 0.2, and of 60 degrees at 0.05, 0.1 and 0.2 (the last one settles slowly).

**R, 2 controls of the remedy**, silent: the passage and the ramp of 60 degrees at 0.5, both with `face_flux`.

**H, 24 held-out cases.** None has been run, as far as the records show. Chosen as a grid, not one by one:

| Group | Cases |
|---|---|
| Ramps under a fixed wall, 40 x 20 | 50, 57, 65 degrees, each at 0.3 and 0.7 |
| Ramps under a symmetry plane, `corrected` | 52, 56, 63 degrees, each at 0.03 and 0.15 |
| Ramp of 60 degrees, 80 x 40 | 0.1 and 0.3 |
| Channel sheared by 53, 57, 62 degrees, 40 x 10 | each at 0.5 and 0.005 |
| Passages | M3 (14160 cells) and M2 (21288 cells) of ADR 1377 as they are; M3 and the coarse sector with `alpha_u = 0.7` |

Order: the estimates of H are made and written down first, then the flows are run, with the shipped settings and with `face_flux`, cap 3000. **Settles** means that the run meets its tolerances. **Grows** means that it does not, or the guard stops it, while `face_flux` settles. If `face_flux` does not settle either, the case says nothing about this mode: it does not count, and it is named. If fewer than 18 count, or fewer than 5 on either side, H is too weak and the result is "not shown".

## Checks

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| V1 | `g` after 60 vectors in the doubly periodic 40 x 10 box of ADR 0084 at 60 and 70 degrees | within 0.01 of 1.0586 and 1.4411 | ADR 0084, "a run grows by the same factor within 1 %" | 0.003 | 3 | code verification |
| V2 | linearity defect, every case | `<= 1e-5` | the solves' 1e-9 and a condition of 1e4; threshold of this protocol | 1e-8 | 1000 | code verification |
| D1 | P: cases not warned | at most 2 of 19, all named | the acceptance ("or the ADR names those"); the number is a threshold of this protocol | 2 | 1 | validation against recorded runs |
| D2 | N: shipped cases warned | 0 of 20 | the acceptance | 0 | none | validation against recorded runs |
| D3 | N: other cases warned | at most 2 of 14, all named | as D1 | 1 | 2 | validation against recorded runs |
| D4 | R | both silent | ADR 1377 K1 | 0.93 | exact | validation against recorded runs |
| H1 | H: wrong verdicts among the cases that count | at most 2, and fewer than today's rule makes on the same cases | threshold of this protocol; the second half is what the item is for | 2 | 1 | validation against new runs |
| K1 | cost in iterations of the run, `k0 + m` | `<= 30` | below a tenth of the shortest converging fan run (356 iterations, ADR 1377 B1) | 29 | 1.03 | code verification |
| K2 | time of the estimate over the mean time of an iteration, with the run's own tolerances and with 1e-9 | reported | - | 25 and 60 | - | record |

**Decision of stage 1.** It *separates* if D1 to D4 and H1 hold with the same form. Then stage 2 follows by amendment. Otherwise the work stops here, the item is proposed partial, and the addendum says which cases fail and what that shows about the mode. No limit, threshold or window is changed after a run. A fault of the harness is corrected by an amendment committed before the corrected run.

**What stage 2 would have to settle**, so that nobody takes stage 1 for the answer: 29 iterations of a mesh of a million cells are minutes, not seconds. The estimate would have to be made on the part of the mesh around the steep faces, or be left out above a number of cells with a word about it. It must obey the stop request, skip meshes without steep faces, and be mutated twice. All of that gets its own limits in the amendment.

**Harness.** One ignored test in a new file, `crates/rcfd-api/tests/pressure_mode_f1332.rs`, which reads its cases from the environment, and a fast test of the estimator on V1's box. No line of `crates/*/src` changes in stage 1.

**Mutations of stage 1**, on the fast test: the flux is not restored after an iteration (linearity must fail); `c` is not subtracted (linearity must fail).

**Not covered.** Turbulence, whose viscosity is held fixed. Convection schemes above first order. Growth that is not of period two: the start-up of ADR 0084's channel B. A run that leaves its solution only from a disturbed state.

## Amendment 1 (2026-12-23, before any code and any run)

The kinds of the table of checks, in the words of rule 14. No limit changes.

| Id | Kind |
|---|---|
| D1 | code verification |
| D2 | code verification |
| D3 | code verification |
| D4 | code verification |
| H1 | code verification |
| K2 | code verification |

## Sources read (2026-12-23)

The Arnoldi method, cited from memory above, was then read: Y. Saad, "Arnoldi Method", in Z. Bai and others (editors), *Templates for the Solution of Algebraic Eigenvalue Problems*, SIAM 2000, online edition at netlib, sections "Basic Algorithm" (equations 122 to 124: `A V_m = V_m H_m + h_(m+1,m) v_(m+1) e_m*`) and "Variants" (a second orthogonalisation is enough). It agrees with what is derived above.

## Amendment 2 (2026-12-23, before any flow of H and before the estimates of the cases it changes)

**The set-up of H had a fault.** The generator `wedge_2d` takes angles up to 60 degrees; the four ramps of 65 and 63 degrees are refused. They become ramps of **59 degrees**, with the viscosities and the other settings registered. H stays at 24 cases. When this was written the estimates of the four ramps of 50 and 57 degrees under a fixed wall were already printed. They stay as they are.

**D1 is already missed.** The small cases of P, N and R are in, for both forms. Three cases of P are silent: the ramps of 58 and 60 degrees under a symmetry plane at viscosity 0.1 and the sheared channel at 0.001. The limit is two. It is not changed, so stage 1 cannot end with "separates". The other registered runs are made all the same: they show whether the estimate is better than today's rule, which the lead needs to know to decide.

**Diagnosis, not a check and no third form.** For the three silent cases the flow is run from the start with each iteration's change recorded, as in ADR 1377: is the growth of period two, and what is `g` later in the run? This says whether another mode is at work or the frozen flux hides this one.

## Addendum 1 (2026-12-23): the predictions for H, written before any of its flows

Committed before the first flow run of these cases. E1 is `g` after 1 iteration and 28 vectors, E10 after 10 iterations and 19 vectors. "Today" is the rule of ADR 1393.

| Case | E1 | says | E10 | says | Today |
|---|---|---|---|---|---|
| ramp50-0.3 | 0.9707 | settles | 0.9511 | settles | silent |
| ramp50-0.7 | 1.0419 | grows | 1.0338 | grows | silent |
| ramp57-0.3 | 1.0885 | grows | 1.0536 | grows | warned |
| ramp57-0.7 | 1.1718 | grows | 1.1632 | grows | warned |
| ramp59-0.3 | 1.1230 | grows | 1.0807 | grows | warned |
| ramp59-0.7 | 1.2093 | grows | 1.2004 | grows | warned |
| sym52-0.03 | 0.2929 | settles | 0.3802 | settles | silent |
| sym52-0.15 | 0.9361 | settles | 0.9239 | settles | silent |
| sym56-0.03 | 0.3162 | settles | 0.3592 | settles | silent |
| sym56-0.15 | 1.0136 | grows | 0.6981 | settles | silent |
| sym59-0.03 | 0.3314 | settles | 0.3900 | settles | silent |
| sym59-0.15 | 1.0730 | grows | 0.9764 | settles | warned |
| fine60-0.1 | 1.3530 | grows | 1.1462 | grows | warned |
| fine60-0.3 | 1.4203 | grows | 1.3009 | grows | warned |
| chan53-0.5 | 1.5408 | grows | 1.5482 | grows | silent |
| chan53-0.005 | 0.4783 | settles | 0.5388 | settles | silent |
| chan57-0.5 | 1.6287 | grows | 1.6350 | grows | warned |
| chan57-0.005 | 0.5462 | settles | 0.8071 | settles | warned |
| chan62-0.5 | 1.7286 | grows | 1.7266 | grows | warned |
| chan62-0.005 | 0.6564 | settles | 0.9309 | settles | warned |
| M3 | 0.5700 | settles | 0.5968 | settles | warned |
| M2 | 0.6278 | settles | 0.6400 | settles | warned |
| M3-au0.7 | 0.8466 | settles | 0.8481 | settles | warned |
| sector-au0.7 | 0.9156 | settles | 0.9085 | settles | silent |

## Addendum 2: results of stage 1 (2026-12-23)

**By the registered rule stage 1 does not separate the cases: D1 is missed, three of P silent against two allowed.** The work stops here; no product code was written. The estimate is nevertheless much better than today's rule, and one of the three misses is a wrong label of mine, not of the estimate. Whether stage 2 follows is the lead's decision, below.

| Id | Limit | Measured (E1) | Met |
|---|---|---|---|
| V1 | within 0.01 of 1.0586, 1.4411 | 1.05865, 1.44114 | yes |
| V2 | `<= 1e-5` | largest 8.7e-7 (`packed_bed`) | yes |
| **D1** | at most 2 of 19 | **3**: ramps under a symmetry plane, 58 and 60 degrees at 0.1; channel sheared by 60 degrees at 0.001 | **no** |
| D2 | 0 of 20 | 0; largest `g` 0.857 (the example fan), then 0.672 | yes |
| D3 | at most 2 of 14 | 1: the ramp of 60 degrees at 0.2, `g` = 1.0002, which settles after 916 iterations | yes |
| D4 | silent | 0.617 and 0.563 | yes |
| H1 | at most 2 wrong, fewer than today's rule | **1 of 23**; today's rule 6 of 23 | yes |
| K1 | `<= 30` iterations | 29 by the registered count `k0 + m`; 30 with the one for `F(0)` | yes |
| K2 | reported | passage: 3.3 s for each iteration of the estimate with solves to 1e-9, against 3.1 s for an iteration of the run (S5 with `face_flux`); 0.9 s with the run's own tolerances, which are too loose, see below | - |

**E10 is worse**: P 8 of 19 silent, N 0 wrong, H 3 of 23 wrong. It misses D1 too, so E1 stays the form that counts. Its 19 vectors are too few for the large passages.

### The large passages, E1

| Case | `g` after 19 | after 28 | after 40 (residual 1e-4 for G) | grows in ADR 1377 or 1393 by |
|---|---|---|---|---|
| G, default | 0.977 | 1.0344 | 1.0336 | 1.0278 at its solution |
| C, capped | 0.970 | 1.0076 | 1.0071 | 1.0018 to 1.0022 |
| G1, `n_mid = 1` | 1.022 | 1.0196 | 1.0288 | 1.012 |
| C1, both | 0.926 | 1.0026 | 1.0015 | 1.0004 |
| T, `trunc_te = 0.03` | 0.971 | 1.0267 | 1.0260 | 1.021 from 50 to 100 |
| K7, `alpha_u = 0.7` | 1.143 | 1.157 | 1.160 | guard at 118 |
| K6, `simple` | 1.168 | 1.141 | 1.147 | guard at 144 |
| S5, viscosity 0.0025 | 1.005 | 1.039 | 1.040 | residual stands |
| G with `face_flux` | 0.607 | 0.617 | 0.617 | settles |

All are on the right side, and they are ordered as the measured growth is, with one exception (G1 after 40). The mesh is the only thing that differs between G and the coarse sector: 1.034 against 0.672, where the angle says 73.4 against 69.6.

**S5 is this mode.** With `face_flux` its pressure residual falls from 1.8e-2 to 2.1e-10 in 1000 iterations and is still falling. The case's tolerance of 1e-10 is not reached within that cap, so "settles" holds in substance and not by the letter. It stays in P, and is warned.

### The held-out set

All but one of the 23 verdicts of addendum 1 came true. The guard stopped 9 runs, 5 stood still at residuals of 0.06 to 0.7 until 3000, 9 converged. Of the runs with `face_flux` all converged but one: the coarse passage M3 with `alpha_u = 0.7`, which needs more than 3000 iterations with either setting (5e-8 and falling). By the rule it does not count.

- Wrong: the channel of 62 degrees at 0.005 (`g` 0.656, stopped by the guard at 60).
- Today's rule is wrong on six: silent on the ramp of 50 degrees at 0.7, the symmetry ramp of 56 at 0.15 and the channel of 53 at 0.5; and it warns on the channel of 57 at 0.005 and the passages M3 and M2, which settle.
- M3 and M2 are the sharpest test: the same passage, coarser, with steeper faces (81.8 degrees). `g` is 0.57 and 0.63. They converge after 1258 and 1344 iterations.

On the design set today's rule is wrong on five cases it was meant for and that grow (the ramps of 55 degrees at 0.5 and 1, the two symmetry ramps, S5; K6 is `simple`, which it does not cover) and warns on five that settle (the sector three times, the ramp of 60 at 0.2, the channel at 0.001).

### The three misses

**The channel at 0.001 does not run away.** Its flow, run for the diagnosis, converges after 185 iterations. ADR 1393 only checks that SV306 is given there; I took the warning for a recorded behaviour. The estimate (0.327) is right about the flow and today's rule is wrong. The set was registered, so the miss counts as registered.

**The two symmetry ramps at 0.1, and the held-out channel of 62 degrees, are real misses with one cause.** All three grow by the period-two mode: successive changes of the pressure have a product of -0.998 or below through nearly the whole growth. But the mode is not unstable at the start. It becomes so in the run:

| `g` after | 1 | 10 | 20 | 30 | 40 | 50 iterations |
|---|---|---|---|---|---|---|
| ramp 58, 0.1 | 0.465 | 0.602 | 1.067 | 1.041 | 1.216 | 0.933 |
| ramp 60, 0.1 | 0.435 | 0.433 | 1.192 | 0.920 | 1.009 | 0.876 |
| channel 62, 0.005 | 0.656 | 0.931 | 0.884 | 1.100 | 1.043 | 1.161 |

(After 10: 19 vectors, else 28.) Meanwhile the alternating part grows from the first iterations. So the growth passes through what the estimate leaves out, the answer of the convecting flux to the pressure swing. These three have the largest share of convection among the cases that grow. No estimate at the start with a frozen flux can see it; one iteration later in the run would.

### What stage 2 would have to deal with

1. **Cost.** The estimate costs as many iterations as registered, and their time is that of the run's own. For 138192 cells that is about 100 s on two threads here, for a million cells more than ten minutes. Too slow for `rcfd check`. Either it is confined to the cells around the steep faces, which nothing here has tested, or it is made only below a number of cells, or during the run and not before it.
2. **The solves must be tight.** With the run's own tolerances the default passage gives 0.980 instead of 1.034 and would be silent. The small cases do not mind (1.3286 against 1.3277).
3. **The number of vectors.** The passages need 25 to 28. C, C1 and G still say "settles" after 19 or 20. 28 was fixed beforehand and is just enough.
4. **A miss stays a miss.** Where the estimate is silent the guard's advice (ADR 1393) remains the safety net.

### Mutations and checks

Both mutations are caught by the fast test: the flux not restored (linearity 2.5e-2 against 1e-5; the committed patch), `F(0)` not subtracted (`g` 0.478 against 1.0586). No file under `crates/*/src` changed, so the default bits are those of the base; `baseline_hashes` was not run.

Deviations: four angles of H (amendment 2). The runs of the design set go to 60 vectors, those of the passages to 40 (E1) and 19 (E10).

Size (actual): partial; 0; 3; 1; 400000

### For the lead: the decision

Taken literally the registration ends the work. The limit of D1 was a threshold of mine; the acceptance asks for "every case on the right side, or the ADR names those it does not", and they are named. Options:

- **(a), recommended**: a stage 2 by amendment, with E1 as measured, today's rule replaced and not combined with it, and its own limits first for the question that is open: whether the estimate made on the cells around the steep faces alone gives the same verdicts.
- (b) the estimate during the run, at iteration 20 and later, as SV301's watch does. It would also see the symmetry ramps. It comes after the start, so the acceptance would have to change.
- (c) leave SV306 as it is and keep the harness as a tool.

### For the lead: roadmap entries

> F-1332: partial. ADR 1414, 2026-12-23: stage 1 measured, without product code, the growth factor of the period-two pressure mode with Arnoldi's method on the solver with its flux held fixed (29 iterations). Held-out set: 1 of 23 verdicts wrong, against 6 for today's SV306; every shipped case silent, every fan passage of ADR 1377 on the right side. The registered limit on the design set is missed (3 of 19 silent, 2 allowed), so no rule was built.

> Gap: SV306 is still the rule of angle and Reynolds number. Silent under the estimate: symmetry ramps of 58 and 60 degrees at viscosity 0.1, whose mode turns unstable only in the run (a third label, the sheared channel at 0.001, was wrong: it converges). Open: the lead's word on stage 2, and a cheap form: the full estimate takes about 100 s for 138192 cells and needs tight solves.

## Addendum 3 (2026-12-23): corrections to addendum 2

Checked against the logs; no verdict changes.

- Of the 23 held-out runs that count the guard stopped **8**, 5 stood still and **10** converged (not 9, 5 and 9).
- The product of successive pressure changes in the three real misses lies between -0.99 and -1.00 in most of the listed iterations, with single values up to -0.79. It is not -0.998 throughout.
- "The largest share of convection among the cases that grow" was not measured. What holds: each has the lowest viscosity at which a case of its own mesh family was seen to grow.
- After 20 vectors T, too, still says "settles" (0.974), beside C, C1 and G.
