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
