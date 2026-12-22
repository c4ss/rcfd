# ADR 1308: F-1047 registration: the case key of BDF2 on the sliding mesh, and one clean run of ADR 1286's checks

Status: **REGISTERED 2026-12-22, written before any code of this registration and before any run of its checks.** Results go in addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1047-f1048-case-keys.md` ([the brief](briefs/f1047-f1048-case-keys.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1047-f1048-case-keys` at d64ac466c, on
F-1262's 312cd9ad5. Scratch folder `E:/projects/cfd/w49i-work/f1047-f1048-case-keys-scratch`. Part 2 (F-1048, F-1259) is ADR 1309.

Size (agent): partial; 0; 0; 1; 600000

(Expected partial: two existing test rows that no answer names stand in the way of the key, see "Held".)

## Why

[ADR 1286](1286-f1047-registration-bdf2-on-the-sliding-mesh.md) gave BDF2 on `[mesh.sliding]` to the library, not to the case file, and two of its rows
held only after an amendment. The maintainer answered on 2026-12-22 (decision 16, quoted in the brief): "remove the bdf2 entry of
`crates/rcfd-api/tests/sliding_case_f303.rs:672`; then one clean re-run closes F-1047."

## What was read

The brief, AGENTS.md and the rules, whole; ADR 1286, 1295 and 1304; `sim/sliding.rs`, `sim/sliding_turb.rs`, `sim/sliding_deforming.rs`, the
switch `set_sliding_time_scheme` and the construction in `sim.rs`, `timectl.rs`, `features.rs`, `rules.rs`, `rules/feature_registry.json`; every existing test that names `bdf2`
together with a sliding mesh. Nothing was built or run.

## Held: two existing test rows besides the one of decision 16

By reading, three existing rows ask that the key is refused:

1. `sliding_case_f303.rs:672`: decision 16 removes it.
2. `feature_registry_f1111.rs:494-501`, the seed row `sl_time_scheme` (Z2, Z2b): the annulus at constant speed with `pimple` and `bdf2` must be refused.
3. `sliding_bdf2_f1047.rs` (rcfd-api), R1, the row `("the case key", ...)`: a laminar annulus with a prescribed speed and `bdf2` must be refused.

Rows 2 and 3 are exactly the combination that the acceptance wants to run, so no design keeps them. Decision 16 does not name them. Therefore the key, its registry
condition, its texts, its tests and the edit of row 1 are written and run on a scratch copy, with rows 2 and 3 edited there as proposed below, and kept as a patch in
the scratch folder. **They come onto the branch only if the maintainer's answer arrives.** The edit of row 1 alone would only weaken a test, so it waits for
the key.

## Design

**D1. The key is the switch.** `new_sliding` builds the run as today and then, with `solver.time_scheme = "bdf2"`, calls
`Simulation::set_sliding_time_scheme(Bdf2)`. So the case run is the library run by construction, and whatever the switch refuses is refused at
`solver.time_scheme`. Nothing in rcfd-fv or rcfd-turb changes.

**D2. The static check** (`rcfd validate`, before any mesh) refuses at `solver.time_scheme`: every scheme but `euler` and `bdf2`, as today and in today's words; and
`bdf2` with what ADR 1286 lists and the settings can show: the planar slider, deforming rotor walls, turning walls (those on the shaft are a part of
them), a radial inlet, consistent correctors, and a motion with an `angle_expression`. The step doubling, the adaptive corrector count and the
fractional step are refused for every sliding run at their own keys already, and stay so.

**D3. The registry condition** `sl_time_scheme` states D2 in the same terms; the number of conditions stays (Z1 fixes it). Its language cannot follow the name in
`mesh.sliding.motion` to that motion's settings. Both the check and the condition therefore refuse `bdf2` when a motion is named and **any** motion of
the case has an `angle_expression`. This refuses one case more than ADR 1286 (a constant-speed motion on the pair beside an expression motion elsewhere). Taken on the maintainer's
standing instruction of 2026-11-11 (take the recommendation).

**D4. Bits.** A case with `euler` takes the calls it took. No default changes: the combination was refused.

**D5. The lag check** (`n_correctors = 1`) starts its one estimate at step 2 with the key, as for every BDF2 case, and at step 1 with the switch. It only
warns or stops, and the cases of K have the default corrector count, which makes no estimate.

## Checks

First the re-run: every check of ADR 1286 with its set-up as corrected by its amendments, its limits unchanged, once, from a target folder of its own. **No row is blind**: the
values below were measured in ADR 1286 and, for SST, moved in the last digits by ADR 1304. Estimate and margin are taken from them.

| Id (ADR 1286) | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| U1 velocity of the uniform flow: annulus, 3-D annulus, 3-D sector | `<= 1e-10` | acceptance | 1.5e-14 | 6e3 | code verification |
| U2 pressure, the same | `<= 1e-10` | acceptance | 8.1e-14 | 1e3 | code verification |
| U3 three-level volume balance | `<= 1e-12` | tolerances row 2 | 3.0e-14 | 33 | code verification |
| U4 the projected oldest flux | `<= 1e-10` | acceptance; tolerances row 6 | 3.5e-15 | 3e4 | code verification |
| U5 the mesh flux of the rotor's faces | `<= 1e-12` | tolerances row 2 | 2.1e-14 | 48 | code verification |
| O1 BDF2, `e(4q)/e(2q)` | `>= 3.5` | acceptance | 3.94 | 1.13 | solution verification |
| O2 the same with Euler | recorded | acceptance | 2.32 | none | solution verification |
| O3 error of BDF2 over Euler's | `< 1` | ADR 1286 | 0.058 | 17 | solution verification |
| S1 with SST: ratios of velocity, k, omega, both schemes | reported, finite | acceptance | 3.970, 3.717, 4.263 | none | solution verification |
| F1 decaying k and omega | `<= 1e-5` relative | ADR 1286 (tolerances row 3, tightened) | 1.0e-6 | 10 | code verification |
| V1 the first step, from the start and after three Euler steps, without and with SST | equal bits | tolerances row 1 | equal | exact | code verification |
| W1 pressure gradient of the turning wall | `<= 1e-9` relative | tolerances row 3 | 2.5e-12 | 400 | code verification |
| I1; I2; I3; I4 | equal; equal, 2 iterations; equal; differs | ADR 1286 | the same | exact | code verification |
| R1 refusals of the library | refused | ADR 1286 | refused | exact | code verification |
| R2 `sliding_interface_f250`, `sliding_periodic_f304`, `ale_bdf2_f345`, `sliding_case_f303` | 0 failed | ADR 1286 | 0 failed | exact | unchanged default output |
| B1 `motion_mesh_bits_f1065`, `sliding_interface_f250_records`, `baseline_hashes` | 0 failed | acceptance; rule 3 | 0 failed | exact | unchanged default output |
| X0 `--lib` of rcfd-fv, rcfd-turb, rcfd-api; `sliding_reimaging_f704`, `sliding_coincidence_f710`, `sliding_periodic_coupled_f721`, `sliding_threshold_scale_f724`, `sliding_sst_f1046`, `sliding_sector_case_f711`, `solved_rotation_implicit_sst_f1067`, `docs_site` | 0 failed | rules 3 and 7 | 0 failed | exact | unchanged default output |

Then the key, in `crates/rcfd-api/tests/sliding_bdf2_case_f1047.rs`, once, on the scratch copy (on the branch after an answer):

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| K1 | the case with `bdf2` against the case with `euler` stepped with `set_sliding_time_scheme(Bdf2)`, 10 steps: velocity, pressure, flux, points; with SST k, omega, nu_t, face viscosity; the motion. Annulus laminar `piso`, annulus laminar `pimple`, annulus SST `pimple` with a prescribed motion, annulus SST with a solved motion explicit and sub-iterated, sector laminar `pimple`, sector SST | equal bits, each | the brief; tolerances row 1 | equal | exact | code verification |
| K2 | the same cases against the `euler` case unswitched: velocity, pressure, flux | differ | negative control of K1 | differ | exact | code verification |
| K3 | `bdf2_bounded`, and `bdf2` with each of: the planar slider, deforming walls, a turning wall, a shaft wall, a radial inlet, consistent correctors, an angle expression | refused at `solver.time_scheme`; the same case with `euler` has no diagnostic there | acceptance of ADR 1286's list; the brief | refused | exact | code verification |
| K4 | `bdf2` with step doubling, the adaptive count, the fractional step | refused at `solver.error_tolerance`, `solver.corrector_control`, `solver.time_advance` | the brief | refused | exact | code verification |
| K5 | the registry condition `sl_time_scheme` on every case of K1 and K3 | fires exactly where the static check refuses | the brief | agrees | exact | code verification |
| K6 | on the copy, with rows 1 to 3 edited: `sliding_case_f303`, `feature_registry_f1111`, `sliding_bdf2_f1047` (rcfd-api), and unedited `feature_registry_f1109`, `sliding_deforming_case_f1044`, `sliding_named_interface_f1031`, `sliding_planar_case_f729` (rcfd-cli), `case_hashes_w48u`, `case_schema_page`, `baseline_hashes`, `motion_mesh_bits_f1065`, `--lib` of rcfd-api | 0 failed | rules 3 and 7 | 0 failed | exact | unchanged default output |

### Mutations

In copies with a target folder of their own.

- MV1 to MV8 of ADR 1286, as run last there: caught by U5; U3; U4; V1 (flow) and V1 (SST); I2; F1; W1; I3.
- MK1 `new_sliding` does not call the switch: K1. Goes with the patch as `sliding_bdf2_case_f1047.mutation.patch`.
- MK2 the static check leaves out the radial inlet: K5.
- MK3 the registry condition leaves out the consistent correctors: K5.

## Decision rule

Every row with a limit of the re-run met in the one run, and MV1 to MV8 caught: the amended rows of ADR 1286 stand on a clean run. With that, all of K met and MK1 to MK3 caught, and **the
key on the branch**, F-1047 is **done**. If the key stays held for want of an answer it is **partial**, its gap the two test rows alone. A row that misses is recorded with its limit
and becomes an ignored `*_known_miss` test, and the item is partial.

## What is not covered

What ADR 1286 lists; BDF2 from the case file on a named pair of a mesh file, which takes the same path after the mesh is read; the divergence at a high eddy
viscosity found by ADR 1304, amendment 2.

## Open questions for the maintainer

May these two existing test rows change, so that the key can be accepted as decision 16 intends?

1. `crates/rcfd-api/tests/feature_registry_f1111.rs:494-501`, `sl_time_scheme`: (a) its firing side takes `"bdf2_bounded"`, which stays refused: recommended; (b) not: the key stays refused.
2. `crates/rcfd-api/tests/sliding_bdf2_f1047.rs`, R1, the row `("the case key", solver("time_scheme = \"bdf2\""))`: (a) remove it: recommended; (b) not: the key stays refused.

## Amendment 1 (2026-12-22, after the re-run on 7a704ce40 and the run of K on the scratch copy, before the code on the branch and the run on it)

1. **The answer has arrived.** The maintainer approved on 2026-12-22 (second list, 5, as the lead relayed it: "i approve all six changes") the edits asked for above: `sl_time_scheme` takes
   `"bdf2_bounded"`, and the row "the case key" of R1 goes. The key comes onto the branch, with the edit of decision 16; each edit is a commit of its own.
2. **One more existing test broke on the copy**, which the reading above had not found: the row `BASE_SCHEMA` of D1 in `sliding_deforming_case_f1044.rs`, a digest of the whole schema with its
   texts. **K6 missed in the run on the copy** for this row alone. The maintainer approved its removal (second list, 6); it came with the merge of `approved-1222b`.
3. **The runs to come**, once, on the head that holds the merge, the key and the edits: the whole re-run of ADR 1286's table again, since the merge changes the fluid load of moving walls
   (F-1246, ADR 1305), and K1 to K6. All limits are unchanged. X0 then runs the two test files edited here in their edited form. K's rows K1 to K5 were all met on the copy, so they are not blind. The text of the schema of `mesh.sliding` says
   what runs.

## Addendum 1: results (2026-12-22)

The whole table was run twice, each run once and complete: on 7a704ce40, before the key and the merge, and on 72ec3f671, with both keys and the approved test edits. The re-run rows are equal in both.

| Row | Limit | Measured on 72ec3f671 | Met |
| --- | --- | --- | --- |
| U1 annulus, 3-D annulus, 3-D sector | `<= 1e-10` | 1.46e-14, 1.45e-14, 8.90e-15 | yes |
| U2 | `<= 1e-10` | 7.61e-14, 8.13e-14, 2.40e-14 | yes |
| U3 | `<= 1e-12` | 3.00e-14, 1.55e-14, 1.87e-14 | yes |
| U4 | `<= 1e-10` | 3.48e-15, 2.88e-15, 1.98e-15 | yes |
| U5 | `<= 1e-12` | 2.08e-14, 1.67e-14, 1.36e-14 | yes |
| O1; O3 | `>= 3.5`; `< 1` | 3.941; 0.058 | yes |
| O2 | recorded | 2.320 | recorded |
| S1 velocity, k, omega | reported | BDF2 3.970, 3.717, 4.263; Euler 2.321, 2.317, 2.331 | reported |
| F1 k, omega | `<= 1e-5` | 1.040e-6, 7.881e-7 | yes |
| V1 | equal bits | equal | yes |
| W1 | `<= 1e-9` | 2.48e-12, 2.14e-12 | yes |
| I1 to I4; R1 | as registered | as registered; refused | yes |
| R2, B1, X0 | 0 failed | 0 failed | yes |
| K1 | equal bits | equal in the seven cases | yes |
| K2 | differ | velocity, pressure and flux differ in each | yes |
| K3, K4 | refused at the key | refused | yes |
| K5 | agrees | agrees | yes |
| K6 | 0 failed | 0 failed | yes |

Beside the registered rows: `sst_true_seams_f1252` with its former known miss, `sst_bdf2_decay_f1262` (both in rcfd-turb and rcfd-api) and `wall_velocity_stress_f1246`: 0 failed.

**Mutations.** MV1 to MV8 caught by the rows named above, MK1 by K1, MK2 and MK3 by K5. They ran on copies of the head before the merge. The committed patch (MK1) was asked again on the final head: K1 fails.

**Deviations.** K6 missed on the scratch copy for the schema digest (amendment 1) and is met on the head, where the approved edit removed the digest.

Size (actual): done; 0; 0; 1; 600000

**Decision.** Every row met, every mutation caught, the key in: **F-1047 is done.**

### For the lead: roadmap entries

> status: done

> ADR 1308, 2026-12-22, done: solver.time_scheme = "bdf2" runs with [mesh.sliding] from the case file and gives the bits of Simulation::set_sliding_time_scheme in seven cases (annulus and sector, laminar and k-omega SST, prescribed, solved and sub-iterated motion). One clean run of every check of ADR 1286 with unchanged limits: uniform flow uniform to 1.5e-14 in velocity and 8.1e-14 in pressure (1e-10), time error ratio 3.94 when the step halves (at least 3.5; Euler 2.32), with SST 3.97, Euler sliding runs keep their bits. Refused at the key with BDF2: planar slider, deforming, turning and shaft walls, radial inlet, consistent correctors, a named motion where any motion has an angle_expression.

The same entries are in `docs/roadmap/proposals/1308-F-1047.json`.
