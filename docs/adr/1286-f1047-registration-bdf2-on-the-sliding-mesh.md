# ADR 1286: F-1047 registration: BDF2 on the sliding mesh

Status: **REGISTERED 2026-12-22, written before any code of F-1047 and before any run of its checks.** Results go in addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1047-bdf2-on-sliding-mesh.md` ([the brief](briefs/f1047-bdf2-on-sliding-mesh.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1047-bdf2-on-sliding-mesh` at
412492bda. Scratch folder `E:/projects/cfd/w49i-work/f1047-bdf2-on-sliding-mesh-scratch`.

Size (agent): partial; 0; 0; 1; 700000

(Expected partial: the case key is held, see "The case key". No check is expected to take more than about two minutes.)

## Why

`[mesh.sliding]` runs implicit Euler only. The BDF2 moving step of ADR 0379 needs one set of faces at all time levels; across a
sliding interface the faces change at every step.

## What was read

The brief, AGENTS.md and the rules, whole; ADR 0379, 0216, 1273 and 1283; the sources `pimple/moving.rs`, `pimple/closure.rs`,
`sliding.rs`, `sliding_periodic.rs`, `motion_mesh.rs`, `motion_coupling.rs`, `sst/moving.rs`, `sim/sliding.rs`,
`sim/sliding_turb.rs`, the time terms of `pimple.rs`, `ddt.rs` and `sst.rs`; the tests named below; `docs/process/tolerances.md`.

## The case key

Four existing tests, not three, expect a refusal: `sliding_interface_f250.rs:1187` and `sliding_periodic_f304.rs:842` (the scheme set
on the solver, `step_sliding` must fail), `ale_bdf2_f345.rs` E3 (`step_sliding` must fail **also after**
`set_moving_mesh_time_scheme(Bdf2)`, so that opt-in cannot be used here), and `sliding_case_f303.rs:672` (the case key
`solver.time_scheme = "bdf2"` with `[mesh.sliding]`, `piso`, walls at rest, must be refused). None is edited. So `step_sliding` and
`step_sliding_periodic` keep refusing BDF2, new entry points take it, and the case key stays refused. Accepting the key with
`pimple` only would pass the last test, but the limit would have no numerical reason: a trick, not taken.

## Design

With `r = dt/dt_old`, `c0 = (1+2r)/(1+r)`, `c1 = 1+r`, `c2 = r^2/(1+r)`, `c1 = c0 + c2`; level `n+1` is the end of the step.

- **D1, mesh flux.** `m3 = c0 m^{n+1} - (c2/r) m^n` on every face that is not an interface face, `m^n` mapped to the new faces. On the
  interface faces `m3` is closed, by the solve that closes the Euler step (and its coupling rule), against
  `(c0 V1 - c1 V0 + c2 V00)/dt`. Hence `sum m3` is that rate in every cell, and with it a uniform velocity solves the three-level
  momentum equation exactly.
- **D2, old fluxes.** `phi^n` is projected as today. `phi^{n-1}`, which the solver holds on the faces of the mesh at `n`, is projected
  by the same rule: kept on mapped faces, on interface faces the interpolation of `u^{n-1}` plus the least correction that
  makes it divergence-free.
- **D3, Rhie-Chow defect.** `c1 r_f D^n - c2 r00_f D^{n-1}`, `r_f` and `r00_f` the interpolated `V0/V1` and `V00/V1`, `D^{n-1}` the defect
  of the step before, mapped; zero on faces that were or are interface faces, as in the Euler step.
- **D4, volumes.** `fix_ddt_bdf2` of ADR 0379.
- **D5, rotor walls.** `u_b . S = m3`, the tangential part at the speed of the end of the step, and
  `dp/dn = -n . (c0 u_b^{n+1} - c1 u_b^n + c2 u_b^{n-1})/dt`, both older values turned on a re-imaging step.
- **D6, k-omega SST.** The time derivative is `(c0 V1 q1 - c1 V0 q0 + c2 V00 q00)/dt`. The sources are taken over `V* = (1+r) V0 - r V00`:
  with a uniform `q` that changes by `S dt` a step, the terms left after D1 are `(c1 V0 dt - c2 V00 (dt + dt_old)) S/dt = V* S`. For
  `V0 = V00` it is ADR 1273's `V0`.
- **D7, first step.** Without the step before (the first step, after `reinitialise`, or when the step count does not follow) the
  step is the Euler step, flow and turbulence.
- **D8, where the history lives.** Not in the solver but in an object `SlidingHistory` beside the mesh pair, with a pending level that
  becomes current on `accept`. `SlidingJoin` holds it behind an opt-in, `with_bdf2`; `Simulation::set_sliding_time_scheme` is the
  library switch of a run, no case key.

Combinations, by name:

| Feature | With BDF2 on `[mesh.sliding]` |
| --- | --- |
| changed step size (CFL control) | runs, variable weights (U) |
| sub-iterated solved rotation (F-1067) | runs: a trial starts from the restored solver, whose histories the snapshot holds, and from the accepted level of D8; k and omega by ADR 1283's `rewind` (I) |
| solved rotation, explicit (F-1066) | runs (I); the order of the coupled motion is not claimed |
| restart files, checkpoints | refused for every sliding run today, unchanged |
| step-doubling error control | refused |
| overset | refused, unchanged |
| planar slider, shaft walls, turning walls at rest, radial inlet, a prescribed angle that is not of constant speed, adaptive corrector count, consistent correctors, fractional step | refused, unchecked |

## The order case

Pair of ADR 0216: rotor `cylinder_ogrid` 144 x 8, r 1 to 1.5; stator 120 x 8, r 1.5 to 2; `L = 0.1`. `nu = 0.01`, rotor speed
`Omega = 2`, the inner wall turning with it, the outer at rest. Start: `u_theta` of the steady flow between the cylinders plus the
divergence-free field of the stream function `0.03 q^2 sin(3 theta)`, `q = (r^2-1)(4-r^2)`, zero on both walls with its slope.
`pimple`, 3 outer iterations, the default correctors, central convection, 2 non-orthogonal correctors, both relaxations 1, linear
solvers 1e-16 absolute and 1e-13 relative.

The nodes of the two sides repeat their pattern every `q720 = 2 pi/720`. The rotor starts at `0.25 q720` and a step turns it by a
multiple of `q720` in the two runs compared, so the overlaps are congruent at every step of both. Steps `4 q720/Omega = 0.01745` and
`2 q720/Omega = 0.008727`, `T = 128 q720/Omega = 0.5585` (32 and 64 steps). **Reference: the same scheme on the same meshes with
`dt = 0.5 q720/Omega = 0.002182`** (256 steps), a quarter of the finer step. Error: root mean square over the cells of the velocity
difference at `T`. The ratio is `e(4q)/e(2q)`: 63/15 = **4.2** for second order, 7/3 = 2.33 for first; so 3.5 stands for an observed
order of 1.81 or more. The reference's own error is part of these numbers and of the limit's meaning.

## Probe before this registration (disclosed)

A probe file, not committed, ran **the existing Euler step only**; a 1-D finite-volume model of the axisymmetric flow was computed
in Python. Neither ran any BDF2 sliding code; there is none.

- The axisymmetric decaying mode of ADR 0216 was dropped: its BDF2 error (6e-5 to 7e-4 in the model) is near the interface error
  (6e-5 to 2e-4 between start angles). Steps of `8 q720` and more diverge in the flow solver and are not used.
- On the case above Euler gave `e = 1.546e-2, 6.662e-3, 2.229e-3` at `4q, 2q, q`: ratio **2.32**. So the Euler row below is not blind.
- Combining the four Euler runs to cancel the first two powers of `dt` left `4.5e-5` rms, which with the weights of the combination
  is at most `1.8e-5` of interface error in one run.
- `u_tt` and `u_ttt` in the moving cells from the finest run: 5.26 and 68.1 rms. The estimate `dt/2 |u_tt| T` gave 2.6e-2 for Euler where
  1.5e-2 was measured. The same for BDF2, `dt^2/3 |u_ttt| T`, gives **3.9e-3 at 4q and 9.7e-4 at 2q**, or with the same factor 2.3e-3
  and 5.7e-4: 30 times the interface error at the finer step, and far above the linear solvers. The interface error can move the
  ratio by about 3 %, to 4.05.

What the estimate leaves out: the Rhie-Chow defect on interface faces, set to zero at every step (D3), is an error of first order in
`dt` with a factor `h^2`.

## Checks

One registered run, after the code compiles and clippy is clean.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| U1 uniform flow `(1, 0.5, 0)` on the annulus, `(1, 0.5, 0.3)` on its 3-D pair, `(0, 0, 1)` on the 3-D sector over a re-imaging; 24 steps, step sizes in the ratio 1, 0.5, 1.5 and rotor speeds that change from step to step: largest velocity deviation | `<= 1e-10` | acceptance | 1e-13 | 1000 | code verification |
| U2 the same runs: pressure, largest difference from its mean | `<= 1e-10` | acceptance ("uniform") | 1e-11 | 10 | code verification |
| U3 `sum m3` against `(c0 V1 - c1 V0 + c2 V00)/dt`, times `dt` over the mean volume, computed in the test | `<= 1e-12` | tolerances row 2 (rounding) | 1e-14 | 100 | code verification |
| U4 the projected `phi^{n-1}`: largest cell sum over the largest face area | `<= 1e-10` | acceptance; tolerances row 6 | 1e-13 | 1000 | code verification |
| O1 the order case, BDF2: `e(4q)/e(2q)` | `>= 3.5` | acceptance | 4.05 to 4.2 | 1.16 | solution verification |
| O2 the same with Euler | recorded | acceptance; probe | 2.32 | none | solution verification |
| O3 `e(4q)` of BDF2 against Euler | smaller | negative control of O1 (that BDF2 is on) | 0.15 to 0.25 | 4 | solution verification |
| S1 the order case with k-omega SST (`k = 0.01`, `omega = 5`): the ratio of velocity, k and omega, BDF2 and Euler | reported; every value finite | acceptance | 4 (BDF2), 2.3 (Euler) for velocity | none | solution verification |
| F1 SST, decaying uniform k = 1, omega = 2 in the uniform flow on the annulus, no wall value of omega, 40 steps of 0.005: k and omega against ADR 1273 U3's closed form, every cell | `<= 1e-5` relative | tolerances row 3 (`<= 1e-3`), tightened: Euler's own error there is 1e-4 and more | 1e-6 | 10 | code verification |
| V1 the first step under BDF2 against the Euler step, annulus and sector: velocity, pressure, flux | equal bits | D7; tolerances row 1 | equal | exact | code verification |
| W1 the wall data of D5 on the inner cylinder at constant speed, annulus and the sector over a re-imaging: `dp/dn` against `u_t (2 sin a - sin(2a)/2)/dt`, `a = Omega dt`, its sign from the outward normal | `<= 1e-9` relative | tolerances row 3 (exact for the discrete problem) | 1e-12 | 1000 | code verification |
| I1 solved rotor with SST, BDF2, annulus and sector, 10 steps: one sub-iteration against the explicit step | equal bits | ADR 1283 T1; tolerances row 1 | equal | exact | code verification |
| I2 inertia 1e200, 5 steps: two trials against the explicit step; iterations | equal bits; 2 | ADR 1283 T2 | equal; 2 | exact | code verification |
| I3 a step that stops after 3 steps: the state against before; three further steps against a run without the stop | equal bits | ADR 1283 T3 | equal | exact | code verification |
| I4 I1's run against Euler's | differs | negative control of I1 to I3 | differs | exact | code verification |
| R1 refusals: every row of the table above that says refused and that a library call can reach; `step_sliding_bdf2` with another scheme; the solver unchanged | refused | rule 1; the brief | refused | exact | code verification |
| R2 `sliding_interface_f250`, `sliding_periodic_f304`, `ale_bdf2_f345`, `sliding_case_f303`, unedited | pass | the lead's order | pass | exact | unchanged default output |
| B1 Euler bits: `motion_mesh_bits_f1065`, `sliding_interface_f250_records`, `baseline_hashes`, unedited | pass | acceptance; rule 3 | pass | exact | unchanged default output |
| X0 unedited: `--lib` of rcfd-fv, rcfd-turb, rcfd-api; `sliding_reimaging_f704`, `sliding_coincidence_f710`, `sliding_periodic_coupled_f721`, `sliding_threshold_scale_f724`; `sliding_sst_f1046`, `sliding_sector_case_f711`, `solved_rotation_implicit_sst_f1067`; `docs_site` | pass | rules 3 and 7 | pass | exact | unchanged default output |

### Mutations

Each on the worktree, put back after its run.

- MV1 `m3` replaced by the mesh flux of the step alone: U1, U3. Committed as `sliding_bdf2_f1047.mutation.patch` (rcfd-fv).
- MV2 the volume of level `n-1` left out (`V00 = V0`): U1 or U3.
- MV3 `phi^{n-1}` not corrected on the interface faces: U4.
- MV4 no Euler start for the turbulence model or the flow: V1.
- MV5 the history's level taken at the trial, not on `accept`: I2.
- MV6 the two-level volume terms in SST: F1.
- MV7 the older wall value not turned on a re-imaging step: W1.

## Decision rule

Every row with a limit met in the one registered run, and each mutation caught: the library part is complete and F-1047 is
**partial**, its gap the held case key alone. A row that misses is recorded as a miss with its limit, becomes an ignored
`*_known_miss` test, and is named in the gap too. With the key accepted after the maintainer's word, F-1047 is done.

## What is not covered

Order in time at the interface alone or in the largest norm (printed, no limit); pressure order; a rotor with blades (its walls'
data are D5, checked on cylinders only); the order on the sector; the order of a solved motion; accuracy of SST in time (its ratio
has no limit); meshes on which the Euler step was not checked; steps at a Courant number above that of `4 q720`.

## Amendment 1 (2026-12-22, after the registered run of the new checks, before the runs it asks for)

The registered run of the three new test files was made once, on 5ca49d0d7. Two rows did not come out:

1. **U1 to U4 on the 3-D sector: not measured.** The test stopped while it set the boundary conditions: at the angle 0 the wrap
   patches have no faces, and it read the first face of each. A defect of the set-up. Correction: the patch kind is asked
   first. No limit, mesh, speed or step changes. The two annulus cases of the same rows were measured and met.
2. **I3: missed, a defect of the code.** After the step that stopped, the state was that of before, but the next step differed
   from the run without the stop. Cause: `Simulation` begins the time step of the turbulence model, which pushes the old levels of
   k and omega, before the sliding step, and the state kept for the sub-iteration (ADR 1283) is that after the push. A
   further step pushes again, and the level `n-1` becomes a copy of level `n`. Euler reads one old level and does not see it.
   Correction: with BDF2 and a sub-iterated motion the run keeps the turbulence state of before the push and puts it back when the
   step fails. **I3 stays a miss of the registered run.**

Also changed: F1 ran Euler beside BDF2, which no row asks for. Its flow diverged from rounding (a factor of about 13 a step, from
1e-14), as the probe's Euler runs did at a large diffusion number: `nut dt/h^2` is about 1.3 here with three outer iterations. BDF2 has
the 1.5 times larger diagonal and stayed at 4e-15. The Euler run is taken out of the test.

Run again: `sliding_bdf2_f1047` of rcfd-fv and of rcfd-api whole and F1, once, with every limit as registered.

## Amendment 2 (2026-12-22, after the first mutation runs, before the runs it asks for)

1. **MV1 was not caught.** The flux of a rigid rotation has no net outflow from a rotor cell at any speed, so U1 and U3 cannot see
   whether the rotor faces carry the speed of the end of the step or the mean speed of the step; at constant speed the two are
   the same. No registered row covers D1 on the rotor faces. New row, with its limit fixed here before its first run:

   | Check | Limit | Source | Estimate | Margin | Kind |
   | --- | --- | --- | --- | --- | --- |
   | U5 in the runs of U1: `m3` on every rotor face that is not an interface face against `m^{n+1} (c0 s1 - (c2/r) s0)/s1`, `s = sin(turn of the step)/dt` (the swept volume of a turning facet is proportional to the sine), over the largest `m^{n+1}` | `<= 1e-12` | tolerances row 2 (rounding) | 1e-14 | 100 | code verification |

2. **MV5 as written was no test of I2**: it overwrote the last level before the step had read it, which made every step an Euler step
   in both runs. It is written again so that the level becomes current at the trial, after the read.
3. **V1 gets a second case**, with and without SST: the first BDF2 step after three Euler steps, where the solver and the model hold
   an older level that must not be used. From a fresh start the code cannot go wrong there, so MV4 needs it. Its limit is V1's.
   It had been run once, and met, before this text.
4. **Build folder.** The mutations were first built in the target folder of the worktree. A mutated build may then be taken as
   fresh (ADR 1285, addendum 1). The registered run and the run of amendment 1 came before the first mutation. V1's second case
   did too. All the same the workspace crates were cleaned from that folder, mutations are built in a folder of their own from
   here on, and **all three test files and every mutation are run again**.

## Addendum 1: results (2026-12-22)

"Registered run" is the one run on 5ca49d0d7. "Again" is the run after both amendments, from cleaned crates (559e0ad2d); where one
value stands the two runs agree in every digit printed. Where a row has several values they are the annulus, the 3-D annulus and
the 3-D sector, or the annulus and the sector.

| Check | Limit | Registered run | Again | Held |
| --- | --- | --- | --- | --- |
| U1 velocity | `1e-10` | `1.46e-14`, `1.45e-14`, sector **not measured** | sector `8.90e-15` | annulus yes; sector after amendment 1 |
| U2 pressure | `1e-10` | `7.61e-14`, `8.13e-14`, not measured | sector `2.40e-14` | the same |
| U3 volume balance | `1e-12` | `3.00e-14`, `1.55e-14`, not measured | sector `1.87e-14` | the same |
| U4 oldest flux | `1e-10` | `3.48e-15`, `2.88e-15`, not measured | sector `1.98e-15` | the same |
| U5 rotor mesh flux (amendment 2) | `1e-12` | no such row | `2.08e-14`, `1.67e-14`, `1.36e-14` | yes, not registered at first |
| O1 BDF2 ratio | `>= 3.5` | **3.941** (rms `8.910e-4`, `2.261e-4`) | the same | yes |
| O2 Euler ratio | recorded | 2.320 (rms `1.546e-2`, `6.662e-3`) | the same | - |
| O3 BDF2 error over Euler's | `< 1` | 0.058 | the same | yes |
| S1 with SST: velocity, k, omega | reported | BDF2 3.970, 3.718, 4.263; Euler 2.321, 2.317, 2.331 | the same | - |
| F1 k, omega | `1e-5` | `1.041e-6`, `7.888e-7` | the same | yes |
| V1 first step | equal bits | equal | equal, also after three Euler steps and with SST | yes |
| W1 wall gradient | `1e-9` | `2.48e-12`, `2.14e-12` | the same | yes |
| I1; I2; I4 | equal; equal, 2; differs | equal; equal, 2; differs | the same | yes |
| I3 after a stopped step | equal bits | **MISSED** | equal | **no**; after amendment 1 |
| R1 | refused | refused | refused | yes |
| R2, B1, X0 | pass | - | 0 failed, no existing test edited | yes |

The largest-norm ratio of O1 is 3.550 (no limit). The reference of the order case is the same scheme at a finer step, so the ratio
says how the error in time falls, not that the flow is right; the reference's own error raises the ratio of a first-order
method from 2 to about 2.3, and that of a second-order one from 4 to a little above. BDF2's 3.94 lies below the estimate.

Mutations, all in a build folder of their own (amendment 2): MV1 by U5, **not by U1 or U3 as registered**; MV2 by U3; MV3 by U1, U2
and U4; MV4 for the flow and for SST by V1's second case; MV5, as rewritten, by I2; MV6 by F1 (`1.4e-4`, `2.0e-4`); MV7 by W1 on the
sector; MV8, the correction of I3 taken out, by I3. MV1 and MV8 are committed as patches.

Deviations: amendments 1 and 2. I3 has no `*_known_miss` test: the cause was the code, and the corrected code cannot show the
miss; MV8's patch does. After the "again" run two statements of `motion_mesh.rs` changed places, so that the mutation patch of
`sliding_swirl_report_f1203` still applies; the three new test files, clippy and every suite of R2, B1 and X0 ran after that. The
refusal of consistent correctors is met by the case for another reason (ADR 0214), so the switch's own refusal of them is untested.

Not covered, besides the list above: BDF2 on a sector whose mesh turns by an implicit periodic partner.

Size (actual): partial; 2; 1; 1; 900000

Decision: **partial**. By the registered rule the registered run was not clean: I3 missed, the sector of U1 to U4 was not measured and
MV1 passed its registered rows. Each holds, or is caught, since the amendments, and no limit moved. The case key stays held.

### Open questions for the maintainer

May the one entry of `crates/rcfd-api/tests/sliding_case_f303.rs:672` that expects `time_scheme = "bdf2"` to be refused with
`[mesh.sliding]` be taken out? (a) Yes, and a follow-up lets the case key call `set_sliding_time_scheme`: recommended, and the only
way to the acceptance as written. (b) Accept the key with `pimple` only, which that test does not see: a trick, not taken.
(c) Keep the key refused. Until an answer (c) holds.

### For the lead: roadmap entries

> status: partial

> ADR 1286, 2026-12-22, partial: BDF2 on the sliding annulus and sector in the library (Simulation::set_sliding_time_scheme, no case key), with the three-level mesh flux closed on the rebuilt interface, both old fluxes projected, the three-level rotor walls and k-omega SST. A uniform flow stays uniform to 1.5e-14 in velocity (limit 1e-10) with changing steps and rotor speeds, over a sector's re-imaging too; on a laminar annulus rotor halving the step divides the time error by 3.94 (limit 3.5; reference: the same scheme at a quarter of the finer step), Euler's by 2.32; with SST by 3.97 in velocity. Euler sliding runs keep their bits. In the registered run the sector's uniform flow was not measured (a set-up defect) and the restart after a stopped sub-iterated SST step missed (a code defect, corrected); both hold after amendment 1. Amendment 2 added the check of the mesh flux on the rotor's faces, which no registered row saw. Nine of nine mutations caught.

> gap: The case key solver.time_scheme = bdf2 stays refused with [mesh.sliding]: sliding_case_f303.rs:672 expects the refusal, and its edit is the maintainer's. Two rows (uniform flow on the sector, I3) hold only after amendment 1. Refused with BDF2: planar slider, turning and shaft walls, radial inlet, angle_expression.

The same entries are in `docs/roadmap/proposals/1286-F-1047.json`.
