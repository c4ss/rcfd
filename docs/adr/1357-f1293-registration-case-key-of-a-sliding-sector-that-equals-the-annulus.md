# ADR 1357: F-1293 registration: `[mesh.sliding] sector_as_annulus`, the case key of a sliding sector that equals the full annulus

Status: **REGISTERED 2026-12-22, written before any code of F-1293 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1293-sector-exact-key.md) (`docs/adr/briefs/f1293-sector-exact-key.md`) and under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1293-sector-exact-key` at a63f5b0ab, scratch folder `E:/projects/cfd/w49i-work/f1293-scratch`.

Size (agent): done; 0; 1; 0; 300000

## The acceptance, by clause

(a) An optional key of the case file, absent by default, switches on the two opt-ins of [ADR 1350](1350-f1284-registration-the-velocity-excess-of-a-sector-at-the-interface-seam.md) (`coupled_non_orth`, `sliding_seam_ddt`) for a `[mesh.sliding]` sector whose periodic partner is implicit; (b) a case with it equals the full annulus case within
`1e-8` of the rotor speed on the order case of [ADR 1341](1341-f1282-registration-the-order-in-time-of-bdf2-on-a-sector-against-the-full-annulus.md), laminar and with `k_omega_sst`; (c) the settings that either opt-in refuses give located errors; (d) a case without the key keeps its bits and its schema output apart from the additive row.
The lead's two clauses: (e) the combination with the carried interface defect (ADR 1340, and its key `carry_interface_defect` of F-1289, on another branch) is measured and either allowed with its number or refused by name; (f) sector against annulus on a second mesh or Reynolds number.

**The default stays** (the lead's decision, on the recommendation of ADR 1350). The evidence so far is one mesh and one Reynolds number.

## What was read

ADRs 1350, 1341, 1327, 0654, 0667; on branch f1289-carry-defect-key at 7e982b32a ADR 1356 and the commit of its key; `sim/sliding.rs`, `sim.rs`, `turb.rs`, `motion_mesh.rs`, `sliding_periodic.rs`, `pimple.rs`, `pimple/moving.rs`; the tests of F-1257, F-1279, F-1284. Nothing was built or run for this item.

**What is not blind.** ADR 1350 measured the library's two opt-ins on the order case: `3.4e-13` and `3.3e-13`. So the rows G repeat a known outcome with the settings that a case makes. With the interface defect carried on both runs and neither opt-in, the difference was `4.3e-4`.

## Design

**D1. The key is the switch.** `sector_as_annulus`, a boolean of `[mesh.sliding]`, default false, left out of the case hash and of the written case at its default (as ADR 1327, amendment 1). With it `new_sliding` sets `coupled_non_orth` and `sliding_seam_ddt` on the built solver. Nothing in rcfd-fv or rcfd-turb changes.

**D2. The static check**, before any mesh, refuses at the key:

| What | Why |
| --- | --- |
| a pair that is no sector: the full annulus, generated or named, and the planar slider | the key is for a sector (clause a) |
| `solver.periodic_partner` other than `"implicit"` | clause a |
| `solver.gradient_equations.momentum` or `.pressure = true` | ADR 0667 refuses `gradient_momentum`, `gradient_pressure` |
| the consistent correctors with `non_orthogonal_correctors > 0` | ADR 0667 |
| `solver.time_advance = "fractional_step"` | ADR 1350 |
| `keep_interface_flux = true`; `carry_interface_defect = true` | D4 |

Two refusals of the library cannot be reached from a sector case: the conservative flux (`[mesh.sliding.pressure]` is for the full annulus) and an immersed volume source (`[mesh.sliding]` takes no solid and no sink).

**D3. The registry**: one condition `sl_sector_as_annulus` of the feature `sliding`, in a list of its own, `conditions_f1293`. The registry only takes paths of the schema, and `carry_interface_defect` is not in the schema of this branch, so that part is added when the two branches meet; the static check reads the path already
(an unknown path reads false).

**D4. With the interface's defect kept or carried: refused, and measured.** On the annulus every interface face then has an old defect. On the sector the direct faces have it and the wrap pairs do not (ADR 1340 D3 for the carried one; `kept_flux` returns the defects of internal faces only). The two opt-ins do not
touch that. So the sector cannot equal the annulus, and the one thing the key promises would not hold. The library's two setters refuse on a run whose case has the key, so that a case with F-1289's key is refused at that key by `Simulation::new` too.

The rule, fixed now: the refusal of either stays if the difference measured (KC, KK) is above `1e-8`. If it is at most `1e-8`, an amendment removes that refusal and states the number. The way to lift it otherwise is to give the wrap pairs the defect; that is a follow-up, not this item.

**D5. What the user must still choose.** With k-omega SST, `turbulence.periodic_seam.diffusivity = "pair"`: the default takes the owner's diffusivity on a seam face, which no internal face does. The key does not set it and does not refuse the default; the page says so, with the number of row U.

## Set-ups

**O**, the order case: ADR 1341's runs (120 degrees against the annulus, 48 and 40 x 8 cells against 144 and 120 x 8, `nu` 0.01, 2 rad/s, first angle 200.25 q, `q = 2 pi/720`, 128 steps of `q`, one re-imaging). A case file cannot start the rotor there with BDF2 (ADR 1332; `bdf2` refuses an `angle_expression`). So both solvers
take their settings from a built case, the sector's with the key and the annulus's without, and nothing is set by hand after that but the linear solvers' tolerances. The k-omega SST model is that of ADR 1350's test, its partner setting read from the case.

**D**, both runs whole from case files, 60 degrees against the annulus, the start of ADR 1341 with six waves in place of three: rotor 30 (180) x 12 cells, stator 22 (132) x 10, `nu` 0.001 (a tenth), 2 rad/s, BDF2, `pimple` with three outer iterations and the default under-relaxation, central convection, two non-orthogonal correctors, tolerances `1e-13`. The node pattern repeats
every `p = 2 pi/1980`; the step turns the rotor by `6.382 p`, 60 steps, one re-imaging at step 52, no coincidence after the start (nearest `0.01 p`). This is a second mesh and a second Reynolds number. A case starts at a coincidence; the parts rule acts on the new mesh only (ADR 0641), so the first step is an ordinary one.

**S**, stopping and starting: D's cases with implicit Euler and the angle `2 min(t, 10 h) + 2 max(0, t - 20 h)`, `h` the step: 10 steps turning, 10 at rest, 10 turning.

`G` is the largest difference in velocity between a sector cell and its images on the annulus over the rotor wall's speed 2, in D and S over all steps, in O at the end.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | a | the case with the key against the case without it and the two settings set on its solver, 12 steps: turning, laminar and SST, Euler and BDF2; laminar with `piso`; SST with a solved motion: velocity, pressure, flux, points, face viscosity, k, omega, nu_t, the motion | equal bits after every step | acceptance; tolerances row 1 | equal | exact | code verification |
| K2 | a | control of K1: against the case without the key, velocity, pressure and flux differ | differ, each | ADR 1350 | differ | exact | code verification (negative control) |
| G1 | b | O, laminar and SST: `G` | `<= 1e-8` | acceptance | 1e-12 | 1e4 | code verification |
| G2 | b | O, control: the sector's settings from the case without the key | `> 1e-8` | ADR 1350 (`2.8e-4`) | 3e-4 | 1e4 | code verification (negative control) |
| D0 | f | D and S: every sector cell matches its images one to one at the start; the starts are equal | `1e-9` in place; `1e-12` in value | ADR 1341 N0 | 1e-15 | 1e3 | code verification |
| D1 | f | D, laminar and SST: `G`; with SST also k and omega, relative to their largest value | `<= 1e-8` each | tolerances row 2, the same discrete problem by two routes | 1e-11 | 1e3 | code verification |
| D2 | f | D, control: the sector without the key: `G` | `> 1e-8` | negative control of D1 | 1e-4 | 1e4 | code verification (negative control) |
| D3 | f | the pressure of D, its mean taken off, over its largest value, with and without the key | recorded | none | 1e-11 | none | solution verification |
| DS | f | S with the key: `G` | `<= 1e-8` | as D1 | 1e-11 | 1e3 | code verification |
| KC | e | O with the interface defect carried on both runs (`SlidingJoin::set_carry_interface_defect`), laminar and SST: `G` with the two opt-ins, and without them | decides D4: above `1e-8` the refusal stays; both recorded | the lead's clause; D4 | 3e-4; 4.3e-4 (known) | none | code verification |
| KK | e | S with the interface flux kept on both runs, the sector with the two settings set on the solver of a case without the key: `G` | decides D4 in the same way; recorded | D4 | 1e-4 | none | code verification |
| R1 | c, e | every row of D2 that this schema can say, with the key: the static check has one error at the key that names it, and `Simulation::new` fails; the same case without the key has none there | refused | acceptance | refused | exact | code verification |
| R2 | e | on a run with the key both setters refuse, name the key and leave the run's bits; on the run without it they are accepted | as stated | D4 | as stated | exact | code verification |
| R3 | c | the registry condition on every case of K1 and R1 fires exactly where the check refuses | agrees | ADR 1327 R4 | agrees | exact | code verification |
| B1 | d | the key written `false`: bits, case hash, written text and JSON of the case without it; written `true` it reads back | equal | acceptance | equal | exact | unchanged default output |
| B2 | d | unedited: the files of row B2 of ADR 1327, `sliding_keep_flux_case_f1257`, `sliding_defect_f1258`, `partner_key_combinations_f1279`, `periodic_partner_key_f1253`, `sliding_deforming_case_f1044`, `inertia_inside_project_f1261`; rcfd-turb `seam_excess_f1284` | 0 failed | rule 3 | 0 failed | exact | unchanged default output |
| S1 | d | the published case schema of base and head, by a script | one property more | acceptance | one | exact | unchanged default output |
| S2 | d | the search of ADR 1327 S2 repeated: those files, `--lib` of rcfd-api and rcfd-mcp, `docs_site`, the Studio unit tests | 0 failed | rule 7 | 0 failed | exact | unchanged default output |
| U | f | D for 20 steps with the key and one setting changed in both runs: `linear_upwind` convection; SST with the default seam diffusivity; Euler with the consistent correctors and no non-orthogonal corrector; the step-consistent form with Euler: `G` | recorded, and stated on the user page | none; the settings a user is likely to have | 1e-11; 1e-4; unknown; unknown | none | code verification |
| Q | | rustfmt, clippy of rcfd-api, `process_report.py --check` | clean; the last may name the generated pages it names at the base | rules 7, 9 | clean | exact | code verification |

K1, K2, R1 to R3 and B1 are in `crates/rcfd-api/tests/sector_as_annulus_case_f1293.rs`, the rest up to KK and U in `crates/rcfd-api/tests/sector_as_annulus_flow_f1293.rs`.

### Mutations

In a copy with a build folder of its own.

- MK1 the key does not set `sliding_seam_ddt`: K1, G1, D1. Committed beside the case test.
- MK2 the key does not set `coupled_non_orth`: G1, D1. Committed beside the flow test.
- MK3 the check leaves out the lagged partner: R1, R3.
- MK4 the condition leaves out the gradient option of the momentum: R3.
- MK5 the setter of the carried defect does not refuse: R2.

## Decision rule

**done** when every row with a limit is met in its one registered run, KC, KK, D3 and U are recorded, D4 is settled by its rule and every mutation is caught. A row that misses is recorded with its limit, becomes an ignored `*_known_miss` test, and the item is **partial**. If an existing test asks for
something this design breaks, that step stops and the exact text goes to the lead. No default changes in any case.

## Not covered

Other pitches, a finer mesh, high Reynolds number; a named sector pair of a mesh file, which takes the same path; the order in time on the second set-up; the settings of U beyond their number; the lagged partner; giving the wrap pairs the kept or carried defect. The agreement is with the annulus's discrete solution, not with an exact one.

## Note 1 (2026-12-22, code and tests written, before any build and any run)

No limit changes. Details fixed while the tests were written:

- The seam's diffusivity `pair` and the implicit partner are written in the sector's cases only; the annulus has no seam. The k and omega solves of D and S take the relative tolerance `1e-14` (`linear_tolerance`, which has no case key).
- KC and KK are asserted as "above `1e-8`", so that the tests fail when a refusal of D4 is no longer needed. By D4 such a failure removes the refusal by an amendment; it is not a miss of the item.
- The static refusal of `carry_interface_defect` cannot be tested on this branch, whose schema does not have the key; R2 tests the setter that F-1289's key calls. When both branches are merged, R1, R3 and the condition `sl_sector_as_annulus` need the row of `carry_interface_defect`.

## Note 2 (2026-12-23, before any build and any run): merged with the code of F-1289

The branch now holds F-1289's code at a254d7271, whose key `carry_interface_defect` is in the schema. As D3 and note 1 foresaw, the condition `sl_sector_as_annulus` and the rows R1 and R3 have it too. S1 compares with a254d7271. No limit changes. With the implicit partner alone `carry_interface_defect` stays allowed (F-1289's checks W1 to W4);
only its combination with `sector_as_annulus` is refused. The count of case keys is 1053.

The lead asked: if row U with the default seam diffusivity shows more than `1e-8`, a warning by name at `validate_case` and at the start of the run belongs to this item. It is registered in an amendment before it is written.

## Amendment 1 (2026-12-23): a warning where the case's own settings break the promise; after the registered run, before its code

The registered run on 51d0f28cf met every row with a limit (table in the addendum). Two earlier attempts did not compile (three format strings of the test's printed lines); nothing ran in them. Row U, recorded, shows that the key does not always give what its name says: with `linear_upwind`, **the default of a case**, `G` is `2.8e-3`
with the key and `3.0e-3` without; with the seam's default diffusivity `4.8e-5`; with the consistent correctors `3.7e-5`; with the step-consistent form `4.2e-13`.

A diagnostic on the same commit (a test file that is not kept; D's set-up, 20 steps, with the key) gave:

| Setting | `G` | |
| --- | --- | --- |
| `upwind`; `blended`; `central` without non-orthogonal correctors | `3.2e-13`; `4.0e-13`; `4.4e-13` | equal |
| no `ddt_correction`; `component_diagonal = "corrected"` | `3.3e-13`; `4.5e-13` | equal |
| `quick`; `tvd_van_leer`; `tvd_minmod`; `high_resolution`; `bounded_central` | `1.6e-3`; `4.3e-3`; `4.7e-3`; `1.8e-2`; `1.7e-2` | not |
| `viscous_stress = "full"` | `1.0e-2` | not |
| SST with `turbulence.convection = "linear_upwind"` | `7.5e-6`, k `3.2e-3`, omega `7.8e-3` | not |

**The cause for the convection**, read in `convection.rs`: a periodic face takes the central correction (or none) whatever the scheme, an internal face the scheme's own. So the schemes that need a gradient differ there, and `upwind`, `central` and `blended` do not. For the full viscous stress and the consistent correctors I did not look for the cause.

**D6. The warning SV304**, beside `SV303` in `check_case`, from the case alone, so that `validate_case`, `rcfd check`, `rcfd validate` and the start of `rcfd run` give it. With `sector_as_annulus = true` one warning for each of these, at the path of the setting:

| Path | When | Fix |
| --- | --- | --- |
| `solver.convection` | another scheme than `upwind`, `central`, `blended` | none: it is a choice of accuracy |
| `solver.viscous_stress` | `full` | none |
| `solver.consistent_correctors.enabled` | true | none |
| `turbulence.periodic_seam.diffusivity` | k-omega SST and not `pair` | `pair` |
| `turbulence.convection` | k-omega SST and another scheme than those three | none |

A warning and no refusal: the key still removes the two differences of ADR 1350, and the lead asked for a warning. The lead asked for it for the diffusivity; the reason holds for the other four, and the convection scheme is the one most cases will meet. The pages name the condition.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| W1 | `SV304` for each of the 12 convection schemes, the full stress, the consistent correctors, and with SST each of the 12 schemes of k and omega and the diffusivity left out, `owner` and `pair`; each also without the key, and the settings of k and omega on a laminar run | one at the path of D6 with the key where D6 says so, its message naming the path and `sector_as_annulus`; none elsewhere | D6 | as stated | exact | code verification |
| W2 | `validate_case` of the SST case without the diffusivity | `SV304`, severity warning, the path and the fix of D6, no error; with the fix applied none | the lead's words | as stated | exact | code verification |
| W3 | `rcfd run` of that case for two steps | exit 0; `SV304` with the path printed before the first iteration; with `pair` none | the lead's words | as stated | exact | code verification |
| W4 | D for 20 steps with the key: the 12 convection schemes, the full stress, the consistent correctors, SST with `linear_upwind` and `blended` for k and omega and with the default diffusivity, and `component_diagonal`, no `ddt_correction`, the step-consistent form, no correctors: the largest of `G`, k and omega | above `1e-8` exactly where `SV304` fires (partly known) | tolerances row 2 | as the table | 1e2 | code verification |

Mutation MW: the check leaves out the diffusivity: W1, W2, W3, W4. Committed beside W3's test. As library code is added, the corrected run repeats every row of the table above, B2, S1 and S2 included, which had not run yet.

## Amendment 2 (2026-12-23): row S2 missed once, on the text of a new test; before the corrected run

The run of B2 and S2 on 024031ccc met B2. In S2 one existing test failed: `rules_w19c`, `e2_no_error_level_false_positives_and_warnings_are_only_sv103`. It evaluates every case text it finds in the sources of the tests and accepts only `SV101` and `SV103` as warnings. The case text of `sector_as_annulus_warning_f1293` leaves out the diffusivity on purpose, so it gets `SV304`, rightly.

The existing test is not edited and no limit changes. The case text of W3 becomes the right set-up, with `diffusivity = "pair"`, and the test takes those two lines out for the run that must warn. So W3 runs the same two cases as before, and `rules_w19c` now also checks that `SV304` is silent on a right set-up. No library code changes.

Ten files of rcfd-mcp failed in the same run for another reason: `rcfd-runner` had not been built beside the test programs, which they ask for by name. That is no miss of the code; they run again with the two programs built.

The corrected run repeats W3, MW and the whole of S2. No other row reads the changed file.

## Amendment 3 (2026-12-23): SV304 says what the user can do; before its code

The lead accepted `SV304` and asked, since it also fires at `linear_upwind`, the default convection scheme, that its text say what the user can do and that the page of the key name the default as such a case. So D6 becomes: the message ends with the value that keeps the promise and with the other choice, to accept the difference, whose measured size it gives (W4, one mesh):

| Path | Value that keeps the promise | Measured difference |
| --- | --- | --- |
| `solver.convection` | `central` (or `upwind`, `blended`) | `2.8e-3` of the rotor speed with `linear_upwind`, up to `1.8e-2` with the others |
| `solver.viscous_stress` | `laplacian` | `1.0e-2` |
| `solver.consistent_correctors.enabled` | `false` | `3.7e-5` |
| `turbulence.periodic_seam.diffusivity` | `pair` | `4.8e-5` |
| `turbulence.convection` | `upwind` (or `central`, `blended`) | `7.8e-3` of the largest omega with `linear_upwind`, `7.5e-6` in the velocity |

The machine-readable fix stays with the diffusivity alone: a program that applies fixes must not change a scheme by itself.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| W5 | every message of the settings of W1 | holds `set <path> = <value>` and "accept"; with that value set in the case, no `SV304` | the lead's words | as stated | exact | code verification |

Mutation MV: the message for the convection names `quick`: W5. When the warning fires and every number of a run stay as they are, but library code changes, so the corrected run repeats all rows of the three test files, B2 included.

## Addendum 1: results (2026-12-23)

The rows ran once as registered on 51d0f28cf, again on 024031ccc after amendment 1 and on 7077ddf46 after amendments 2 and 3, with the same digits in every number printed below. B2, S1, S2, Q and the mutations are of 7077ddf46. `G` is the largest velocity difference from the annulus over the rotor speed.

| Check | Limit | Result | Met |
| --- | --- | --- | --- |
| K1; K2 | equal bits; differ | equal in 12 steps of six cases, 5 to 10 quantities; velocity, pressure and flux differ without the key | yes |
| G1 `G` laminar; SST | `1e-8` | `3.4e-13`; `3.4e-13` | yes |
| G2 without the key | above `1e-8` | `2.8e-4`; `2.8e-4` | yes |
| D0 | `1e-9`; `1e-12` | asserted, no number printed | yes |
| D1 `G` laminar; SST with k, omega | `1e-8` each | `6.1e-13`; `5.8e-13`, `3.0e-13`, `2.3e-13` | yes |
| D2 without the key | above `1e-8` | `1.7e-3`; `1.2e-3` | yes |
| D3 pressure with the key; without | recorded | `1.3e-11`; `6.9e-3` (SST `1.5e-11`; `6.9e-3`) | |
| DS a rotor that stops and starts | `1e-8` | `2.6e-13`, pressure `4.3e-12` | yes |
| KC defect carried, the two opt-ins; without them | decides D4 | laminar `2.9e-4`; `4.3e-4`. SST `2.7e-4`; `4.3e-4` | refusal stays |
| KK flux kept | decides D4 | `2.9e-4`, pressure `2.3e-3` | refusal stays |
| R1, R2, R3 | as stated | as stated | yes |
| B1 | equal | equal | yes |
| B2 | 0 failed | 17 files, 118 passed, 0 failed, 21 ignored, none edited | yes |
| S1 | one property more | one, `mesh.sliding.sector_as_annulus`, against a254d7271 | yes |
| S2 | 0 failed | rcfd-api 940, rcfd-cli 37, rcfd-mcp 301, rcfd-runner 8, rcfd-workspace 42, `docs_site` 2 passed, 0 failed, 163 ignored; Studio unit tests 581 passed, 0 failed, 29 skipped. On 024031ccc it missed (amendment 2) | yes |
| W1, W2 | as stated | as stated | yes |
| W4 | above `1e-8` exactly where `SV304` fires | 23 settings: `3.2e-13` to `4.5e-13` where silent, `3.7e-5` to `1.8e-2` where it fires | yes |
| W3 | as stated | `SV304` before the first iteration, none with `pair` | yes |
| W5 | as stated | 26 settings, each value silences the warning | yes |
| Q | clean | rustfmt and clippy clean; `process_report.py --check` names `docs/adr/index.md` and `docs/reference-data.md`, the two pages of the base (ADR 1356) | yes |
| U with the key; without | recorded | `linear_upwind` `2.8e-3`; `3.0e-3`. Consistent correctors `3.7e-5`; `6.6e-4`. Step-consistent `4.2e-13`; `6.7e-4`. SST, the owner's diffusivity `4.8e-5`; `6.7e-4` | |

**The reference.** Every row compares the sector with the full annulus on the same mesh, step and settings, so no order in time or error of a reference enters. The finding of ADR 1356 addendum 1, that its reference (one conformal block, two outer iterations) has the first order in time only, does not touch them; it also means that being equal to the annulus says nothing about the accuracy of either.

**Deviations.** Amendments 1 and 2. W1 and W4 name 12 convection schemes; the list has 14, and all were run. Two first starts did not compile. The first run of B2 and S2 was stopped and started again because it built without `--release`; nothing had run in it.

The Studio's inventory was written by hand with the code; the unit test that compares it with the built engine passes (1053 case keys, 1489 entries). The search of S2 is the pattern of ADR 1327; its hits in rcfd-fv, rcfd-io, rcfd-mesh and rcfd-post are other functions called `check` and were left out, as there.

**Mutations**, seven of seven caught; the control passed first in the same copy.

| Mutation | Failed |
| --- | --- |
| MK1 | K1, G1, D1 as named; DS and W4 too |
| MK2 | G1, D1 as named; K1, DS and W4 too |
| MK3 | R1, R3 |
| MK4 | R3 |
| MK5 | R2 |
| MW | W1, W2, W3, W4 as named; W5 too |
| MV | W5 |

**By clause.** (a) K1, R1. (b) G1: holds, with the convection of the order case. (c) R1 to R3. (d) B1, B2, S1. (e) measured and refused: the wrap pairs get no defect, so the sector is 2.7e-4 to 2.9e-4 from the annulus. (f) D1 and DS.

**What the key does not do.** With `linear_upwind`, the default convection of a case, the sector is `2.8e-3` from the annulus, nearly as far as without the key (`3.0e-3`). `SV304` and the page say so, with the two choices of the user. The evidence is two meshes and two Reynolds numbers, all laminar flow or k-omega SST at low Reynolds number.

Size (actual): done; 0; 1; 0; about 450000

**Decision by the rule: done.** Every row with a limit is met in its registered run, except S2, met in the corrected run of amendment 2; KC, KK, D3 and U are recorded; both refusals stay; every mutation is caught.

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 1357, 2026-12-23, done: [mesh.sliding] sector_as_annulus (a boolean, absent by default) switches on the two opt-ins of ADR 1350, coupled_non_orth and sliding_seam_ddt, for a sector pair with solver.periodic_partner = "implicit". With it the sector is the full annulus to 3.4e-13 of the rotor speed on the order case of ADR 1341 and to 6.1e-13 on a second mesh and Reynolds number, laminar and with k-omega SST (limit 1e-8); without it 2.8e-4 and 1.7e-3. A rotor that stops and starts agrees too. This holds with the convection schemes upwind, central and blended. With the others, the default linear_upwind among them (2.8e-3), the full viscous stress, the consistent correctors or the seam's default diffusivity it does not; the key is allowed there and the new warning SV304 names the setting, the value that keeps the promise and the size of the difference. keep_interface_flux and carry_interface_defect are measured (2.7e-4 to 2.9e-4) and refused beside it. A case without the key keeps its bits, its hash and its schema apart from the new key. Seven of seven mutations caught.

> Follow-up `sector-coupled-faces-gradient-schemes` (The convection schemes with a gradient on the coupled faces of a sector as on internal faces; after F-1293): Every limit not stated here is registered in the ADR before the run. An opt-in gives the periodic faces of a sector (side seams and wrap pairs) the convection scheme's own deferred correction, with the gradient and the far cell turned from the partner's side, in place of the central correction that convection.rs gives them now. With it and [mesh.sliding] sector_as_annulus = true, the sector equals the full annulus within 1e-8 of the rotor speed on the second set-up of ADR 1357 with linear_upwind and at least three of the other schemes that SV304 names, laminar, and with linear_upwind for k and omega too; SV304 is then silent for those schemes. The full viscous stress and the consistent correctors are diagnosed: the cause of their difference is named, or removed in the same way. Without the opt-in every bit stays.

> Follow-up `sector-wrap-pairs-old-defect` (The kept flux and the carried defect on the wrap pairs of a sliding sector; after F-1293, F-1289): Every limit not stated here is registered in the ADR before the run. The wrap pairs of a sliding sector get the old Rhie-Chow defect that the interface faces in the same place have on the full annulus, with keep_interface_flux and with carry_interface_defect, each switched on by its own key. With sector_as_annulus = true beside either key the sector equals the full annulus with the same key within 1e-8 of the rotor speed on the set-ups KC and KK of ADR 1357, laminar and with k_omega_sst, and the two refusals of ADR 1357 D4 are lifted; if it does not, the refusals stay and the measured difference and its cause are recorded. Without sector_as_annulus every bit stays.

The same entries are in `docs/roadmap/proposals/1357-F-1293.json`.

## Addendum 2 (2026-12-23): `due_for` of the flow test changed by F-1322

F-1322 ([ADR 1394](1394-f1322-registration-gradient-schemes-on-the-coupled-faces-of-a-sliding-sector.md)) gives the periodic faces the convection schemes with a gradient as on internal faces. `due_for` in `sector_as_annulus_flow_f1293.rs` therefore no longer expects `SV304` for `linear_upwind`, `quick` and the schemes of k and omega; it still does for the limited schemes of the velocity. The lead decided this, before the file was on main. The results above are those of the old treatment.
