# ADR 1505: F-1397 registration: a case key for the old-difference term of periodic faces

Status: **REGISTERED 2026-12-24, written before any code of F-1397 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1397-coupled-ddt-key.md` ([the brief](briefs/f1397-coupled-ddt-key.md)) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1397-coupled-ddt-key` at f3612130b. Scratch folder `E:/projects/cfd/w49i-work/f1397-scratch`.

Size (agent): done; 0; 1; 1; 250000

## Acceptance, by clause (the lead's words, numbered here)

- **A0** A case key for `PimpleSettings::coupled_ddt_correction`, opt-in; absent, a case keeps its bits and its hash.
- **A1** Shown on rotational pairs: a sector against the full annulus, or the same sector cut at another angle, in a transient run, with an equal limit registered here.
- **A2** Key and moving or sliding mesh together give a located error or a warning, never silence.
- **A3** How the seam error falls with cell size and time step is measured.
- **A4** The shipped transient cases with periodic pairs are listed, with how much each changes with the key. No recorded value is edited.
- **A5** One recommendation on the default for the maintainer, with that list.

## What is known (not blind)

From [ADR 1497](1497-f1391-registration-order-on-periodic-faces.md): the periodic faces lack a term that every internal face has; the seam then shows in the flow, whatever the time step. From scratch probes made for this text, on the box of ADR 1497 with another start field (32 x 32, `nu` 1e-3, `piso`), the largest velocity difference between a flow and the same flow started half a box further, moved back:

| | without | the term alone | the term and the pair mean |
| --- | --- | --- | --- |
| BDF2, central, no force | 6.5e-3 | 1.5e-14 | 1.5e-14 |
| the same with a body force across the seam | 6.1e-3 | **2.0e-2** | 1.7e-14 |
| BDF2, upwind, with the force | 6.1e-3 | 8.3e-3 | 8.4e-15 |
| BDF2, `linear_upwind` | 3.6e-2 | 3.6e-2 | 3.6e-2 |
| `linear_upwind`, scheme and gradient of an internal face at the seam (`coupled_non_orth`, `coupled_convection`) | 6.6e-3 | - | 9.8e-15 |

1. **With a body force the term alone makes it worse.** The face force takes each side's own coefficient (`coupled_body_pair_mean` off), so the two fluxes of a pair are not opposite, and the term carries that error on.
2. **With BDF2, a deferred scheme and one outer iteration it also needs `periodic_partner_extrapolated`** (central: 2.9e-2 without).
3. **With `linear_upwind`, the scheme most cases use, and `quick` the key alone gains nothing you can see**, because the seam takes the central value there. That is another difference with library settings of its own.
4. With the consistent correctors, the corrected diagonal, Euler or the full stress the term is as good (at most 1.7e-14). With `[solver.rhie_chow] step_consistent` 1.8e-4 is left, against 6.7e-3.
5. The sector of check R1 gave 5.8e-15 with the term and 9.4e-6 to 2.7e-5 without (central, two forms), 4.7e-6 (upwind).
6. The seam error on 8, 16, 32 and 64 cells was 0.14, 0.039, 0.0070, 0.00091 (central, 64 steps), and with 512 steps 0.146, 0.042, 0.0076, 0.0010.

So S1 to S3, R1, R2 and H1 are confirmations. **Blind:** K1 to K4, F1 and G1.

## Design

**D1. The key.** `solver.periodic_ddt_correction`, a boolean, default `false`, left out of the hash and of the written case at its default. `true` sets three library settings: `coupled_ddt_correction`, `coupled_body_pair_mean` and `periodic_partner_extrapolated` (points 1 and 2 above: the term needs the other two to be what an internal face has). The rotated partner velocity stays the business of `solver.periodic_partner`. No library line of `rcfd-fv` changes.

**D2. Refusals,** located at the key: an algorithm other than `piso` and `pimple`; variable density; VOF; `solver.time_advance = "fractional_step"` (it reads the term only with a setting that no case has); `solver.ddt_correction = false` (nothing to carry on); `mesh.overset`; **`dynamic_mesh.enabled`; `[mesh.sliding]`**, whose message names `mesh.sliding.sector_as_annulus`, the key that gives the side seams of a sliding sector their old difference. `Simulation::set_dynamic_mesh_of` compares and builds the moving case, so it meets the same refusal.

**D3.** A mesh without a periodic pair is accepted and nothing changes, as with `solver.periodic_partner`; the page says so.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | A0 | A periodic channel (`box_2d`, `periodic_x`, body force, `piso`, BDF2, 20 steps) with the key against the library call with the three settings; and against the case without the key | equal bits; not equal | A0 | equal | exact | code verification |
| K2 | A0 | Hash and written text of a case with the key `false` or absent; `baseline_hashes` unedited | equal; pass | A0 | equal | exact | unchanged default output |
| K3 | A0 | Each refusal of D2 but the motions gives an error at the key | present | D2 | present | exact | code verification |
| K4 | A2 | `dynamic_mesh.enabled`, `[mesh.sliding]` (annulus and sector) and `set_dynamic_mesh_of` with the key: an error at the key; the sliding one names `sector_as_annulus` | present | A2 | present | exact | code verification |
| S1 | A0 | The box, half a box further, with the three settings and without: central deferred, central in the matrix, upwind; Euler and BDF2; without and with the force (1, 0.7) | with `<= 1e-10`, without `>= 1e-3`, each | symmetry | 2e-14; 6e-3 | 1e3; 6 | code verification |
| S2 | A0 | The term without the pair mean, with the force, BDF2 central | `>= 1e-3` | point 1 | 2e-2 | 20 | code verification |
| S3 | A5 | `linear_upwind`: with the three settings; and with `coupled_non_orth` and `coupled_convection` too | `>= 1e-3`; `<= 1e-10` | point 3 | 3.6e-2; 1e-14 | 36; 1e3 | code verification |
| R1 | A1 | A 60 degree sector, 24 x 12 cells between radius 1 and 1.5, against the full annulus of 144 x 12: a swirl with six vortices between walls at rest, `nu` 1e-3, BDF2, `rotational_periodic_implicit`, 100 steps at a Courant number of 0.6; central in both forms and upwind; largest velocity difference over the largest speed at the start | with `<= 1e-10`, without `>= 1e-6`, each | rotation symmetry | 1e-14; 1e-5 | 1e4; 9 | validation |
| R2 | A1 | The same sector cut 30 degrees further | as R1 | the same | the same | 1e4; 9 | validation |
| H1 | A3 | The seam error on the box with 8, 16, 32, 64 cells and 64 and 512 steps, `nu` 1e-3 and 1e-2 (central), and on the sector with 12 x 6, 24 x 12 and 48 x 24 cells at 100 and 400 steps to the same time | box, 32 to 64 cells: order `>= 2`; box, 64 to 512 steps: does not fall; the rest reported | point 6 | 2.9 to 4.4; rises by 5 to 10 % | 0.9; exact | validation |
| F1 | A4 | The shipped fan passage `cases/axial_fan_sector` (steady as shipped), run with `pimple`, `periodic_partner = "implicit"`, Euler, upwind, 200 steps, with and without the key: largest velocity difference over the tip speed, and the change of the pressure rise and of the blade's torque | runs without divergence; reported | A4 | below 1e-3 | - | validation |
| L1 | A4 | The list of all case files of `cases`, `example-projects`, `example-projects-linux`, `bench` and the tests' data that are transient and have a periodic pair | reported | A4 | no shipped case that reads the key | - | validation |
| G1 | A4 | On a hosted branch the three settings are on by default on a mesh at rest; every test binary that names a periodic pair and `piso` or `pimple` runs once: the list of tests that fail and do not fail on main | reported | A4, A5 | 10 to 40 tests | - | unchanged default output |
| Q | - | clippy of the touched crates with all targets, format, `docs_site`, the schema tests, `studio_counts.py`, every tracked mutation patch still applies, `process_report.py --check` (only `docs/adr/index.md` may be out of date), the proposal check | pass | rules 7, 9, 16 | pass | exact | code verification |

**H1 is judged by its two limits only.** If F1 diverges with both or cannot be set up from the shipped file, it is reported as such and a smaller time step is taken once by an amendment.

**The recommendation (A5)** is written from G1, F1 and L1. It is the maintainer's to take; nothing here changes a default. [F-775](../ROADMAP.md) holds the related default of the fractional step since 2026-11-18 "until the fan path needs it".

## Mutations

| Id | Change (each committed as a patch) | Must be caught by |
| --- | --- | --- |
| 1 | the key does not set the pair mean of the body force | K1 |
| 2 | the refusal beside `[mesh.sliding]` left out | K4 |
| 3 | the older time level of the coupled term left out | R1 |

## Not covered

A key for the scheme at the seam (point 3): proposed as a follow-up. Turbulence quantities at the seam (`turbulence.periodic_seam`), temperature and scalars. Meshes that are not orthogonal at the seam beyond F1. Meshes that differ on the two sides of the seam.

## Open questions for the maintainer

None before the work; the default is put to the maintainer after it.

## Amendment 1 (2026-12-24, after the first runs, committed before the corrected ones)

**H1 missed on the box.** From 32 to 64 cells the last order was -0.23 with 64 steps and 2.01 with 512 (`nu` 1e-3), -0.19 and 0.86 (`nu` 1e-2), and the error fell with the step, 0.0163 to 0.0019 on 64 cells. The table under point 6 above was measured with `periodic_partner_extrapolated` on; the check ran the library's defaults. There a second difference of the seam is in it, the partner's velocity of the deferred correction, one step behind with BDF2 and one iteration (point 2), and that one falls with the step. The limits stay, and the check stays as `h1_box_known_miss`, ignored. New:

- **H1b**, the same with `periodic_partner_extrapolated` on, so that only the missing term is left: the two limits of H1. Not blind, point 6. The sector's part of H1 has no limit and stands.

**F1** diverged without the key at step 21 with a step of 2e-4. As registered, a smaller step is taken once: **5e-5, and 800 steps, to 0.04 s.** Scratch runs without the key: 100 steps with 5e-5 and with 2e-5 are bounded, and with 2e-4 and the consistent correctors too. Nothing has been run with the key.

**Set-ups that did not run.** K1 to K4 drove the channel with `physics.body_force`, which a transient run refuses; they take an acceleration source. The last part of K4 (`set_dynamic_mesh_of`) runs without a drive, because a dynamic mesh refuses sources. The checks are the same. The first compilation of H1 failed; it gave no number.

## Addendum 1 (2026-12-24): results

| Id | Result | |
| --- | --- | --- |
| K1 | the key is the library run with the three settings, bit for bit, and not the case without it | met |
| K2 | hash and written text equal with the key `false` or absent; `baseline_hashes` unedited, and green with the settings on by default as well (G1) | met |
| K3 | six refusals, each at the key | met |
| K4 | sliding annulus, sliding sector (both name `sector_as_annulus`), `dynamic_mesh.enabled`, `set_dynamic_mesh_of`: an error each | met |
| S1 | twelve combinations: with 3.2e-15 to 1.7e-14; without 5.6e-3 to 4.0e-2 | met |
| S2 | 2.0e-2 without the pair mean | met |
| S3 | `linear_upwind` 3.6e-2 with the key; 9.8e-15 with the scheme and gradient of an internal face as well | met |
| R1 | sector against annulus, central, central in the matrix, upwind: with 1.3e-14, 1.0e-14, 7.4e-15; without 1.9e-5, 5.3e-5, 9.3e-6 | met |
| R2 | sector cut elsewhere: with 6.7e-15, 7.7e-15, 4.7e-15; without 3.1e-5, 5.8e-5, 9.4e-6 | met |
| H1 | box, last order in the cell: -0.23 and 2.01 (`nu` 1e-3, 64 and 512 steps), -0.19 and 0.86 (1e-2); on 64 cells it falls from 0.0163 to 0.0019 with the step | **missed** (amendment 1) |
| H1, sector | 12 x 6, 24 x 12, 48 x 24: 1.8e-4, 1.9e-5, 1.5e-6 (100 steps); 2.0e-4, 2.1e-5, 2.0e-6 (400 steps) | reported |
| H1b | the missing term alone: 0.139, 0.0393, 0.0070, 0.00091 (64 steps) and 0.146, 0.0416, 0.0076, 0.0010 (512); last orders 2.95, 2.91 (`nu` 1e-3), 4.39, 3.98 (1e-2); does not fall with the step | met |
| F1 | with 2e-4 diverged without the key at step 21 (Courant number 1.6e6). With 5e-5 both run 800 steps. See below | reported; **the estimate, below 1e-3, was wrong by a factor of 47** |
| L1 | 13 transient case files are shipped; **none changes**. See below | reported |
| G1 | 24 tests fail of 156 binaries. See below | reported |
| Q | here: clippy of the workspace members `rcfd-fv` and `rcfd-api` with all targets, format, `studio_counts.py`, all 636 patches apply. The rest was cut off, see below | open, addendum 2 |

**F1, the fan passage from its uniform start** (tip speed 6, 13 332 cells, laminar at a chord Reynolds number of about 5, upwind, Euler; the shipped file calls itself a smoke case):

| step | largest velocity difference over the tip speed | blade torque without, with | inlet pressure without, with |
| --- | --- | --- | --- |
| 200 | 0.023 | -0.013781, -0.013862 (+0.6 %) | 9.751, 9.722 (-0.3 %) |
| 400 | 0.036 | -0.019386, -0.019513 (+0.7 %) | 7.850, 7.825 (-0.3 %) |
| 600 | 0.043 | -0.022856, -0.022974 (+0.5 %) | 7.029, 7.005 (-0.3 %) |
| 800 | 0.047 | -0.025605, -0.025717 (+0.4 %) | 6.536, 6.512 (-0.4 %) |

So on this coarse sector the seam moves the local velocity by up to 5 % of the tip speed and the integral values by about half a percent. The flow is still developing at the end.

**L1.** Read from all 248 case files in the repository.

| Transient file | Periodic pair | With the key |
| --- | --- | --- |
| `bench/large/l2_cylinder512_piso`, `cylinder-re100` and `cylinder-re200` of both wind-tunnel projects, `cylinder_adr0763`, `U-a15` and `U-a17` of F-868 (8 files) | none | accepted, no change (D3) |
| `bench/speed/c11_sliding_annulus`, `a3`, `d0`, `d1` of `rotor_rules_f1033` (4 files) | none, sliding | refused |
| `docs/investigations/f1311-linux-gate/rotor-sector-backwards` | yes, sliding sector | refused |

The five case files that declare a periodic patch (`axial_fan_cgrid`, `axial_fan_sector`, `kepsilon_channel`, `sst_channel`, `rotating_channel`) and the passages with a generated pair are steady (`simplec`), which has no time term. No recorded value was edited.

**G1, the three settings on by default on a mesh at rest** (run 51570145422, Windows; the last scheduled full gate on main is green):

| Tests | What they say |
| --- | --- |
| 5: `f879_short_run`, `f885_short_run`, `f885_kg_short_run`, `f885_af_short_run`, `f870_tm_short_run` | **the recorded FAN-01 runs move.** After 20 steps of the start of check H: torque 2.5546 against 2.6074 (-2.0 %), pressure rise 104.28 against 110.18 Pa (-5.4 %), site speed 13.837 against 13.824 |
| 5: recorded bits of `f286`, `f294`, `f296`, `f300`, `f302` | transient periodic turbulence runs change bits, as they must |
| 7: held rotors and sectors, `h_a_held_rotor`, `h_a_held_sector`, `z1_kept_flux_at_rest`, `s_a_solved_rotor`, `z_sst_at_rest`, `zl_laminar_at_rest`, `z_a_rotor_at_rest` | **a sliding sector held still would no longer be the frozen join** (velocity 2e-7 to 6e-4 against 1e-12), because the moving step does not read the settings. The full annuli pass |
| 5: `f754` (2), `f1391` (2), `pc3n` | their arm "without the term" no longer is without |
| 2: `r2_twenty_steps` (energy 308.823 against 308.837), `s3_tg_s_default` (Taylor-Green velocity error 1.708e-3 against 2.10e-3, better; pressure error 8.98e-3 against 8.2e-3, worse) | recorded values move |

| Mutation (all committed) | Caught by |
| --- | --- |
| 1 no pair mean | K1 |
| 2 no refusal beside `[mesh.sliding]` | K4, the case without its error |
| 3 older level left out | R1, 0.157 against 1e-10 |

**By clause.** A0: K1, K2, K3. A1: R1, R2. A2: K4, always an error. A3: H1, H1b; the missing term's part falls with about the third power of the cell and not with the step, and with BDF2 and one deferred iteration a second part falls with the step. A4: L1, F1, G1. A5: next.

## Recommendation on the default (A5), for the maintainer

**Leave the default off, and set the key in new transient runs of a periodic mesh at rest.** Reasons:

1. No shipped case file would change (L1), so a new default would help only library callers and new cases, and these can set the key.
2. It would move recorded results, the FAN-01 runs of check H among them, by 2 % and 5 % after 20 steps (G1). Those records would have to be taken again.
3. It would make a sector at rest differ from the same sector on a sliding mesh held still, until the moving step carries the term too.
4. With the default scheme `linear_upwind` the larger part of the seam's error stays (S3).

Against it: the term is right. With it the seam cannot be seen, and without it F1 shows a local effect of 5 % of the tip speed. The question is worth taking again when points 3 and 4 are done, together with F-775, whose hold of 2026-11-18 ends "when the fan path needs it".

**Cut off.** From midday of 2026-12-24 tests run in pull requests only, by the maintainer's word. The last local step (schema tests, `baseline_hashes`, `docs_site`, the `--lib` tests) was stopped before it gave a result; it runs hosted, addendum 2. Everything in the tables above except G1 ran here before that.

**Not shown.** Which of the two FAN-01 values is nearer to a fine mesh, and what the key does to the developed fan flow: F1 and the 20-step runs are starts, and F1 is laminar at a very low Reynolds number. The share of each of the three settings in F1 and G1. Why the pressure error of `s3_tg_s_default` rises. The key with turbulence models in a check of its own (G1 ran them, without a symmetry check). Seams with different meshes on the two sides. `linear_upwind` and `quick` on a rotational pair.

Size, actual: done; 0 further registrations, 1 amendment; 1 hosted run of 45 minutes; 1 question; bytes read not measured

### For the lead: roadmap entries

> F-1397 done: the key `solver.periodic_ddt_correction`, absent = today's bits and hashes. It gives periodic faces the old-difference term of the internal faces; a sector then equals the full annulus and the sector cut elsewhere to 1.3e-14 (1e-5 to 6e-5 without). Moving meshes, sliding included, refuse it at the key. The part of the seam's error from the missing term falls with the third power of the cell and not with the time step. No shipped case file changes. In a transient start of the shipped fan passage the key moves the local velocity by up to 4.7 percent of the tip speed and the torque by 0.4 percent. Recommendation to the maintainer: leave the default off; on by default, 24 tests fail, five of them recorded FAN-01 runs.

> New item, deps F-1397: A case key for the convection scheme at periodic faces on a mesh at rest. Acceptance: Every limit not stated here is registered in the ADR before the run. An optional key gives the periodic faces the scheme and the gradient correction of an internal face (`coupled_non_orth`, `coupled_convection`) in transient `piso` and `pimple` runs on a mesh at rest; absent, bits and hashes stay. With it and `solver.periodic_ddt_correction` a box flow with `linear_upwind` cannot show where the seam is, on a translational and on a rotational pair, to a limit registered beforehand; a case that does not read it gives a located error.

## Open questions for the maintainer after the work

1. The default of `solver.periodic_ddt_correction`. Recommended: stay off, for the four reasons above.

## Addendum 2 (2026-12-24): the hosted run, row Q met

Run 51584553694 (Windows, commit e8a8cf374, this branch with the base of its pull request merged in): 16 test binaries, 85 tests, 0 failed. Among them the new checks K1 to K4, S1 to S3, R1 and R2, `baseline_hashes` unedited, the schema and registry tests, `docs_site`, and the three test files whose mutation patches lie beside the lines this work touches. The library tests ran in the pull request's own check. A run before it, 51580821733, stopped at a wrong name in its list and ran no test. H1, H1b and F1 are ignored tests and ran only locally, before the base was merged in; so did the three mutations.
