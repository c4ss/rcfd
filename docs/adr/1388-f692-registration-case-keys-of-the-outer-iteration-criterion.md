# ADR 1388: F-692 registration: the case keys of the outer-iteration criterion and its window

Status: **REGISTERED 2026-12-23, written before any code of F-692 and before any run of its checks.** Results go in addenda at the end; nothing above them is
changed after a run.

Brief: `docs/adr/briefs/f692-outer-criterion-keys.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-536, F-550. Written by Claude Opus 5.6
(`claude-opus-5-6`). Branch `f692-outer-criterion-keys` from a018fda6e, scratch folder `E:/projects/cfd/w49i-work/f692-outer-criterion-keys-scratch`.

Size (agent): done; 0; 0; 0; 200000

## What was read

ADR 0458 (the criterion), 0617 (the window; its questions 1 and 2 and the maintainer's answer of 2026-11-18), 0451 (the channel), 1318 (the pattern of a key), and ADR 1382 on
its branch with the log of its Taylor-Green test. Code: `pimple.rs`, `motion_coupling.rs`, `stepctl.rs`, `overset.rs`, `sim.rs`, `sim/restart.rs`, `runctl.rs`, `cosim_case.rs`. Nothing was run.

## Design

- **D1. The keys.** `solver.outer_tolerance`, a number from 0 to 1, default 0 = off: exactly `solver.n_outer` outer iterations. A value `tol` above 0 is
  `PimpleSettings::outer_pressure_tolerance = Some(tol)`, and `n_outer` is then the cap. `solver.outer_scale_window`, a whole number of at least 1, default 18, is
  `outer_scale_window`, read only with the tolerance. The default 18 is the recommendation of ADR 0617, questions 1 and 2 (the library default stays `None`); taken on
  the maintainer's standing instruction of 2026-11-11 (take the recommendation). 1 is the scale of ADR 0458 and is handed over as `None`, the same bits (ADR 0617 W1).
- **D2. Hash and text.** Both keys are left out of the hash and of the written text at their defaults.
- **D3. Refused at the key**: the tolerance with an algorithm other than `pimple` (`piso` has one outer iteration), variable density, VOF, `[mesh.overset]` (its own outer loop does not
  read the criterion), and `n_outer = 1`, the default, where the cap leaves nothing to end. The window other than 18 without the tolerance.
- **D4. The window's history when a step is taken again or a run goes on from a file.** The history of the scale is not in `PimpleState`, and a field added there would
  break four existing tests that build one. So today a repeated step would enter its trial into the history, and a restart would lose it. Without a change, step
  doubling, a co-simulation and a restart would give other bits than they should. Therefore: each entry carries its step number; `restore` drops the entries after the restored step; two
  more than needed are kept, since step doubling goes at most two steps past its start; the restart file gets a section `outer_firsts`, written only when there are entries. The library
  coupling `step_implicit` goes on refusing the window (ADR 1274 R4, a test on main); the case refuses it at the key and names the way out, `outer_scale_window = 1`.
- **D5. Reported**, only with the key: `outer_iterations` and `outer_cap` (the step ended at the cap without meeting the tolerance) in every `iteration` status event, and
  `outer_iterations` with `steps`, `mean`, `max`, `at_cap` in `finish`. Without it a user cannot see that the cap is too low.
- **D6. Documentation**: a section in `docs/case-schema.md` with the cost measured below; `docs/dynamic-mesh.md` says twice that there is no key. The sentence on the order of `bdf2` belongs to F-1313.

## Set-ups

- **FQ**, the channel of ADR 0451 (30 x 16 cells, `N` = 16 steps in a period, 6 periods) with the settings KW of ADR 0617 (consistent correctors, tolerance 1e-3, cap 50, window 18). The case is
  a TOML file with a native mesh file, both written to a folder and read with `Case::load`. The inflow is an expression of `t`. *Library call*: `PimpleSolver::new` on the mesh in memory, with the settings written out,
  no `Simulation`; the inflow of each step is the value on the patch of the case's run, which must be the formula of ADR 0451 to 1e-9 of its largest value. One setting of KW has no case key, the absolute
  tolerance of the momentum solver: both runs have the default.
- **FC**, the same channel with 120 x 40 cells, at `N` = 25, 50, 100, one period each: an ignored record.
- **TG**, Taylor-Green from a case text alone: `box_2d`, periodic, side `2 pi`, `nu` 0.1, `linear_upwind`, `bdf2`, linear solvers at 1e-12, `t = 1`, `dt` = 0.1, 0.05, 0.025, 0.0125, 16 and 32 cells a side. It differs from ADR 1382
  in one point: a case can only start with a uniform pressure, here 0. Order: `log2(d2/d3)` of the relative L2 differences of the velocity at neighbouring steps. *Settled*: tolerance 1e-8, cap 50, window 18; an order counts only if no step ended at the cap.

**What is not blind**: ADR 1382 measured 2.021 on 16 cells with the library setting, without a window and with the exact start pressure, 1.023 without `step_consistent`, 1.80 on 32 cells with one outer iteration, and 7 outer iterations a step.

## Checks

In `crates/rcfd-api/tests/outer_criterion_keys_f692.rs`, but L, in `crates/rcfd-fv/tests/outer_scale_restore_f692.rs`. Each is run once.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| B1 FQ, 96 steps: velocity, pressure, flux and the outer record of the case file against the library call | 0 values differ | acceptance | 0 | exact | code verification |
| B2 FC, three levels, the same (ignored record) | 0 values differ | acceptance (the channel of ADR 0451) | 0 | exact | code verification |
| B3 FQ without the keys, and with the window 1 | each differs from B1 | negative control of B1: both keys act | many | exact | code verification (negative control) |
| O1 TG settled with `step_consistent`, 16 and 32 cells: order | `>= 1.9` | the lead's order; tolerances.md, observed order | 2.02, 2.01 | 0.1 | solution verification |
| O2 TG settled without `step_consistent`, 16 cells | `< 1.9` | negative control of O1 | 1.02 | 0.9 | solution verification (negative control) |
| O3 TG with `step_consistent` and no tolerance (one outer iteration), 32 cells | `< 1.9` | negative control of O1: the new key is needed | 1.80 | 0.1 | solution verification (negative control) |
| H content hash and written text of a case without the keys and with both at their defaults; the hash with each other value; the text read back | equal, no key in the text; different; the same hash | acceptance; D2 | as stated | exact | unchanged default output |
| V the refusals of D3 and D4 and the values -0.1, 1.5, window 0 | each at its key | D1, D3 | all | exact | code verification |
| R FQ to step 10, restart file, a new run from it to step 24, against the run without a stop | 0 values differ, records equal | D4 | 0 | exact | code verification |
| R0 the restart file of FQ without the keys | no section `outer_firsts` | D4 | none | exact | unchanged default output |
| L library, window 3: after 1 full and 2 half steps and a `restore`, twice, the next 6 steps against a solver that took no trials | 0 values differ, records equal | D4 | 0 | exact | code verification |
| E events of a run with the key: every `iteration` has the count of the record, `finish` the summary; without the key neither | equal; absent | D5 | as stated | exact | code verification |
| I the inventory made from the built programs, against a018fda6e | 0 rows removed or changed, 2 added | the approval of 2026-11-18 | 2 | exact | unchanged default output |
| X `outer_scale_f550`, `outer_criterion_f536`, the unit tests of rcfd-fv and rcfd-api, the tests that read the schema, the inventory, restart files or status events, `docs_site` | 0 failed, no existing file edited | rules 3, 7 | 0 | exact | unchanged default output |
| BH `baseline_hashes`, `case_hashes_w48u` | pass, unedited | rule 3 | pass | exact | unchanged default output |
| Q rustfmt, clippy with `-D warnings`, the tracked mutation patches, the proposal check, `process_report.py --check` | clean; the last may name `docs/adr/index.md` | rules 7, 9 | clean | exact | code verification |

**Measured, no limit**: C, the cost. TG with `step_consistent`, 16 and 32 cells, at the tolerances 1e-2, 1e-3, 1e-4, 1e-6, 1e-8 and with 1 and 2 outer iterations: order, `d3`, mean and largest number of outer iterations a step. An ignored record; the docs quote it.

### Mutations

- MU1 the tolerance is not handed over: B1 and O1. Committed as `outer_criterion_keys_f692.mutation.patch`.
- MU2 the window is not handed over: B1.
- MU3 `restore` keeps the entries: L.
- MU4 the section is not read: R.
- MU5 the keys enter the hash at their defaults: H.

## Decision rule

**done** when every row is met in its one run and every mutation is caught. A row that misses keeps the item partial, with its limit. An existing test that breaks stops the work, and its text goes to the lead.

## Not covered

Runs with a solved flow and turbulence: the criterion looks at the pressure alone. The choice of a tolerance for other flows. The overset loop. The implicit rotation coupling with a window above 1. The Studio's or the runner's display of the counts.

## Open questions for the maintainer

None.

## Amendment 1 (2026-12-23, after the first run of the fast rows, before the corrected runs)

The fast rows ran once on a0eaf46e0. Met: B3, O1 (2.021 on 16 cells, 2.007 on 32), O2 (1.023), H, V, R, R0, E. **Missed: B1 and O3.** L met its limits (0 values differ, records equal),
but its test failed on an assertion that is not registered, that the window acts in the compared steps.

**B1**: 379701 values differ, from the first step on. Read from a comparison of the two solvers before and after step 1: the mesh, the start velocity and pressure and every setting are equal, except the two extensions of the consistent
correctors that every case switches on (periodic pairs and body forces, neither present here). What differs is the **start flux on the inflow patch**: a case builds its run with the inflow at
`t = 0`, the library run of ADR 0451 with an inflow at rest. The first step then differs by 2e-10 m/s. It has nothing to do with the keys: a defect of the set-up.
*Corrected*, B1c and B2c: the library run is built with the inflow that the case's run has before its first step, and with the two extensions on. Limit, mesh, steps and settings stay. B2 has not run; it runs in the corrected form only.

**O3**: with `step_consistent` and one outer iteration the order on 32 cells reads 2.562, not below 1.9. The estimate 1.80 of ADR 1382 is for a start with the exact pressure, and a case starts with the
pressure 0. The differences are 12, 9 and 6 times those of the settled runs (2.56e-3, 4.79e-4, 8.10e-5 against 2.13e-4, 5.27e-5, 1.31e-5), so an error made in the first step, where the predictor has no pressure
gradient, seems to hide the one the control is about. That is a reading; the corrected runs test it.
*Corrected*, O3c and O1c, both on 32 cells with the exact start pressure of ADR 1382 put into the built run:

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| O3c `step_consistent`, one outer iteration: order | `< 1.9` | as O3 | 1.80 (ADR 1382) | 0.1 | solution verification (negative control of O1c) |
| O1c `step_consistent`, settled: order | `>= 1.9` | as O1 | 2.01 | 0.1 | solution verification |

The registered O3 stays missed: **from a case's own start, the order does not show that the key is needed; the size of the error does.** The docs may not say that one outer iteration gives first order there.

**L**: the steps 6 to 11 have a growing first change, so the largest of three is the step's own. The test now runs from step 5, as before, and from step 10, the peak of the inflow, after which it falls; the
assertion that the window acts holds for the second.

The old forms of B1 and O3 stay as ignored records. The decision rule stays; B1 counts by B1c. O3's miss is reported with the verdict, and the lead judges it.

## Amendment 2 (2026-12-23, after the first run of the mutations, before the corrected runs)

MU1 is caught by B1 (also by B3, E, R), **but not by O1**; MU2 by B1, MU3 by L, MU4 by R. **MU5 is not caught by H.** Two tests are too weak, not the code:

- **O1**: without the tolerance the run makes all 50 outer iterations, which is as settled. *Corrected*: a run whose settings have `outer_tolerance` must also have a record of its outer iterations.
- **H**: a parsed case has every default filled in, so a case without the keys and one with them at their defaults have the same tree whatever the marks in the schema say. *Corrected*, Hc: the hash of the
  case without the keys is also compared with the hash that the code of a018fda6e gives for the same text, written into the test as a number; it is read from a build of that commit's sources. Limit: equal.

The corrected O1 and H, the two mutations MU1 and MU5 against them, and MU5 against `case_hashes_w48u` (estimate: caught) run once each.

## Addendum 1: results (2026-12-23)

Status: **partial by the decision rule**: every row is met but O3, in its registered form. The acceptance text of F-692 is met. Actual size: partial; 2 amendments; 0; 0 questions; bytes not measured.

| Check | Result | Met |
| --- | --- | --- |
| B1c | 0 of the values of 96 steps differ, records equal (as registered: 379701, a defect of the set-up) | yes |
| B2c | 0 differ at 25, 50 and 100 steps a period; 8.96, 7.28, 6.27 outer iterations a step on average, 12 at most, none at the cap | yes |
| B3 | 4002 values differ without the keys, 3926 with the window 1 | yes |
| O1, O1c | 2.021 (16 cells), 2.007 (32); 2.007 with the exact start pressure | yes |
| O2 | 1.023 | yes |
| O3 | **2.562, limit below 1.9** | **no** |
| O3c | 1.795, with the exact start pressure | yes |
| H, Hc, V, R, R0, L, E | as stated; R 0 of 3886 values differ, L 0 from both starts | yes |
| I | 1053 to 1055 case keys, 1489 to 1491 in all; 2 rows added, none removed or changed | yes |
| X | 45 test binaries, 522 passed, 0 failed; 38 Studio unit tests (capabilities, settings, case editor) passed; no existing file of tests edited, no schema golden needed a row | yes |
| BH | pass, unedited | yes |
| Q | rustfmt clean; clippy clean at the second run (one finding in the new test); 468 of 468 tracked patches apply | yes |

**C, the cost** (`d3` = the relative velocity difference between `dt` 0.025 and 0.0125; the mean over a run, lowest and highest of the four steps):

| Setting | Order 16 | Order 32 | d3 16 | d3 32 | Outer iterations a step |
| --- | --- | --- | --- | --- | --- |
| 1 iteration | 1.078 | 2.562 | 1.019e-4 | 8.103e-5 | 1 |
| 2 iterations | 2.054 | 2.206 | 1.754e-5 | 1.385e-5 | 2 |
| 1e-2 | 2.022 | 2.011 | 1.732e-5 | 1.308e-5 | 2.58 to 3.56 |
| 1e-3 | 2.021 | 2.007 | 1.733e-5 | 1.311e-5 | 3.15 to 3.76 |
| 1e-4 | 2.021 | 2.007 | 1.733e-5 | 1.311e-5 | 4.10 to 4.64 |
| 1e-6 | 2.021 | 2.007 | 1.733e-5 | 1.311e-5 | 4.86 to 6.10 |
| 1e-8 | 2.021 | 2.007 | 1.733e-5 | 1.311e-5 | 6.01 to 7.50 |

Two fixed iterations also reach 1.9 on this flow. The tolerance is no condition for the order here; it is what tells that a step has converged.

**Mutations.** 5 of 5 caught after amendment 2: MU1 by B1, O1 (and B3, E, O1c, R); MU2 by B1; MU3 by L; MU4 by R; MU5 by Hc and by `case_hashes_w48u`. Before it MU1 passed O1 and MU5 passed H.

**Not covered**, besides the list above: `rcfd run` prints no counts and the runner's `residuals.jsonl` has none; they are in the status stream only. `n_outer` ends at 50, so the cap cannot be set higher.

### Open questions for the maintainer

None.

### For the lead: roadmap entries

Proposed status: partial by the rule; the lead judges whether O3 holds the item.

> ADR 1388, 2026-12-23, partial: solver.outer_tolerance (default 0 = off) and solver.outer_scale_window (default 18) end the outer iterations of a pimple step; solver.n_outer is the cap. A case file gives the bits of the library call on the channel of ADR 0451 at 25, 50 and 100 steps a period. Taylor-Green from a case file with bdf2 and step_consistent is of order 2.02 (16 cells) and 2.01 (32); 1.02 without step_consistent. The cost there: 3.2 to 3.8 outer iterations a step at 1e-3, 6.0 to 7.5 at 1e-8, the same order. The window's history now survives a restart and a repeated step. Iteration and finish events give the counts and the steps that ended at the cap. Refused at the key: other algorithms, variable density, VOF, overset, n_outer = 1. Hashes, case texts and existing tests unchanged; Studio inventory +2 rows.

> Gap: Every row of the acceptance text is met. Open by ADR 1388's own rule: its negative control O3 missed. From a case's own start (pressure 0), Taylor-Green on 32 cells with one outer iteration shows order 2.56, not below 1.9, with a time difference 6 times larger; with the exact start pressure, which a case cannot give, it shows 1.80 as estimated. So the order alone does not show there that the key is needed. The lead decides whether this holds the item.
