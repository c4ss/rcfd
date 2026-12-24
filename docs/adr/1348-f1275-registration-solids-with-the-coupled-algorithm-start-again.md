# ADR 1348: F-1275 registration: a case with solids in a flow solved by the coupled algorithm is not refused

Status: **REGISTERED 2026-12-22, written before any code of F-1275 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's message of 2026-12-22. The item has no brief of its own; it is the follow-up of
[ADR 1312](1312-f1270-registration-no-error-for-a-case-that-runs.md) (Amendment 2, row 3), whose item came from the brief `docs/adr/briefs/f1034-land.md` ([the brief](briefs/f1034-land.md)).
Rules: `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1275-coupled-solid-refusals` on 744161af5 ("the base"). Scratch folder `E:/projects/cfd/w49i-work/f1275-scratch`.

Size (agent): done; 0; 0; 2; 250000

## The item, as proposed

The lead asked for title, deps and acceptance.

- **Title:** A case with solids in a flow solved by the coupled algorithm is not refused.
- **Deps:** F-1270, F-1108, F-1034.
- **Acceptance:** Every limit not stated here is registered in the ADR before the run. (a) The three cases of `coupled_cht` that ADR 1312 names have no error in `validate_case`, start through `start_run` and finish, the cavity with
  the benchmark Nusselt number of ADR 0029 within its 2 %. (b) Every case with solids that the engine refuses is still refused with an error at the key the engine names, and `start_run` makes no run of it; on at least twelve
  seeded cases, four of them a segregated algorithm with a solved flow, which keep SV001 and VC240. (c) A combination that builds but that no record has verified with solids is refused at its own key. (d) The reports of every
  case file of the repository keep their bytes.

## What was read

ADR 0029 (D3 to D5, checks C and D), ADR 0024 D5, ADRs 0031, 0947, 1078, 1109, 1250 and 1312. Code: `cht.rs::check`, `case.rs::semantic_errors`, `validate_case.rs::flow`, `feature_rules.rs`, `rules.rs`, `features.rs`, the coupled engine in
`sim.rs` and `rcfd-fv` `coupled.rs`; the two rule files; the tests named below. No external source: the item corrects a condition. Nothing was run.

## Why the three cases are refused

`cht.rs::check` allows solids with a prescribed flow **or** with `solver.algorithm = "coupled"` (ADR 0029 D3). The rule SV001 (`setup_rules.json`) and the first requirement of the feature `cht_solids` (`feature_registry.json`) hold the
older condition, a prescribed flow only. They were written as mirrors of the check and one of its two ways was left out. Since `start_run` refuses a case with an error, the mirrors now decide. SV001 also refuses the case in
`rcfd run`, `rcfd validate`, a study, a chain and a design evaluation, because all of them read the same rules.

## Design

- **D1.** SV001 fires on solids with a flow that is not frozen **and an algorithm other than `coupled`**. Its message names both ways. Id, severity, category, path and fix stay.
- **D2.** The requirement of `cht_solids` becomes "the algorithm is `coupled`, or the flow is frozen". It stays the first one, enforced by SV001.
- **D3. What SV001 hid.** `validate_case` runs the semantic checks and builds the simulation, so whatever the engine refuses is an error at the engine's key without SV001. What is left is a case the engine builds but that is not right. I compared
  the checks of the coupled algorithm with those of the solids; two additions of [ADR 1109](1109-f126-registration-frozen-rotor-and-mixing-plane-on-the-transient-and-coupled-solvers.md) pass both:
  - **an MRF zone** (`sources.<n>.transient_coupled`). The wall between fluid and solid is at rest in the laboratory (`u = 0`), also for a solid that lies in the rotating zone and should turn with it. The MRF force on that wall is the mean of the fluid
    cell's and of the solid cell's, whose velocity is zero;
  - **a mixing plane** (`mixing_plane.transient_coupled`), whose bands average over the faces of a patch, those of solid cells among them.

  No record has verified either with solids. Until now SV001 stopped them everywhere but in a library call and a live session. `cht.rs::check` therefore refuses them, at `sources.<n>.type` and at `mixing_plane.enabled`. This is
  the engine's own check, so every way in agrees. It adds a refusal to those two ways, for a combination nobody has checked. Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).
- **D4.** `frozen_flow = true` with `coupled` stays refused (VC101 at `solver.frozen_flow` and `solver.algorithm`, VC250).
- **D5.** `docs/case-schema.md` names the two new refusals.

The two new refusals are not conditions of the feature registry: `feature_registry_f1110.rs` fixes their number (58), and VC101 gives the error already.

## Arithmetic

Contact resistance in the duct of ADR 0029 D: the heat flux through the interface is `q = 1`, so a resistance `R = 0.1` adds `q R` to the temperature of the whole solid. The difference between the outer surface and the bulk is then
`17/35 + 0.5/10 + 0.1 = 0.63571`, and the profile set at the inlet and outlet is 0.725 in place of 0.625 at the interface.

The cavity of ADR 0029 C3 is one cell of 1.2/60 = 0.02 deep and 1 high, so `Nu = -q_in/0.02`.

## Checks

`crates/rcfd-api/tests/coupled_solids_f1275.rs` ("T") and `crates/rcfd-mcp/tests/coupled_solids_start_f1275.rs` ("M", through the `rcfd-mcp` binary with the real runner). "The three": the cavity of C3 (60 x 50) and the duct of D with 16 and 32 cells
across the fluid, with the texts of `coupled_cht.rs`. Clauses a, b, c, d as above.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V1 | a | T: `validate` of the three: error-level diagnostics | 0 on 3 of 3 | the acceptance | 0 | exact | code verification |
| V2 | a | T: `check_only` (the check of `rcfd run --check-only`, study and chain use the same rules) of the three | exit code 0 on 3 of 3 | the acceptance | 0 | exact | code verification |
| S1 | a | M: `start_run` of the three, waited for to the end | state `finished`, 3 of 3 | the acceptance | 3 | exact | code verification |
| S2 | a | M: the cavity's run: `Nu` from its report `q_in` against 1.118 | <= 2 % | ADR 0029 C3 | 0.03 % | 67 | solution verification |
| S3 | a | M: the same run: `abs(q_in + q_out)/abs(q_in)` | <= 1e-9 | ADR 0029 C3 | 4.2e-11 | 24 | code verification |
| A1 | a | T: four more cases with solids and a solved flow that ADR 0029 D4 lists: a body force, buoyancy (the cavity), a contact resistance, a convective outer wall: errors of `validate`, then 3 steps without a failure | 0 and no failure, 4 of 4 | the acceptance; ADR 0029 D4 | 0 | exact | code verification |
| A2 | a | T: the duct (16) with `R = 0.1`: the temperature difference against 0.63571 | <= 1e-2 | ADR 0029 D1 | 2e-3 | 5 | code verification |
| R1 | b | T: the duct with `simple`, `simplec`, `piso`, `pimple` and a solved flow: VC101 and SV001 at `solver.frozen_flow`, VC240 at `solids`; the engine refuses | all three, 4 of 4 | the acceptance | 4 | exact | code verification |
| R2 | b | T: ten cases with `coupled` that the engine refuses, each with an error at its key: frozen flow (`solver.frozen_flow`), energy off (`solids`), k-epsilon (`turbulence.model`), rheology (`rheology.model`), a scalar (`scalars`), a zone source (`zone_sources.q`), the reference cell in a solid (`solver.p_ref_cell`), a slab that splits the cavity (`solids.slab.zone`), flow into a solid row (`boundaries.xmin.velocity`), an outlet without a pressure (`boundaries.xmax.pressure`); no SV001 | 10 of 10 | the acceptance | 10 | exact | code verification |
| R3 | c | T: an MRF zone and a mixing plane with `transient_coupled` in the duct: an error at `sources.rotor.type` and `mixing_plane.enabled` that names the solids; the same without the solids: no such error | 2 of 2; 0 of 2 | the acceptance | 2; 0 | exact | code verification |
| R4 | b, c | M: `start_run` of five of them (`simple`, `pimple`, the reference cell in a solid, the split cavity, the MRF zone): code 1003, and no run folder is made | 5 of 5 | the acceptance; ADR 1250 | 5 | exact | code verification |
| N1 | a | negative control of V1: SV001 as it was, read from its old text by the same engine, on the three | fires on 3 of 3 | V1 | 3 | exact | code verification (negative control) |
| D1 | d | scratch: the reports of `validate` for every case file under `cases/`, `example-projects/` and `crates/*/tests/fixtures`, on the base and on the head | equal bytes, all | the acceptance; rule 3 | equal | exact | unchanged default output |
| B1 | d | unedited: `coupled_cht`, `coupled`, `cht_case`, `cht_flows_f289`, `rules_w19c`, `feature_registry_f1108` (red in one test, below), `feature_registry_f1109` to `f1113`, `f1140` and `f1230`, `f126_interfaces_transient_coupled`, `participation_checks_f1118`, `validate_case_sliding_join_f1270`, the lib tests (`rcfd-api`); `validate_case_feature_rules_f1116`, `list_features_f1114`, `case_revisions_f1034`, `region_roles_f1117` (`rcfd-mcp`) | 0 failed but the one named | rule 7 | 0 | exact | unchanged default output |
| Q1 | rule 7 | fmt, clippy `-D warnings` of `rcfd-api` and `rcfd-mcp`, `docs_site`, every tracked `*.mutation.patch` applies, the proposal check, `process_report.py --check` (only `docs/adr/index.md` may be not current) | as stated | rule 7 | met | exact | code verification |

**Mutations:** MU1, D1 taken out (V1; committed as `coupled_solids_f1275.mutation.patch`); MU2, D2 taken out (V1, by VC240); MU3, SV001 never fires (R1); MU4, the requirement of D2 always holds (R1); MU5, the two refusals of D3 taken out (R3).

## The existing test that must change

`crates/rcfd-api/tests/feature_registry_f1108.rs`, `n1_each_wrong_registry_is_refused_naming_its_cause`, seed g, puts a wrong operator into the registry by replacing a piece of its text. D2 closes two more brackets in that piece. Lines 309 and 310:

```rust
        r#""op": "eq", "value": true}, "enforced_by": "SV001""#,
        r#""op": "eqq", "value": true}, "enforced_by": "SV001""#,
```

become

```rust
        r#""op": "eq", "value": true}]}, "enforced_by": "SV001""#,
        r#""op": "eqq", "value": true}]}, "enforced_by": "SV001""#,
```

The seed and what it asserts stay the same. The edit needs the maintainer's word (rule 2), so it is not made here. It is proved in a scratch copy: check E1, that file passes whole there.

## Decision rule

**Done** if every row and E1 hold on one commit and the five mutations are caught; it is then held until the edit is approved. **Partial** otherwise.

## Not covered

Solids with an MRF zone or a mixing plane made to work. The documentation text of the key `solids` in the schema still says "Needs energy.enabled and solver.frozen_flow = true"; it is in the schema golden, so it is a question for the maintainer.

## Amendment 1, 2026-12-22: who is refused that ran before, and whether anybody is

Written after the code and before any build or run, on the lead's message that accepts the item with the title, deps and acceptance above. No limit is changed.

**What D3 takes away.** Solids with the coupled algorithm and an MRF zone or a mixing plane (`transient_coupled = true`) were stopped by SV001 in `start_run`, `rcfd run`, `rcfd validate`, a study, a chain and a design evaluation. **A library call
(`Simulation::new`) and a live session (`rcfd serve`, the session tools) do not read SV001 as a refusal: there such a case ran before and is refused now.** Its numbers were never checked by any record. The lead accepted both refusals.

Without `transient_coupled = true` the coupled algorithm refuses a source and a mixing plane by itself (`sources.rs::check`, `mixing_run.rs::check`), so only a case with that key can be newly refused. Two checks are added:

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| U1 | d | every tracked file that holds the text `transient_coupled`, outside the ADRs, the roadmap and the library sources: those that also hold `solids`, each read and named | 0 that set both in one case, but this item's own tests | the lead's message; rule 3 | 0 | exact | unchanged default output |
| U2 | d | scratch copy with a line written to a file whenever one of the two refusals is made: the test programs of U1's files and `coupled_cht`, `cht_case` and D1's case files | 0 lines | as U1 | 0 | exact | unchanged default output |

If either finds a case, the work stops and the case is reported to the lead.

## Amendment 2, 2026-12-22: the case files D1's list leaves out

Written after D1 (118 files, 0 different) and before the run of this row. No limit is changed. Clause (d) says every case file of the repository; D1's three places leave out the case files that lie beside tests, under `docs/investigations`, `bench`,
`example-projects-linux` and elsewhere. None of D1's files has solids. Added:

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| D2 | d | as D1, for every tracked `.toml` and `.json` file outside `docs/roadmap`, `docs/process`, `apps`, `scripts` and `wiki` that is no `Cargo.toml` (files that are no case give their read error); the number with solids is given; on the head with the probe of U2 | equal bytes, all; 0 lines of U2 | the acceptance; rule 3 | equal; 0 | exact | unchanged default output |

The first form of `coupled_solids_start_f1275.rs` did not compile (a name was ambiguous); no row of it had run when it was corrected.

## Addendum 1: results (2026-12-22)

**Done by the decision rule, and held until the maintainer approves the edit of `feature_registry_f1108.rs`.** No limit was changed. T, B1 and the mutations ran on 395548ab4; M and clippy on 18ae4ccd5, which differs from it only in the imports of M and in this ADR. Release build, Windows.

| Id | Limit | Measured | Met |
|---|---|---|---|
| V1 | 0 errors on 3 | 0 on 3 of 3 | yes |
| V2 | exit code 0 on 3 | 0 on 3 of 3 | yes |
| S1 | `finished`, 3 | 3 of 3 | yes |
| S2 | <= 2 % | Nu 1.1183 against 1.118: 2.77e-4 | yes |
| S3 | <= 1e-9 | 4.21e-11 | yes |
| A1 | 0 errors, no failure, 4 | 4 of 4, 3 steps each | yes |
| A2 | <= 1e-2 | 0.635596 against 0.635714: 1.857e-4 | yes |
| R1 | 4 of 4 | 4 of 4: VC101 and SV001 at `solver.frozen_flow`, VC240 at `solids` | yes |
| R2 | 10 of 10 | 10 of 10 | yes |
| R3 | 2 of 2; 0 of 2 | 2 of 2 with solids; 0 of 2 without | yes |
| R4 | 5 of 5 | 5 of 5: code 1003, 0 run folders | yes |
| N1 | fires on 3 | 3 of 3 | yes |
| D1 | equal bytes | 118 files, 0 different, 0 with solids | yes |
| D2 | equal bytes; 0 lines | 516 files, 0 different; 0 lines; 1 with an error at a key of `solids` (`validate_case_feature_rules_f1116/f05.toml`) | yes |
| B1 | as before, one named test red | `rcfd-api`: 276 passed, 1 failed, the named `n1_each_wrong_registry_is_refused_naming_its_cause`; `rcfd-mcp`: 26 passed, 0 failed | yes |
| U1 | 0 files | 0 | yes |
| U2 | 0 lines | 0 lines; the control (T with the same probe) wrote 2 | yes |
| E1 | passes whole | 6 passed, 0 failed, 1 ignored, in the scratch copy with the edit | yes |
| Q1 | rule 7 | fmt clean; clippy `-D warnings` clean; `docs_site` 2 of 2; 431 of 431 mutation patches apply; the last two below | yes, but for the two below |

| Mutation | Failed |
|---|---|
| MU1 | V1 and V2 on 3 of 3 (SV001), A1, R2 |
| MU2 | V1 on 3 of 3 (VC240), A1 |
| MU3 | R1 on 4 of 4 (no SV001) |
| MU4 | R1 on 4 of 4 (no VC240) |
| MU5 | R3 on 2 of 2 |

**Q1, what is not as registered.** `process_report.py --check` names `docs/adr/index.md` and also `docs/reference-data.md`; both are already not current on the base. The proposal check cannot be met on this branch: its roadmap does not hold F-1275 yet. The
lead sets `base` to the commit that adds the item.

**Correction to "Not covered".** It says the text of the key `solids` is in the schema golden. **That is wrong.** The text stands in `crates/rcfd-api/src/cht.rs` line 80 only. I replaced it in the scratch copy and ran every test program of `rcfd-api` that
reads the schema and holds a digest, hash or golden (30), 11 of `rcfd-mcp` (the golden and list tests among them) and `ui_cli_adr0730` of `rcfd-cli`: 0 failed. So the new text needs no edit of a test or golden.

**Added to the registered checks:** the same 11 programs of `rcfd-mcp` and `ui_cli_adr0730` on the head: 0 failed.

**Deviations.** The first form of M did not compile (Amendment 2); D2 was added after D1 had run, because D1's list was narrower than clause (d).

**Not run:** the hosted gate (the lead's word); the whole test suites of the other crates; Linux. That nobody is newly refused is shown for the files and test programs of U1, U2 and D2, not for cases outside the repository.

Size (actual): done; 0 (two amendments); 1; 2; not measured

### Open questions for the maintainer

1. **May lines 309 and 310 of `crates/rcfd-api/tests/feature_registry_f1108.rs` be replaced** as the section "The existing test that must change" gives them? The registry line they copy now closes two more brackets; the seed and the assertion stay.
   (a) Yes. (b) No: the item cannot land, and the three cases stay refused. *Recommendation: (a)*; proved by E1.
2. **May the text of the key `solids` say what the engine does?** `crates/rcfd-api/src/cht.rs` line 80, old end: `Needs energy.enabled and solver.frozen_flow = true`; new end:
   `Needs energy.enabled, and solver.frozen_flow = true or solver.algorithm = coupled`. (a) Yes. (b) Leave it; it then tells a user less than is allowed. *Recommendation: (a).* No test or golden changes.

### For the lead: roadmap entries

> Status: done.

> Note: as in `docs/roadmap/proposals/1348-F-1275.json`.

## Addendum 2, 2026-12-22: the text of `solids`, decided by the lead

Open question 2 is answered by the lead, not by the maintainer: the text moves no test and no golden (Addendum 1), so it is a lead decision. **Option (a).** Commit 027c7adbc replaces the end of line 80 of `crates/rcfd-api/src/cht.rs` with the wording of
question 2. `docs/case-schema.md` already names both ways and is not changed. On that commit, 0 failed: `baseline_hashes` (3 passed, 1 ignored), `case_schema_page` (2), `ui_byte_identity_adr0730` (5), `ui_metadata_adr0730` (7), `ui_cli_adr0730` (6), `docs_site` (2).

Question 1 (lines 309 and 310 of `feature_registry_f1108.rs`) stays open with the maintainer. The edit is not made, and the item stays held until the answer.

## Note (2026-12-23): the approved edit is in

Approved by the maintainer's answer of 2026-12-23, item 16, and applied in 2decc2b16: lines 309 and 310 of `feature_registry_f1108.rs` (6 passed). Status: **done**, unchanged.
