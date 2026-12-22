# ADR 1315: F-1272 registration: the sliding order case diverges at steps of 8 q720 through the pressure lag of one corrector, convection included

Status: **REGISTERED 2026-12-22, written before any code of F-1272 on the branch and before the registered run.** A probe on a scratch copy came first, as the
brief asks; it is disclosed below with its numbers. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1272-sliding-large-step.md` ([the brief](briefs/f1272-sliding-large-step.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1272-sliding-large-step` at 943176e00.
Scratch folder `E:/projects/cfd/w49i-work/f1272-sliding-large-step-scratch`.

Size (agent): done; 0; 0; 0; 200000

## Why

[ADR 1286](1286-f1047-registration-bdf2-on-the-sliding-mesh.md) notes that its order case diverges at steps of `8 q720` and more.
[ADR 1311](1311-f1269-registration-uniform-flow-divergence-at-high-eddy-viscosity.md) says that this lies below its limit and is not explained. **That statement is wrong**: it counted the viscous
part of the momentum diagonal only.

## The cause, isolated on a scratch copy (disclosed)

The order case of ADR 1286: 3 outer iterations, one corrector, no relaxation, `nu = 0.01`, rotor at 2 rad/s. Two runs whose start pressures differ by a pseudo-random 1e-9 are compared; *growth* is the
factor per step of their largest velocity difference. *Estimate* is that of [ADR 0073](0073-wave34b-transient-floor-pimple-lag.md) on the matrices of the step.

| Step | Euler: result, estimate | BDF2: result, estimate |
| --- | --- | --- |
| 4 q720 (0.0175) | stable, 0.27 | stable, 0.08 |
| 6 q720 | stable, 0.87 | stable, 0.26 |
| 8 q720 (0.0349, Courant 1.5) | **diverges**, 1.96 (growth 2.2, 2.0, then more as the flow itself goes) | stable, 0.61 |
| 12 q720 | diverges, 6.0 | diverges, 1.9 |
| 16 q720 | diverges, 13 | diverges, 3.9 |

One thing changed at a time, Euler, 8 q720:

| Changed | Result | Estimate |
| --- | --- | --- |
| **the same joined mesh at rest, ordinary step** (the fixed-mesh control) | diverges | 2.5 |
| 6; 12 outer iterations | diverges faster | 3.9; 18 |
| 1 outer iteration | grows slowly, 1.4 per two steps | 1.2 |
| upwind in place of central convection | diverges alike | 1.96 |
| no `ddt_correction`; no non-orthogonal correctors | diverges alike | 1.96 |
| **two correctors**, also at 16 q720; three | stable | 0.00, 0.01; 0.00 |
| relaxation 0.8 and 0.5 | stable | 0.10 |
| consistent correctors | stable | 0.27 |
| `nu = 1e-4` in place of 0.01 | stable, just | 0.84 |

So it is the cause of ADR 1311 again: neither the sliding interface nor the deferred part of central convection. The lagged pressure error is multiplied per outer iteration by at most
`D = lambda_d dt/c0`, where `lambda_d` is the whole off-diagonal part of the momentum diagonal: **with the implicit upwind part of convection**,

    lambda_d = [ sum_f nu |S_f|/d_f + sum_f max(phi_f - m_f, 0) ] / V.

The bound still holds: every mode has `|lambda - lambda_d| <= lambda_d` (sum of the magnitudes of the neighbour coefficients) and `Re lambda >= 0`, so `|lambda - lambda_d| / |c0/dt + lambda| <= D`. In this case
the two parts are about equal, which is why the viscous part alone looked safe.

## Is anything near it

- **Shipped sliding cases**: `bench/speed/c11_sliding_annulus.toml` and the three rule cases `crates/rcfd-mcp/tests/rotor_rules_f1033/*.toml` use `piso` with two correctors, so this instability of one corrector does
  not concern them. Their own estimate is recorded in row P.
- **A fan.** With `nu = 1e-5` the convective part is all of it, and the limit is a Courant number (the solver's own, largest over the cells). Probe, 3 outer iterations, Euler:

| Courant | one corrector, no relaxation | one corrector, 0.8 and 0.5 | two correctors | `piso`, two correctors |
| --- | --- | --- | --- | --- |
| 1.5 | stable, 0.83 | stable, 0.11 | stable, 0.00 | stable, 0.09 |
| 3 | diverges, 6 | stable, 0.18 | stable, 0.01 | stable, 0.23 |
| 6 | diverges, 47 | stable, 0.33 to 0.5 | stable, 0.1 to 0.7 | stable, 0.56 to 0.8 |
| 11 | diverges | diverges, 2.1 | grows and saturates, 0.8 to 6 | grows, 1.4 to 1.9 |

  A fan resolved at a blade tip is commonly run at Courant numbers of 1 to 10 there. One corrector without relaxation is therefore out of range for it, and the default of two is near its own limit at the top of that range. The set-up
  rule SV301 estimates that one, before the run, from the start field.

## Design

**D1. Removed by an opt-in that exists**: two correctors, the default of a case.

**D2. Warned of by name**: since ADR 1311 a `[mesh.sliding]` run with one corrector makes the ADR 0073 estimate on its first step, on the whole matrix, convection included. That covers this case. No solver
line changes; what was missing is that it is checked for this case, and the true limit.

**D3. The limit in words**: the text of `PimpleSettings::pimple` and `docs/dynamic-mesh.md` name `lambda_d` with its convective part and the Courant numbers above. ADR 1311 gets an addendum that corrects its statement.

By name: Euler and BDF2 alike with `c0` 1 and 1.5; first step only, as in ADR 1311 (F-1273 looks later); no key, no schema text.

## Checks

A, C, L, S, N in `crates/rcfd-fv/tests/sliding_large_step_f1272.rs`, W and P in `crates/rcfd-api/tests/sliding_large_step_f1272.rs`. *d(n)* is the largest velocity difference of the two seeded runs after step n,
*umax* the largest velocity (the wall turns at 2).

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| A | two correctors, 100 steps: Euler 8 q720 turning and at rest, BDF2 12 q720 turning: umax; d(100)/d(1) | `<= 4` (twice the wall speed); `<= 1` | acceptance (removed); bounded, decaying | 2.1; 0.05 (probe, 24 steps, not the last run) | 2; 20 | code verification |
| C | the same three with one corrector (control) | umax passes 20 within 24 steps | ADR 1286's note | by step 10 | 2 | code verification |
| L- | one corrector, below the limit: Euler 5 q720, BDF2 7.5 q720 | estimate `< 1` and d(40) `<=` d(1) | D3 | 0.5; 0.1 | 2 | code verification |
| L+ | above it: Euler 7 q720, BDF2 11 q720 | estimate `>= 1` and d(30) `>= 10` d(10), or umax past 20 | D3 | 1.4, 1.5; 300 | 1.4 | code verification |
| S | `dt_s = 1/max lambda_d` with both parts, from the start's flux relative to the mesh, Euler | estimate `< 1` and d(40) `<=` d(1) | the bound above | about 4 q720, 0.3 | 3 | code verification |
| N | the same with the viscous part alone (control: the mistake of ADR 1311) | `>= 8 q720 / 2`, the step that diverges | C | 13 q720 | 1.6 | code verification |
| W1 | the order case as a case file, one corrector, Euler, 8 q720 | one `pressure_lag` warning, at step 1, naming `solver.n_correctors` and `solver.dt` | acceptance | one | exact | code verification |
| W2 | the same at 4 q720; at 8 q720 with two correctors; BDF2 (library call) at 8 q720 | none | acceptance, both sides | none | exact | code verification |
| W3 | BDF2 at 12 q720 | one, at step 2 | acceptance | one | exact | code verification |
| P | `pressure_lag_preflight` of the four shipped sliding cases | recorded | the brief | none | none | code verification |
| X | unedited: `baseline_hashes`; `--lib` of rcfd-fv; rcfd-fv `sliding_bdf2_f1047`; rcfd-turb and rcfd-api `sliding_lag_f1269`; `docs_site` | 0 failed | rules 3 and 7 | 0 failed | exact | unchanged default output |

*Checked for degeneracy:* C shows that A can fail; N that S depends on convection; the steps of L were not run in the probe. One registered run of the two new files. No row compares with a measurement.

### Mutations

In a copy with a build folder of its own.

- MU1 the check not made on a sliding step (`moving_mesh_lag` off in the case path): W1. Committed beside the api test.
- MU2 the check left at step 1 for BDF2: W2, which then warns at 8 q720.
- MU3 the second corrector skipped in the step: A.

## Decision rule

Every row with a limit met in the one registered run and each mutation caught: **done**. A row that misses is recorded with its limit and becomes an ignored
`*_known_miss` test, and the item is **partial**.

## What is not covered

The onset with two correctors at Courant numbers of 6 to 11 is probed, not checked; the check at later steps and on other moving meshes (F-1273); library callers, who get no warning unless they ask; a measured case.
