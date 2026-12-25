# ADR 1404: F-366 registration: the case table of the consistent correctors carries every flag

Status: **REGISTERED 2026-12-23, written before any code of F-366 and before any run of its checks.** Results go in addenda at the end; nothing above them is
changed after a run.

Brief: `docs/adr/briefs/f366-consistent-corrector-keys.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-322. Written by Claude Opus 5.6
(`claude-opus-5-6`). Branch `f366-consistent-corrector-keys` from 889575fa5, scratch folder `E:/projects/cfd/w49i-work/f366-scratch`.

Size (agent): partial; 0; 0; 1; 200000

## What is there and what is missing (base 889575fa5)

| Part of the acceptance | Today | To do |
| --- | --- | --- |
| key `enabled` | there (F-301), default `false`, not in the hash at its default. It sets the library's `enabled`, `periodic` and `body_force` together | only its text |
| keys `periodic`, `body_force` | missing; implied by `enabled` | add, default **`true`**: with `false` a case that has only `enabled = true` would change |
| keys `non_orthogonal`, `component_diagonal`, `face_jump` | missing; the combinations are refused by hand-written rules at `enabled`, though the library has had all three since F-322 | add, default `false` |
| `sim.rs` uses `set_consistent` | no: three older fields are assigned one by one | do |
| `ConsistentCorrectors::conflicts`, each refusal at its flag | no: five rules in `sim.rs`, the first that applies, all at `enabled` | do |
| `overset.rs` reads `consistent_flags().enabled` | no: it reads the older field, so `settings.consistent.enabled` alone passes the refusal | do |
| the older field in `Simulation::set_sliding_time_scheme` | read there too (not in the acceptance, the same defect) | do |
| the three older `PimpleSettings` fields removed, ADR 0214 and 0223 amended | no | **not done here**, see below |
| defaults bit-identical | | checked |

What later items changed: F-367 (ADR 0360) opened the periodic combinations in the library only, behind `consistent_periodic_extensions`, and has its own item for a key. F-443 put `rhie_chow` beside the table. F-1230 (ADR 1238)
put the table into three conditions of the feature registry (`sl_time_scheme`, `sl_sector_as_annulus` and their companions); they name `enabled`, which stays. F-1293's SV304 warns on `enabled`; it stays. ADR 1382
(F-1313) and F-1322 change nothing in the table. None of them did a part of this item.

**The three older fields stay.** They are written or read in 14 existing test files (rcfd-fv 10, rcfd-post 4) and in two of rcfd-api, and `consistent_value_f322.rs` V1 tests their very behaviour. The approval covers added golden rows
only. So this clause is left out, the item is at most partial, and the exact texts go to the lead.

## Design

- **D1. The keys**: five booleans beside `enabled`, with the defaults of the table above. Each is left out of the hash and of the written text at its default. A flag without `enabled` does nothing, as in the library (ADR 0258 V1).
- **D2. One value**: `sim.rs` builds a `ConsistentCorrectors` from the table and hands it over with `set_consistent`, only when `enabled` is true, so a case without it keeps the default settings.
- **D3. One set of rules**: when the run is built, the combinations come from `conflicts` with a `ConsistentContext` of the case: the fractional step; the number of non-orthogonal correctors; the gradient options of the pressure equation;
  the component diagonal; a body force (`physics.body_force`, buoyancy, momentum UDF, sources with a force, `bulk_velocity`, two-way particles); lumped components (every type, as today); periodic pressure faces; a dynamic or sliding mesh.
  Every conflict is reported, at `solver.consistent_correctors.<flag>`, in words of the case file. Today's rule that the solver must be the incompressible transient one is not a conflict of flags and stays at `enabled`.
- **D4. A second diagnostic at `enabled`.** `consistent_correctors_case_f301.rs` C2, which may not be edited, wants a diagnostic at `enabled` for the non-orthogonal correctors, the component diagonal and the lumped components. When a refusal is at another flag,
  one more diagnostic at `enabled` follows and points to it.
- **D5.** `overset.rs` and `set_sliding_time_scheme` read `consistent_flags().enabled`.
- **D6.** Documentation in `docs/case-schema.md`, inventory rows (+5) and `docs/studio-coverage.md`.

## Set-ups

- **CY**: `example-projects/wind-tunnel/cases/cylinder-re100.toml`, 16 steps, as ADR 0223 C1.
- **PJ**: the channel with a porous jump of ADR 0223 C2 (20 x 2 cells, `pimple`, 3 outer iterations), 10 steps.
- **SI**: a channel of 20 x 6 cells with no-slip walls, `nu` 0.01, `pimple`, linear solvers at 1e-12, once with the porous jump and once with a `network_outlet` in place of the fixed outlet pressure, run until steady: the largest change of the velocity in a step is
  at most 1e-12 of its largest value, or 20000 steps.
- *Library run* of a check: the same case with `enabled = false`, and `set_consistent` called on its built solver.

## Checks

In `crates/rcfd-api/tests/consistent_corrector_keys_f366.rs`, but O in `crates/rcfd-fv/tests/overset_consistent_value_f366.rs` and the unit part of R in the new module. Each is run once.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| B0 CY with `enabled = true` alone: content hash, written text, and the bits of `u` and `p`, against the values the base gives (taken from a build of the registration commit) | equal | acceptance | equal | exact | unchanged default output |
| H1 hash and text of CY with `enabled = true`, with the five keys written at their defaults | equal to those without them | acceptance | equal | exact | unchanged default output |
| H2 each key at its other value: hash; the text read back | differs; the same hash | D1 | as stated | exact | code verification |
| M1 the flags in the built solver, for each key alone at its other value and for the table at its defaults | the expected value of all six | D1, D2 | equal | exact | code verification |
| M2 case against library run: CY with one non-orthogonal corrector and `non_orthogonal`; CY with the corrected component diagonal and `component_diagonal`; PJ with `face_jump` | 0 values differ | acceptance: the key is the library's flag | 0 | exact | code verification |
| M3 the runs of M2 against the same cases without the table | at least one value differs | negative control of M2: the correctors act | many | exact | code verification (negative control) |
| R every one of the 13 refusals: from a case where a case can reach it, else from the rule function alone, which is then said | a diagnostic at `solver.consistent_correctors.<flag>` that names the other setting's case key | acceptance | 13 | exact | code verification |
| R2 two combinations in one case | both reported | acceptance, "each" | both | exact | code verification |
| R3 the arms of R that reach a case, without `enabled` | each builds | negative control of R | all | exact | code verification (negative control) |
| S SI, both arms, `face_jump = true` against the case without the table: `u`, `p` | `<= 1e-8` of the largest value | tolerances.md, same discrete problem by two routes | 1e-11 | 1e3 | code verification |
| O overset with `consistent.enabled` alone; `set_sliding_time_scheme(Bdf2)` with the same | both refused | acceptance; D5 | refused | exact | code verification |
| I inventory made from the built programs, against the base | 0 rows removed or changed, 5 added | the lead's approval | 5 | exact | unchanged default output |
| X `consistent_*`, `overset_f134` E1, the tests that read the schema, the registry or the inventory, `docs_site` | 0 failed, no existing file edited | rules 3, 7 | 0 | exact | unchanged default output |
| BH `baseline_hashes`, `case_hashes_w48u`, `w48v_case_hashes` | pass, unedited | rule 3 | pass | exact | unchanged default output |
| Q rustfmt, clippy with `-D warnings`, tracked mutation patches, proposal check, `process_report.py --check` | clean; the last may name the two generated files | rules 7, 9 | clean | exact | code verification |

### Mutations

- MU1 `non_orthogonal` is not handed over: M1, M2. Committed as `consistent_corrector_keys_f366.mutation.patch`.
- MU2 every refusal is reported at `enabled` only: R. Committed as `consistent_corrector_keys_f366_paths.mutation.patch`.
- MU3 the default of `periodic` is `false`: M1, B0.
- MU4 `overset.rs` reads the older field: O.
- MU5 the new keys enter the hash at their defaults: H1, B0.

## Decision rule

**partial** when every row is met in its one run and every mutation is caught, since the older fields stay. A row that misses stays a miss, with its limit. An existing test that breaks stops the work, and its text goes to the lead.

## Not covered

A key for `consistent_periodic_extensions` (F-367). The moving-mesh combinations (F-321). The accuracy of the three combinations in the library (ADR 0258). Any change of the default of `enabled`.

## Open questions for the maintainer

1. May the existing tests that use the three older fields be edited so that the fields can go? The texts are with the lead. Recommendation: yes, the change is mechanical but for V1 of `consistent_value_f322.rs`.

## Amendment 1 (2026-12-23, after the first valid run of the API checks, before the corrected runs)

A first start of the test program was void: it had linked the library of the base copy, which shares the target folder (new keys "not found"). It says nothing about the code. In the same step set-up O got the missing `kind = "prescribed"`.
The first valid run, on the commit "set-up O names the kind of its motion": **met** B0, H1, H2, M1, M2 (0, 0, 0), M3 (9216, 9216, 120), O (sliding half). **Not met**: R in two arms, S in both; R2 was not reached.

**R, BodyForce.** The case built. `physics.body_force` acts only in the steady algorithms, as its schema text says; the transient cylinder has no body force, so there is nothing to refuse. The arm is a defect of the set-up.
*Corrected*: the body force is a momentum source, `sources.<name>`. The pages on the key name only what gives a transient run a body force: buoyancy, a momentum UDF, sources other than porous, two-way particles.

**R, FaceJumpMovingMesh.** Another rule refuses lumped components with a dynamic mesh first, at `components.jump.type`, and `[mesh.sliding]` refuses them too. No case reaches this refusal, so it is shown by the rule function alone, as the check foresaw.

**S missed: 1.26e-4 for the velocity and 1.72e-4 and 2.05e-4 for the pressure, limit 1e-8**, both runs settled after 158 and 164 steps. The face jump is not the cause. A trial of the same channel without any component, with `enabled` alone, gave 1.8e-4 for `n_outer = 3`,
the same with `n_outer = 10`, and 4e-13 with `alpha_u = 1`, and 2e-12 with `n_outer = 1`. So **with velocity relaxation in the outer iterations (`alpha_u` below 1, the case default is 0.9, and `n_outer` above 1) the settled state with the correctors is not the default's**.
That is how the library is since F-299; the converged face flux of a relaxed outer iteration depends on `alpha_u` (F-885, ADR 0811), and the two forms of the correctors differ in it. That link is a reading, not tested. The steady identities of ADR 0214, 0223 and 0258 were measured without relaxation.
S stays as an ignored record with its limit. *Corrected*:

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| S2 SI with `alpha_u = 1`, both arms | `<= 1e-8` | as S | 1e-11 | 1e3 | code verification |

The trial is not blind for the case without a component; with one nothing was run. The sentence "a converged step is that of the default correctors" in `docs/case-schema.md` gets its condition. The decision rule stays; S's miss is reported with the verdict.

## Addendum 1 (2026-12-23): results

| Check | Limit | Result | Met |
| --- | --- | --- | --- |
| B0 content hash, text, field bits of CY with `enabled` alone | the base's three values | equal (`0x2f289c1f9f0fa3ea`, `0x6ef0b0e667079dd6`, `0xdb244a6c0c48ecca`) | yes |
| H1 hash, TOML and JSON text with the five keys at their defaults | equal | equal | yes |
| H2 hash with each other value; read back | differs; same | as stated for all five | yes |
| M1 the six flags in the built solver, 7 tables | as set | equal | yes |
| M2 case against library run: `non_orthogonal`, `component_diagonal`, `face_jump` | 0 values | 0, 0, 0 | yes |
| M3 the same against the run without the correctors | at least 1 | 9216, 9216, 120 | yes |
| R twelve refusals from a case, each at its flag with the other setting named | all | all; BodyForce after amendment 1 | yes |
| R the 13th, FaceJumpMovingMesh | the rule function alone | reported at `face_jump`; no case reaches it | yes |
| R2, R3 | both reported; all build | non_orthogonal, component_diagonal, then the pointer at `enabled`; all build | yes |
| S as registered (`alpha_u` 0.9, `n_outer` 3): `u`; `p`; porous jump, network outlet | `1e-8` | `1.26e-4`, `1.26e-4`; `1.72e-4`, `2.05e-4` | **no**, ignored record |
| S2 with `alpha_u = 1`: `u`; `p` | `1e-8` | `1.2e-12`, `7.6e-13`; `6.3e-12`, `1.7e-12` | yes |
| O overset; BDF2 on a sliding mesh | refused | refused, refused; the overset test's control without the flag builds | yes |
| I inventory and coverage page written from the built programs | 0 removed or changed, 5 added | equal byte for byte to the committed files: base plus 5 rows (1061 case keys, 1497 in all) | yes |
| X existing tests, with BH | 0 failed, no file edited | 58 test programs, 380 passed, 0 failed, 61 ignored | yes |
| Q | clean | clean; `process_report.py --check` names `docs/adr/index.md` only, which the lead writes | yes |

**There is no schema golden to re-record.** The tests that compared the schema with a frozen recording were restated on 2026-11-17 (`ui_byte_identity_adr0730.rs`); every test that reads the schema passes unedited.

**Mutations.** 5 of 5 caught, in a copy with its own target folder. MU1 by M1, M2 and R; MU2 by R; MU3 by M1 and H1; MU4 by O; MU5 (one key, `face_jump`) by B0. Two did not fail where the registration also expected it:
MU3 passes B0, whose case has no periodic face and whose hash leaves out a default whatever it is; MU5 passes H1, which compares two cases that both hash the key. B0 and M1 carry these two.

**The finding of S**, for users: with velocity relaxation in the outer iterations the consistent correctors settle on a slightly different state than the default ones. This is not new with these keys. `docs/case-schema.md` now says it, and the key's schema text has the condition.

**The removal of the older fields, tried in a copy.** The change is made by a script over 1 source and 16 test files: `x.consistent_correctors`, `x.consistent_periodic`, `x.consistent_body_force` become `x.consistent.enabled`, `.periodic`, `.body_force`. Beyond that, six
assertions that read the older fields beside the value go (five in `consistent_value_f322.rs`, one in `consistent_extensions_f322.rs`), and some comments change. All 16 test files compile with the fields gone. Seven were run there and pass
(the two above, `consistent_correctors_f301`, `consistent_periodic_defaults_f367`, `step_consistent_paths_f443`, `consistent_correctors_case_f301`, `outer_criterion_keys_f692`), and so do `baseline_hashes` and the two new test files; the other nine were only compiled. The amendments to ADR 0214 and ADR 0223 belong to that change and are not written.

**Verdict by the rule**: partial. The older fields stay, and S missed as registered.

### Open questions for the maintainer

1. May the existing tests that use the three older fields be edited as in the lead's patch, so that the fields can go? Recommendation: yes.

### For the lead: roadmap entries

Proposed status: partial.

> ADR 1404, 2026-12-23, partial: [solver.consistent_correctors] carries the library's six flags. New keys: periodic and body_force (default true, what enabled alone has always meant), non_orthogonal, component_diagonal and face_jump (default false). A case with enabled alone keeps hash, text and field bits. Each key gives the bits of the library flag. Each refusal of ConsistentCorrectors::conflicts is reported at solver.consistent_correctors.<flag>, and once more at enabled, as an existing test wants. sim.rs uses set_consistent; overset.rs and set_sliding_time_scheme read consistent_flags().enabled. Steady channel with a porous jump or a network outlet: equal to the default correctors to 1e-11 with alpha_u = 1. No golden changed; Studio inventory +5 rows; no existing test edited.

> Gap: The three older PimpleSettings fields stay, and ADR 0214 and 0223 are not amended: 16 existing test files use the fields, and editing them is not approved (a tried patch is with the lead). Missed as registered: with alpha_u = 0.9 and n_outer = 3 the steady state with the correctors differs from the default's by 1.3e-4 (velocity) and 2.1e-4 (pressure), limit 1e-8; it does so without a component too, and not with alpha_u = 1.

## Addendum 2 (2026-12-23): the three older fields are gone

Allowed by the maintainer's answer of 2026-12-23, item 37, to question 1 above. Branch `f366-old-fields-gone` from 3dd52149d.

`PimpleSettings::consistent_correctors`, `consistent_periodic` and `consistent_body_force` are removed. `consistent_flags` returns the value `PimpleSettings::consistent`, and `set_consistent` sets it. The 16 test files are edited by the patch of addendum 1, line for line;
`pimple.rs` was merged by git, since other items had changed lines near by. No other file used the fields: the workspace compiles. ADR 0214 and ADR 0223 are amended. The older fields of V1 of ADR 0258 went with this too.

| Check | Limit | Result | Met |
| --- | --- | --- | --- |
| The 16 edited files, `consistent_corrector_keys_f366`, `overset_consistent_value_f366`, `baseline_hashes` | 0 failed | 19 test programs, 113 passed, 0 failed, 44 ignored | yes |
| `consistent_benchmarks_f301`, whose 9 tests are all ignored as heavy: the 5 that take minutes, run by hand | 0 failed | 5 passed (the periodic Stokes box, the B3 cavity, the completion and order runs) | yes |
| clippy of the workspace with `-D warnings`, rustfmt, `checkbatch.sh` | clean | clean; `process_report.py --check` names `docs/adr/index.md` only, which the lead writes | yes |

Not run: the other ignored tests of these files (heavy runs, known misses and records).

**Verdict**: every clause of the acceptance is met. The item stays partial for S, which missed as registered.

### Open questions for the maintainer

None.

### For the lead: roadmap entries

Proposed status: partial.

> ADR 1404, 2026-12-23, partial: [solver.consistent_correctors] carries the library's six flags. New keys: periodic and body_force (default true, what enabled alone has always meant), non_orthogonal, component_diagonal and face_jump (default false). A case with enabled alone keeps hash, text and field bits. Each key gives the bits of the library flag, and each refusal of ConsistentCorrectors::conflicts is reported at solver.consistent_correctors.<flag>, and once more at enabled. sim.rs uses set_consistent; overset.rs and set_sliding_time_scheme read consistent_flags().enabled. The three older PimpleSettings fields are removed, with 16 test files edited (maintainer's answer of 2026-12-23, item 37) and ADR 0214 and 0223 amended. Steady channel with a porous jump or a network outlet: equal to the default correctors to 1e-11 with alpha_u = 1. No golden changed; Studio inventory +5 rows.

> Gap: Missed as registered: with alpha_u = 0.9 and n_outer = 3 the steady state with the correctors differs from the default's by 1.3e-4 (velocity) and 2.1e-4 (pressure), limit 1e-8; it does so without a component too, and not with alpha_u = 1. Every clause of the acceptance is met.
