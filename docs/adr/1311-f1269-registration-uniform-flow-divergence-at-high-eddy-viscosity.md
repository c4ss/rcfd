# ADR 1311: F-1269 registration: the uniform flow that diverges at a large eddy viscosity is the pressure lag of one corrector

Status: **REGISTERED 2026-12-22, written before any code of F-1269 on the branch and before the registered run.** A probe on a scratch copy came first, as the
brief asks; it is disclosed below with its numbers. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1269-sliding-high-viscosity.md` ([the brief](briefs/f1269-sliding-high-viscosity.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1269-sliding-high-viscosity` at cdffae37c.
Scratch folder `E:/projects/cfd/w49i-work/f1269-sliding-high-viscosity-scratch`.

Size (agent): done; 0; 0; 0; 160000

## Why

[ADR 1304](1304-f1262-registration-bdf2-sliding-uniform-decay.md) amendment 2 found that a uniform flow on the turning annulus diverges with `k/omega = 0.5` at steps of 0.0075, with
Euler and BDF2, and not with the rotor at rest. The cause was not looked for.

## The cause, isolated on a scratch copy (disclosed)

**It is not the sliding step.** It is the pressure lag of a step with one pressure corrector, described in
[ADR 0073](0073-wave34b-transient-floor-pimple-lag.md) R5. The set-up uses `PimpleSettings::pimple(nu, 3)`, which has **one** corrector, with its relaxation replaced by
`alpha_u = alpha_p = 1`. In that model a lagged pressure error is multiplied per outer iteration by `kappa = (lambda - lambda_d)/(c0/dt + lambda)`, with `|kappa| <= D = lambda_d dt/c0`
for every mode `0 <= lambda <= 2 lambda_d`; without relaxation the step multiplies it by `kappa^n_outer`.

Set-up of the table: the annulus pair at 1 rad/s, uniform flow, 3 outer iterations, step 0.0075, Euler, laminar with `nu = 0.501` unless said; one thing changed at a time. *Growth* is the
measured factor per step of the largest velocity error once it is constant; *estimate* is the existing estimate of ADR 0073 (`pressure_lag_check`, with `moving_mesh_lag` on).
*Seeded* means a pseudo-random start pressure of size 1e-9.

| Changed | Growth | Estimate |
| --- | --- | --- |
| nothing (no turbulence model) | 62.8 | 66.6 |
| rotor at rest, not seeded | none in 100 steps | 61.9 |
| **rotor at rest, seeded** | 58.6 | 61.9 |
| **one fixed ring, no interface, ordinary step, seeded** | about 50 | 48.2 |
| the same ring with BDF2 | about 18 | 16.4 |
| rotor speed 0.1; 4 rad/s | 54; 87 | 62.6; 86.9 |
| outer iterations 1, 2, 4, 6 | 3.2 and rising, 14.3, 257, 4290 | 4.0, 16.5, 271, 4546 |
| BDF2, seeded | 21.5 | 21.4 |
| k-omega SST, BDF2, seeded | 25.9 | 26.0 |
| no non-orthogonal correctors; no `ddt_correction`; upwind | 62.9; 63.3; 64 | 66.4; 66.6; 66.6 |
| **two correctors; three** | none | 0.02; 0.00 |
| relaxation 0.8 and 0.5 (the defaults of `pimple`) | none | 0.54 |
| consistent correctors | none | 0.61 |

So the interface, its diffusive flux, the velocity history turned with the rotor, the turbulence model, the non-orthogonal part, the carry-over and the convection scheme do not cause it. The rotor
at rest looked stable only because its pressure stays exactly zero: nothing seeds the growth. The turning mesh supplies rounding errors. The BDF2 runs that looked stable in ADR 1304 are of the same kind.

**How it depends on the step.** `D` is proportional to `nu_eff dt/h^2` over `c0` (1 for Euler, 1.5 for BDF2) and the factor per step is its cube here. The seeded runs give, for `nu = 0.501`:

| | decays (estimate) | grows (estimate) |
| --- | --- | --- |
| Euler | 0.0010 (0.23), 0.0014 (0.60), 0.0016 (0.87) | 0.0018 (1.22), 0.0022 (2.16) |
| BDF2 | 0.0018 (0.38), 0.0022 (0.68) | 0.0026 (1.10), 0.0032 (1.98) |

The speed of the rotor enters weakly (54 to 87 per step between 0.1 and 4 rad/s).

**Two correctors at the recorded steps.** SST, not seeded, 100 steps: at most 1.1e-14 for Euler and BDF2, with 0.005, 0.0025, 0.0075 in turn and with 0.0075. **Rows A below are therefore not blind**;
neither are R and C. The steps of G, L and S, and all rows W, were not run.

## Who is affected

- **No default case.** `solver.n_correctors` is 2 by default. No case, bench case or example project with `[mesh.sliding]` in the repository sets it to 1.
- A case with `[mesh.sliding]` and `solver.n_correctors = 1` **gets no warning today**: `solver.pressure_lag_check` (default `warn`) is set but skipped on a moving mesh, because
  `PimpleSettings::moving_mesh_lag` stays off. This is the defect to correct.
- Library callers of `PimpleSettings::pimple` who set the relaxation to 1. The committed row F1 of ADR 1286 with SST (BDF2, 0.005, 40 steps, limit 1e-5) is one; by the table it lies above the limit and
  passes because its seed is at rounding. Its order rows (`nu_eff` 0.012) lie below. No test is edited.
- The divergence at `8 q720` noted in ADR 1286 has `nu_eff` 0.012 and `D` below 1. It is **not** explained by this.

## Design

**D1. The opt-in that keeps the flow uniform exists**: two correctors (`PimpleSettings::n_correctors`, `solver.n_correctors`, there the default). Nothing is added.

**D2. The warning.** A run with `[mesh.sliding]` makes the check of `solver.pressure_lag_check` on its sliding steps: the case path sets `moving_mesh_lag` when a check is set. It works on copies of the
step's matrices and changes no field. `warn` emits the located `pressure_lag` warning, which names `solver.n_correctors` and `solver.dt`; `raise` stops the run. `set_sliding_time_scheme` moves the
check to step 2 for BDF2, whose first step is Euler, and back to 1, as the case path does.

**D3. The step limit.** The run is warned of when the estimate reaches 1. By the model that is `D = 1`, `dt* = c0/lambda_d`. With the largest `lambda_d` of a cell, `sum_f nu |S_f| / (d_f V)`, this gives a step
`dt_s` below which no mode grows, without an estimate.

**D4. By name.**

| Case | Decision |
| --- | --- |
| two or more correctors | no check at run time, as today; the set-up rule SV301 estimates them before the run, for `[mesh.sliding]` too, on the joined mesh at rest |
| annulus, sector, planar and deforming sliding runs | the flag is set in one place for all |
| `[dynamic_mesh]`, `[mesh.overset]` | unchanged: no check |
| the check looks once, at step 1 or 2 | unchanged; an eddy viscosity that grows later is not seen |
| library settings | unchanged; the text of `PimpleSettings::pimple` and `docs/dynamic-mesh.md` name the limit |
| schema | no key, no text changed |

## Checks

A, C, R, G, L, S in `crates/rcfd-turb/tests/sliding_lag_f1269.rs`; W, D in `crates/rcfd-api/tests/sliding_lag_f1269.rs`. The library set-up is that of ADR 1304 V with `alpha_u = alpha_p = 1`, 3 outer iterations.
*err* is the largest velocity error over the cells.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| A | SST, two correctors, Euler and BDF2, steps 0.005, 0.0025, 0.0075 in turn and 0.0075: err at every one of 100 steps | `<= 1e-10` | acceptance | 1.1e-14 (probe) | 9000 | code verification |
| C | the same four runs with one corrector (control) | err passes 1e-2 within 100 steps | ADR 1304 amendment 2 | passes by step 27 | 4 | code verification |
| R | not the sliding step: rotor at rest, and one fixed ring with `step`, laminar, Euler 0.0075, seeded: growth from step 5 to 6; the ring with two correctors: err(8)/err(1) | `>= 10`; `<= 1` | the model: `D^3` with `D > 10^(1/3)`; decay | 58, 50; 0.06 (probe) | 5; 16 | code verification |
| G | growth against the estimate, laminar, seeded, one corrector: Euler 0.003, BDF2 0.0045, `(err(12)/err(8))^(1/4)` | within 10 % | ADR 0073 B4a | 5 % | 2 | code verification |
| L- | below the limit, seeded: Euler 0.0015, BDF2 0.00225 | estimate `< 1` and err(100) `<=` err(1) | D3 | 0.73, 0.73; 0.1 | 1.4 | code verification |
| L+ | above it, seeded: Euler 0.0020, BDF2 0.0030 | estimate `>= 1` and err(40) `>= 10` err(10) | D3 | 1.6, 1.6; 1e6 | 1.6 | code verification |
| S | `dt_s` of D3 from the mesh, Euler, seeded: the estimate at `dt_s` and err(100)/err(1) | `< 1`; `<= 1` | D3 | `dt_s` 0.0011, 0.3; 0.2 | 3 | code verification |
| W1 | annulus case, `nu = 0.5`, `pimple`, 3 outer iterations, relaxation 1, `n_correctors = 1`, step 0.0075, default check | one `pressure_lag` warning, at step 1, naming `solver.n_correctors` and `solver.dt` | acceptance | one | exact | code verification |
| W2 | the same at step 0.001; with two correctors at 0.0075; with `off` | no such warning | D2, D4 | none | exact | code verification |
| W3 | the same as W1 with `raise` | stopped at step 1, state `diverged` | ADR 0077 | stopped | exact | code verification |
| W4 | sector case with SST (`k/omega` 0.5), one corrector, 0.0075 | one warning at step 1 | D4 | one | exact | code verification |
| W5 | W1 as a library run with BDF2 | one warning, at step 2 | D2 | one | exact | code verification |
| W6 | two correctors: `pressure_lag_preflight` of the sliding case | an estimate, `< 1` | D4 | 0.02 | exact | code verification |
| D | W1 for 5 steps, `warn` against `off`: u, p, flux | equal bits | rule 3 | equal | exact | unchanged default output |
| X | unedited: `baseline_hashes`; `--lib` of rcfd-fv, rcfd-turb, rcfd-api; rcfd-turb `sliding_bdf2_sst_f1047`, `sst_bdf2_decay_f1262`; rcfd-api `sliding_case_f303`, `sliding_sector_case_f711`, `sliding_planar_case_f729`, `sliding_bdf2_f1047`, `sliding_sst_f1046`, `sst_bdf2_decay_f1262`, `w35b_lag_check`, `setup_warnings_w49j`; `docs_site` | 0 failed | rules 3 and 7 | 0 failed | exact | unchanged default output |

*Checked for degeneracy:* C shows that the runs of A can fail; the estimates of L lie on both sides of 1 and its seeds do not vanish. One registered run of the two new files. No row compares with a measurement.

### Mutations

In a copy with a build folder of its own.

- MU1 `moving_mesh_lag` not set by the case path: W1. Committed beside the api test.
- MU2 the check left at step 1 for BDF2: W5.
- MU3 the estimate with one outer iteration in place of those of the step: G.
- MU4 the second corrector skipped in the step: A.

## Decision rule

Every row with a limit met in the one registered run and each mutation caught: **done**. A row that misses is recorded with its limit and becomes an ignored
`*_known_miss` test, and the item is **partial**.

## What is not covered

The onset with two or more correctors across thin cells (ADR 0214; SV301 estimates it before the run); an eddy viscosity that grows after the checked step; the check on `[dynamic_mesh]` runs
(ADR 0223 Q2); the divergence at `8 q720` of ADR 1286; agreement with a measured case.

## Addendum 1: results (2026-12-22)

Rows A, C, R, G, L, S ran on bd631341e, rows W and D on the commit after it, release profile, Windows, the shared machine. No library line and no limit was changed after a run.

| Id | Limit | Registered run | Met |
| --- | --- | --- | --- |
| A | `1e-10` | steps in turn: Euler `6.26e-15`, BDF2 `7.05e-15`; 0.0075: Euler `1.36e-14`, BDF2 `4.54e-15` | yes |
| C | passes 1e-2 | at steps 15, 25, 9, 12 in the same order | yes |
| R | `>= 10`; `<= 1` | rotor at rest 58.2, fixed ring 51.7; ring with two correctors `6.0e-2` | yes |
| G | 10 % | Euler 5.221 against 5.181; BDF2 5.211 against 5.181 | yes |
| L- | `< 1`; `<= 1` | Euler 0.0015: 0.725, `3.0e-2`; BDF2 0.00225: 0.725, `3.0e-2` | yes |
| L+ | `>= 1`; `>= 10` | Euler 0.0020: 1.649, `4.3e6`; BDF2 0.0030: 1.649, `3.8e6` | yes |
| S | `< 1`; `<= 1` | `dt_s` 1.145e-3: 0.333, `5.0e-2` | yes |
| W1 | one warning at step 1 | one, 59.98 per step, names both keys | yes |
| W2 | none | none in the three runs | yes |
| W3 | stopped at step 1 | `diverged` after 1 step | yes |
| W4 | one at step 1 | one, 23.9 per step | yes |
| W5 | one at step 2 | one, 28.4 per step | yes |
| W6 | `< 1` | 0.015 | yes |
| D | equal bits | 17160 values equal; one estimate against none | yes |
| X | 0 failed | 0 failed, after the correction of a link below; `baseline_hashes` unchanged | yes |

The equal estimates of Euler and BDF2 in G and L are expected: the steps are in the ratio 1.5 of `c0`, and the model depends on `dt/c0` alone.

**Mutations**, four of four caught: MU1 W1 (no warning); MU2 W5 (step 1); MU3 G (estimate 1.596 against a growth of 5.22); MU4 A (4.1 to 7.6). MU1 is committed as a patch.

**Deviations.** (1) bd631341e holds a case test that did not compile, because the result of clippy was not read before the commit. The registered run of rows W and D was therefore made on the next
commit, which changes that one line of the test; none of these rows had run before. (2) `docs_site` failed once on this ADR: the link to ADR 0073 named a file that does not exist. Only the link was corrected.

Size (actual): done; 0; 0; 0; 200000

Decision: **done** by the registered rule.

### For the lead: roadmap entries

> status: done

> ADR 1311, 2026-12-22, done: the uniform flow that diverged on the turning annulus at k/omega 0.5 does so through the pressure lag of a step with one pressure corrector and no relaxation (ADR 0073), not through the sliding step. It diverges alike without a turbulence model, with the rotor at rest (58 per step) and on a fixed ring without an interface (52 per step) once the pressure is seeded, and the growth per step is that of the ADR 0073 estimate within 1 percent (5.22 and 5.21 against 5.18). The factor per step is the third power, for 3 outer iterations, of a number proportional to nu_eff dt/h^2 (over 1.5 with BDF2); the rotor speed enters weakly. With two correctors, the default of a case, the flow stays uniform to 1.4e-14 (limit 1e-10) over 100 steps at the recorded step sizes with Euler and BDF2. A [mesh.sliding] run with solver.n_correctors = 1 skipped solver.pressure_lag_check without a word; it now makes the check and warns by name (raise stops it) when the estimate reaches 1. The limit is checked from both sides: decay at 0.0015 (Euler) and 0.00225 (BDF2), growth at 0.0020 and 0.0030, for nu 0.501. No default bits change. Four of four mutations caught. Not covered: the check looks once, at step 1 (2 with BDF2): an eddy viscosity that grows later is not seen. [dynamic_mesh] and [mesh.overset] runs with one corrector still skip it. Library callers get no warning unless they set pressure_lag_check and moving_mesh_lag. The divergence at steps of 8 q720 noted in ADR 1286 lies below this limit and is not explained.

> Follow-up `lag-check-later-steps`: The pressure-lag check follows a growing eddy viscosity and covers every moving mesh. Every limit not stated here is registered in the ADR before the run. A run with one pressure corrector whose eddy viscosity carries the ADR 0073 estimate past 1 after its first step is warned of by name before the velocity error has grown by a factor of 1000, on a mesh at rest, a [mesh.sliding], a [dynamic_mesh] and a [mesh.overset] run. A run whose estimate stays below 1 gets no warning, fields are bit-identical with warn and off, and the estimates cost at most 5 percent of the run time of a 1000-step case.

> Follow-up `sliding-large-step-divergence`: The divergence of the sliding order case at steps of 8 q720. Every limit not stated here is registered in the ADR before the run. The divergence noted in ADR 1286 (order case, 2 rad/s, steps of 8 q720 and more, nu_eff about 0.012, below the limit of ADR 1311) is reproduced and its cause isolated by switching one part of the step at a time, with a fixed mesh as control. Either it is removed, behind an opt-in if default bits would change, or the run is warned of by name above a limit checked from both sides.

The same entries are in `docs/roadmap/proposals/1311-F-1269.json`.

## Addendum 2 (2026-12-22): a correction by ADR 1315

Two statements above are wrong: that the divergence at `8 q720` of ADR 1286 has `D` below 1, and that it is not explained by this (in "Who is affected", "What is not covered" and the note for the
roadmap). `D` was formed there with the viscous part of the momentum diagonal alone. With the implicit part of convection it is above 1, the estimate of the step is 1.96, and the cause is the same:
[ADR 1315](1315-f1272-registration-sliding-order-case-at-large-steps.md). The step `dt_s` of D3 likewise needs the convective part when the flow moves relative to the mesh by more than a small Courant number.
The checks of this ADR are not affected.
