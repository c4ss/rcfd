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
