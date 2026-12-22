# ADR 1309: F-1048 and F-1259 registration: k-omega SST with `[dynamic_mesh]` in the case file, and one clean run of ADR 1295's checks

Status: **REGISTERED 2026-12-22, written before any code of this registration and before any run of its checks.** Results go in addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1047-f1048-case-keys.md` ([the brief](briefs/f1047-f1048-case-keys.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1047-f1048-case-keys`, after the registration of part 1
([ADR 1308](1308-f1047-registration-case-key-of-bdf2-on-the-sliding-mesh.md)). Scratch folder `E:/projects/cfd/w49i-work/f1047-f1048-case-keys-scratch`.

Size (agent): partial; 0; 0; 1; 600000

(Expected: F-1048 done, F-1259 partial, because one existing test that no answer names stands in the way of the key, see "Held".)

## Why

[ADR 1295](1295-f1048-registration-sst-on-the-deforming-mesh-and-rotor.md) runs k-omega SST on a moving mesh by a library call; the case file refuses it, and the api rows held only after two
amendments. The maintainer answered on 2026-12-22 (decision 17, quoted in the brief): "the seed row `dm_turbulence` of
`crates/rcfd-api/tests/feature_registry_f1111.rs:112-119` uses `k_epsilon`; the refusal, the registry condition and the schema text except SST."

## What was read

The sources of ADR 1308, and `dynmesh.rs`, `sim/dynmesh_turb.rs`, `turb.rs` (the scope of the models by algorithm), the step in `sim.rs`; every existing test that names a dynamic mesh together with a
turbulence model. Nothing was built or run.

## Held: one existing test besides the row of decision 17

`crates/rcfd-api/tests/sst_dynamic_mesh_f1048.rs:302-306`, in `e_refusals_of_the_call`: the block "the case file still refuses the combination" asks that `[dynamic_mesh]` (prescribed, smoothing,
`pimple`) with `k_omega_sst` is refused. That is the combination the acceptance wants to run, and decision 17 does not name the test. As in ADR 1308, the key with its condition, texts and tests,
the edit of `dm_turbulence` and the proposed edit of this block are run on a scratch copy and kept as a patch; **they come onto the branch only if the maintainer's answer arrives.**

## Design

**D1. What is accepted.** `turbulence.model = k_omega_sst` with `dynamic_mesh.enabled`, `solver.algorithm` `piso` or `pimple`, `motion = "prescribed"`, `deformation` `rigid` or `smoothing`, and no solved
motion. Everything else keeps today's refusal at `dynamic_mesh.enabled`: six-DOF, solved motions, layering, remeshing, every other model. `solver.time_scheme` other than `euler` keeps its own.

**D2. `piso`.** `turb.rs` refuses SST with `piso` except on the sliding mesh. The exception takes D1's cases too; the step is `pimple` with one outer iteration (ADR 1273 D5). The registry condition `tu_sst` says the same.

**D3. The step** is the one of `set_dynamic_mesh_of`: `Simulation::new` makes the dynamic mesh and the turbulence state, and the step lends the state whenever there is one. No solver code changes.

**D4. The registry condition** `dm_turbulence` states D1; the number of conditions stays. The condition language cannot follow the name in `dynamic_mesh.region_motion` to that motion's kind, so
check and condition refuse SST when a region motion is named and **any** motion of the case is solved. This refuses one case more than the library call (a prescribed region motion beside an unused solved
one). Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

**D5. Texts.** The schema text of `dynamic_mesh` says that `k_omega_sst` runs with a prescribed motion; the refusal names what is available.

**D6. Bits.** A case without the combination takes the calls it took; the combination was refused.

## Checks

First the re-run: every check of ADR 1295 with its set-up as corrected by its amendments, its limits unchanged, once. **No row is blind**; the estimates are the values of ADR 1295.

| Id (ADR 1295) | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| F1 uniformity of k and omega, four deformations | `<= 1e-10` | acceptance of F-1048 | 1.9e-15 | 5e4 | code verification |
| F2 against the mesh at rest | `<= 1e-12` | acceptance | 1.7e-15 | 600 | code verification |
| F3 against the closed form | `<= 5e-3` | ADR 1295 (first-order error of the step) | 6.6e-4 | 8 | code verification |
| FC1, FC2 the same under the composed motion | `<= 1e-10`, `<= 1e-12` | acceptance | 6.0e-14, 7.5e-15 | 1e3, 130 | code verification |
| FC3 volume balance | `<= 1e-12` | ADR 1290 G1 | 1.7e-14 | 59 | code verification |
| FC4 wall distance; its change | `<= 1e-12` m; `>= 0.01` m | tolerances row 2 | 0; 0.102 | exact; 10 | code verification |
| C1 wall force of the channel with moving interior points | `<= 1e-2` | acceptance (handed to ADR 1295) | 2.7e-3 | 3.7 | code verification |
| C2 the worst wall face | `<= 3e-2` | ADR 1295 | 9.0e-3 | 3.3 | code verification |
| B1 volume balance of the breathing cylinder | `<= 1e-12` | acceptance; ADR 1290 G1 | 2.2e-14 | 45 | code verification |
| B2 k flux balance; k, omega positive | `<= 1e-10` | ADR 1273 C1 | 8e-16 | 1e5 | code verification |
| B3 | recorded | none | 9.2e-3 | none | code verification |
| Z zero displacement is the sliding join | equal bits | ADR 1290 Z1 | equal | exact | code verification |
| K rotor at rest, kept flux | `<= 1e-12` | ADR 1292 Z | 0 | exact | code verification |
| AG the channel that translates, four cases | `<= 1e-9` | ADR 0033 G3 | 6.5e-13 | 1.5e3 | code verification |
| AS the wall that moves with smoothing: wall distance; its change | `<= 1e-12` m; `>= 0.1` m | FC4 | 0; 0.141 | exact; 1.4 | code verification |
| FZ | recorded | none | 2.75e-2 N/m | none | code verification |
| E the refusals, library and api | all refused | ADR 1295 D4 to D6 | refused | exact | code verification |
| X unedited: rcfd-fv `ale_gcl`, `ale_flows`, `mesh_smoothing`, `sliding_deforming_f1043`, `sliding_deforming_rest_f1043`, `sliding_keep_flux_f1251`; rcfd-turb `f286_transient_sst`, `sliding_bdf2_sst_f1047`; rcfd-api `dynamic_mesh`, `f286_transient_sst`, `f286_default_bits`, `motion_mesh_bits_f1065`, `sliding_sst_f1046`, `sliding_keep_flux_f1251`, `feature_registry_f1111`, `baseline_hashes`; `--lib` of the three; `docs_site` | 0 failed | rules 3 and 7 | 0 failed | exact | unchanged default output |

Then the key, in `crates/rcfd-api/tests/sst_dynamic_mesh_case_f1259.rs`, once, on the scratch copy (on the branch after an answer):

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| P1 | the channel of ADR 1295 A from the case file against the run of `set_dynamic_mesh_of`, 10 steps: velocity, pressure, flux, points, face viscosity, k, omega, nu_t, wall distance. Rigid translation and smoothing, each with `piso` and with `pimple` (2 outer), and a prescribed `region_motion` with `pimple` | equal bits, each | acceptance of F-1259; tolerances row 1 | equal | exact | code verification |
| P2 | the same cases against the SST case at rest: velocity, omega | differ | negative control of P1 | differ | exact | code verification |
| P3 | SST with a six-DOF body, a solved region motion, layering; k-epsilon, Spalart-Allmaras, WALE and mixing length with the prescribed motion | refused at `dynamic_mesh.enabled`, "a turbulence model" | acceptance | refused | exact | code verification |
| P4 | SST and the prescribed motion with `bdf2`; SST with `piso` and no dynamic mesh | refused at `dynamic_mesh.enabled`; at `turbulence.model` | the brief; ADR 0199 | refused | exact | code verification |
| P5 | the registry conditions `dm_turbulence` and `tu_sst` on every case of P1, P3 and P4 | fire exactly where the static check refuses | acceptance | agrees | exact | code verification |
| P6 | on the copy, with the two edits: `feature_registry_f1111`, `sst_dynamic_mesh_f1048`, and unedited `feature_registry_f1109`, `feature_registry_f1110`, `dynamic_mesh`, `f286_transient_sst`, `f294_transient_keps_sa`, `f300_transient_rans`, `region_motion_f1070`, `sliding_deforming_case_f1044`, `case_hashes_w48u`, `case_schema_page`, `baseline_hashes`, `--lib` of rcfd-api; rcfd-mcp `validate_case_feature_rules_f1116`, `list_features_f1075` | 0 failed | acceptance ("a case without the combination keeps its bits"); rules 3 and 7 | 0 failed | exact | unchanged default output |

### Mutations

In copies with a target folder of their own.

- MU1 to MU6 of ADR 1295: caught by F2; F2 or FC1; F2; FC4 and AS; AG; E and `r1_refusals_by_name`.
- MP1 the step of the case run does not lend the state: P1. This is MU5's line; it is asked here of the case file.
- MP2 the check accepts a solved region motion: P3. Goes with the patch as `sst_dynamic_mesh_case_f1259.mutation.patch`.
- MP3 the registry condition accepts layering: P5.

## Decision rule

Every row with a limit of the re-run met in the one run, and MU1 to MU6 caught: ADR 1295 stands on a clean run and **F-1048 is done**; its clause "lifting the refusal of dynmesh.rs" is the subject of F-1259, to which
the lead split it. All of P met, MP1 to MP3 caught, and **the key on the branch**: **F-1259 is done**. If the key stays held for want of an answer, F-1259 is **partial**, and whether F-1048 may close
before it is the lead's to say. A row that misses is recorded with its limit and becomes an ignored `*_known_miss` test, and its item is partial.

## What is not covered

What ADR 1295 lists, without the case key; SST with `[dynamic_mesh.wall_displacement]` on the sliding mesh, which stays refused at `turbulence.model`; the fluid load of a moving wall with SST.

## Open question for the maintainer

May the block `crates/rcfd-api/tests/sst_dynamic_mesh_f1048.rs:302-306` ("the case file still refuses the combination") be removed? (a) Yes: recommended, and the only way to the acceptance of F-1259. (b) No: the case file
keeps the refusal.

## Amendment 1 (2026-12-22, after the re-run on 7a704ce40 and the run of P on the scratch copy, before the code on the branch and the run on it)

1. **The answer has arrived.** The maintainer approved on 2026-12-22 (second list, 5, as the lead relayed it: "i approve all six changes") the removal of the block "the case file" of E in
   `sst_dynamic_mesh_f1048.rs` (lines 303 to 306; "302-306" above is off by one). The key comes onto the branch with it and with the edit of decision 17, each edit a commit of its own.
2. **P6 missed in the run on the copy** for one row, the digest `BASE_SCHEMA` of `sliding_deforming_case_f1044.rs`, which the changed schema text breaks (ADR 1308, amendment 1). Its removal is approved (second list, 6) and
   came with the merge of `approved-1222b`.
3. **The runs to come**, once, on the head that holds the merge, the key and the edits: the whole re-run of ADR 1295's table again (the merge changes the fluid load of moving walls, F-1246) and P1 to P6. All limits are
   unchanged. P1 to P5 were all met on the copy, so they are not blind.

## Amendment 2 (2026-12-22, after MP1 on the scratch copy, before the row below has run)

1. **MP1 was not caught by P1.** The registration is wrong there: the run of the case file and the run of `set_dynamic_mesh_of` go through the same line of `Simulation::step`, so a step that does not lend the
   state is wrong in both by the same bits. P1 says that the key gives the library run; it cannot say that this run is right. That is AG's and AS's part, which start from the library call.
2. **One more row**, so that the case file has a check that does not share the line. It adds to the table and replaces nothing:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| P7 | AG from the case file: the channel that translates with its walls at -0.6, `piso` and `pimple` (2 outer), 20 steps, against the SST case at rest in the frame of the walls: velocity, pressure, k, omega, nu_t | `<= 1e-9`, relative | ADR 0033 G3, as AG | 7e-13 | 1.5e3 | code verification |

3. **MP1 is asked again**, of P7. The decision rule reads "all of P met, P7 included, MP1 to MP3 caught".

## Addendum 1: results (2026-12-22)

The re-run rows were run twice, each run once and complete: on 7a704ce40, before the key and the merge, and on 72ec3f671, with both keys and the approved test edits. The values are equal but for the recorded times.

| Row | Limit | Measured on 72ec3f671 | Met |
| --- | --- | --- | --- |
| F1; F2 | `<= 1e-10`; `<= 1e-12` | `<=` 1.86e-15; `<=` 1.70e-15 | yes |
| F3 | `<= 5e-3` | 6.26e-5, 6.61e-4 | yes |
| FC1; FC2; FC3 | `<= 1e-10`; `<= 1e-12`; `<= 1e-12` | 6.00e-14; 7.51e-15; 1.69e-14 | yes |
| FC4 | `<= 1e-12` m; `>= 0.01` m | 0; 0.102 m | yes |
| C1 | `<= 1e-2` | 2.74e-3 | yes |
| C2 | `<= 3e-2` | 8.95e-3 | yes |
| B1; B2 | `<= 1e-12`; `<= 1e-10` | 2.21e-14; 8.02e-16 | yes |
| B3 | recorded | 9.214e-3 | recorded |
| Z; K | equal bits; `<= 1e-12` | equal; 0 | yes |
| AG, four cases | `<= 1e-9` | worst 6.5e-13 | yes |
| AS | `<= 1e-12` m; `>= 0.1` m | 0; 0.141 m | yes |
| FZ | recorded | 2.752696e-2 N/m, largest nu_t 1.574342e-3 m2/s | recorded |
| E; X | refused; 0 failed | refused; 0 failed | yes |
| P1 | equal bits | equal in the five cases | yes |
| P2 | differ | velocity and omega differ in each | yes |
| P3, P4 | refused at the key | refused | yes |
| P5 | agrees | agrees | yes |
| P6 | 0 failed | 0 failed | yes |
| P7 (amendment 2) `piso`; `pimple` | `<= 1e-9` | 6.5e-13; 1.1e-13 | yes |

**Mutations.** MU1 to MU6 caught by the rows named above, MP2 by P3, MP3 by P5. **MP1 was not caught by its registered row P1**; P7 catches it (1.3e-1 in velocity, 4.0 in pressure). MU1 to MU6, MP2 and MP3 ran on
copies of the head before the merge; MP1 against P7 and the committed patch (MP2) ran on the final head, and both tests fail as they must.

**Deviations.**

1. P6 missed on the scratch copy for the schema digest (amendment 1) and is met on the head, where the approved edit removed the digest.
2. In the run on 72ec3f671 the test file of P1 to P5 and P7 did not compile: the print of P7 had an invalid format string. No row of it had been measured on the branch then. The print alone was corrected (8e2601bf4) and the file was run once.
   The other rows were not run again, since that commit changes nothing but this test file.

Size (actual): done; 0; 0; 1; 600000

**Decision.** Every row of the re-run met and MU1 to MU6 caught: **F-1048 is done.** All of P met, P7 included, MP1 to MP3 caught (MP1 by the row of amendment 2) and the key in: **F-1259 is done.**

### For the lead: roadmap entries

For F-1048:

> status: done

> ADR 1309, 2026-12-22, done: one clean run of every check of ADR 1295 with the corrected set-ups and unchanged limits. The free stream stays uniform to 1.9e-15 under the deformations of ADR 0033 G2 and to 6.0e-14 under the composed motion (1e-10) and equals the run at rest to 7.5e-15 (1e-12); the channel with moving interior points keeps its wall force within 2.7e-3 (1e-2); the breathing cylinder keeps its volume balance to 2.2e-14 (1e-12); a channel that translates with its mesh is the channel at rest to 6.5e-13 (1e-9). The case key is F-1259. Refused with SST: BDF2, six-DOF and solved motions, layering, remeshing.

For F-1259:

> status: done

> ADR 1309, 2026-12-22, done: [dynamic_mesh] with turbulence.model = "k_omega_sst" runs from the case file (prescribed motion, rigid or smoothing, piso or pimple) with the bits of Simulation::set_dynamic_mesh_of in five cases, and a channel that translates is the channel at rest to 6.5e-13 (1e-9). Six-DOF, solved motions, layering, BDF2 and the other turbulence models stay refused at their key, and the feature registry fires exactly where the check refuses.

The same entries are in `docs/roadmap/proposals/1309-F-1048.json` and `docs/roadmap/proposals/1309-F-1259.json`.
