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
