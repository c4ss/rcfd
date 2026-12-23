# ADR 1382: F-1313 registration, stage 1: why the reference of ADR 1356 is first order in time

REGISTERED 2026-12-23, written before any code of F-1313 and before any run of its checks. Brief: `docs/adr/briefs/f1313-converging-reference.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-1289, F-885.

This registers **stage 1 alone**, the cause. Stage 2 (a reference that converges, then check A of ADR 1356) is registered by an amendment after the lead has seen stage 1.

## Acceptance, by clause

The follow-up `carry-defect-accuracy-reference` of ADR 1356 and the brief.

| Clause | Text, shortened | Here |
| --- | --- | --- |
| a | it is found why the reference changes more from 64 to 128 cells than from 32 to 64, and is first order in time with BDF2 | stage 1: S, B, D1 |
| b | a fault of the solver becomes an item of its own | stage 1: the decision |
| c | the documented second order holds for a user's normal settings, or the lead is told at once | stage 1: U |
| d | the users' passage | stage 1: P |
| e | cost and stability of `step_consistent`, the recorded results a changed default would move | stage 1: C, L, H |
| f | a reference with an own error of at most 0.1 of the smallest error it judges, then check A once | stage 2, not registered here |

## What is known

- **The record of ADR 1356, amendment 5** (720 cells around, BDF2, `pimple`, two outer iterations, two correctors, no relaxation; velocity, pressure): 8 to 16 steps 3.25e-2, 7.19e-2; 16 to 32 steps 1.63e-2, 3.58e-2; so order 1.00, 1.01. At 8 steps, 32 to 64 cells across 1.48e-2, 3.24e-2; 64 to 128 cells 4.21e-2, 8.07e-2.
- **The reference block is at rest.** Only the pair turns. So the first order that was seen is not made by a moving mesh.
- **ADR 0073, 0822**: the default face flux carries an error `O(dt h^2)`. BDF2 on Taylor-Green has the order 1.015, 1.452, 2.035 at 16, 32, 64 cells; with `rhie_chow_step_consistent` 2.022 at 16 cells; an exact start changes nothing (1.064).
- **docs/case-schema.md** calls `bdf2` "second order, Euler first step", without a condition.
- Scales of the block flow: one turn by a cell of the rotor is `P` = 0.0436 s. The layer that grows from the walls, `sqrt(nu t)`, is 0.021 after `P` and 0.051 after 6 `P`; a cell is 0.031, 0.016, 0.008 across at 32, 64, 128.

## The rival causes, and the run that tells each apart

| | Cause | What it predicts | Run |
| --- | --- | --- | --- |
| V1 | the face flux, `O(dt h^2)` | first order in time, but **falling** by 4 per halving of the cell | `step_consistent` on and off, all else equal |
| V2 | the coupling of velocity and pressure is not converged after two outer iterations | an error that grows with `D = nu dt (sum of 1/h^2 of the faces) / 1.5`, 1.0, 1.25, 2.2 at 32, 64, 128 cells and 8 steps: first order in `dt` **and growing with refinement** | 2, 4, 8 and converged outer iterations; six correctors with two outer iterations tell the pressure's part from the momentum's |
| V3 | the first step of BDF2 is Euler | a part of the difference made in the first step only | the same developed start with an Euler first step and with the true older level |
| V4 | the start flow is not free of divergence on the mesh, and its pressure is zero | goes when the run starts from a developed flow | cold start against developed start |
| V5 (new) | the start flow does not fit the walls: viscous force and pressure do not balance there, so a layer thinner than a cell at 64 cells starts at `t = 0` | large differences between meshes, more at 128 cells, which first resolve the layer | the same run as V4: it is gone from a developed flow. V4 and V5 are told apart only by the place: V5 sits in the cells at the walls |

V1 alone cannot be the cause of the growth from 64 to 128 cells. My expectation, before any run: V2 makes the first order, V5 a part of the growth. I am fairly sure of neither.

A sixth cause is ruled out by reading: the pressure lag of **one** corrector (ADR 0073) does not act, because a case file takes two (`solver.n_correctors`).

## Set-ups (fixed now)

**TG**, the vortex of `f885_order_case.rs` with its settings (`nu` 0.1, linear upwind without limiter, linear solvers at 1e-12), periodic, 16 and 32 cells a side, `t = 1`, `dt` = 0.1, 0.05, 0.025, 0.0125. Its flow is exact, so an exact older level exists.

**B**, the block of the reference: the case text of `carry_defect_accuracy_f1289.rs` with 144 cells around instead of 720 (the flow has period 3 around) and 64 across; 4, 8, 16 and 32 steps in `P`, six `P`. The library solver of the simulation is used where a setting has no case key. Fewer cells around is the one change, and S4 checks that it keeps the effect.

**BT**, B with the whole block turning at 1 rad/s and walls at rest, through `step_ale` and `set_moving_mesh_time_scheme`. Taylor-Green does not fit a turning block: a periodic square cannot turn in its own pattern. So BT has no exact solution and is compared with itself at other steps, like B.

**Arms.** *base*: `pimple`, two outer iterations, two correctors, `alpha` 1. *conv*: base with the outer loop ended at `outer_pressure_tolerance` 1e-8, at most 50 iterations; a step that reaches 50 makes the arm "not converged" and it gives no order. *rc*: `rhie_chow_step_consistent`. *user*: the case defaults, `piso` with BDF2 and nothing else chosen.

- TG, BDF2: outer 2, 4, 8, conv; each without and with rc; both sizes; conv + rc with an Euler and with an exact start. Euler scheme: conv + rc.
- B, BDF2: user, base, outer 4, outer 8, conv, base with six correctors, base + rc, conv + rc. Euler scheme: conv + rc.
- B from a **developed** flow, for base and conv + rc: the state after two `P` of a conv + rc run with 64 steps in `P`; first step Euler, and the same with the older level of that run one `dt` before.
- B at 32 and 128 cells across, 8 steps, cold and developed, for base and conv + rc.
- BT, BDF2: base and conv + rc.

**Measure**: that of ADR 1356 (volume-weighted, relative, velocity and pressure less its mean; root mean square over the six `P`; for TG at `t = 1`). `d1`, `d2`, `d3` are the differences of neighbouring steps, `p = log2(d2/d3)` is the order that is read, `log2(d1/d2)` is printed beside it. Between meshes the finer is averaged over the cells of the coarser.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | a | TG 16, conv, default flux: `p` | in [0.5, 1.5] | tolerances.md, observed order: 0.5 of order 1 | 1.0 (ADR 0822) | 0.5 | solution verification (negative control) |
| S2 | a | TG 16, conv + rc: `p` | `>= 1.9` | tolerances.md, observed order | 2.02 (ADR 0822) | 0.12 | solution verification |
| S3 | a | Euler, conv + rc, TG and developed B: `p` | in [0.5, 1.5] | as S1 | 1.0 | 0.5 | solution verification (negative control) |
| S4 | a | B, base: `p` of velocity and of pressure | in [0.5, 1.5] | as S1 | 1.0 (ADR 1356) | 0.5 | solution verification |
| D1 | a | at least one registered arm of B with BDF2 has `p` of velocity and of pressure | `>= 1.9` | tolerances.md, observed order | 2.0 | 0.1 | solution verification |
| U | c | B and TG 32, user: `p` of velocity | `>= 1.9` | docs/case-schema.md (second order); tolerances.md | about 1, a miss | none | solution verification |
| L | e | `step_consistent` stops or passes twice the start's largest speed at no step at which the default does not | none | acceptance | none | exact | code verification |
| P | d | `docs_site` with the passage | 0 failures | acceptance | 0 | exact | unchanged default output |

**Measured, no limit**: every `d` and `p` of every arm; **C**: wall time, outer iterations and pressure iterations of rc over those without, on TG 32 and B, user and base, each timed three times in turn, the median taken; **H**: with the schema default of `step_consistent` changed in a scratch copy, the entries of `baseline_hashes` that change (one build, one run; the copy is deleted, nothing recorded is edited).

**L**: B at 64 cells, user and base, 24 steps each at 32, 8, 2 and 1 steps in `P` and at steps of 2 and 4 `P`; TG 32, user, `dt` 0.0125, 0.1, 0.4, 1.6.

**How the arms are read.** A cause *makes* the first order if the arm that removes it alone has `p >= 1.9` in both fields. It *has a part* if that arm changes `d3` by 20 % or more, in either field. Else it has none. If no arm removes it alone, the combined arms decide together and the causes in them are named together. The growth with refinement is read the same way on the ratio of the two differences between meshes: 1 or more is growth, below 1 is none.

## Library, tests, mutation

No library line changes. One test file, `crates/rcfd-api/tests/time_order_f1313.rs`: S1, S2 and the Euler control on TG as fast tests; B, BT, C and L as ignored records, run once. Committed mutation `time_order_f1313.mutation.patch`: the solver ignores `rhie_chow_step_consistent`; S2 must fail.

**The users' passage** (docs/case-schema.md at `solver.time_scheme`, and docs/run-control.md, the page on running transient cases): when BDF2 reads first order with the default face flux, how to see it (halve the step twice, compare the differences), and `solver.rhie_chow.step_consistent = true`, with 1.015, 1.452, 2.035 and 2.022 of ADR 0822. If V2 has a part, it says so with the measured numbers.

Size (agent): partial; 1; 1; 0; 198524

## Decision rule

Stage 1 is answered if S1 to S4 and D1 are met and the reading names a cause. The first order is then **a fault of the solver** if it stays with converged outer iterations, and **of the settings** if converged iterations alone remove it. A miss of S1 to S4 voids the reading of the arms on that case. A miss of D1 means that the cause is not among the five; it is reported so. A miss of U goes to the lead at once, whatever the cause. F-1313 itself stays partial after stage 1, as clause f is stage 2.

## Not covered

Turbulence, energy, sliding meshes (`step_consistent` is off across a sliding interface, ADR 0352), the exact start on a turning mesh (its first step after a restore is Euler), other convection schemes, `bdf2_bounded`, the fractional step.

## Open questions for the maintainer

None. The default of `step_consistent` stays as it is.

## Amendment 1 (2026-12-23, after the records of TG, U and B; before the code and the runs of X and Q below)

**Known when this was written.** `s_taylor_green_orders`, `tg_arms_record`, `u_second_order_with_the_defaults` and `b_arms_record` have had their one run. The other records have not run: the lead held the machine for timings. The records ran on the test file with the blob hash 16ffff2bbbe88a6e240f0729837906690015a1f7, which was committed as 68b5956f0 while the last of them ran, not before the first, because the formatter failed and took the commit with it. The file was not edited in between.

Read by the registered rule, on B (`d3` over that of base, velocity and pressure):

| Cause | Arm | `d3` ratio | Part |
| --- | --- | --- | --- |
| V1 face flux | base + rc; conv + rc | 1.000, 1.000 | none |
| V2 outer iterations | 4; 8; settled | 1.000, 1.000 | none |
| V2 pressure correctors | six instead of two | 0.005, 0.004; order 3.15, 3.51 | **makes it**, by the rule |
| V3 first step | developed: Euler against true older level | 0.952, 0.958 against 0.919, 0.927 | none |
| V4, V5 start flow | developed | 0.952, 0.958 | none |

S1 to S4 and D1 are met. U is missed on both cases: 1.791 on TG, 1.465 on B. Euler from the developed flow has 1.25, 1.28 and differences less than twice those of BDF2, so the error of B is not set by the time scheme.

**Why this does not answer stage 1 yet.** When the outer iterations settle, the pressure of the predictor is that of the corrector, and the corrected velocity is the predicted one. That holds for any number of correctors, so the settled step has **one** solution. By that, *conv* and *six correctors* must agree up to their splitting error, and the outer iterations show that this is about 1 % of `d`. They differ by a factor of 200. So the step depends on the number of correctors in a way that this reading does not show, or one of the two arms is not what it is called. The order above 3 of six correctors is no proof of second order either.

**A second open point.** On TG with rc, the exact older level gives order 1.02 at 16 cells and 0.79 at 32, the Euler first step 2.02 and 2.01.

### The rivals and the runs, in the order the lead set

**X, the exact start on TG.** X1: the older level is exact for the flow but not for the mesh, whose vortex decays at another rate. With `e` the relative difference of the two rates, the older level is off by `e dt`, and BDF2 carries `-e dt / 2` for good (the roots of the scheme are 1 and 1/3): first order, small with the cell, no fault. X2: a fault in the first step from a given older level, or in the old terms (flux, pressure, the two levels).

- *Run*: conv + rc on 16 and 32 cells to `t = 0.2` with `dt` = 0.0015625, then from there the four steps of TG for 1 s, with the older level of that same run, 64, 32, 16 and 8 of its steps before. X1 predicts order 2, X2 keeps order 1.
- *Beside it*: `e` from the first fine step at `t = 0`. A hand fit of the recorded `d` to `A dt + B dt^2` asks for `e` = 0.020 at 16 cells and 0.0014 at 32.

**Q, the number of correctors.** Q-a: the settled step really depends on it, a fault of the solver. Q-b: the settling test ends too early. Q-c: the lagged non-orthogonal part of the pressure equation.

- *Run*: one BDF2 step of `P`/4 and one of `P`/32 on B at 16, 32 and 64 cells across, from the developed flow with its true older level, outer iterations settled to 1e-12 (at most 200), with 2, 3 and 6 correctors; printed: the distance of the results in velocity, pressure and face flux, and the radius of the largest velocity difference. The same without non-orthogonal correctors (Q-c). Q-b is the cause if the distance falls with the tolerance: 1e-8 beside 1e-12.
- *Beside it*: the distance between the runs of base and of six correctors at the same step size, over six `P`, at 4, 8, 16 and 32 steps; and six correctors with settled outer iterations.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| X | a | TG 16 and 32, conv + rc, older level of the same mesh: `p` | `>= 1.9` | tolerances.md, observed order | 2.0 | 0.1 | solution verification |
| Q | a | settled step, 2 against 3 and 6 correctors: velocity, every mesh and both steps | `<= 1e-8` | tolerances.md, same discrete problem by two routes | none; the argument above says met, the records say missed | none | code verification |

**Decision, added to the rule**: if X is met, the exact start is no fault, and ADR 0822's own exact start (1.064) is read the same way. If Q is missed with settled outer iterations, the first order of B is a fault of the solver; then the smallest case of it, the cause if reading finds it, and a proposed item, and **no correction in this item** (the lead's word). If Q is met, the arm of six correctors is looked at before anything is said about B.

**Order of the runs**: X, Q, then the meshes, the turning block, stability, cost, mutation, H and P as registered.

**The users' passage** changes by the lead's word: it states what was measured, with cell counts and settings, and takes back the unconditional "second order" of docs/case-schema.md by the same measure. `step_consistent = true` alone does not restore the order at the case defaults (TG 32: 1.80; B: 1.47), so the passage may not promise that.

The registered size stays: partial; 1; 1; 0.

## Amendment 2 (2026-12-23, after the run of Q; before the code and the runs of K below; X has not run)

By the lead's word Q ran before X. **Q is missed**: 2 against 6 correctors differ in the velocity by 2.3e-4, 5.8e-4, 1.9e-3 at 16, 32, 64 cells and `P`/4, and by 6.5e-7, 1.9e-6, 1.1e-5 at `P`/32. Settled to 1e-8 or to 1e-12, with 0 or 6 passes for the non-orthogonal part, the numbers are the same: Q-b and Q-c are out. (At `P`/32 the tolerance 1e-12 is not reached in 200 iterations; at 1e-8 it settles.)

**Cause, by reading** (`pimple.rs`, `a_p /= n_active`): the predictor solves component `k` with its own diagonal `a_k`, the correctors form `H_k / a_P` with the mean `a_P`. My argument in amendment 1, that the settled step has one solution, holds only where all `a_k` are equal. The symmetry planes at the two ends of the block act on `u_z` alone. For the velocity in the plane that is a false sink of `(a_P - a_k) / V = (1/3) 4 nu / dz^2` = 1.33 per second (`dz` = 0.1). It does not go with `dt`. This is the default `component_diagonal = "averaged"`, known since ADR 0010 and ADR 0074 (docs/component-diagonal-default.md); `"corrected"` removes it.

**What it explains**: each corrector goes one step from the right velocity towards that of the equation with the sink, so more correctors carry more of it, and how much is left out depends on `dt nu / h^2`: first order in time, growing with refinement, the same for Euler and BDF2, untouched by outer iterations, face flux and start. Six correctors then converge, cleanly, to the flow **with** the sink, and D1 was met by an arm that is wrong.

**K** (component_diagonal corrected, all else as in the arms named; the records of B stay as they are):

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | a | Q with corrected, settled to 1e-8 and 1e-10, 2 against 3 and 6 correctors, 16, 32, 64 cells, `P`/4 and `P`/32: velocity, at the tighter tolerance that settles | `<= 1e-8` | as Q | 1e-9 | 10 | code verification |
| K2 | a | B, conv + rc, corrected, developed with the true older level: `p` of velocity and pressure | `>= 1.9` | tolerances.md, observed order | 2.0 | 0.1 | solution verification |
| K3 | a | the sink: decay rate of the kinetic energy over six `P`, six correctors, averaged less corrected, over twice 1.33 per second | in [0.8, 1.2] | derived above; the class "observed order" has no row for it, so it is a reading and decides nothing | 1.0 | 0.2 | code verification |

Measured beside them, no limit: base and user, corrected, from the cold start (what a user gets with that one key); base at 32, 64, 128 cells, corrected (the growth with refinement); and the distance between averaged and corrected runs of base at 32 steps, the size of the error in the reference of ADR 1356.

**Decision, added**: if K1 and K2 are met, the first order and the growth on B come from the averaged diagonal, a fault of the solver's default that is known and has a key; no new library item is proposed for it, but the lead is told which records of this item's parents carry it, and stage 2 uses the key. If K1 is met and K2 is not, the rest is named by the arms of V1 to V5 run again with the key. If K1 is missed, the cause is not this one.

The registered meshes, turning, stability and cost records run with the averaged default as registered; the meshes and the turning block also with the key.

Size, against the registration: one further amendment.

## Amendment 3 (2026-12-23, by the lead's word; K1 known, K2 and the later records running or not begun, N not written)

The lead asked for two additions before the run of K. K1 had ended when the message was read: it is **met**, the largest distance is 2.1e-14 against `1e-8`. So the first addition is late for K1 and in time for K2; it repeats the decision of amendment 2 and changes nothing in it.

**What refutes the reading**: settled steps that still differ with the corrected diagonal (K1 missed), or an order of B that stays below 1.9 with it (K2 missed); in the second case the diagonal is a cause and not the only one. And, new, settled steps that differ on a block without symmetry planes (N1 missed).

**N, the control without symmetry planes**: the block with two cells in z and its two ends made a periodic pair (`Mesh::set_periodic`), all else as B, `averaged`. Every component then has the same diagonal. From the cold start two settled steps (1e-10) of `P`/4, the first Euler, the second BDF2, with 2 and 6 correctors, 16 and 32 cells across.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| N1 | a | N, averaged, 2 against 6 correctors: velocity | `<= 1e-8` | as Q | 1e-13 (K1) | 1e5 | code verification |
| N2 | a | the same procedure and mesh with symmetry planes, averaged: velocity | `>= 1e-6` | the size Q measured, 2.3e-4, less two decades | 1e-4 | 100 | code verification (negative control) |

**If the reading holds**, by the lead's word: the size of the sink on the block at the working step relative to the flow (the K base record), a list by name of the recorded sliding results and shipped cases that run `averaged` between z symmetry planes, an addendum for ADR 1356 (check A), and a proposed item (F-1315) for the default. No default changes here. Q stays recorded as missed.

## Amendment 4 (2026-12-23, by the lead's word; K1 to K3, X and the runs beside Q known, the records below not begun)

K1, K2, K3 and X are met. The lead has the meshes, the turning block and the stability run with `component_diagonal = "corrected"`, since a record of the averaged flow measures the sink. So:

- the registered records of B on three meshes and of BT with `averaged` (`b_meshes_record`, `bt_turning_record`) are **not run**; `k_meshes_record` and `k_turning_record` of amendment 2 stand for them;
- **L** and **C** take the corrected diagonal on B, with the same steps, arms and limit. TG has no component-specific condition, and its rows stay;
- **N1, N2** run as registered in amendment 3.

Nothing else changes.

## Amendment 5 (2026-12-23, after the run of N, before its corrected run)

N ran once on f76d8ecd9. At 16 cells N1 is met (2.0e-12) and N2 is met (3.1e-3). At 32 cells it stopped without a number: in one of the two blocks the pressure change did not fall to 1e-10 of the step's first within 200 outer iterations. That is a defect of the set-up, not a result: Q and K1 had shown that settling to 1e-8 gives the same distances as a tighter test, and that 1e-12 is below what some steps reach.

**Change**: the steps settle to 1e-8, as in Q and K1. The limits of N1 and N2, the meshes and the steps stay. The old test stays as an ignored record; the corrected one runs once at 16 and 32 cells.

## Amendment 6 (2026-12-23, after a diagnostic of N, before its corrected run)

**Amendment 5 named the wrong cause.** With the 1e-8 test N1 is met at 16 cells (5.8e-11) and has no value at 32. A diagnostic on a temporary edit, not committed, shows why: at 32 cells the block with symmetry planes settles in 7 or 8 iterations (N2 6.2e-3, met), and the periodic block **diverges** in its first step, with 2 and with 6 correctors.

**The set-up is defective**: `Mesh::set_periodic(patch, partner)` sets one direction only. Every other caller sets both (`zmin` to `zmax` and back); the control set the first alone, so one end of the block had a partner and the other had none. The value met at 16 cells was measured on the same defective block and does not count either.

**Change**: both directions are set. Meshes, steps, settling to 1e-8 and the limits stay as in amendment 5. The corrected control runs once at 16 and 32 cells. The defective one stays as an ignored record. If the corrected block diverges too, N1 is a missed row and is reported as one.
