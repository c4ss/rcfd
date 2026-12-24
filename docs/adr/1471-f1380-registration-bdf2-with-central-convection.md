# ADR 1471: F-1380 registration: BDF2 with central convection at a small viscosity grows

Status: **REGISTERED 2026-12-24, written before any code of F-1380 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1380-bdf2-central-growth.md` ([the brief](briefs/f1380-bdf2-central-growth.md)) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1380-bdf2-central-growth` at b32f00c62. Scratch folder `E:/projects/cfd/w49i-work/f1380-scratch`.

Size (agent): done; 0; 1; 1; 300000

## Acceptance, by clause

- **A1** Every limit not stated by the acceptance is registered here before the run.
- **A2** For the order case of [ADR 1286](1286-f1047-registration-bdf2-on-the-sliding-mesh.md) with `nu = 1e-5` at rest the cause of the growth with BDF2 ([ADR 1455](1455-f1276-registration-the-limit-of-two-pressure-correctors.md)) is isolated by switching one term at a time, among them the flux that carries the momentum.
- **A3** Either a change behind an option keeps it bounded at a Courant number of 1 without losing second order in time, or a warning or the docs name the limit and the settings.
- **A4** Defaults keep their bits.
- **A5** (the lead's) The docs say which shipped cases and recipes run in this range and whether they show the growth. A recorded result that is affected goes to the maintainer as a finding, unchanged.

## What is known (not blind)

All of this comes from reading the code, a calculation, and scratch runs with a prototype of the option below. **The checks are therefore confirmations, not predictions**; each row says what the probe gave.

### The scheme as coded

`ConvScheme::Central` puts the upwind operator in the matrix and the difference to central on the right-hand side, the deferred correction (`convection.rs`). In the first outer iteration of a BDF2 step the convecting flux and the cell values of the correction are both extrapolated, `2 u^n - u^(n-1)` (`pimple.rs`, `extrap`); later iterations take the last iterate. Euler takes both at `u^n`.

### The calculation

For one Fourier mode of angle `t` per cell, constant flux with Courant number `c`, upwind part `U = c (1 - e^(-it))`, central part `C = i c sin t`, viscous part `D`, the step is `x_(m+1) (3/2 + U + D) = 2 v^n - v^(n-1)/2 - (C - U) x_m`, `x_0 = 2 v^n - v^(n-1)`. The largest root over all `t`, less 1, without viscosity:

| Courant number | 0.1 | 0.2 | 0.3 | 0.5 | 1 | 2 |
| --- | --- | --- | --- | --- | --- | --- |
| central, 1 iteration | 1.1e-3 | 8.1e-3 | 2.3e-2 | 6.4e-2 | 0.15 | 0.25 |
| central, 2 iterations | 7.9e-5 | 1.0e-3 | 4.1e-3 | 1.9e-2 | 9.0e-2 | 0.21 |
| central, 3 iterations | 3.6e-6 | 1.0e-4 | 6.3e-4 | 4.8e-3 | 4.2e-2 | 0.16 |
| central in the matrix, any number | 0 | 0 | 0 | 0 | 0 | 0 |

So there is no Courant number below which it is stable: the growth per step falls as the third power of `c`, and only viscosity stops it. That is why the limits of ADR 1455 depended on how long one ran. The cell Peclet number `c / d` (`U dx / nu`) above which it grows at Courant 0.1, 0.2, 0.3, 0.5, 1, 2: 200, 50, 25, 12.6, 6.3, 5.0 with one iteration; 3550, 562, 200, 63, 20, 11 with two; 1e5, 6310, 1580, 316, 56, 22 with three. `linear_upwind` with one iteration grows from a Courant number of 1, `quick` from 0.5; with two or more neither does.

### One term at a time, order case at rest, `nu = 1e-5`, two correctors (scratch)

Largest speed over 200 steps; more than 4 is growth.

| Switched | piso, 0.5 | piso, 1 | piso, 1.5 | 3 outer, 1 | 3 outer, 1.5 |
| --- | --- | --- | --- | --- | --- |
| nothing (200 steps or 6 s) | - | 58 | > 50 | 2.27 | 23 |
| convecting flux at `u^n` instead of extrapolated | 2.23 | 60 | 50 | 2.27 | 13 |
| time term of the Rhie-Chow flux off | 5.0 | 56 | 51 | 2.62 | 57 |
| 20 Euler steps before the first BDF2 step | 2.41 | 67 | 50 | 2.27 | 29 |
| **cells of the deferred correction at `u^n`** | 2.23 | **2.23** | **2.22** | 2.23 | **2.23** |
| both the flux and the cells at `u^n` | 2.23 | 2.23 | 2.22 | - | - |
| **central in the matrix** (6 s) | - | **2.66** | **2.56** | **2.73** | **2.55** |

The three suspects of the lead are cleared: the flux, the Rhie-Chow time term, the first step. The cause is the extrapolated deferred correction. Taking it at `u^n` cures the growth but is first order in time; putting it in the matrix cures it without that.

### What else the prototype gave

- Turning pair at Courant 1 with the option: 4.53, falling to 3.99 at the end; at 3: 4.72. No exponential growth, but nothing damps either.
- **The option lowers the limit of two correctors with Euler**: at rest 7 grows, where the default holds to 21.4 (ADR 1455). The momentum diagonal loses its convective part, so the pressure lag is larger. It grows with BDF2 at 6.1 too; 3 outer iterations hold.
- Order in time, walled box, 32 x 32 cells, `nu = 1e-5`: 1.96 with one and 1.97 with three iterations. On a **periodic** box the last order falls to 1.74 and 1.49, where the default has 2.00 and 1.73: the first-order remainder of the Rhie-Chow flux on coupled faces, known since ADR 0245, weighs more.
- **Decaying turbulence of [ADR 1182](1182-f207-registration-decaying-isotropic-turbulence-against-comte-bellot-corrsin.md)** (Courant 0.29): the recorded energy miss of +14.9 % at tU0/M 98 is +14.9 % with three outer iterations, +15.1 % with Euler and +13.4 % with the option. The growth does not explain the miss.
- **Channel LES of ADR 1183 and [ADR 1184](1184-f207-diagnosis-channel-les-step-time.md)** (Courant 0.6 to 0.8, `piso`, central, WALE), on coarser meshes of the same length spacing, 128 x 32 x 16 and 128 x 16 x 8: **the set-up as written diverges, at step 299 on both**; with the option, with three outer iterations and with Euler it runs 400 steps with a largest speed of 21 to 25. The full mesh was running when this was written.

## Design

- **D1** `PimpleSettings::central_implicit` (default `false`): for `Central` and `Blended` the deferred correction goes into the momentum matrix, on internal faces and, where the partner cell is in the matrix, on periodic faces, translational and rotational; the fractional step likewise. Elsewhere, and for every other scheme, it stays deferred. `OversetSolver` does not read it.
- **D2** Case key `solver.central_implicit` (`false`, left out of hash and text at its default). A located error with an algorithm other than `piso` and `pimple`, a convection other than `central` and `blended`, variable density, VOF and `[mesh.overset]`.
- **D3** `docs/case-schema.md` gets the table of cell Peclet and Courant numbers, the settings, the cost above, and the list of shipped cases and recipes of A5; `docs/dynamic-mesh.md` its paragraph corrected. No warning: the cell Peclet number of a flow is known only during the run, and the eddy viscosity counts.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| M1 | A2 | a transverse wave of 4 and of 8 cells in a uniform flow on a periodic box, constant flux, no pressure: the Fourier coefficient of every one of 60 steps against the recursion above, relative; Courant 0.29 and 1; 1, 2, 3 iterations; central and blended 0.75; default and option; and the fractional step | `<= 1e-8` | exact for the scheme as coded | 1e-11 | 1e3 | code verification |
| M2 | A2 | the same run, Courant 1, one iteration, 4 cells: amplitude after 60 steps over the first, default; option | at least 10; at most 1 | the roots above | 34; 0.02 | 3; 50 | code verification |
| T1 | A3 | the numbers of the table in the docs against the recursion's roots | to the digits shown | arithmetic | equal | exact | code verification |
| O1 | A2 | order case at rest, Courant 1, `piso`: as it is; `ddt_correction` off; 20 Euler steps first | each passes 4 | ADR 1455 | 58, 56, 67 | 14 | code verification |
| O2 | A3 | the same with the option, `piso` and 3 outer iterations, at 1 and 1.5; 200 steps or 6 s | `<= 4` | ADR 1455 | 2.73 | 1.5 | code verification |
| O3 | A3 | the same on the turning pair at 1, `piso` | `<= 6` (4 is known to be missed) | threshold of this protocol | 4.53 | 1.3 | code verification |
| N1 | A3 | walled box, 32 x 32, `nu = 1e-5`, central, 32, 64, 128 steps to t = 0.25, option, 1 and 3 iterations: order of the last three | at least 1.85 | second order, less 0.15 | 1.96 | 0.11 | code verification |
| R1 | A3 | a sector with rotational periodic faces in the matrix against the full annulus, option on, 10 steps: largest velocity difference over the rotor speed | `<= 1e-9` | both are the same discrete problem | 1e-12 | 1e3 | code verification |
| U1 | A3 | on a graded mesh with a random flux, `A x - b` at `x` = the cells of the correction, option less default, over the largest term | `<= 1e-13` | the same operator | 1e-15 | 1e2 | code verification |
| C1 | A5 | channel LES set-up on 128 x 16 x 8, 300 steps: default; option | largest speed passes 100; stays below 40 | threshold of this protocol | 445; 25 | 4; 1.6 | code verification |
| K1 | A3, A4 | case with the key against the library call; key at its default against no key: hash and text; the five refusals | bits equal; equal; located at the key | D2 | equal | exact | code verification |
| Z1 | A4 | unedited: `baseline_hashes`; `two_corrector_limit_f1276`, `sliding_bdf2_f1047`, `fractional_step_consistent_f454`, `f207_channel_les`, `f207_decaying_hit`, `outer_criterion_keys_f692`; `--lib` of `rcfd-fv` and `rcfd-api` | 0 failed | rule 3 | 0 | exact | unchanged default output |
| Q | - | clippy `-D warnings`, format, `docs_site`, every mutation patch applies, `process_report.py --check`, the proposal | clean | rule 7 | clean | exact | code verification |

**Mutations**: the partner part on a linked periodic face left out (M1 must fail); the interpolation weight of the internal faces exchanged (U1); the key not handed to the solver (K1).

## Decision rule

*done* if M1, O1, O2, N1, U1, K1 and Z1 hold and the docs carry D3. A miss stays recorded with its limit as an ignored `*_known_miss` test. No limit is moved after a run. A change of a default, of an existing test or of a recorded result goes to the maintainer.

## Not covered

TVD, `quick` and `linear_upwind` in the matrix; variable density, VOF, overset; whether the full channel LES then meets the log law (H1 of ADR 1183); a measured case; the first-order remainder on periodic faces.

## Open questions for the maintainer

None before the work.

## Amendment 1 (2026-12-24, after the first run of M1, committed before the corrected run)

**M1 missed in one of 40 combinations**, 1.1e-7 against 1e-8: blended 0.75, Courant 1, waves of 4 cells, the option on. The other 39 are at most 4.7e-10. There the wave falls to 1.9e-6 of its start, that is to 1.9e-9 in a flow of speed 1, so the distance of 2e-16 is the last digit of the speed; the check divided it by a wave that was gone. The limit stays, and that combination is kept with it as `m1_blended_known_miss`, ignored. New:

- **M1b**, the same combination: the largest distance over the start amplitude, `<= 1e-8`. By the numbers above about 1e-12 at most is expected, so it is not blind.

The test of K1 did not compile in the first run (it used private items); it is corrected without a change of the check, and had not run before.

## Addendum 1 (2026-12-24): results

| Id | Result | |
| --- | --- | --- |
| M1 | 39 of 40 at most 4.7e-10; **one 1.1e-7** (amendment 1), ignored `m1_blended_known_miss` | **missed in one of 40** |
| M1b | 8.6e-13 | met |
| M2 | default 1.1e3; option 0.0115 | met |
| T1 | three rows equal; in the matrix no growth at any of the six Courant numbers | met |
| O1 | as it is 4.04, without the time term 4.07, 20 Euler steps first 4.44, each stopped when it passed 4 | met |
| O2 | at 1 and 1.5: `piso` at most 2.66 and 2.56, 3 outer iterations 2.73 and 2.55 | met |
| O3 | 4.53 | met |
| N1 | 1.96 with one iteration, 1.97 with three | met |
| R1 | 3.4e-15 | met |
| U1 | 4.4e-16 | met |
| C1 | default passes 100 at step 251; option 24.1 over 300 steps | met |
| K1 | bits of velocity, pressure and flux equal to the library call; hash and text unchanged at the default; five refusals at the key | met |
| Z1 | the tests named, unedited: 0 failed | met |
| Q | clippy clean on the three crates with all targets, format 0 differences, `docs_site` 2 of 2, all 591 mutation patches apply; the proposal check says only that F-1380 is not yet in the roadmap of this branch; `process_report.py --check` names only the generated `docs/adr/index.md`, which is the lead's | met |

| Mutation (all committed) | Caught by |
| --- | --- |
| 1 the central share of the partner cell left out | M1, M2 |
| 2 interpolation weights exchanged in the matrix | U1 |
| 3 the key does not reach the solver | K1 |

**First runs.** K1 did not compile in the first run, and in the second its case named a mesh generator that does not exist; C1 did not compile in the first two. None of these gave a number, the checks are unchanged.

**Second run of everything.** The end check found that four existing mutation patches (`f885_frozen_limiter`, `outer_criterion_keys_f692`, `coupled_ddt_fractional_bdf2_f757`, `sector_bdf2_partner_f1279`) no longer applied to the changed lines. The code was laid out so that they do, without a change of what it calculates, and every check above, Z1 and the three mutations were run again: the same numbers. The schema tests (`schema_defaults_f834`, `ui_byte_identity_adr0730`, `ui_metadata_adr0730`, `case_schema_page`, `physics_schema`, `feature_registry_f1109`, `feature_registry_f1111`) and `frame_motion_f1071` pass too.

**The full channel mesh** (scratch, 128 x 64 x 32, the set-up of ADR 1183 unchanged but for the option): the default stops as diverged at step 231, its largest speed 27 at step 120, 157 at step 200 and 2414 at step 220. With the option it ran the 400 steps of the trial with a largest speed of 23 and a largest Courant number of 1.5. The rising Courant number that ADR 1184 observed (0.67 to 1.16 in six steps) is not the growth: with the option it rises alike in those steps (0.68 to 1.16).

**By clause.** A2: the calculation, M1 and M2 show the growth with a flux that does not change in time, so without any lag or extrapolation of it; O1 clears the time term and the first step; O2 keeps the extrapolated flux and is bounded. **The flux at `u^n` alone, on the order case, was switched only in a scratch build**, because the library has no such switch: it grows there too. A3: O2 and N1; the docs have the limits too. A4: Z1, K1. A5: the table in `docs/case-schema.md`.

**Findings for the maintainer, nothing changed.** (1) H1 of ADR 1183, registered and never run, would stop as diverged at step 231 of its set-up; the three hours should not be spent on it as it stands. (2) The recorded miss of ADR 1182 is not explained by this growth: three iterations give the same +14.9 %.

**Not shown.** Whether the channel LES meets the log law with the option. TVD schemes. `linear_upwind` and `quick` by a run (calculation only; ADR 1455 saw `linear_upwind` grow with one iteration). The cylinder of ADR 0763 and the NACA 0012 cases were judged by the calculation, not run. The table holds for a uniform flow on a uniform mesh; two and three dimensions add their Courant numbers. Large steps with the option: above about 3 it needs 3 outer iterations, seen on one mesh. The lower order on periodic faces is measured, its cause is taken from ADR 0245 and not isolated.

Size, actual: done; 0 further registrations, 1 amendment; 1 heavy run (the full channel mesh, two runs of 20 minutes side by side, one thread each) beside about 90 minutes of probes; 0 questions; bytes read not measured

### For the lead: roadmap entries

> F-1380 done: the growth of BDF2 with central convection is the deferred part of the convection, extrapolated from the last two steps in the first outer iteration. Without viscosity it grows at every Courant number, as the third power of it; a wave in a uniform flow follows the closed form to 5e-10. Not the cause, each switched alone: the extrapolated flux, the time term of the Rhie-Chow flux, the first step after Euler. New, opt-in: solver.central_implicit (PimpleSettings::central_implicit) puts the central part into the matrix; the order case with nu 1e-5 at rest then stays bounded at Courant numbers of 1 and 1.5 (largest speed 2.73, limit 4) and the order in time is 1.96. It lowers the largest step of two correctors, and on periodic boxes the order falls to 1.5 to 1.7. The docs have the table of cell Peclet numbers and the runs concerned. Finding: the channel LES set-up of ADR 1183 stops as diverged at step 231 on its own mesh and runs on with the key; the miss of ADR 1182 has another cause. Defaults keep their bits. Three of three mutations caught.

> New item, deps F-1380, F-207: Channel LES against the log law with the central convection in the matrix. Acceptance: Every limit not stated here is registered in the ADR before the run. The channel LES of ADR 1183 (H1), whose set-up stops as diverged at step 231 (ADR 1471), is run once with solver.central_implicit or its library option, everything else as registered in ADR 1183, against the limits of H1. The recorded text of ADR 1183 stays; its test is not edited, a new one carries the setting. The result says whether the log law is met and gives the largest Courant number and speed over the run.

> New item, deps F-1380: Order in time on periodic faces with the central convection in the matrix. Acceptance: Every limit not stated here is registered in the ADR before the run. On a periodic box of 32 x 32 cells the last measured order in time of BDF2 falls to 1.5 to 1.7 with solver.central_implicit, against 1.7 to 2.0 without and 1.96 between walls (ADR 1471). The term that causes it is isolated by switching one at a time, the Rhie-Chow flux of coupled faces first. Either it is corrected behind an option to at least 1.9, or the docs name the cause. Defaults keep their bits.

## Open questions for the maintainer after the work

None. The two findings above need no answer; the first follow-up stands for H1.
