# ADR 1316: F-1273 registration: the pressure-lag check follows a growing eddy viscosity and covers every moving mesh

Status: **REGISTERED 2026-12-22, written before any code of F-1273 on the branch and before the registered run.** The design was tried on a scratch copy first;
that probe is disclosed below with its numbers, its failures included. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1272-sliding-large-step.md` ([the brief](briefs/f1272-sliding-large-step.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1272-sliding-large-step` at 41e854898.
Scratch folder `E:/projects/cfd/w49i-work/f1272-sliding-large-step-scratch`.

Size (agent): done; 0; 0; 0; 200000

## Why

With one pressure corrector `solver.pressure_lag_check` makes the estimate of [ADR 0073](0073-wave34b-transient-floor-pimple-lag.md) once, at the first step. An eddy viscosity or a flow that grows later is
not seen, a `[dynamic_mesh]` run is not checked at all, and a `[mesh.overset]` run, by reading, is refused. The estimate cannot simply be repeated: one costs about 10 to 16 steps
([ADR 0077](0077-wave35b-solver-robustness-under-automation.md): 15), and 5 percent of 1000 steps is 50.

## Probe on a scratch copy (disclosed)

- **Overset, confirmed by a run.** The case of [ADR 1163](1163-f312-registration-overset-component-in-the-case-tree.md) with `n_correctors = 1` and the key at its default (or `raise`) is refused with "overset: a setting outside the
  overset path (ADR 0219 S2)", which names no key. With `off` it runs; at `nu = 0.2` the velocity then goes from 1.3 to 3e5 in 12 steps without a word. The refusal and the default are both older
  than F-1269, which did not cause it.
- **A cheap trigger works.** The bound of [ADR 1311](1311-f1269-registration-uniform-flow-divergence-at-high-eddy-viscosity.md) and [ADR 1315](1315-f1272-registration-sliding-order-case-at-large-steps.md), the lag number `D = lambda_d dt/c0` of each cell, is the momentum diagonal the step already has: one pass over the
  cells. A repeated estimate that starts from the last mode with a loose pressure tolerance costs 1 to 6 steps.
- **A first version failed.** It asked for the next estimate when `D` had grown by what would carry the estimate to 0.8, with 4 repeats and one more per 333 steps. In three of four runs the repeats were spent at 0.93 to 0.98 and the
  run diverged unwarned. The version below aims at 1.2.
- **A set-up of mine was wrong, not the estimate.** The sliding run of row B at a viscosity of 0.1 was warned of (1.02). A converged estimate gives 1.055 and the error does grow, 2.3-fold in 150 steps. Row B
  uses 0.08 (converged 0.92).
- Noise added to the start mode, and the donor interpolation of the fringe errors left out, changed no verdict. The first was removed; the second is kept because it is what the step does, and no check claims to see it.

## Design

**D1. Follow** (`PimpleSettings::lag_follow`, `None` by default for library callers). After the first estimate `rho` of a run with `n` outer iterations a new one is due when some cell has `D >= 0.8` and `D` has grown since the last estimate by
`(1.2/rho)^(1/n)`, at least 1.1 and at most 2. It takes 6 power iterations from the last mode, relative tolerance 1e-3. At most 5 repeats, and one more per 500 steps. After an estimate of 1 or more there is no further one:
a run is warned once. A step taken again (a coupled motion) repeats its estimate; a run set back to an earlier step starts afresh.

**D2. Every moving mesh.** The case path sets `moving_mesh_lag` and `lag_follow` wherever it sets the check, so `[dynamic_mesh]` and `[mesh.sliding]` follow it, a lent turbulence closure included.

**D3. Overset.** `OversetSolver` accepts `pressure_lag_check` and makes the same estimate on its own rows: fringe errors from their donors, hole errors zero, the offset of the mass coupling included. `raise` ends the run as elsewhere.
A library run that joins the check with the geometry corrections, a prescribed fringe flux, the fixed fringe pressure, `rhie_chow_step_consistent` or two correctors is refused with a message that names `pressure_lag_check`.
A case that was refused now runs; no case that ran changes.

**D4.** The texts of the key (`schema.rs`, `docs/case-schema.md`, `docs/dynamic-mesh.md`) say so.

By name: no new key, no enum value, no reply field. `off` makes no estimate. The fractional step, the adaptive corrector count and runs with two or more correctors are as before.

## Checks

G, B, V, R, M, I, K, T, E in `crates/rcfd-fv/tests/lag_follow_f1273.rs`: a uniform flow, seeded with a pressure of 1e-9, on a ring at rest, the ring turning (`step_ale`), a sliding pair and an overset pair; piso, one corrector, viscosity
0.02 growing by a tenth per step. *Growth* is the largest velocity error over its least value so far. W, O, D in `crates/rcfd-api/tests/lag_follow_f1273.rs`, through case files.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| G | four meshes, the viscosity grows on | first estimate `< 1`; one warning, after step 1, growth `<= 1000` then | acceptance | steps 35, 33, 17, 27; growth 1.0 | 1000 | code verification |
| G0 | control: the same runs go on | error `> 1` within 80 steps | the warning is true | 2.3 to 7 | 2 | code verification |
| B | the viscosity stops at 0.2, 0.2, 0.08, 0.1; 120 steps | no warning, at least one repeated estimate, error at the end `<=` that of step 1 | acceptance | none; 0.49 to 0.96 | 1.04 | code verification |
| V | the estimate at the warning against 200 tight iterations | within 10 percent | a tenth is one step of the viscosity | 4 | 2 | code verification |
| R | overset, constant viscosity 0.25, 0.3, 0.4, 0.6: converged estimate against the measured growth per step of the error, 1e-7 to 1e-3 | within 10 percent | as V; independent of the estimate | 2 | 4 | code verification |
| M | at rest, a spot grows to 0.2 and stays, then one on the other side grows on | growth `<= 1000` at the warning; its cell at `x < 0` | the mode moves | 1.0; -1.06 | 1000 | code verification |
| I | the runs of G with the check and without | velocity, pressure and flux bit-identical, at least 2 estimates | acceptance | equal | exact | unchanged default output |
| K | work: 1000 steps with a viscous spot that moves in every step | 6 to 7 estimates, `<= 56` applications of the step map, no warning | D1: 20 + 6 x 6 | 7; 56 | exact | code verification |
| T | time of the run of K with and without the check, median of 3 pairs | `<= 5` percent | acceptance | 3 to 4 | 1.3 | code verification |
| E | overset library run with two correctors, corrections, fixed fringe pressure | refused, the message names `pressure_lag_check` | the lead's rule | named | exact | code verification |
| W1 | channel at rest, k-omega SST, an eddy viscosity of 1 enters at the inlet; of 0.005 | one warning at step 2 to 40 naming `solver.n_correctors` and `solver.dt`; none | acceptance | step 4; none | exact | code verification |
| W2 | the same channel translating with its mesh | the same | acceptance | step 4; none | exact | code verification |
| W3 | `[dynamic_mesh]` case file, laminar, a wall closes the channel | one at step 2 to 45; none with `off` | acceptance | step 13 | exact | code verification |
| W4 | `[mesh.sliding]` case, the solver's viscosity raised by a tenth per step | one, after step 1 | acceptance | step 42 | exact | code verification |
| O | `[mesh.overset]` case, one corrector: default at `nu` 0.2; default and `off` at 0.01; `raise` at 0.2 | one at step 1; none; diverged after 1 step by the check | the lead's rule | 3.52; 0.34 | exact | code verification |
| D | case files at rest, translating, closing, overset (stable and warned): default against `off` | bit-identical | acceptance | equal | exact | unchanged default output |
| S | tracked case files (`*.toml`) that set one corrector | listed | the brief | none, so none can warn | none | code verification |
| X | unedited: `baseline_hashes`; `--lib`, `w34b_lag`, `overset_f134`, `overset_f338` of rcfd-fv; `w35b_lag_check`, `w36b_lag_known`, both `sliding_lag_f1269`, both `sliding_large_step_f1272`, `overset_case_f312`, `dynamic_mesh`, `sst_dynamic_mesh_f1048`, `consistent_defaults_case_f301`; `docs_site` | 0 failed | rules 3 and 7 | 0 failed | exact | unchanged default output |

**T is not run with the others**: the machine is shared. It is an ignored test, run once when the lead says that the machine is quiet. Until then the item waits on it; K bounds the work without a clock.

*Checked for degeneracy:* G0 shows that the warned runs do diverge, B that the check can be silent after a repeat, R that the overset map is right by a quantity it does not enter. The viscosity of the sliding and overset runs is laminar;
an eddy viscosity from a model is in W1 and W2. No row compares with a measurement.

### Mutations

In a copy with a build folder of its own.

- MU1 the case path does not set `moving_mesh_lag`: W2, W3. Committed beside the api test.
- MU2 a repeated estimate is never due: G, W1.
- MU3 the budget is not kept: K.
- MU4 half the pressure gradient in the predictor of the overset estimate: R.
- MU5 the overset solver refuses the check again: O.

## Decision rule

Every row with a limit met in its one registered run and each mutation caught: **done**; without T, **waiting on T**, and nothing is claimed about time. A row that misses is recorded with its limit and
becomes an ignored `*_known_miss` test, and the item is **partial**.

## What is not covered

A run that spends its repeats below 1 and then grows waits up to 500 steps for the next one. Runs with two or more correctors at the Courant numbers of a fan get no run-time warning (F-1276). Library callers get nothing unless they ask.
An overset run with an eddy viscosity does not exist. A measured case.
