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

## Addendum 1: results (2026-12-22)

The one registered run is on e642139d3, release profile, Windows, the shared machine. No limit was changed after it. **Row T is not run**: it waits for a quiet machine.

| Id | Limit | Registered run | Met |
| --- | --- | --- | --- |
| G | growth `<= 1000`, one warning after step 1 | rest step 35, turning 33, sliding 17, overset 27; growth 1.0 in each | yes |
| G0 | error `> 1` | 2.6, 7.0, 4.4, 2.3 | yes |
| B | no warning, a repeat, error decays | none; last estimates 0.49, 0.49, 0.96, 0.43; errors from 1e-11 to 1e-14 and less | yes |
| V | 10 percent | 1.228 against 1.281; 1.162, 1.161; 1.020, 1.004; 1.163, 1.187 | yes |
| R | 10 percent | 1.230 against 1.220; 1.398, 1.410; 1.734, 1.765; 2.467, 2.421 | yes |
| M | `<= 1000`; `x < 0` | 1.0; -1.06 | yes |
| I | bits | equal in the four runs, 3 or 4 estimates | yes |
| K | 6 to 7; `<= 56`; none | 7; 56; none | yes |
| T | `<= 5` percent | **not run** | open |
| E | names the key | three of three | yes |
| W1, W2 | one, step 2 to 40; none | step 4, 1.43 per step, in both; none | yes |
| W3 | one, step 2 to 45; none with `off` | step 13, 1.05; the run diverges at step 25; none | yes |
| W4 | one after step 1 | step 42, 1.17 | yes |
| O | one at step 1; none; diverged after 1 | 3.52; none in both; diverged after 1, by the check | yes |
| D | bits | equal in the five cases | yes |
| S | listed | no tracked `*.toml` sets one corrector, so no shipped case can warn | recorded |
| X | 0 failed | 0 failed; `baseline_hashes` unchanged | yes |

**Mutations**, five of five caught: MU1 W2, W3 (no warning); MU2 G, W1; MU3 K (1000 estimates); MU4 R (0.615 against 1.220); MU5 O. MU1 is committed as a patch. The first mutation run was void: its copy was
taken before the tests were committed, so every command failed for want of the test file; it was repeated on the right tree.

**A decision taken after registration**, while the code was written and before the registered run; it is not in the design above: an overset estimate that cannot be evaluated counts as growth without bound instead of ending the step, so that `warn` cannot stop a run that
`off` lets through. No check reaches it.

Size (actual): partial; 0; 0; 0; 200000

Decision: **waiting on T**, which the roadmap writes as partial. With T met it is done.

### For the lead: roadmap entries

> status: partial

> ADR 1316, 2026-12-22, partial until its timing is run: a run with one pressure corrector makes the pressure-lag estimate again when the lag number of a cell (dt times its viscous and outflow coefficients) has grown enough to carry it past 1, on a mesh at rest and on [dynamic_mesh], [mesh.sliding] and [mesh.overset] runs, and is warned of by name once. In four library runs whose viscosity grows by a tenth per step the warning comes before the velocity error has grown at all (limit a factor of 1000), and none comes below the limit; the same with a k-omega SST eddy viscosity that enters a channel at rest or translating with its mesh. The estimate on the overset rows is within 3 percent of the measured growth of the error. An overset case with one corrector was refused with a message that named no key; it now runs with the check. Fields are bit-identical with warn and off. The work is bounded: at most 5 repeated estimates and one more per 500 steps, 56 applications of the step map in 1000 steps. No tracked case file sets one corrector. Five of five mutations caught. One decision was taken after registration: an overset estimate that cannot be evaluated counts as growth without bound and does not end the step; no check reaches it. The schema's description of solver.pressure_lag_check still says one estimate and not on dynamic meshes: a test of F-1044 pins the schema's bytes, and correcting the text needs its constant BASE_SCHEMA recorded again.

> gap: Row T, the time of a 1000-step run with and without the estimates (limit 5 percent, median of 3), is written as an ignored test and not run: it needs a quiet machine.

The same entries are in `docs/roadmap/proposals/1316-F-1273.json`. The finding of the fan probe has a proposal of its own, `docs/roadmap/proposals/1316-F-1276.json`, under the reserved id F-1276. It is the follow-up `two-corrector-courant-limit` of
`1315-F-1272.json`: one item, to be entered once.

> F-1276: The limit of two pressure correctors at the Courant numbers of a fan. Depends on F-1272. Every limit not stated here is registered in the ADR before the run. For the order case of ADR 1286 with nu 1e-5 the largest Courant number at which a run with the default of two pressure correctors stays bounded is found for Euler and BDF2, with piso and with pimple of 3 outer iterations, on the turning pair and on the mesh at rest (the probe of ADR 1315: stable at 6, growing at 11). The pre-run estimate SV301 is compared with it from both sides, also when the estimate rises during the run. Either SV301 or a run-time check warns by name above the limit, or the docs name the Courant number and the settings that raise it.

> ADR 1316, 2026-12-22, entered from the probe of ADR 1315: with the default of two pressure correctors and nu 1e-5 the order case of ADR 1286 is stable at a Courant number of 6 and grows at 11 (pressure-lag estimate 1.4 to 1.9 with piso, 0.8 to 6 with 3 outer iterations). A mesh that resolves a blade tip reaches this, and the user gets no warning during the run: the run-time check looks at one corrector only, and SV301 looks once, at the start field.

## Addendum 2: the hosted gate and the schema text (2026-12-22)

Gate 51133640550 on b23100004: one test failed of 1945 in shard 3, `sliding_deforming_case_f1044::d1_a_case_without_the_table_and_the_schema_keep_their_bytes`. **F-1273 broke it.** The test holds the hash of the
whole schema as JSON, descriptions included, and D4 had reworded the description of `solver.pressure_lag_check`. The test is not in row X, so the registered run did not see it.

The test is not edited. The description in `schema.rs` has its old bytes again, and the test passes. That part of D4 is therefore **not delivered**: the description still says "one estimate" and "Not used by the
fractional step or dynamic meshes", which is no longer true. `docs/case-schema.md` and `docs/dynamic-mesh.md` are right. To correct it, the constant `BASE_SCHEMA` of that test has to be recorded again, which is the
maintainer's decision. No solver line changed and no result of addendum 1 depends on the text.

## Addendum 3: the schema text is delivered; corrects addendum 2 (2026-12-22)

**Addendum 2 is out of date in two points.** There is no question to the maintainer: the maintainer's answer of 2026-12-22 had the digest `BASE_SCHEMA` removed from
`d1_a_case_without_the_table_and_the_schema_keep_their_bytes`, which now checks the table and the bytes of three cases only. This branch was older than that change. And D4 is delivered in full.

lead-batch13-1222 (be2bcb4f1) is merged into the branch without a conflict, with its form of that test. In a commit of its own after the merge the description in `schema.rs` says that the estimate is made again at a later step,
at most 5 times and once more per 500 steps, and also with `dynamic_mesh`, `mesh.sliding` and `mesh.overset`.

By reading, no other test of the merged tree pins this text. `ui_byte_identity_adr0730`, `ui_metadata_adr0730` and `ui_cli_adr0730` compare with the live schema; the digests in the `solid_*` tests and
`f616_superelement_case_default_bits` are of the solid case's schemas (`schema`, `intermediate_schema`, `nonlinear_schema`), which do not hold the key; the other uses of `case_schema()` read named nodes or key names; the Studio inventory holds
no descriptions. Nothing was built or run after the merge: the gate of batch 14 does that. Row T is still open, so the item stays partial.

The note of the roadmap entry in addendum 1 is replaced by this one:

> ADR 1316, 2026-12-22, partial until its timing is run: a run with one pressure corrector makes the pressure-lag estimate again when the lag number of a cell (dt times its viscous and outflow coefficients) has grown enough to carry it past 1, on a mesh at rest and on [dynamic_mesh], [mesh.sliding] and [mesh.overset] runs, and is warned of by name once. In four library runs whose viscosity grows by a tenth per step the warning comes before the velocity error has grown at all (limit a factor of 1000), and none comes below the limit; the same with a k-omega SST eddy viscosity that enters a channel at rest or translating with its mesh. The estimate on the overset rows is within 3 percent of the measured growth of the error. An overset case with one corrector was refused with a message that named no key; it now runs with the check. Fields are bit-identical with warn and off. The work is bounded: at most 5 repeated estimates and one more per 500 steps, 56 applications of the step map in 1000 steps. No tracked case file sets one corrector. Five of five mutations caught. One decision was taken after registration: an overset estimate that cannot be evaluated counts as growth without bound and does not end the step; no check reaches it. The schema's description of solver.pressure_lag_check says when the check is made and on which meshes.
