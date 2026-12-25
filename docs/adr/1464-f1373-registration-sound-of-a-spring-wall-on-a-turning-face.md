# ADR 1464: F-1373 registration: the sound of a mass-spring-damper wall on a turning face against a closed form and a mesh at rest

Status: **REGISTERED 2026-12-24, written before any code of F-1373 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Brief: `docs/adr/briefs/f1373-turning-wall-sound.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-1368 (ADR 1452). Written by Claude Opus 5.6 (`claude-opus-5-6`). Branch `f1373-turning-wall-sound` from a4e7038bb, scratch folder `E:/projects/cfd/w49i-work/f1373-scratch`.

Size (agent): done; 0; 1; 0; 138566

Acceptance (the follow-up of ADR 1452): "the unsteady gas load of a mass-spring-damper wall on a face that turns is checked: the sound that the wall radiates or reflects while its mesh turns, with the displacement of the plate, is compared with a closed form or with a run of the same problem on a mesh at rest or on a finer mesh; every limit is registered in the ADR before the run."

## Derivation

- **DR1, the ring.** Gas at rest between a rigid inner circle `r_i` and an outer circle `R` of locally reacting plates that turn with the mesh at the rate `W`. A circle that turns about its centre sweeps nothing, so the gas can stay at rest. The normal of every face turns with `W`. The plate feels the outward force `m W^2 (R + xi)` (ADR 1452 DR1). With the reference pressure of the wall `p = p0 + m W^2 R` the plates rest at `xi = 0`, and `K = k - m W^2` is left of the spring.
- **DR2, sound without an angle.** A pulse that depends on the radius only does not see that the plates move sideways. So the turning ring with `(p0 + m W^2 R, k)` and a ring at rest with `(p0, k - m W^2)` are the same problem, also for a pulse that is not small.
- **DR3, sound with an angle.** For `p' = P(r) e^{i(w t - n a)}` with the lab angle `a`, a plate meets the frequency `w' = w - n W`. Its normal velocity in the gas is `u = i w' xi`, and `(K - m w'^2 + i w' r) xi = P(R)`. With `i w u = -P'` and `rho = c = 1`: `P'(R) (K - m w'^2 + i w' r) = w w' P(R)`. `P` solves `P'' + P'/r + (w^2 - n^2/r^2) P = 0` with `P'(r_i) = 0`. The complex `w` are the free modes of the ring. The test integrates `P` with the classical Runge-Kutta method and finds `w` by Newton's method; no Bessel functions are needed.
- **DR4, the start.** In the first moving step the plate has the chord velocity of its face (ADR 1432 DR3), which for a turning face at the distance `a` along its normal is `v_0 = -a (1 - cos(W dt))/dt`, about `-a W^2 dt/2`, off the velocity of the continuous motion. The library cannot know the velocity of the mesh before its first step. The set-ups of the ring take `v_0` out through `set_msd_wall_state`.
- **DR5, row S of ADR 1452.** Its estimate had one source, the pressure of the cell centre taken at the face. It left out `v_0`, although DR4 of that ADR names it. There `a = 0.5`, `W = 0.5`, `dt` = 1.05e-3, so `v_0 = -6.5e-5`. The plate (`k - m W^2 = 20`, about 22 with the gas between the plates, `m = 20`, `r = 1`) then swings with the frequency 1.05 and the decay 0.025: at t = 8 `xi` is off by `-6.5e-5/1.05 e^{-0.2} sin(8.4) = -4.3e-5`, which is 3.4e-4 of the equilibrium 0.127. The measured error was 3.7e-4. So the start would explain most of it. The runs of set-up D test this.

## Set-ups

Library only. Gamma 1.4, density 1, pressure 1/1.4, `c = rho c = 1`, solver defaults (RK3). `cylinder_ogrid` from `r_i = 0.5` to 1, slip on the inner circle, wall on the outer one: `m = 1`, `r = 0.2`, `k = 1`; `W = 0.5`, so `K = 0.75` and the wall moves sideways at Mach 0.5. `R` in the reference pressure is the radius of the face centres. Constant steps of 0.8 of the smallest `max_dt` at the start, to t = 4.

- **N0**: 64 x 40 cells, a ring pulse of pressure `1e-2 p0 exp(-((r - 0.75)/0.08)^2)` with the isentropic density, at rest at the start. Run T turns; run E is at rest with DR2. The same steps. Measures: the largest difference of `xi` over all faces and steps over the largest `|xi|` of E; the largest difference of the pressure over all cells at the end over the largest `|p - p0|` of E at the end.
- **N2**: a free mode of DR3 with `n = 2`, amplitude `1e-4` of pressure, all fields and `(xi, v)` of the mode at the start. Three runs on 64 x 40 cells: the mode near `w = 1.471 + 0.0354 i` (it runs with the wall), that near `-3.061 + 0.0166 i` (against it), both turning, and that near `0.786 + 0.0605 i` with `W = 0` as a check of the set-up. Measure: `A(t) = (2/N) sum p' e^{2 i a}` over the ring of cells beside the wall, with the lab angle of each cell, and `X(t)` the same for `xi` over the faces; `A(4)/A(0)` and `X(4)/X(0)` against `e^{4 i w}`: relative difference of the magnitude, difference of the phase.
- **F**: the first run of N2 on 128 x 80 cells.
- **D**: set-up S of ADR 1452 on 80 x 40 and on 160 x 80 cells, each as it was and with `v_0` taken out.

## Checks

`crates/rcfd-fv/tests/msd_wall_turning_sound_f1373.rs`. Each is run once.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| N0x displacement, turning against at rest | `<= 1e-2` | ADR 0265 T0 (moving against resting run over the incident wave) | 1e-3 | 10 | code verification |
| N0p pressure at the end | `<= 1e-2` | the same | 1e-3 | 10 | code verification |
| N0n run T against a ring at rest with `k` in place of `k - m W^2`: displacement | `>= 5e-2` | negative control of N0x | 0.2 | 4 | code verification (negative control) |
| N2 three runs, `A` and `X`: magnitude; phase | `<= 2e-2`; `<= 2e-2` rad | ADR 0243 M2 (closed form of linear theory) | 1e-3; 7e-3 (pressure of the cell centre taken at the face) | 20; 3 | code verification |
| N2c the run with the wall against the mode with `K = k`: phase | `>= 0.1` rad | negative control of N2 | 0.34 | 3 | code verification (negative control) |
| N2d the run against the wall, against the mode with `w' = w`: phase | `>= 0.1` rad | negative control of N2 | 0.44 | 4 | code verification (negative control) |
| F magnitude; phase | `<= 1e-2`; `<= 1e-2` rad | half the row N2 at half the cell size | 5e-4; 3.3e-3 | 20; 3 | solution verification |
| X existing tests, unedited, if a source file changes: as row X of ADR 1452; otherwise the sources are unchanged and only `docs_site` runs | no failure that the base does not have | rules 3, 7; the lead's brief | 0 | exact | unchanged default output |
| Z rustfmt, clippy with `-D warnings` on `rcfd-fv`, every tracked mutation patch with `git apply --check`, proposal check (on a scratch base with the entry if the roadmap lacks it), `process_report.py --check` | clean; the last may name generated files | rules 7, 9 | clean | exact | code verification |

**D is a diagnosis and has no limit.** It is reported in full: the error of each run, and the difference between the two starts beside the value of DR5. If DR5 is wrong, the addendum says so. F and D are heavy records (ignored, run once), and so is any other test above two minutes.

### Mutations

- MU1 the centrifugal term left out: N0, N2. Committed as `msd_wall_turning_sound_f1373.mutation.patch`.
- MU2 the jump of the face velocity left out: N0.
- MU3 the gas does not feel the plate (the velocity of the plate is 0 in the face state): N0, N2.

## Decision rule

**done** when every row is met in its one run and every mutation is caught; otherwise partial, the missed row an ignored `*_known_miss` record with its limit. If a row shows a defect of the solver, the correction is registered as an amendment before its run.

## Not covered

A plane wall that turns under sound (the lab problem has no resting twin and no closed form here); a wall that moves along its normal and turns at once under sound; three dimensions; measured cases.

## Sources

DR1 to DR4 from Newton's law and linear acoustics in polar coordinates. ADR 0243, 0265, 1432 and 1452 read in the repository. No vendor code or documentation was used.

## Open questions for the maintainer

None before the runs.

## Amendment 1 (2026-12-24), after the run at dff091ced and before the runs it registers

**Two misses.** N0p: `1.447e-2` against `<= 1e-2`. N2, the mode against the wall: `4.92e-2` and `7.00e-2` rad against `2e-2` each. They stay misses with their limits, as the ignored tests `n0p_pressure_known_miss` and `n2_mode_against_the_wall_known_miss`. All other rows were met.

**The cause is the gas scheme on 64 cells around the ring, not the wall.** Read from runs of a test file that is not kept (no registered rows):

| Ring | Cells around x across | N2, mode against the wall: pressure | N0p |
| --- | --- | --- | --- |
| plates, turning | 64 x 40 | -4.92e-2, -6.46e-2 rad | 1.45e-2 |
| rigid outer wall, turning | 64 x 40 | -4.01e-2, -6.31e-2 rad | 1.05e-2 |
| plates, at rest | 64 x 40 | -3.35e-2, -5.07e-2 rad | |
| rigid outer wall, at rest | 64 x 40 | -2.73e-2, -4.37e-2 rad | |
| plates, turning | 64 x 80 | -4.57e-2, -7.16e-2 rad | 2.97e-2 |
| plates, turning | 128 x 40 | -8.6e-3, -1.17e-2 rad (displacement -9.7e-3, -1.88e-2) | 5.7e-3 |
| rigid outer wall, turning | 128 x 40 | -5.7e-3, -1.35e-2 rad | 1.9e-3 |

A ring with neither plates nor motion has most of the error, and it falls with the cells around the ring, not with those across. (Each rigid ring runs its own mode, `w = 2.6812`.) The estimate of row N2 had the pressure of the cell centre at the face as its only source and left out the error of the gas scheme.

**Rows added.** The same set-ups, measures and limits on 256 x 40 cells, a mesh that has not been run:

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| N0A as N0x and N0p | `<= 1e-2` each | N0x, N0p | 3e-4; 3e-3 | 30; 3 | code verification |
| N2A the mode against the wall, as N2 | `<= 2e-2`; `<= 2e-2` rad | N2 | 3e-3; 6e-3 | 7; 3 | code verification |

Both are heavy records (ignored, run once). They do not undo the misses: the item stays partial by the decision rule. They say whether the acceptance is met with a mesh that carries the sound.

## Addendum 1 (2026-12-24): results

Machine: Windows, release build, two build jobs and two test threads. The registered rows ran once at dff091ced, those of amendment 1 once at e138c4bf2. No source file of the solver changed.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| N0x | `<= 1e-2` | `3.00e-3` (1254 steps) | yes |
| N0p | `<= 1e-2` | `1.447e-2` | **no** |
| N0n | `>= 5e-2` | 0.119 | yes |
| N2 with the wall: pressure; displacement | `<= 2e-2`; `<= 2e-2` rad | `9.41e-3`, `3.85e-3`; `4.21e-3`, `8.7e-4` | yes |
| N2 against the wall | the same | `4.92e-2`, `6.46e-2`; `4.87e-2`, `7.00e-2` | **no** |
| N2 at rest | the same | `2.00e-3`, `5.00e-3`; `3.43e-3`, `1.61e-3` | yes |
| N2c | `>= 0.1` rad | 0.344 | yes |
| N2d | `>= 0.1` rad | 0.368 | yes |
| F | `<= 1e-2`; `<= 1e-2` rad | `2.29e-3`, `1.40e-3`; `7.4e-4`, `3.0e-4` | yes |
| N0A displacement; pressure | `<= 1e-2` each | `2.50e-4`; `2.70e-3` | yes |
| N2A | `<= 2e-2`; `<= 2e-2` rad | `3.36e-3`, `2.85e-3`; `3.71e-3`, `4.52e-3` | yes |
| X | sources unchanged; `docs_site` | no file under `crates/*/src` differs from the base; `docs_site` passes | yes |
| Z | clean | rustfmt, clippy on all targets of `rcfd-fv`, 582 patches with `git apply --check` clean; `process_report.py --check` names only `docs/adr/index.md`; the proposal check passes on a scratch base with the entry | yes |

**D, why row S of ADR 1452 had about twice its estimated error.** DR5 is right.

| Cells | Start | Largest error | Mean error |
| --- | --- | --- | --- |
| 80 x 40 | as in ADR 1452 | `7.50e-4` | `-6.98e-4` |
| 80 x 40 | `v_0` taken out | `6.0e-5` | `-3.7e-6` |
| 160 x 80 | as in ADR 1452 | `3.73e-4` | `-3.46e-4` |
| 160 x 80 | `v_0` taken out | `3.2e-5` | `+5e-7` |

The start moves the mean by `-6.94e-4` and `-3.46e-4`; DR5 gives `-6.9e-4` and `-3.4e-4`. So the error of row S was the start velocity, of first order in the first step. The source that the estimate did name, the pressure of the cell centre at the face, was estimated at `1.6e-4` and is in truth not above the `3.2e-5` that remain. The wall itself was right in ADR 1452.

**What the start means for a case.** A case cannot set the state of the plates. Where the mesh turns from its first step on, the plates get the velocity `a W^2 dt/2` against their faces. In the ring of N0 (step `3.19e-3`) that is a velocity of `4.0e-4`, beside a pulse of `7.1e-3` in pressure; there the test takes it out. The page on acoustics now says so and advises a motion that begins smoothly.

**Mutations.** All three are caught. MU1 (no centrifugal term): N0x by 0.11, N2 by 0.36 rad. MU2 (no jump of the face velocity): N0x by a factor 100, N2 by 0.53. MU3 (the gas does not feel the plate): N2 by 1.3 also at rest; N0 does not see it (`3.7e-4`), because both of its runs have the same wall, contrary to what was registered. So N0 checks the turning and only N2 and F check the gas load itself. MU1 is committed as a patch.

**Verdict by the rule**: partial, because of the two misses. With the rows of amendment 1 every clause of the acceptance is met: sound that a turning wall reflects and radiates, with the displacement of its plates, against a closed form and against a mesh at rest, each limit registered before its run.

### Open questions for the maintainer

1. May the item count as done with the two misses kept as known misses, since the amended rows meet the same limits? Recommendation: yes.

### For the lead: roadmap entries

Proposed status: partial.

> ADR 1464, 2026-12-24, partial by its registered rule: two rows missed on 64 cells around the ring because the gas scheme does not carry the sound there (a ring with rigid walls misses nearly as much); the same rows with the same limits, registered in amendment 1 before their run, are met on 256 cells. A ring of gas with outer plates that turn at Mach 0.5: a ring pulse against the same problem at rest with the stiffness k - m W^2, displacement 2.5e-4 and pressure 2.7e-3 (limits 1e-2); free modes with an angle against linear theory with the shifted frequency w - n W, with the wall 2.3e-3 and 1.4e-3 rad, against it 3.7e-3 and 4.5e-3 rad (limits 1e-2 and 2e-2). No source file changed. Row S of ADR 1452: its error came from the start velocity of the plate, a W^2 dt/2, which its estimate left out; without it the error is 3.2e-5 instead of 3.7e-4. Three mutations caught.
