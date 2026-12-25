# ADR 1469: F-1378 registration: the start of a mass-spring-damper wall on a mesh that already moves at the first step

Status: **REGISTERED 2026-12-24, written before any code of F-1378 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Brief: `docs/adr/briefs/f1378-spring-wall-start.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-1373 (ADR 1464). Written by Claude Opus 5.6 (`claude-opus-5-6`). Branch `f1378-spring-wall-start` from 188543a5a (288cc0445 merged with lead-batch20-1223), scratch folder `E:/projects/cfd/w49i-work/f1378-scratch`.

Size (agent): done; 0; 1; 0; 65898

Acceptance (the follow-up of ADR 1464): "the plate of a mass-spring-damper wall with wall_frame = "mesh" starts with the velocity that its face has at the start time, taken from the motion of the case, not with the mean velocity of the first step; row S of ADR 1452 run from a case file then has an error not above 1e-4 without a state set by hand; the default of the library call and every case without the key keep their results; every limit not stated here is registered in the ADR before the run."

**Cases with `wall_frame = "mesh"` on a mesh that accelerates get other results.** The lead allows it, because the key is not on `origin/main`. Checked: `git grep` on `origin/main` (f25b912a7) finds neither `wall_frame` nor `MsdWallFrame`, and `git cat-file -e` finds none of the test files `msd_wall_moving_f1354.rs`, `acoustic_keys_moving_mesh_f1354.rs`, `msd_wall_turning_f1368.rs`, `spring_wall_turning_f1368.rs`, `msd_wall_turning_sound_f1373.rs`. (The key came with F-1354, not F-1368; both are in batch 20 only.)

## Derivation

- **DR1.** The plate takes the jump `-n . (w_new - w_old)` at the start of each step (ADR 1432 DR3). In the first step there is no `w_old`, so it starts with the mean velocity of its face over that step. With `w_old` the velocity of the face at the start time, the same jump gives the plate the start of the continuous motion.
- **DR2, the velocity from the motion.** With `x(t)` the face centre by the motion of the case, `w(0) = (4 x(dt/2) - 3 x(0) - x(dt))/dt`, of second order, and only from times within the first step: an expression need not hold before the start, and may have a kink after the first step. For a constant velocity it is the mean velocity but for rounding.
- **DR3, a displacement that is not zero at the start.** The mesh of the case stands at `x_m`, and the first step takes it to `x(dt)`, also if `x(0)` is not `x_m`. That jump is one of the set-up, and the plate goes with its face, as it did before. So `w_old = w(0) + (x(0) - x_m)/dt = (4 x(dt/2) - 2 x(0) - x_m - x(dt))/dt`.
- **DR4, row S from a case.** A case has no key for the displacement at the start, and row S starts at 0.127. So the wall pressure is raised until the plates balance at `xi = 0` on average: `p = <p_gas> + m W^2 a`, with `<p_gas>` the mean of the solid rotation over the face centres of the wall. The gas pressure varies along the wall, so single plates still move, by up to about 3e-3 of the scale below; to first order their mean does not. The start velocity acts on all plates alike, so it is in the mean: ADR 1464 set-up D measured `-6.98e-4` with it and `-3.7e-6` without it on 80 x 40 cells. The scale is the displacement that `m W^2 a` gives, `m W^2 a/(k - m W^2) = 0.125`, that of row S.

## Design

- **D1. Library.** `CompressibleSolver::set_msd_start_velocity(&[Vec3])`: the velocity of every boundary face at the start, used as `w_old` of the first moving step. An error without a wall, with another number of faces, with a value that is not finite, and after the first moving step. Without the call everything is as before, bit for bit. `msd_start_open()` tells whether it can still be given.
- **D2. Case.** The first moving step of a case with a wall gives it by DR2 and DR3. No key: the start of ADR 1432 was an error of the set-up and nobody would choose it. A case without a spring wall does not pass there.
- **D3. An edited test.** Row C of ADR 1452 (`c_turning_case_is_the_solver_set_up_by_hand` in `crates/rcfd-api/tests/spring_wall_turning_f1368.rs`) compares a case with a solver set up by hand. The solver by hand gets the start of DR2; its limit stays. No other existing test is edited.

## Set-ups

- **A**: row A1 of ADR 1452 (a heavy plate on a turning rod), with the exact start velocity `W x n_z` given: `xi = a (cosh t - 1)`; steps of 4e-3 and 2e-3.
- **S**: DR4 from a case file: 80 x 40 cells on 1 x 0.5, `deformation = "rigid"`, `rotation_angle_expression = "0.5 * t / 1 [s]"` about the centre, the gas in solid rotation by expressions, `m = 20`, `k = 25`, `r = 1`, to t = 8. Measure: `|<xi>|/0.125` over both walls. The plates of a case are read by running the same case in the library: S1 the library with the exact start velocity, S0 the library without the call. The case itself is read through its wall state.
- **J**: a case of 40 x 1 cells on length 1, `xmax` wall M of ADR 0243, all points displaced by `1e-5 [m]` at every time; one step.

## Checks

`crates/rcfd-fv/tests/msd_wall_start_f1378.rs` (A, B, R) and `crates/rcfd-api/tests/spring_wall_start_f1378.rs` (S, J). Each is run once.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A at steps of 2e-3 | `<= 1e-3` | [tolerances.md](../process/tolerances.md), closed form of the continuum | 1e-6 | 1000 | code verification |
| A2 observed order | within 0.5 of 2 | tolerances.md | 2 | | solution verification |
| An without the call, against the same form | order within 0.5 of 1 | negative control of A | 1 | | code verification (negative control) |
| S from the case file | `<= 1e-4` | acceptance | 4e-6 | 25 | code verification |
| S0 the library without the call | `>= 3e-4` | negative control of S; ADR 1464 D | 7e-4 | 2 | code verification (negative control) |
| S1 case against library with the exact start: largest difference of `xi` over 0.125 | `<= 1e-6` | tolerances.md, closed form of the continuum, tightest; DR2 leaves `W^3 dt^2/12` | 1e-8 | 100 | code verification |
| J `|xi|` after the step over the displacement | `<= 5e-2` | DR3; without it the plate stays behind by the whole displacement | 4e-3 | 12 | code verification |
| B the library without the call, and with a start velocity equal to the mean of the first step: 50 steps on a turning mesh, three schemes | `<= 1e-12` | tolerances.md, two routes, only rounding | 1e-16 | 1e4 | code verification |
| R the refusals of D1, state unchanged | refused | D1 | refused | exact | code verification |
| C row C of ADR 1452 with the edit of D3 | `<= 1e-12` | ADR 1452 | 0 | | code verification |
| K no result of a case without the key moves: `baseline_hashes`, `case_hashes_w48u`, the compressible and moving-mesh tests | as X | acceptance | equal | exact | unchanged default output |
| X existing tests, unedited but for D3, as row X of ADR 1452, and the ignored rows S (ADR 1452), N0A, N2A and F (ADR 1464) once | no failure that the base does not have | rules 3, 7; the lead's brief | 0 | exact | unchanged default output |
| Z rustfmt, clippy with `-D warnings`, every tracked mutation patch with `git apply --check`, proposal check (on a scratch base with the entry if the roadmap lacks it), `process_report.py --check` | clean; the last may name generated files | rules 7, 9 | clean | exact | code verification |

### Mutations

- MU1 the case does not give the start velocity: S, S1, C. Committed as `spring_wall_start_f1378.mutation.patch`.
- MU2 the displacement at the start is not taken out (`x(0)` for `x_m`): J.
- MU3 the library ignores the start velocity: A2.

## Decision rule

**done** when every row is met in its one run and every mutation is caught; otherwise partial, the missed row an ignored `*_known_miss` record with its limit.

## Not covered

A key for the displacement of the plates at the start; the gas at the start, which the case must state so that it fits the moving walls; a restart; three dimensions; measured cases.

## Sources

Newton's law, a one-sided difference of second order. ADR 1432, 1452 and 1464 read in the repository. No vendor code or documentation was used.

## Open questions for the maintainer

None before the runs.

## Addendum 1 (2026-12-24): results

Machine: Windows, release build, one build job and two test threads. The registered rows ran once, at 133eaea08.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| A | `<= 1e-3` | `1.23e-6` | yes |
| A2 | 2 within 0.5 | 2.000 | yes |
| An | 1 within 0.5 | 1.000 (error `2.16e-3`) | yes |
| S | `<= 1e-4` | `3.3e-6` (single plates move by up to `2.2e-3`, DR4) | yes |
| S0 | `>= 3e-4` | `7.07e-4` | yes |
| S1 | `<= 1e-6` | `7.3e-8` | yes |
| J | `<= 5e-2` | `7.8e-3` | yes |
| B | `<= 1e-12` | `3.3e-16` | yes |
| R | refused | refused, state unchanged | yes |
| C | `<= 1e-12` | `3.5e-14` | yes |
| K | equal | `baseline_hashes`, `case_hashes_w48u` and the compressible and moving-mesh tests pass | yes |
| X | no failure that the base does not have | `rcfd-fv` 265 passed; `rcfd-api` 665 passed, 1 failed; `rcfd-cli` 6 passed. The failure is `s1_every_shipped_case_is_silent`, which the base has. Rows S, N0A, N2A and F once by hand: met, with the figures of ADR 1452 and 1464 | yes |
| Z | clean | rustfmt, clippy on all targets of `rcfd-fv` and `rcfd-api`, 583 patches with `git apply --check` clean; `process_report.py --check` names only `docs/adr/index.md`; the proposal check passes on a scratch base with the entry | yes |

**What row S shows and what it does not.** The registered measure is the mean over the plates, because a case cannot start its plates at their own equilibrium. Row S of ADR 1452 took the largest error of a single plate. For single plates of a case there is S1: each is within `7.3e-8` of the library with the exact start. The library with that start and the plates at equilibrium has a largest error of `6.0e-5` on the same 80 x 40 cells (ADR 1464, D). The two together give the statement for single plates; no one run gives it.

**What changed for cases.** A case with `wall_frame = "mesh"` whose mesh accelerates in its first step, or has a displacement at the start, gets other results: in row S by `7.1e-4` of the displacement. With a constant velocity only rounding changes; the unedited tests of ADR 1432 pass. The first moving step makes two more geometries.

**Edited tests.** One: `c_turning_case_is_the_solver_set_up_by_hand` in `crates/rcfd-api/tests/spring_wall_turning_f1368.rs`, as D3 says; its limit is unchanged. The file is not on `origin/main`.

**Mutations.** All three are caught. MU1 (no start velocity from the case): S `7.1e-4`, S1 `7.3e-4`, C `4.7e-4`. MU2 (the start displacement not taken out): J 0.995. MU3 (the library ignores it): A `2.2e-3`, A2 1.000, and R. MU1 is committed as a patch.

**Verdict by the rule**: done.

**Not proven**: a case with `deformation = "smoothing"` from its start velocity (the code is the same, no row covers an accelerating start there); three dimensions; a restart.

### Open questions for the maintainer

1. Does the mean over the plates, with S1 for the single plates, count as "row S from a case file"? Recommendation: yes.

### For the lead: roadmap entries

Proposed status: done.

> ADR 1469, 2026-12-24, done: a mass-spring-damper wall of a case with wall_frame = "mesh" starts with the velocity its face has at the start time, taken from the motion of the case within the first step by a difference of second order; the library takes it with set_msd_start_velocity, and without that call it is unchanged. The turning vessel of row S of ADR 1452 from a case file on 80 x 40 cells: mean displacement of its plates 3.3e-6 of the centrifugal displacement (limit 1e-4), 7.1e-4 without the start velocity; every plate within 7.3e-8 of the library with the exact start. A bead on a turning rod is then of second order (1.2e-6) instead of first (2.2e-3). Cases with the key on a mesh that accelerates at the start get other results; no result without the key moved. Three mutations caught.
