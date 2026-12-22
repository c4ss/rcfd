# ADR 1291: F-1043 registration: the step at zero turn explained, a rotor that stops and starts, and the checks of ADR 1290 run again

Status: **REGISTERED 2026-12-22, written before any test of this record and before any run of its checks.** The diagnosis below was
run before it and is exploratory. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's order of 2026-12-22 and the brief
`docs/adr/briefs/f1043-sliding-rotor-deforming-walls.md` ([the brief](briefs/f1043-sliding-rotor-deforming-walls.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7, rule 13. Branch
`f1043-sliding-rotor-deforming-walls` at 611f8e9a4. Scratch folder
`E:/projects/cfd/w49i-work/f1043-sliding-rotor-deforming-walls-scratch`.

Size (agent): done; 0; 0; 0; 200000

## Why

[ADR 1290](1290-f1043-registration-sliding-rotor-with-deforming-walls.md) is partial. Its T1 missed by the clock of the test. Its T3,
recorded without a limit, is the larger matter: a step in which the rotor does not turn is taken by the deforming-mesh step (D4), and
one step of the sliding path at zero turn differs from it by `1.9e-4` in velocity and up to `8.2e-3` in pressure. A rotor that stops
or starts changes from one to the other.

## What was read

The lead's order; ADR 1290 whole; the rules whole; `docs/process/tolerances.md`; `sliding.rs` (`sliding_step_swept`, `remap_flux`),
`pimple/moving.rs` (`step_ale_with_walls`, `sliding_advance`), the pressure correctors of `pimple.rs`, `motion_mesh/deforming.rs`,
`SlidingJoin::step_data`; ADR 1064 for the form.

## Diagnosis (exploratory, run before this registration, no limit)

Set-up: T3's pair P and wavy wall with turning walls, the state after 0.05 s of deforming-mesh steps at 0.0123 rad, then one step of
each kind. "Fixed mesh" is the same without any displacement and without the new code: `step` against `sliding_step` and
`step_sliding` at an unchanged angle. All values are largest differences over the largest value. `dt = 0.005`, 2 correctors, 1 outer
iteration, 2 non-orthogonal correctors unless said.

**One term makes the difference.** The terms of the sliding step's data were replaced one at a time by those of the other step:

| Replaced on the interface faces | Moving wall: velocity, pressure | Fixed mesh: velocity, pressure |
| --- | --- | --- |
| nothing (T3) | `1.86e-4`, `6.92e-3` | `1.82e-4`, `8.52e-3` |
| the closure of the mesh flux | `1.86e-4`, `6.92e-3` | `1.82e-4`, `8.52e-3` |
| the remapped old flux | `1.86e-4`, `6.92e-3` | `1.82e-4`, `8.52e-3` |
| **the old Rhie-Chow defect** `phi - interp(u) . S` | `4.1e-10`, `4.0e-9` | `5.6e-11`, `9.3e-10` |
| the defect and the old flux | `2.8e-16`, `1.1e-14` | 0, 0 |

`remap_flux` gives the interface faces of the new mesh no old defect, because they are new faces (ADR 0216 M4). With
`ddt_correction` off the two steps differ by `4.2e-10` and `4.4e-9`, so the term is the transient Rhie-Chow correction and nothing
else. Weights, wall conditions and tolerances are not involved: tolerances `1e-6`, `1e-9`, `1e-13`, correctors 1 to 6, outer
iterations 1 to 8 and non-orthogonal correctors 1 to 8 leave the velocity within 8 % and, from two correctors on, the pressure
within 0.3 %.

**It is a property of the existing sliding step.** The fixed mesh gives the same size without a line of the new code.

**Behaviour.**

| | velocity | pressure |
| --- | --- | --- |
| mesh 1, 2, 3, 4 (72 k by 4 k rotor cells, `k`), `dt = 0.005` | `9.5e-4`, `1.9e-4`, `7.4e-5`, `3.6e-5` | `6.8e-2`, `6.9e-3`, `2.2e-3`, `1.1e-3` |
| the same with `dt = 0.01/k` | `8.6e-4`, `1.9e-4`, `8.9e-5`, `5.3e-5` | `3.3e-2`, `6.9e-3`, `3.3e-3`, `2.2e-3` |
| `dt` 0.01, 0.005, 0.0025, 0.00125 on mesh 2 | `1.4e-4`, `1.9e-4`, `2.2e-4`, `2.4e-4` | `3.2e-3`, `6.9e-3`, `1.4e-2`, `2.9e-2` |

So it falls with the mesh, also when the time step is refined with it, **but at a fixed mesh the pressure part grows as `1/dt`**.
The reason: the pressure corrector adds `gamma_p/dt` times the defect to the face flux, and `gamma_p` is close to `dt`, so leaving
out a defect `delta` (a velocity) removes a flux `delta S` whatever the step is; the pressure that restores continuity in one
step is of order `delta h/dt`, and `delta` is the error of the face interpolation, first order on the skewed interface faces and
second elsewhere. The velocity change is then of order `delta`, the pressure pulse times `dt` as well.

**The two switches are not alike.** After steps of the sliding path (a rotor that stops) the first deforming-mesh step differs from a
further sliding one by `8.3e-5` and `3.1e-3`; after deforming-mesh steps (a rotor that starts) by `1.9e-4` and `6.9e-3`, because
the faces at rest have built up a defect that the first turning step drops. The trace of one such step falls by 1.4 a step in velocity
and to `1.1e-3`, then by 1.6 a step, in pressure.

## Decision

- **It is not a fault of the new path but the discretisation error of the existing sliding step**, so nothing is corrected.
  `step_sliding` keeps its bits.
- **But the new path is where it shows.** `SlidingJoin` takes the sliding step at zero turn too, so a rigid rotor that stops never
  changes the step; with D4 a rotor with displaced walls does. The other choice, the sliding path at zero turn, would have no
  switch, would keep the error in every step at rest and would not meet the acceptance ("equals the deforming-mesh step"). D4 stays.
- Carrying the defect over the first turning step would change `sliding_step`'s data at zero displacement (Z2) and is not done.
- The size of the jump and its `1/dt` go in `docs/dynamic-mesh.md`.

No library code changes under this record.

## New checks

A new test file, `crates/rcfd-fv/tests/sliding_deforming_rest_f1043.rs`. The state is developed to **0.1 s**, which the exploration
did not use for refinement in the mesh or the step.

- **J**: P with `k` = 2 and 4 (144 `k`/2 by 8 `k`/2 against 120 `k`/2 by 8 `k`/2), the wavy wall of ADR 1290, turning walls, angle
  0.0123, PS with 2 non-orthogonal correctors, developed by `DeformingRotorJoin` itself; then one step of it against one of the sliding
  path. "Fixed": the same mesh undisplaced, `PimpleSolver::step` against `step_sliding`.
- **Q**: the rotor slows to rest and starts again while the wall moves: speed `2 (1 - 5 t)` to `t = 0.2`, rest to `t = 0.4`, then
  `10 (t - 0.4)`, to `t = 0.6`. All steps are those of `DeformingRotorJoin`.
  - QU: uniform flow on P and P3, wavy wall, the 60 steps of ADR 1290's U. The technique's wall conditions are replaced by the uniform
    velocity after each `step_data`, as in U, so that the walls let the flow through.
  - QB: the breathing cylinder, walls at rest, ADR 1290's B (`dt = 1/800`, 480 steps, six non-orthogonal correctors).
  - QV: walls that turn, wavy wall, the vortices of ADR 1290's T1 as start, `dt = 0.005`, 120 steps; beside it a run whose steps are all of
    the sliding path.

## Checks

One registered run of both test files, unamended.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A every row of ADR 1290 (G1, G2, U1, U2, Z1, Z2, T1 as `t1c_...`, T2, B1 to B5, W1, W2, S1, R1 to R3), file unchanged | as in ADR 1290 | ADR 1290 | its addendum 1 | as there | as there |
| J1 the sliding path at zero turn with the old flux and the old defect of the interface faces put back, against the step at rest: velocity, pressure, moving and fixed | `<= 1e-12` | tolerances row 2 (rounding) | 1e-14 | 100 | code verification |
| J2 the jump, moving over fixed, velocity and pressure, `k` = 2, `dt` = 0.005 | between 0.2 and 5 | the lead's question ("by as much"): the same order of magnitude | 1.1, 0.5 | 2.5 | code verification |
| J3 order of the jump from `k` = 2 to 4 at `dt = 0.005`: velocity | `>= 0.9` | tolerances, observed order: formal less 0.1; formal 1 (`delta`) | 2.4 | none | solution verification |
| J3 the same: pressure | `>= 1.9` | the same; formal 2 (`delta h/dt`) | 2.7 | none | solution verification |
| J4 the same with `dt` = 0.005 to 0.0025: velocity, pressure | `>= 0.9` | the same; formal 1 | 1.8, 1.6 | none | solution verification |
| J5 exponent of the pressure jump in `dt`, 0.005 to 0.0025, `k` = 2 | -1.5 to -0.5 | tolerances, observed order: within 0.5; formal -1 | -1.05 | none | solution verification |
| Q0 the steps of QU, QB, QV: sliding, then deforming-mesh, then sliding, each kind at least 10 in a row, two switches | exact | the lead's order | exact | exact | code verification |
| Q1 QU: velocity and pressure less its mean, every step | `<= 1e-10` | ADR 1290 U1, U2 | 1e-13 | 1000 | code verification |
| Q2 volume balance of every cell and step of QU, QB, QV | `<= 1e-12` | ADR 1290 G1 | 3e-14 | 30 | code verification |
| Q3 QB, QV: the flux through the interface against that through the rotor's wall, every step, over the run's largest wall flux | `<= 1e-10` | ADR 1290 B5 | 1e-14 | 1e4 | code verification |
| Q4 QB: against `a a'/r`; against its mean over the step; swirl | `2e-2`; `1e-2`; `1e-2` | ADR 1290 B1, B2, B4 | 8.6e-3; 8.3e-3; 1.7e-3 | 1.2 | code verification |
| Q5 QV against the run of sliding steps: the largest difference in velocity and pressure over the turning, resting and turning parts and at the two switches | recorded | J | none | none | code verification |
| X0 ADR 1290's list of existing suites, unedited, and `docs_site` | pass | rules 3 and 7 | pass | exact | unchanged default output |

The orders are lower bounds: the exploration saw higher ones, and why the skewed faces do better than their formal order is not
studied.

### Mutations

In a copy with a build folder of its own.

- MV1 to MV8 of ADR 1290 again, each by a row that caught it there.
- MV9 the displaced rotor does not become current after a deforming-mesh step, so the first turning step after the rest starts from
  a stale rotor: Q2 and Q1; not by any test of ADR 1290's file. Committed as `sliding_deforming_rest_f1043.mutation.patch`.

## Decision rule

Every row with a limit met in the one registered run and each mutation caught: **done**. A row that misses is recorded with its limit,
becomes an ignored `*_known_miss` test, and the item stays **partial**.

## What is not covered

As ADR 1290. Also: whether the jump matters for the load on a blade that starts from rest (the pressure pulse of one step grows as
`1/dt` on a given mesh); a remedy in `sliding_step`, which would change existing results; 3-D orders of the jump.

## Amendment 1 (2026-12-22, after the registered run, before the run it asks for)

The registered run was made once, on e6ab58cab. Every row with a limit was met except one:

**Q3 missed in QV**: the flux through the interface differs from that through the rotor's wall by `4.81e-8` of the largest wall flux,
limit `1e-10`. QB met it with `3.4e-15`.

Diagnosis (exploratory): a defect of the set-up. QV was registered with 2 non-orthogonal correctors, QB with 6. The final flux of a
corrector carries the explicit non-orthogonal term of the last pressure, which the last solved equation did not have; the cells keep
that divergence. ADR 0216 found this on the same pair (its amendment 2 (b); its A1 missed for it by the same limit) and set six
correctors for its interface mass check, which ADR 1290's B took over. The largest value over the 120 steps of QV, as a flux
(wall flux 0.253):

| Correctors | rotor stops and starts | rotor held at 0.0123 rad, no switch |
| --- | --- | --- |
| 0 | `3.3e-16` | `3.6e-16` |
| 1 | `1.3e-7` | `1.2e-7` |
| 2 | `1.2e-8` | `6.7e-9` |
| 3 | `2.3e-10` | `1.2e-10` |
| 4 | `1.4e-11` | `7.5e-12` |
| 6 | `3.6e-14` | `2.0e-14` |
| 8 | `3.3e-16` | `3.9e-16` |

It falls with every corrector, is there without any switch, and is largest in the first two steps, not at a switch (`1.2e-10` at
rest, `1.3e-10` after the restart, with 2 correctors). A plain `SlidingJoin` step at constant speed has it as well (`3.9e-11` with 2
correctors, `8e-16` with 6; its wall flux is zero, so not relative).

Correction: QV runs with six non-orthogonal correctors, the value of ADR 0216 and of QB. Nothing else changes, no limit. The set-up as
registered stays as the ignored `qv_two_correctors_known_miss`. Run: the new test file once more. The corrected value is known from
the diagnosis. **Q3 of QV stays a miss of the registered run.**

## Addendum 1: results (2026-12-22)

"Registered" is the one run on e6ab58cab. After amendment 1 the new test file ran once more; every row but Q3 of QV gave the same
digits.

| Check | Limit | Registered run | Met |
| --- | --- | --- | --- |
| A every row of ADR 1290 | as there | T1 0 and 0 (velocity, pressure; both kinds of wall); the others the digits of ADR 1290's addendum 1 | yes |
| J1 flux and defect put back, moving; fixed | `1e-12` | `4.0e-16`, `6.1e-15`; 0, 0 | yes |
| J2 moving over fixed: velocity, pressure | 0.2 to 5 | 1.07, 0.52 | yes |
| J3 order in the mesh, velocity: moving, fixed | 0.9 | 2.24, 2.27 | yes |
| J3 pressure | 1.9 | 2.52, 2.73 | yes |
| J4 order in mesh and step, velocity | 0.9 | 1.68, 1.70 | yes |
| J4 pressure | 0.9 | 1.47, 1.71 | yes |
| J5 exponent of the pressure in `dt` | -1.5 to -0.5 | -1.05, -1.03 | yes |
| Q0 two switches | exact | QU at steps 21, 40 of 60; QB 160, 320 of 480; QV 40, 80 of 120 | yes |
| Q1 uniform flow, P; P3: velocity, pressure | `1e-10` | `1.0e-14`, `6.3e-14`; `9.4e-15`, `5.1e-14` | yes |
| Q2 volume balance, QU (P, P3), QB, QV | `1e-12` | `1.7e-14`, `7.3e-15`, `2.6e-14`, `1.8e-14` | yes |
| Q3 flux through the interface, QB | `1e-10` | `3.4e-15` | yes |
| **Q3, QV** | `1e-10` | **`4.81e-8`** | **no**; `1.41e-13` after amendment 1 |
| Q4 breathing cylinder: `a a'/r`, its mean, swirl | `2e-2`, `1e-2`, `1e-2` | `8.558e-3`, `8.309e-3`, `8.98e-4` | yes |
| X0 the existing suites, `baseline_hashes`, `docs_site` | pass | 0 failed, no existing test edited | yes |

Q5, recorded, QV against sliding steps throughout, velocity and pressure: turning 0, 0; first step at rest `8.1e-5`, `1.0e-3`; at rest
at most `3.4e-4`, `1.0e-3`; first step turning again `1.2e-4`, `6.4e-4`; the next `5.6e-5`, `1.7e-4`; last step `5.2e-7`,
`4.0e-7`. The pressure is relative to that of the moving wall, so the same jump looks smaller than in J.

Size of the jump at 0.1 s, moving wall: `1.9e-4`, `3.9e-3` (`k` = 2, `dt` = 0.005); `4.0e-5`, `6.7e-4` (4, 0.005); `2.2e-4`, `8.0e-3` (2, 0.0025);
`5.8e-5`, `1.4e-3` (4, 0.0025).

Mutations, nine of nine caught: MV1 by G1, G2, U1; MV2 by G2, Z2; MV3 by G2; MV4 by W2 alone; MV5 by W1, T2; MV6 by T1, T2, W2;
MV7 by R3; MV8 by T1 and Q0; MV9 by Q1 and Q2 (volume balance `0.16`), and by no test of ADR 1290's file. MV9 is committed as a patch.

Corrections and deviations: amendment 1. The diagnosis says the velocity stays within 8 % for 1 to 6 correctors; for one corrector it is
8.3 %. No library code changed under this record.

Size (actual): partial; 0; 0; 0; 200000

Decision: **partial** by the registered rule, because Q3 of QV missed in the one registered run. What ADR 1290 left open is closed: its
checks have a clean run, unamended, T1 among them, and T3 is explained. The miss is one of a new row's set-up; the code is that of
ADR 1290's registered run. Whether an amendment that corrects a set-up alone stops "done" is the lead's rule to apply.

### For the lead: roadmap entries

> status: partial

> ADR 1291, 2026-12-22, partial by its own rule: every row of ADR 1290 was run again once, unamended and with unchanged limits, and met, zero turning (T1) with equal values. The difference between the sliding step at zero turn and the deforming-mesh step (T3, 1.9e-4 in velocity, up to 8.5e-3 in pressure) is one term, the old Rhie-Chow defect that step_sliding does not give to interface faces; with the old flux and defect put back the steps agree to 6.1e-15, and on a fixed joined mesh the existing step_sliding differs from step by as much, so no code was changed. The jump falls with the mesh (orders 2.2 and 2.5) and with mesh and step together (1.7 and 1.5), but on a given mesh its pressure part grows as 1/dt. A rotor that slows to rest and starts again while the wall moves keeps a uniform flow to 1.0e-14 (limit 1e-10) and every cell's volume balance to 2.6e-14 (1e-12) across both switches. One new row missed in the registered run: the interface mass of the run with turning walls, 4.8e-8 against 1e-10, because it was set up with two non-orthogonal correctors where ADR 0216 needs six; with six it is 1.4e-13 (amendment 1, no code changed). Nine of nine mutations caught.

> gap: The interface mass row of the stop-and-start run with turning walls (ADR 1291 Q3) missed in the registered run by its set-up (two non-orthogonal correctors) and holds only after amendment 1. Refused with deforming rotor walls: sector and planar pairs, BDF2, turbulence models, solved rotation, fractional step, turning and shaft walls, radial inlet. The first turning step after a rest has a pressure pulse that grows as 1/dt.

The same entries are in `docs/roadmap/proposals/1291-F-1043.json`.

## Amendment 2 (2026-12-22, form only)

The first row of the table of checks gives its kind as "as there". Every row of ADR 1290 but X0, which is listed apart here, is of one
kind:

| Id | Kind |
| --- | --- |
| A every row of ADR 1290 (G1, G2, U1, U2, Z1, Z2, T1 as `t1c_...`, T2, B1 to B5, W1, W2, S1, R1 to R3), file unchanged | code verification |

## Note of the lead (2026-12-22): F-1043 done

The proposal says partial by this registration's rule. By `docs/process/lead-process.md`, "Status by the registered rule", F-1043 is
**done**: every row of ADR 1290 was met here in one run without amendment (T1 = 0); the one miss, Q3 of the turning wavy wall, is
a row beyond the acceptance, its amendment changed the test's correctors from two to six (the value ADR 0216 had found
necessary on this pair) and no limit, it was committed before the corrected run, the first set-up stays as an ignored known
miss, and no library line changed. The jump between the step at rest and the sliding step belongs to the existing
`step_sliding`; its remedy behind an opt-in is F-1251 (`keep-interface-flux`, proposed by ADR 1273).
