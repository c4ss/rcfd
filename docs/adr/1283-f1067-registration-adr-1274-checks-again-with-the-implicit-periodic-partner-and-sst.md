# ADR 1283: F-1067 registration: the checks of ADR 1274 run again with the implicit periodic partner, and the sub-iteration with k-omega SST

Status: **REGISTERED 2026-12-22, written before any code and before any run under it.** Results go in addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the lead's order of 2026-12-22 on the
brief `docs/adr/briefs/f1067-solved-rotation-implicit.md` ([the brief](briefs/f1067-solved-rotation-implicit.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1067-solved-rotation-implicit` at
749d52a28, which holds ADR 1274's work, F-1046, F-1075 and F-1117. Scratch folder
`E:/projects/cfd/w49i-work/f1067-solved-rotation-implicit-scratch`. A further registration of F-1067 under rule 13.

Size (agent): done; 0; 1; 0; 250000

(Expected done; heavy: S1 on the annulus again, about 4 minutes; bytes read about 250 000.)

## Why

1. [ADR 1274](1274-f1067-registration-sub-iterated-coupling-of-a-solved-rotation.md) decided partial. The light rotor's decay
   missed on the sector (`4.85e-2`, limit `2.15e-2`) through the lagged periodic partner of ADR 0664; S3 at `I = 0.01` and H2 on
   the sector had defective set-ups. **Those misses stand on record**; their ignored tests stay as they are. The table is run
   again once, with the set-ups that its amendments ended with and every limit unchanged.
2. [ADR 1273](1273-f1046-registration-sst-on-the-sliding-mesh.md) (F-1046) sweeps k and omega inside the sliding step.
   `step_implicit` puts the flow back before a further trial and after a step that stops, not the turbulence state.

## What was read

The brief, AGENTS.md and the rules, whole; ADR 1274 whole; ADR 1273's design and cases; `motion_coupling.rs`,
`pimple/closure.rs`, `sst/moving.rs`, `sim/sliding_turb.rs` whole; the fields and `begin_step` of `sst.rs`, `TurbState`, the trait
`TurbulenceModel`, `sliding_advance`, `PimpleSolver::snapshot` and `restore`; `sliding_sst_f1046.rs`; ADR 0952 and 1277 for the
form; `docs/process/tolerances.md`.

## The turbulence state in a trial, from the code

`begin_time_step` fixes the old levels of k and omega once per time step, before the sliding step, so a further trial does not
take a second time step of them: the lead's reading is right in part. But each trial's first sweep starts from what the trial
before left: k and omega (the lagged coefficients and the production limiter are nonlinear in them), `nut`, the wall
viscosities, the wall data and the geometry. So the trials are not one function of the torque; the converged step depends on
the path, and a stopped step leaves all of it, and the solver's face viscosity, changed. TC below is to confirm this first.

## Design

- **D1.** `SlidingClosure` gains `save` (keep the state of now) and `rewind` (put the kept state back). `step_implicit` calls `save`
  at the start, and `rewind` where it puts the solver back: before every further trial and after a step that stops. The
  solver's `nu_face` is kept and put back with the other fields.
- **D2.** `TurbulenceModel::duplicate`, `None` by default, gives a copy of the model with its state; k-omega SST returns one. The
  api's closure keeps a copy of the run's turbulence state. A model without a copy makes `save` fail, and the coupled step
  is refused before anything is touched.
- **D3.** A failed `install` drops the closure from the solver today. It is put back first, so that it can be rewound.
- A step without `step_implicit` never saves: its operations are today's. Restoring being small, the combination is not refused.

## Arithmetic done beforehand

`new1283.py` in the scratch folder, by ADR 1274's way (Chebyshev `K(s)`, the finite-volume model as the second way); no solver run.
At `I = 0.02`, below the explicit bound 0.0338: `lambda = 4.9891794` (finite volumes, extrapolated: 4.9891807), the second root
24.0, the window `round(0.5027/(lambda dt)) = 20` steps. The model with the pair's cells gives `5.07e-3` over it, and `0.315` for
the control rate `c/(I + I_a)`. The limit is ADR 1274's for the same reason: F-1066's S1 bound `2 e_q + e_m c T/I` holds per time
constant, and the window is S1's exposure, 0.5027 time constants.

## The cases

Everything of ADR 1274 (pairs, text, tolerances, starts, steps) unless said here.

- **Sector runs have `PimpleSettings::rotational_periodic_implicit = true`**, `c_h` and H1's case included. It is a library
  setting; no case key selects it.
- **S3 at `I = 0.01`**: annulus, table `[-4, 4]`, least squares from 0.5 (amendment 1); sector, table `[0, 4]`, least squares from
  `0.01/(0.01 + 0.04443)` (amendment 2). At `I = 0.1` as registered in ADR 1274. **H2** on the annulus (amendment 1).
- **DL** at `I` = 0.01, 0.1 and **0.02**, which no solver run of any kind has seen, on both pairs.
- The annulus rows of ADR 1274, E, R4, H2 and H3 are the unedited tests of `solved_rotation_implicit_f1067.rs`, run whole with its
  heavy record S1. The sector rows and DL at 0.02 are in a new file, `solved_rotation_implicit_sector_f1067.rs`. The sector
  tests of the old file run without the partner; they are reported, not counted.
- **T** (SST): F-1046's flows FA (annulus) and FS (sector) with `wall_omega = "automatic"` and `pimple` with 2 outer iterations, nu
  1e-3, `dt = 0.005`, the rotor solved from speed 1. `torque_scale = 1e-3` N m, tolerance 1e-10, cap 20. The partner setting stays
  off: these rows are about the state, not about accuracy.
  - TC, T2: `I = 1e200`, so that every trial has the same speed, bit for bit; the fixed factor 1; 5 steps.
  - T1, T3: `I = 1e-3`, Aitken from 0.5. T4: `I = 1e-3`, 10 steps, k and omega solved to 1e-14 (`linear_tolerance`, ADR 1273 D9).
  - T5: ADR 1274's laminar sector run with a closure written in the test, constant viscosity, whose second `install` fails.

**What is not blind.** Every row of ADR 1274 has been run with its limit in some form: the sector's DL gave `4.82e-3` and
`2.98e-3` with the partner (after a probe), S3 at 0.01 and H2 passed as amended. Blind are: the sector's M, S1, S2, S3, O, X, B1, R
and H1 with the partner on, DL at `I = 0.02` on both pairs, and T.

## Checks

TC is run first, on the library as it is, with the test file alone added. Every other row is run once, after the code and
after clippy on the new tests.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| TC T2 before the code: k, omega or nut of the sub-iterated run against the explicit run | differ (T2 fails) | the lead's order of 2026-12-22 (confirm first); negative control of T2 | differ | exact | code verification (negative control of T2) |
| T1 one sub-iteration against the explicit step with SST, both pairs, 10 steps: bits of velocity, pressure, flux, points, face viscosity, k, omega, nut, angle and speed | equal | acceptance ("equals the explicit run bit for bit"); tolerances row 1 | equal | exact | code verification |
| T2 two trials at one speed: the sub-iterated run against the explicit run, the bits of T1; the iterations of every step | equal; 2 | the lead's order; tolerances row 1 | equal; 2 | exact | code verification |
| T3 a step that stops at the cap 3 (fixed factor 0.1) after 3 steps: the bits of T1 against before; three further steps against a run without the stop | equal; equal | acceptance ("with the flow and the motion restored"); tolerances row 1 | equal | exact | code verification |
| T4 the speed after 10 steps with least squares and the fixed factor 0.3 against Aitken's, both pairs | `<= 1e-8` | tolerances row 2; ADR 1274 M | 1e-10 | 100 | code verification |
| T4c the same for the explicit run | `> 1e-8` | negative control of T4 | 1e-3 | 1e5 | code verification (negative control of T4) |
| T5 the calls of a closure whose second `install` fails | 1 save, 2 rewinds, the step's error names the install, ADR 1274 R2's bits equal | rule 1 (D1, D3); tolerances row 1 | as stated | exact | code verification |
| E1 | `>= 10` | acceptance; ADR 1274 | 43.6 | 4.4 | code verification (negative control of M, DL, S2, S3) |
| E2; E3 | `<= 1`; `>= 10` and `<= 1` | acceptance; ADR 1274 | 1; 8e9 and 1 | exact | code verification |
| C every step of M, S1, DL, S2, S3, O converges | all, `<= 20` iterations | acceptance; ADR 1274 | 3 to 16 | 1.25 | code verification |
| M (sector) | `<= 1e-8` | tolerances row 2; ADR 1274 | 4.2e-11 | 240 | code verification |
| S1, both pairs | `<= 2.15e-2` | acceptance; ADR 1233 S1 | 1.29e-2 | 1.7 | code verification |
| S1h, both pairs | `<= 9.7e-3` | ADR 1233 S1h | 4.9e-3 | 2.0 | code verification |
| DL `I` = 0.01 and 0.1, both pairs | `<= 2.15e-2` | acceptance; ADR 1233 S1 at the same exposure | 4.9e-3, 3.1e-3 | 4.4 | code verification |
| DL `I = 0.02`, both pairs, unseen | `<= 2.15e-2` | acceptance; ADR 1233 S1 at the same exposure | 5.1e-3 | 4.2 | code verification |
| DLp the sector at `I = 0.01` without the partner | `> 2.15e-2` | negative control of DL on the sector; ADR 1274's miss kept in the run | 4.85e-2 | 2.3 | code verification (negative control of DL) |
| S2, `I` = 0.01 and 0.1, both pairs | `<= 2.45e-2` | acceptance; ADR 1233 S2 | 1.62e-2 | 1.5 | code verification |
| S2h | `<= 1e-3` | ADR 1233 S2h; tolerances row 3 | 3.1e-4 | 3.2 | code verification |
| S3, `I` = 0.01 and 0.1, both pairs | `<= 1.28e-2` | acceptance; ADR 1233 S3 | 7.8e-3 | 1.6 | code verification |
| S3h | `<= 1e-3` | ADR 1233 S3h; tolerances row 3 | 5.8e-4 | 1.7 | code verification |
| X | `<= 1e-8` | tolerances row 2; ADR 1274 | 8.4e-9 | 1.2 | code verification |
| O, both pairs, two relaxations | `<= 9.91e-3` | acceptance; ADR 1274 | 4.1e-3 | 2.4 | code verification |
| Oh | `<= 1e-3` | tolerances row 3 | 2.9e-4 | 3.4 | code verification |
| G interface mass; GCL | `<= 1e-10`; `<= 1e-12` | F-250 acceptance; ADR 1233 G | 9e-14; 2e-14 | 1100; 50 | code verification |
| B1, both pairs | bits equal | acceptance; tolerances row 1 | equal | exact | unchanged default output |
| R1, R2, R3 (sector), R4 | as ADR 1274 | acceptance; ADR 1274 | as stated | exact | code verification |
| H1 both pairs; H2 annulus; H3 | as ADR 1274 | the brief; acceptance; ADR 1274 | as stated | exact | code verification |
| DLc, S2c, S3c, Oc | fail their check | negative controls of ADR 1274 | 0.17, 0.115, 0.12, 3.8e-3 | 3.8 | code verification (negative controls of DL, S2, S3, Oh) |
| BH `baseline_hashes`; B `motion_mesh_bits_f1065`, unedited | passing | rule 3; tolerances row 1 | passing | exact | unchanged default output |
| X0 existing files, unedited: rcfd-api `--lib`, `sliding_sst_f1046`, `solved_rotation_f1066`, `motion_history_f1072`, `motion_outcomes_f1072`, `motions_connectors_f1069`, `motion_mesh_f1065`, `region_motion_f1070`, `sliding_case_f303`, `sliding_sector_case_f711`, `sliding_planar_case_f729`; `--lib` of rcfd-fv and rcfd-turb; rcfd-cli `docs_site` | pass (ignored records not run) | rules 3 and 7 | pass | exact | unchanged default output |

### Mutations (rule 16)

On the worktree, each file put back after its run.

- MV1 the turbulence state is not rewound: T2, T3 expected. Committed as `solved_rotation_implicit_sst_f1067.mutation.patch`.
- MV2 the solver's face viscosity is not put back: T3 expected.
- MV3 a failed `install` drops the closure (today's code): T5 expected.
- MV4 `save` keeps the state of the first step only: T2 expected.
- ADR 1274's committed patch (MU4) must still apply and be caught.

## Decision rule

**done** for F-1067 when every row is met in its one registered run and each mutation is caught. A row that misses keeps F-1067
partial: it becomes a `*_known_miss` record with its limit and is diagnosed. A failed control leaves its check unproven, with the
same effect. If TC finds no difference, that is reported, and the state is restored all the same.

## What is not covered

What ADR 1274 names, except turbulent flow, of which only the state is checked: no accuracy of a sub-iterated SST rotor is
claimed, nor the partner setting together with SST. The case keys stay held: their edit of `motions_connectors_f1069.rs` is with
the maintainer, and a sector *case* therefore has neither the coupling nor the partner by key. F-1067's acceptance names no key.

## Amendment 1 (2026-12-22): T4's fixed factor; the miss stands

The registered run was made once, at f6f4a07ce. Every row was met but **T4, which is missed**: with the fixed factor 0.3 the first
step on the annulus stood at `1.15e-3` after its 20 iterations (tolerance 1e-10) and stopped the run. The sector and the control
T4c were not reached. By the decision rule F-1067 stays partial whatever the corrected test gives.

The set-up is at fault, by arithmetic I did not do: a fixed factor `w` leaves `|1 - w (1 + g)|` of the residual per iteration, `g`
the slope of the torque map, so with `g` near 0 the factor 0.3 leaves `0.7^20 = 8e-4`. No factor below 0.68 can reach 1e-10 in 20.

The corrected test takes the added inertia's factor in place of 0.3. The wall cell (`dn = 0.5/16` m) is thicker than the layer of
one step, so the fluid inertia of one step is `I_1 = dt nu 2 pi R1^3 L/dn = 1.005e-4`, and `w = I/(I + I_1) = 0.9087`. With a wall
viscosity up to 4 times the molecular one the residual falls by at least 0.27 per iteration: 18 iterations at most. The limit, the
cap, the tolerance and everything else stay. The failed test stays as an ignored record. No library code changes.

## Addendum 1: results (2026-12-22)

Release profile, `CARGO_BUILD_JOBS=2`. TC was run on the library of 749d52a28 with the SST test file alone added. The registered
run was made once at f6f4a07ce, after clippy on the new tests: 41 tests passed, one (T4) failed, S1 on the annulus included.
The corrected T4 was run once at e35d03034. Only comments of the library changed after the registered run.

| Check | Limit | Measured (annulus; sector) | Met |
| --- | --- | --- | --- |
| TC before the code | T2 fails | velocity, pressure, flux, face viscosity, k, omega and nut differ after every step; 2 to 3 iterations | yes |
| T1 one sub-iteration with SST, 10 steps | bits equal | equal; equal | yes |
| T2 two trials at one speed, 5 steps | bits equal; 2 iterations | equal, 2; equal, 2 | yes |
| T3 a stopped step; three further steps | bits equal | equal; equal | yes |
| T4 as registered | `1e-8` | least squares 0; **the factor 0.3 stopped the run in step 1**; sector not reached | **no** |
| T4 amended (amendment 1) | `1e-8` | `6.6e-12`; `5.6e-12` | yes amended |
| T4c | `> 1e-8` | `1.13e-1`; `1.13e-1` (in the amended run) | yes amended |
| T5 a failing `install` | 1 save, 2 rewinds, bits equal | 1, 2, equal; the error names it | yes |
| E1; E2; E3 | `>= 10`; `<= 1`; `>= 10`, `<= 1` | 1.3e9; 1; 8.1e9, 1 | yes |
| C | all, `<= 20` | every step; at most 14 (fixed 0.2, sector) | yes |
| M (sector) | `1e-8` | at most `3.8e-11` | yes |
| S1; S1h | `2.15e-2`; `9.7e-3` | `1.286e-2`, `4.91e-3`; `1.271e-2`, `4.95e-3` | yes |
| DL `I = 0.01` | `2.15e-2` | `4.90e-3`; `4.82e-3` (not blind) | yes |
| DL `I = 0.1` | `2.15e-2` | `3.07e-3`; `2.98e-3` (not blind) | yes |
| **DL `I = 0.02`, unseen** | `2.15e-2` | `4.62e-3`; `4.53e-3` | yes |
| DLp the sector without the partner, `I = 0.01` | `> 2.15e-2` | `4.85e-2`: ADR 1274's miss, again | yes (control) |
| S2 `I` = 0.01, 0.1 | `2.45e-2` | `1.587e-2`, `1.575e-2`; `1.550e-2`, `1.543e-2` | yes |
| S2h | `1e-3` | `3.5e-5`, `1.5e-4`; `3.2e-5`, `1.0e-4` | yes |
| S3 `I` = 0.01, 0.1 | `1.28e-2` | `7.83e-3`, `7.75e-3`; `7.69e-3`, `7.57e-3` | yes |
| S3h | `1e-3` | `6.2e-5`, `1.5e-4`; `1.9e-5`, `1.4e-4` | yes |
| X | `1e-8` | `5.4e-9`; `8.3e-9` | yes |
| O; Oh, both relaxations | `9.91e-3`; `1e-3` | `3.85e-3`, `3.1e-5`; `3.85e-3`, `3.1e-5` | yes |
| G mass; GCL | `1e-10`; `1e-12` | at most `2.0e-14`, `2.2e-14`; `3.1e-14`, `1.9e-14` | yes |
| B1; R1 to R4; H1; H2; H3 | as ADR 1274 | bits equal; restored; seven refusals; equal; stops at step 1 at the cap; refused | yes |
| DLc, S2c, S3c, Oc | fail their check | at least 0.165, 0.115, 0.121; `3.85e-3` | yes |
| BH; B | passing | 3 passed; 9 passed | yes |
| X0 | pass | 0 failed: rcfd-api lib 165 and the files named, rcfd-fv lib 117, rcfd-turb lib 25, `docs_site` | yes |

With the partner the sector now agrees with the annulus where the lag had shown: Oh `3.1e-5` (ADR 1274: `2.9e-4`), S3h at 0.01
`1.9e-5` (`3.9e-4`). The old file's sector tests, without the partner, gave ADR 1274's numbers again.

**What was wrong with SST.** Not a second time step of k and omega: their old levels are fixed once per step. A further trial
started from the k, omega and nut the trial before had left, so the converged step depended on the path, and a stopped step left
them changed. An explicit run, and every run without `set_rotation_coupling`, was never affected.

Mutations, on the worktree, each restored: MV1 by T2, T3 and T5; MV2 by T3; MV3 by T5; MV4 by T2 and T3; ADR 1274's MU4 by R, T3, T5
and H2. MV1 is committed. In MV4 the first kept state is replaced by the step's own where the cell counts differ, or it could not
have been put on the other pair. MV4 and MU4 ran in a second call of the script, whose text anchor for MV4 rustfmt had wrapped.

Clippy (`-D warnings`, all targets) and rustfmt are clean for rcfd-fv, rcfd-turb and rcfd-api; all 376 mutation patches apply.

Deviations: amendment 1. Not run: the ignored records again. Not covered, as registered: the accuracy of a sub-iterated SST
rotor, and SST together with the implicit partner. The case keys stay held.

Size (actual): partial; 1; 1; 0; 300000

Decision by the registered rule: **partial**. Every row that carries ADR 1274's acceptance clauses held in the one registered run
without amendment, but T4 missed in it, by my set-up, and the rule asks for every row.

### Open questions for the maintainer

None new. ADR 1274's two questions, the case keys and the key of the implicit partner, stay open.

### For the lead: roadmap entries

> status: partial

> ADR 1283, 2026-12-22, partial: ADR 1274's table was run again in one registered run with its corrected set-ups, unchanged limits and the implicit periodic partner of ADR 0664 on the sector (a library setting), and every row of it held, among them the light rotor's decay at I = 0.02 that no run had seen (sector 4.5e-3, annulus 4.6e-3, limit 2.15e-2); ADR 1274's misses stay on record: the sector's decay without the implicit partner (4.85e-2, measured again) and the first set-ups of the table torque at I = 0.01 and of the step that stops on the sector; with k-omega SST a further trial of a step used to start from the k, omega and nut of the trial before, and step_implicit now puts the turbulence state and the face viscosity back, so that two trials at one speed are equal bit for bit and a stopped step leaves the state of its start; one new row, T4 (the same SST run with every relaxation), missed because its fixed factor 0.3 could not converge within the cap, and holds with the added inertia's factor after amendment 1 (6.6e-12, limit 1e-8).

> gap: Every acceptance row held in ADR 1283's registered run, but its row T4 (the same SST run with every relaxation) missed through its own set-up and passed only after an amendment: by the registered rule an unamended run of T4 is open. On a sector the decay needs rotational_periodic_implicit (ADR 0664), without which it misses (4.85e-2, limit 2.15e-2). No case key selects it or the implicit coupling: motions.<n>.coupling waits for the maintainer's word on motions_connectors_f1069.rs.

A further registration that runs the T rows once, as they are now, would close the item by the rule. The follow-up
`implicit-rotation-coupling-case-keys` of ADR 1274 stands; none is added. The same entries are in
`docs/roadmap/proposals/1283-F-1067.json`.

## Note of the lead (2026-12-22): done

The proposal says partial by the registration's own rule, every row in one unamended run. `docs/process/lead-process.md`,
"Status by the registered rule" (the maintainer, 2026-11-18), decides the status, and its points hold: T4's amendment moved no
limit, corrected a set-up only (a fixed factor of 0.3 cannot reach 1e-10 within 20 iterations), and was committed (85e8db693)
before the corrected run (e35d03034); the failed test stays as an ignored record; and after the registered run (f6f4a07ce)
only comments of the library changed. Every clause of F-1067's acceptance held in the registered run without amendment.
F-1067 is **done**. The case keys `motions.<n>.coupling` and one that selects `rotational_periodic_implicit` are not in the
acceptance; the first waits for the maintainer's word on `motions_connectors_f1069.rs`. Without the implicit partner a
sector's decay misses its limit (4.85e-2, limit 2.15e-2).
