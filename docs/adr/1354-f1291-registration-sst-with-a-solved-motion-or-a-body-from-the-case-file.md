# ADR 1354: F-1291 registration: k-omega SST with a solved motion or a six-DOF body from the case file

Status: **REGISTERED 2026-12-22, written before any code of F-1291 and before any run.** Results go in addenda at the end; nothing above them is
changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1291-sst-solved-motion-case.md` ([the brief](briefs/f1291-sst-solved-motion-case.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1291-sst-solved-motion-case` on top of the held branch
`f1260-lift-refusals`. Scratch folder `E:/projects/cfd/w49i-work/f1291-sst-solved-motion-case-scratch`.

Size (agent): partial; 0; 0; 1; 120000

(Expected partial until the edits under "Held" are answered.)

## Why

[ADR 1309](1309-f1048-registration-case-key-of-sst-on-a-dynamic-mesh.md) D1 lets a case file run k-omega SST on a dynamic mesh with a prescribed motion only, because the load of a body and of a solved motion left out the
turbulent wall shear. [ADR 1351](1351-f1260-registration-the-load-of-a-moving-wall-with-the-turbulent-wall-shear.md) closes that gap in the library, and its held branch lifts the refusal of `Simulation::set_dynamic_mesh_of`. The case file
is the rest.

## What was read

`dynmesh.rs` (check, `takes_sst`, schema), `sim/dynmesh_turb.rs`, `sim/sliding_turb.rs` (`piso_allowed`), `turb.rs`, `motions.rs` (the source of a region motion), `feature_registry.json`; ADR 1295, 1309, 1351; every existing test
that names a dynamic mesh with a turbulence model, and the tests that hold a digest of a schema. Nothing was built or run.

## Design

- **D1. What is accepted.** `turbulence.model = "k_omega_sst"` with `dynamic_mesh.enabled`, `solver.algorithm` `piso` or `pimple` and `deformation` `rigid` or `smoothing`, whatever moves the patches: the displacement
  expressions, a six-DOF body, a `region_motion` of any kind, explicit or strong. This replaces ADR 1309 D1.
- **D2. What stays refused**, each at the key that refuses it today: layering, remeshing and every other turbulence model at `dynamic_mesh.enabled`, "together with a turbulence model"; `bdf2` there too, "solver.time_scheme other than
  euler"; `piso` with SST and no dynamic mesh at `turbulence.model`. The refusal names what is available: `k_omega_sst` with `deformation` `rigid` or `smoothing`.
- **D3. The registry.** `dm_turbulence` and `tu_sst` lose the two terms on the motion. ADR 1309 D4 had to refuse a prescribed region motion beside an unused solved one, because the condition language cannot follow a name;
  with no term on the motion that extra refusal goes away. The number of conditions stays.
- **D4. No solver code.** `Simulation::new` already makes the body or the solved motion and the turbulence state, and the step lends the state whenever there is one.
- **D5. Bits.** Only cases that were refused change. This is by reading until the suites of row S6 have run.

## Held: edits of existing tests

They are kept as patches with the exact old and new text in the scratch folder, not on this branch:

1. `crates/rcfd-api/tests/sst_dynamic_mesh_case_f1259.rs`, `refused()`: the rows "a six-DOF body" and "a solved region motion" with their two texts leave. P3 asks for the refusals this item lifts. The new test runs both cases.
2. `crates/rcfd-api/tests/sst_dynamic_mesh_case_f1259.mutation.patch`: it changes the line that D1 removes, so it no longer applies. Its replacement lets `takes_sst` accept layering, which P3 still catches.
3. From ADR 1351: the rows "six-DOF" and "a solved motion" of `e_refusals_of_the_call` in `sst_dynamic_mesh_f1048.rs`.

Recommended: all three. Without them P3 of F-1259, one test of F-1048 and the check that every mutation patch applies fail on this branch. No digest or golden holds the schema text of `dynamic_mesh`, by search.

## Checks

`crates/rcfd-api/tests/sst_solved_motion_case_f1291.rs`. The ring and the channel are those of ADR 1351 (48 x 12 cells of `1 <= r <= 2`; 40 x 16 cells). Six steps each.

The cases of S1 and S2: a body that turns in the ring, explicit, strong, and explicit with `solver.wall_loads.stress = "wall_velocity"`; a solved rotation in the ring, explicit and strong; a body that carries the channel, `rigid` and `piso`; a
solved translation of the channel's lower wall, `smoothing`, strong. `pimple` with 2 outer iterations but for the one with `piso`.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| S1 the run of the case file against the run of `set_dynamic_mesh_of`, every step: velocity, pressure, flux, points, face viscosity, k, omega, nu_t, wall distance, the state of the body or of the motion with its load, the coupling iterations | equal bits, each | the lead's brief; `docs/process/tolerances.md` row 1 | equal | exact | code verification |
| S2 the same cases against the SST case at rest: velocity, k | differ | negative control of S1 | differ | exact | code verification |
| S3 from the case file, the load the step held against the moment report of the wall: a body in the ring, explicit (report of the end of the step before); a solved rotation, strong (report of the step). S1 shares every line of the step with the library run and cannot see an error in it (ADR 1309, amendment 2) | relative `<= 1e-8`, each | acceptance of F-1260; rows L1 and L2 of ADR 1351 | explicit 1e-12; strong 1e-9 | 1e4; 10 | code verification |
| SN control of S3: against the report with the molecular viscosity | relative `>= 1e-2` | row N of ADR 1351 | above 0.1 | 10 | code verification |
| S4 the refusals of D2, each with a body and with a solved motion: SST with layering, remeshing, `bdf2`, `simple`; k-epsilon, Spalart-Allmaras, WALE, mixing length; and SST with `piso` and the dynamic mesh switched off | refused at the path and with the words of D2 | the lead's brief; ADR 1309 P3, P4 | refused | exact | code verification |
| S5 the conditions `dm_turbulence` and `tu_sst` on every case of S1 and S4, and on a prescribed region motion beside an unused solved one | fire exactly where the check refuses; on no accepted case | ADR 1309 P5; D3 | agrees | exact | code verification |
| S6 rcfd-api, unedited: `feature_registry_f1108`, `feature_registry_f1109`, `feature_registry_f1110`, `feature_registry_f1111`, `dynamic_mesh`, `region_motion_f1070`, `partner_key_combinations_f1279`, `sliding_deforming_case_f1044`, `sliding_sst_f1046`, `f286_transient_sst`, `wall_loads_key_f1271`, `case_hashes_w48u`, `case_schema_page`, `baseline_hashes`, `--lib`; rcfd-mcp `validate_case_feature_rules_f1116`, `list_features_f1075`; rcfd-cli `docs_site`. In a scratch copy with the three edits: `sst_dynamic_mesh_case_f1259`, `sst_dynamic_mesh_f1048` | 0 failed; without the edits the last two fail in the named rows and nowhere else | rules 3 and 7 | 0 failed | exact | unchanged default output |

**Mutations**, on copies with a target folder of their own: MS1 `takes_sst` asks for a prescribed motion again (S1); MS2 `takes_sst` accepts layering (S4; also the replacement of edit 2, P3); MS3 `dm_turbulence` asks for a
prescribed motion again (S5; committed); MS4 `MovingMesh::load` without the face viscosity (S3).

## Decision rule

**Done** if the held edits are answered with yes and on the branch, F-1260 is done, every row meets its limit in the one registered run and every mutation is caught. **Partial** otherwise. A row that misses is recorded with its
limit.

## Not covered

What ADR 1351 lists but for the case file; a solved rotating frame with a turbulence model; BDF2, layering and remeshing with SST; the other turbulence models on a dynamic mesh; comparison with a measured or published motion.

## Open question for the maintainer

May the three edits under "Held" be made? Recommended: yes.

## Amendment 1 (2026-12-22, before any run): one run with F-1260

The rows of [ADR 1351](1351-f1260-registration-the-load-of-a-moving-wall-with-the-turbulent-wall-shear.md) and of this ADR run in one go on this branch. No row, limit or mutation changes. The expected failures without the held edits, by name: `e_refusals_of_the_call` of
`sst_dynamic_mesh_f1048` in the rows "six-DOF" and "a solved motion", and `p3_p4_everything_else_stays_refused` of `sst_dynamic_mesh_case_f1259` in the rows "a six-DOF body" and "a solved region motion". The scratch copy with the
three edits also serves the mutations, with a target folder of its own.

## Addendum 1: results (2026-12-22)

The registered run and the unedited suites ran once, on 39fd82e47, release, 2 test threads. Build and clippy (`-D warnings`, rcfd-fv and rcfd-api) were clean at the first try.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| S1, seven cases | equal bits | equal at every step | yes |
| S2, seven cases | differ | velocity, k and every other field differ | yes |
| S3 | `<= 1e-8` | body, explicit 2.8e-14; solved rotation, strong 1.1e-14 | yes |
| SN | `>= 1e-2` | 1.38; 1.37 | yes |
| S4, 18 cases | refused at the key | refused | yes |
| S5, 26 cases | registry and check agree | agree; neither fires on an accepted case | yes |
| S6 | 0 failed | 0 failed; the two files with held edits fail in the four named rows and nowhere else, and pass in the scratch copy with the edits | as registered |

**Mutations**, in that scratch copy with a target folder of its own, after a clean control there: MS1 caught by S1; MS2 by S4 and by P3 of `sst_dynamic_mesh_case_f1259`, so the replacement of its mutation patch works; MS3 by S5; MS4
by S3.

**Verdict: partial** by the decision rule, until the three held edits are answered. With them on the branch every other condition of "done" is met.

### For the lead: roadmap entries

> status: partial

> ADR 1354, 2026-12-22, partial until held test edits are answered: a case file with turbulence.model = k_omega_sst and [dynamic_mesh] runs with a six-DOF body or a solved region_motion, explicit or strong, rigid or smoothing, piso or pimple. Seven cases have the bits of Simulation::set_dynamic_mesh_of; the load held equals the moment report within 3e-14 (limit 1e-8). Layering, remeshing, BDF2 and the other models stay refused at their key, and the registry fires exactly where the check refuses. One more case is accepted than the title says: a prescribed region_motion beside a solved motion of [motions] that nothing uses. ADR 1309 D4 refused it only because the registry language cannot follow the name of the motion. The condition tu_sst changed with dm_turbulence, because piso with SST needs it. No solver code; the listed suites pass unedited but for the refusals the item lifts. All four mutations caught.

> gap: Held for existing test edits: crates/rcfd-api/tests/sst_dynamic_mesh_case_f1259.rs (two rows of P3) with its mutation patch, and sst_dynamic_mesh_f1048.rs (two rows of e_refusals_of_the_call); a scratch copy with the edits passes. Until they are made these tests fail on the branch and the F-1259 mutation patch does not apply.

The same entries are in `docs/roadmap/proposals/1354-F-1291.json`. No follow-up.

## Note (2026-12-23): the approved edit is in

Approved by the maintainer's answer of 2026-12-23, item 20, and applied in 8caca5b87 (with F-1260). The tests pass and the mutation is caught. With the edit on the branch the decision rule gives **done**.
