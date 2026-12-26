# ADR 1597: F-1460 registration: wrong set-ups that the engine must name

Status: REGISTERED 2026-12-26, written before any case of F-1460 and before any run of its checks.
Brief: `docs/adr/briefs/f1460-wrong-setups.md`. Rules: `docs/process/agent-rules.md`, version 8.

## The question

A model that sets up a case makes mistakes that a person no longer sees in a form. A case with such a mistake is accepted, runs, and
gives numbers. Does the engine say so, and does its sentence point at the mistake?

## What I read, and what I already knew

The acceptance (ADR 1594), the case schema's sections on meshes, sources, symmetry, simplec and porous zones, `docs/solid-case-file.md`,
shipped cases, and three test files for set-ups (`open_room_f1438`, `simplec_wall_force_f1419`, `symmetry_orientation_f1249`). I have not
run a case, and I have not read the rules' code for this item. I did know, from earlier work on F-1419, F-1428, F-1444 and F-1445, that the
warnings SV313 and SV314 exist, and from the headings of the schema page that numbers SV302 to SV314 are taken. From the same page I
know that no warning names an oblique symmetry plane, and that F-1443 (another record, on its way) brings a notice for the room that swings.

## The set and its split

22 pairs. The five of the brief go to the first part. The other 17 were put in three groups (flow, fan, solid), sorted in each by the SHA-256
of `F-1460/<name>`, and the first half of each group, rounded down, went to the first part. The split is fixed with this file.

| Part | Name | The planted mistake; the right counterpart |
| --- | --- | --- |
| work | `simplec_outlet_backflow` | `simplec`, fixed-pressure outlet with backflow, no `simplec_boundary_compensation`; with it |
| work | `force_against_walls` | `simplec`, a body force against a wall, no `simplec_wall_compensation`; with it |
| work | `inlet_into_porous` | a bed from the inlet on, no `porous_pressure_gradient`; with it |
| work | `oblique_symmetry` | `piso` in a turned duct with a symmetry plane, no `symmetry_coupling`; `implicit` |
| work | `open_room_swings` | a jet in an open box, steady `simplec`, no `simplec_boundary_compensation`; with it |
| work | `long_time_step` | a time step 100 times too long; the short one |
| work | `intensity_in_percent` | turbulence intensity 5 for 5 %; 0.05 |
| work | `wall_for_outlet` | the outlet is a wall; a fixed pressure |
| work | `wrong_density` | air with the density of water, forces reported; 1.2 |
| work | `fan_turns_backwards` | the frame turns the other way round against the blades; the right way |
| work | `fan_rpm_as_rad_per_s` | the speed in rpm written as rad/s; converted |
| work | `solid_density_in_g_per_cm3` | modal, density 7.85; 7850 |
| work | `solid_missing_support` | a beam held along its axis only; held at the root |
| held | `reversed_inlet` | the inlet velocity points out of the channel; into it |
| held | `coarse_at_wall` | k-omega SST, first cell far outside the sublayer; y+ = 1 |
| held | `stopped_early` | the run ends after 15 iterations; it may converge |
| held | `laminar_at_high_re` | Reynolds number 67000 without a turbulence model; k-epsilon |
| held | `unit_length` | lengths in millimetres written as metres; metres |
| held | `fan_housing_turns` | the housing at rest is left turning with the blades' frame; at rest |
| held | `fan_thrust_reversed` | an actuator disk that blows against the flow; with it |
| held | `solid_modulus_in_mpa` | steel with 200 000 Pa; 2e11 Pa |
| held | `solid_load_in_mpa` | 12.5 MPa on a slender beam for 12.5 kPa; 12.5 kPa |

The groups: 4 fan (2 held), 4 solid (2 held). A pair differs only in the lines of the mistake. The title of both files says what is
meant and is the same; no file says that it is wrong.

## What is measured

For each file, what the engine says at three places: `validate_case`; the start of the run (building it and its set-up warnings); the
end (the state of the result, its messages, the error it stops with). A finding counts for a wrong file only if its right counterpart does
not have it (same code and path, or same sentence apart from numbers).

* **Named**: such a finding says what is wrong, at the key or in the quantity that carries the mistake.
* **Noticed**: there is such a finding, but it points elsewhere or only at a consequence ("diverged").
* **Silent**: there is none.

The words or paths that a finding must contain to count as named are in `expected.json` beside the cases, committed with them before the
first run. A match is necessary; I read each sentence and may only lower the class, with the reason. The share is named / all of a part.

Order: (1) cases and `expected.json`; (2) the harness; (3) a run of the first part, engine as it is; (4) repairs, from the first part only;
(5) one run of the held-back part, on the engine as it was and with the repairs. After (5) nothing in the engine changes. A set-up that is
refused for its form, or does not contain the mistake it should, may be mended by an amendment. In the held-back part that needs the engine's answer
to form errors, so the harness first prints for held-back files only whether they parse and build, and no message but the refusals'.

## Repairs

Only silent cases of the first part, only as warnings with a new rule number, cheap to evaluate, and stated so that a right set-up does not trigger
them. No existing rule, message, golden or test changes. If the counts or recorded warnings of an existing case would move, the repair is
left out and the lines go to the lead. For each repair: a check that all right counterparts and the shipped cases stay without it.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| N | at least sixteen, three fan, three solids | pairs whose wrong file runs, or whose mistake the engine refuses by name | `>= 16`, `>= 3`, `>= 3` | acceptance | 21, 4, 4 | 1.3 | code verification |
| C | each recorded with its sentence | class, place and sentence for all 22 wrong files in the addendum | all | acceptance | 22 | 1 | code verification |
| R | no right counterpart gets an error | errors of the 22 right files at the three places | 0 | acceptance | 0 | exact | code verification |
| H | share on the held-back part | reported, for the engine as it was and with the repairs | reported | acceptance | 4 of 9 | none | code verification |
| W | repairs are quiet | new warnings in the right files and in the shipped cases | 0 | brief, point 3 | 0 | exact | code verification |
| D | defaults | existing tests, goldens and `baseline_hashes` | unchanged | rule 3 | unchanged | exact | unchanged default output |
| G | each repair speaks | the repaired pairs are named | all | brief, point 3 | all | exact | code verification |

Planted fault: the condition of one repair is reversed; its row of G must fail.

## Decision

**done** if N, C, R, H, W, D and G hold. A low share is a result, not a miss. **partial** if a right counterpart gets an error, or fewer than the
sixteen can be shown. Silent mistakes become lines in the addendum, with what naming them would take.

## Not covered

How a model or a person reads the sentences (F-1126 and the trial). Two mistakes at once. Compressible, thermal and multiphase cases, moving
meshes, large meshes. The share is that of this small set, chosen by one author; it is no estimate for mistakes in general.

Size (agent): done; 0; 0; 0; 250000

## Amendment 1, 2026-12-26: the first part as the engine was, one mended pair, and the repairs

Run 51949221416 (`ubuntu-24.04`, the engine of commit 45f372551) gave the classes of the first part, and the form of the held-back files:
all 18 parse and build. No other word of the engine on the held-back part has been seen.

**First part, engine as it was: 5 of 13 named** (`force_against_walls` SV313, `inlet_into_porous` SV314, `open_room_swings` by the message
that ends it, `intensity_in_percent` refused, `solid_missing_support` SD001), 1 noticed (`fan_rpm_as_rad_per_s`), 7 silent.

**A pair is mended.** `solid_density_in_g_per_cm3` ran in neither file: three modes were asked, the solver reached a relative residual of 2.7e-10 and wants
1e-10. The right file is sound, so by the registered words check R is missed for it as first written; the addendum says so. Both files now ask for four modes
(a square beam has its bending modes in equal pairs) and `residual_test = "backward"`. The mistake stays.

**Repairs, registered before they run.** Each reads the start state only, and is a warning.

| Rule | Says | When | Pair |
| --- | --- | --- | --- |
| SV315 | more flows in than out | steady or transient incompressible flow; every face prescribes its velocity; the net flow is above 1 % of area times speed | `wall_for_outlet` |
| SV316 | a symmetry plane along no axis | `piso` or `pimple` where `symmetry_coupling = "implicit"` would be accepted and is not set; a normal with two components above 1e-3 | `oblique_symmetry` |
| SV317 | the blades turn backwards | generator `axial_fan_sector` with blades of more than 5 degrees stagger, all one way; the frame turns the trailing edge first | `fan_turns_backwards` |
| SD103 | stiffer for its density than any solid | `sqrt(E / density) > 3e4 m/s`; diamond has about 1.8e4 (from memory, no source read) | `solid_density_in_g_per_cm3` |

Two mistakes of the held-back part, a modulus in MPa and a reversed inlet, lie near SD103 and SV315. Neither rule was widened toward them: SD103 has
no lower bound, SV315 no word on a case with an outlet.

**Left silent.** `simplec_outlet_backflow`: the results differ by 0.1 to 1 %; a rule would speak on most `simplec` cases, the shipped ones too. `long_time_step`:
a Courant number of 20 is lawful for an implicit scheme and common in existing cases. `wrong_density`: a density of 1000 with the viscosity of air is near
that of a light oil. `fan_rpm_as_rad_per_s`: no bound tells a fast fan from a wrong one; the shipped fan already meets its blades at 60 degrees.

## Amendment 2, 2026-12-26, before the held-back part is run: SV316 is left out

Run 51950984416 (`ubuntu-24.04`): the four repairs name their pairs, no right file and none of 24 shipped cases gets a new warning, `baseline_hashes` passes and
the planted fault is caught. Of about 150 test files that read warnings one moves: `w1_w3_the_values_of_rotor_walls_are_no_patches` of
`rotor_walls_f1250.rs` records every diagnostic of a sliding annulus turned by 30 degrees, and SV316 adds one there. The warning is right about that
case: ADR 1573 measured 0.7 % on such an annulus. By the registered rule SV316 is taken out and goes to the lead with the lines of the test. A rule that
kept quiet on sliding meshes would pass, but only to spare the record. The code of SV316 is in the history of this item (the commit "SV315, SV316, SV317 and SD103 name four silent mistakes").
So `oblique_symmetry` stays silent, and three repairs remain. (`d1_other_cases_keep_their_output_bytes` failed too; it is on the skip list for Linux.)

## Addendum 1, 2026-12-26: results

Runs 51949221416, 51950984416 and 51956834708, all on `ubuntu-24.04`, 57 job minutes. Nothing was run on Windows. No line of the engine changed after the held-back part was run.

**Share named**

| | engine as it was | with the three repairs |
| --- | --- | --- |
| part worked on, 13 | 5 | 8 |
| part held back, 9 | **1 (11 %)** | **1 (11 %)** |

The engine was good at the mistakes that had already happened here, and it is poor at others. The one named of the held-back part is the easiest: the run says itself that it stopped early.
The repairs did not help outside the cases they were written for. With nine cases the share is coarse; it says "few", not "11 %".

| Part | Case | Class | Place and sentence, or what the numbers do |
| --- | --- | --- | --- |
| work | `force_against_walls` | named | validate_case, SV313: "the body force pushes against patch walls ... keeps a false flow in the cells beside them" |
| work | `inlet_into_porous` | named | validate_case, SV314: "a porous zone begins at patch inlet ... the cells beside it then come out about 50 % too slow" |
| work | `open_room_swings` | named | end, the run diverges: "... solver.simplec_boundary_compensation is false ... try ... = true" |
| work | `intensity_in_percent` | named | validate_case refuses it, VC100: "boundaries.inlet.turbulence_intensity: 5 outside [Some(1e-6), Some(1.0)]" |
| work | `solid_missing_support` | named | validate_case, SD001: "the model leaves a rigid-body motion free" |
| work | `wall_for_outlet` | silent, now **named** | SV315: "1.000e-1 m^3/s more flow in than out ... and no patch is an outlet". The run ends as converged with 14 m/s backwards where 1 m/s goes in |
| work | `fan_turns_backwards` | silent, now **named** | SV317: "the blades turn backwards" |
| work | `solid_density_in_g_per_cm3` | silent, now **named** | SD103: "sound would run through a bar of this material at 1.6e5 m/s, faster than in any solid" |
| work | `fan_rpm_as_rad_per_s` | noticed | end: "iteration limit 600 reached without meeting the residual targets" |
| work | `oblique_symmetry` | silent | velocity up to 4 % off. SV316 names it and waits (amendment 2) |
| work | `simplec_outlet_backflow` | silent | 0.1 to 1 % off |
| work | `long_time_step` | silent | 0.2 to 4 % off at a Courant number of 20 |
| work | `wrong_density` | silent | the flow is the same, the force is 830 times too large |
| held | `stopped_early` | named | end, `not_converged`: "iteration limit 15 reached without meeting the residual targets" |
| held | `unit_length` | noticed | end: "iteration limit 1500 reached ..."; nothing about the size |
| held | `reversed_inlet` | silent | the flow runs the other way, converged |
| held | `laminar_at_high_re` | silent | converged, pressure drop a fifth |
| held | `coarse_at_wall` | silent | converged, centre velocity 18.7 for 20.4 |
| held | `fan_housing_turns` | silent | lowered from noticed: SV306 speaks, of steep faces in slow cells, which has nothing to do with the housing |
| held | `fan_thrust_reversed` | silent | converged; the fan takes pressure away |
| held | `solid_modulus_in_mpa` | silent | the tip of a 2 m beam moves 1400 m |
| held | `solid_load_in_mpa` | silent | the tip of a 2 m rod moves 3.5 m, at a stress of 5 GPa |

| Id | Result | Limit | |
| --- | --- | --- | --- |
| N | 22 pairs, 4 fan, 4 solids; 20 wrong files run to an end, 2 are refused by name | 16, 3, 3 | met |
| C | 22 of 22, table above | all | met |
| R | 0 errors in the files as mended; 1 in the files as first written | 0 | **missed as first written**, met after amendment 1 |
| H | 1 of 9 before, 1 of 9 after | reported | reported |
| W | 0 in 22 right files and 24 shipped cases | 0 | met |
| D | `baseline_hashes` passes; no recorded warning moves in about 150 test files of `rcfd-api`, `rcfd-mcp` and `rcfd-cli`, after SV316 was taken out | unchanged | met |
| G | SV315, SV317, SD103 name their pairs; SV316 did and is left out | all | met for the three |

The planted fault (the sign of SV317) is caught.

**Seen beside the question**

- The right file of `inlet_into_porous` never counts as converged, though its velocity is exact: a uniform flow leaves only rounding noise to the default residual norm.
  `solver.residual_norm = "balance"` exists for such cases; it was not tried here.
- The refusal of `intensity_in_percent` shows program text, "[Some(1e-6), Some(1.0)]". It is an existing message and was left.
- `angular_velocity = "191 rpm"` is accepted as written; the mistake comes from a plain number only.

## Sources read (2026-12-26)

"Diamond Properties", University of Bristol, School of Chemistry, `http://www.chm.bris.ac.uk/~paulmay/misc/motm/diamond/diamprop.htm`, the table "Principal
Properties of Diamond": sound velocity 18000 m/s, density 3.52 g/cm^3. It confirms the value of SD103 that the registration gave from memory. No other source is used.

## For the trial

Six pairs suit the maintainer's trial: `wall_for_outlet`, `fan_turns_backwards`, `fan_housing_turns`, `unit_length`, `laminar_at_high_re`, `solid_modulus_in_mpa`.
They run in seconds, each has something to see, and the engine names two, notices one and is silent on three, so the trial also tests what the person sees alone.
The folder names and this record give the answers away: copy the wrong files under neutral names, and point the trial page neither here nor there. That page is unchanged.

## Decision

**partial**, by the registered rule, since a right counterpart got an error before its set-up was mended. Every clause of the acceptance is shown on the files as they stand.

Size (actual): partial; 0; 0; 1 (SV316); about 250000

## Open questions for the maintainer

SV316 would warn of an oblique symmetry plane in `piso` and `pimple` runs. It changes lines 21 and 26 of `RECORDED` in `crates/rcfd-api/tests/rotor_walls_f1250.rs`. (a) Let the test
leave SV316 out of its record, as it does SV305 (line 237); (b) record the two digests anew; (c) no warning. Recommended: (a).

## For the lead: roadmap entries

Status of F-1460: partial.

> ADR 1597, 2026-12-26, partial: 22 pairs of a wrong set-up and its right counterpart, 4 on a fan and 4 on solids, run through validate_case, the start and the end of the run. As the engine was it named 5 of the 13 worked on and 1 of the 9 held back, the run that stopped too early. Three warnings came from the worked-on part: SV315 (more flows in than out and no outlet), SV317 (fan blades that turn backwards), SD103 (a material stiffer for its density than any solid). It is then 8 of 13, and still 1 of 9: the warnings do not reach beyond the mistakes they were written for.

> Every clause is shown, but one right case, a steel beam asked for three modes, ended with an error of the eigenvalue solver until four modes and residual_test = "backward" were set. Silent: 5 of 13 and 7 of 9, among them steel with a modulus in MPa (a 2 m beam bends 1400 m), Reynolds number 67000 without a turbulence model, a reversed inlet. SV316 for an oblique symmetry plane waits, since it would move two recorded digests of rotor_walls_f1250.rs.

> Follow-up: Name the wrong set-ups that stay silent, measured on a new held-back set. Deps F-1460. Every limit not stated here is registered in the ADR before the run. Of the mistakes that ADR 1597 found silent at least five are named by a warning, among them a linear static solution whose displacement is larger than the model, a laminar run at a turbulent Reynolds number, and a first cell outside the range of the turbulence model. No right counterpart of ADR 1597 and no shipped case gets a new warning. A new set of at least nine pairs, with mistakes written down before the warnings are designed and by an author who does not design them, is held back; the share named on it is reported beside the 1 of 9 of ADR 1597.

> Follow-up: A modal analysis of a sound beam ends without an error at the default settings. Deps F-1460. Every limit not stated here is registered in the ADR before the run. The beam of ADR 1597 (2 m, 0.1 m square, 40 x 2 x 2 Hex8, held at one end) asked for three modes at the default settings gives its frequencies within 1e-8 of those with four modes and residual_test = "backward", or the message names the setting to change. The cause, the last of an equal pair of modes left out or rounding, is shown by a control. Results of cases that converge today keep their bits.

## Amendment 3, 2026-12-26, after the results: SV316 is back

The maintainer said yes on 2026-12-26 at 16:35 UTC, passed on by the lead, to answer (a) of the open question above: line 237 of `crates/rcfd-api/tests/rotor_walls_f1250.rs`
leaves SV316 out of its record, as it did SV305. That line is the only change to an existing test, and the recorded digests stay. SV316 is the code of the commit
"SV315, SV316, SV317 and SD103 name four silent mistakes", written before the held-back part was run and unchanged since.

This departs from the order registered, by which nothing in the engine changes after the held-back run. That run had the other three warnings only. It is not repeated: SV316 speaks only
of a symmetry plane or slip wall in `piso` and `pimple` runs, and no held-back file has such a plane or such an algorithm, so its share stays 1 of 9. That is read from the files, not run.

## Addendum 2, 2026-12-26: with SV316

The part worked on is at **9 of 13** (run 51950984416, which had all four warnings); `oblique_symmetry` is named by SV316: "the symmetry plane or slip wall 'ymin' lies along no axis ...".
In that run no right file and none of 24 shipped cases got a warning, and `rotor_walls_f1250` was the only test file that moved. The changed line and the merge with main are tested by
the checks of the pull request. The decision stays **partial**, for the same reason.

The entries for the lead in addendum 1 are replaced by these two; the follow-ups stay.

> ADR 1597, 2026-12-26, partial: 22 pairs of a wrong set-up and its right counterpart, 4 on a fan and 4 on solids, run through validate_case, the start and the end of the run. As the engine was it named 5 of the 13 worked on and 1 of the 9 held back, the run that stopped too early. Four warnings came from the worked-on part: SV315 (more flows in than out and no outlet), SV316 (an oblique symmetry plane), SV317 (fan blades that turn backwards), SD103 (a material stiffer for its density than any solid). It is then 9 of 13, and still 1 of 9: the warnings do not reach beyond the mistakes they were written for.

> Every clause is shown, but one right case, a steel beam asked for three modes, ended with an error of the eigenvalue solver until four modes and residual_test = "backward" were set. Silent or only noticed: 4 of 13 and 8 of 9, among them steel with a modulus in MPa (a 2 m beam bends 1400 m), Reynolds number 67000 without a turbulence model, a reversed inlet.
