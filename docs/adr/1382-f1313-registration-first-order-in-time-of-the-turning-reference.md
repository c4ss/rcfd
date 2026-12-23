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
