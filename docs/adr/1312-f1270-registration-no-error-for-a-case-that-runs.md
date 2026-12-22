# ADR 1312: F-1270 registration: validate_case reports no error for a case that runs

Status: **REGISTERED 2026-12-22, written before any code of F-1270 and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's message of 2026-12-22, which
opens the item and gives its goal: "validate_case gives no MG002 for the patches the sliding join makes itself, still gives it
for every other empty patch or zone, a sweep of all shipped and test-written flow cases finds no other case that runs but is
refused by the start_run gate (or each one found is named), and E1 of F-1034 passes 62 of 62 on the corrected head". No brief
file. Rules: `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1034-land`; the base of
every comparison is 27b54312f ("the base"; its `validate_case` is that of 5c9d1859b). Scratch folder
`E:/projects/cfd/w49i-work/f1034-land-scratch`, `CARGO_BUILD_JOBS=2`.

Size (agent): done; 1; 1; 0; 400000

## The item

[ADR 1250](1250-f1034-registration-landing-case-revisions-and-the-start-run-gate.md) Addendum 4 found that the gate of
`start_run` refuses a sliding sector case that runs, through a false MG002 of
[ADR 1077](1077-f1079-registration-validate-case-mesh-topology.md) D1. Clauses: a1 no MG002 for the patches the join makes
itself; a2 MG002 for every other empty patch or zone; a3 the sweep; a4 E1 of F-1034 (recorded in ADR 1250).
The roadmap does not hold F-1270 yet; the lead enters it.

## What was read, and what was run beforehand

The rules; ADRs 1077 and 1250 in full, 1301 in part; `rcfd-mesh` `sliding_periodic.rs` (the join, its constants `WRAP_A` and
`WRAP_B`); `rcfd-api` `sim.rs` (`build_mesh`, the sector generator), `sim/sliding.rs` (`new_sliding`, the named pairs),
`mesh_interfaces.rs`, `mesh_preview.rs` (`run_mesh`), `validate_case.rs`; the tests of F-1079 and F-1092. No external source: the
item compares the checker with what the code's own run does.

Run beforehand on a copy of the base in the scratch folder, no check of the item: the test file of J1 and J2 below. J2 as
expected. J1: 4 of 7 cases free of errors, all 7 run 3 steps. The three with errors:

1. the generated sector with `[mesh.sliding]`: 2 MG002 (the known fault);
2. **the same sector without `[mesh.sliding]`**: 2 MG002. The generator `annulus_3d_sector_cylindrical_interface` always calls the
   periodic sliding join; without the table its pair is frozen. The run ends normally (exit 0 of the base `rcfd run`);
3. **a sector pair named in a mesh file** (F-1092): VC110 at `mesh.interfaces.stage`. `validate_case` builds the mesh by
   `build_mesh`, whose frozen join refuses periodic patches; the run starts on a mesh of its own, joined by the sliding join.

Why F-1079's T6 did not find 2: its case of this generator gives no `mesh.sector_angle`, so the mesh is refused with VC110 at
that key, which the test does not count as "not built".

## Design

**D1, the patches a join made.** One function beside the join's use in `sim/sliding.rs`, `join_patches(case)`, gives `WRAP_A` and
`WRAP_B` of `rcfd_mesh::sliding_periodic`, by those constants, when the mesh `validate_case` checks was made by the periodic
sliding join, and nothing otherwise. That is: the generator is `annulus_3d_sector_cylindrical_interface`, or `[mesh.sliding]` names a
sector pair of a mesh file (D3). MG002 passes over an empty patch with a name of that list. The join refuses a mesh that has a patch with
one of these names, so in a joined mesh they are its own. No name prefix, no second list.

**Departure from the lead's words**, for the lead to weigh: the message asks for the exemption "only when `[mesh.sliding]` is enabled
with the kind that makes them". Case 2 shows that the same join makes the patches without the table, and that such a case runs. The goal
("no MG002 for the patches the sliding join makes itself") and point 2 of the message (a fault of the same kind, small, with a
seed) cover it, so the condition is the join, not the table. The seed asked for, the same names empty without `[mesh.sliding]`, is J2: a mesh file.

**D2, everything else keeps MG002.** The loop over zones is not touched.

**D3, a named sector pair is checked on the mesh its run starts on.** For `[mesh.sliding]` with `interface` naming a pair declared a sector
(ADR 1231 D2), and no error of the sliding checks, `validate_case` takes the pair's joined mesh at offset 0 with its zone `rotor`, by the functions
`new_sliding` calls. Every other case is built by `build_mesh` as before. A refusal is VC110 as before. It is a fault of the same kind
(a false error on a sliding sector), small, with a seed (J1), so it is corrected here by point 2 of the lead's message.

The gate of `start_run` is not touched. No default, golden or test is changed.

## Checks

`crates/rcfd-api/tests/validate_case_sliding_join_f1270.rs` (J1, J2) and a unit test in `validate_case.rs` (J3).

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| J1 | a1 | seven cases, each run 3 steps without a failure and validated: sector sliding and frozen, annulus sliding and frozen, planar sliding, named sector sliding, named annulus sliding: error-level diagnostics | 0 on 7 of 7 | the goal | 0 | exact | code verification |
| J2 | a2 | a box mesh file with two empty patches that bear the join's names, no `[mesh.sliding]`: MG002 | exactly 2, at the two names | the goal; the lead's seed | 2 | exact | code verification |
| J3 | a2 | a mesh of the sector join at offset 0 with a further empty patch `spare` and an empty cell zone `void`, with `[mesh.sliding]`: MG002 | exactly 2: `boundaries.spare`, `mesh` (void) | the goal; the lead's seeds | 2 | exact | code verification |
| W1 | a3 | the sweep below, class T: every error-level diagnostic on a case that builds | each named with code, case and cause; 0 unnamed | the goal | all named | exact | code verification |
| W2 | a3 | the sweep, class F: as W1 | as W1 | the goal | all named | exact | code verification |
| D1 | defaults | the reports (diagnostics, spec, graph) of class F, base against head | equal bytes, less the project folder's path | rule 3 | equal | exact | unchanged default output |
| B1 | a2, defaults | unedited: the three `validate_case_mesh_topology*` files, `validate_case_faulty_cells_f1248`, `participation_checks_f1118`, `sliding_sector_named_interface_f1092`, `sliding_sector_case_f711`, `baseline_hashes`, the lib tests of `rcfd-api` | 0 failed | rule 7 | 0 | exact | unchanged default output |
| Q1 | rule 7 | `fmt_check.py`, clippy `-D warnings` of `rcfd-api`, `docs_site`, the proposal check against a scratch copy of the roadmap that holds F-1270, every tracked `*.mutation.patch` applies, `process_report.py --check` (only `docs/adr/index.md` may be not current) | as stated | the rules | met | exact | code verification |

J3 is a unit test because a case cannot make its mesh: the generator has no further patch, and the split of a named pair leaves empty
patches and zones out before the join.

**The sweep.** Class T, "test-written": the cases for which `Simulation::new` succeeds in the non-ignored tests of `rcfd-api`, `rcfd-mcp`,
`rcfd-runner` and `rcfd-workspace` (test files and lib tests), also in the programs these start. In a scratch copy of the corrected head, never committed, a
hook round `Simulation::new` writes each distinct case (its settings as JSON) once per process with its error-level diagnostics from
`validate_case` on the same settings and folder, and, where there are errors, whether 2 further steps of a fresh simulation run without
failure. The project's confinement of files is left out: the folder is the drive. A test binary gets at most 15 minutes; one that needs more is named. Class F, "files":
every tracked `.toml` or `.json` file that has a `mesh` table with `source`, `generator` or `file`, or `materials` with `mesh`, validated in place with
its project as the root. A file whose mesh is not in the repository cannot be built and is counted apart.
**The two counts are registered in an amendment before the diagnostics are read.** Estimate: 1500 and 250.

Then each error is sorted: a case that does not run (no fault); a seed written to have that error; or a false error, which is
corrected here if it is of the kind of D1 or D3, small and seeded, and otherwise named as a follow-up.

## Mutations

Each once, in a `git archive` copy with a target folder of its own.

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | the exemption is taken out | J1 (committed as `validate_case_sliding_join_f1270.mutation.patch`) |
| MU2 | the names are exempt in every mesh | J2 |
| MU3 | every empty patch of a joined mesh is exempt | J3 |
| MU4 | the zones of a joined mesh are exempt too | J3 |
| MU5 | the named sector is built by `build_mesh` | J1 |

## Decision rule

**Done** if every row holds in one run on one commit and every mutation is caught. A false error that the sweep finds and this record does
not correct leaves the item done if it is named with a follow-up, as the goal allows. **Partial** otherwise.

## Not covered

Solid cases beyond class F; ignored tests; cases of the other crates' tests; a case that builds but fails in a later step.

## Open questions for the maintainer

None.

## Amendment 1, 2026-12-22: the counts of the sweep, and a set-up of J3

Written before any diagnostic of the sweep was read and before the registered run of J1 to J3. No limit is changed.

**The brief** whose house rules hold for this branch is `docs/adr/briefs/f1034-land.md` ([the brief](briefs/f1034-land.md)); F-1270
itself was issued by message.

**Counts.** Class T: 2042 distinct cases from the 549 test programs of the four crates (none reached the 15 minutes), of them 65 built inside
the programs `rcfd` and `rcfd-mcp` that the tests start; estimate 1500. The record of one (a run stopped by its test) is cut short; it is looked at by hand. Class F: 242 files, 233 tracked files and 9 cases written out from the texts in the
Studio's tests and measuring scripts and in `python/tests`; estimate 250.

**J3.** Its case text named no solver, and the default solver is refused with `[mesh.sliding]`, so the text did not parse when the lib tests
ran as part of the sweep. It gains a `[solver]` table; nothing else of the test changes.

**An existing test that this item's goal breaks.** The same runs show it: `crates/rcfd-api/tests/rotor_walls_f1250.rs` (ADR 1301, W3) records
digests of the diagnostics of ten sliding cases, and those of the generated sector (`rotating` and `rest`, entries 2 and 7 of `RECORDED`) hold the two
false MG002. Without them the digest is `0x29408f300d7c78bc`, the value recorded for the annulus. No form of a1 keeps the old digests. The
test is not edited: its edit needs the maintainer's word (rule 2). It is left red, and named in the results.

## Amendment 2, 2026-12-22: what the sweep found, and two more corrections (D4, D5)

Written after the diagnostics were read and before any code of D4 and D5 or any run of their checks. No limit is changed.

**Class F:** 0 false errors. The 59 flow files that build have no error; every flow file with an error does not build.
**Class T:** 91 of 2041 cases have an error. The 2042nd record is empty: `case_revisions_f1034` ended an `rcfd-mcp` process while it wrote.
A second run of that test program gave 8 cases, whose errors are listed in the results. Sorted:

| Cases | Diagnostic | Sort |
|---|---|---|
| 69 (and 1 that does not run) | VC240 `particles.enabled`: `pa_evaporation`, `pa_breakup`, `pa_dispersion` | **false**: the case has no `[particles.evaporation]`, `[particles.breakup]` or `[particles.dispersion_from_model]` |
| 1 | VC240 `turbulence.model`: `tu_plugin` (`rsm_tree`, `c6_plugin_key_equals_model_key`) | **false**: the plugin `rsm` runs with piso and pimple |
| 3 | SV001 and VC240 `solids` (`coupled_cht`) | **false**: solids in a flow solved with `algorithm = "coupled"` (ADR 0029) |
| 4 | VC200 `regions.r1.cell_zone` (`rotr`) | seed of F-1032, F-1034 and F-1076 |
| 9 | VC200, VC220, VC261 (`participation_checks_f1118`) | seeds of F-1118: an interface or pair on an excluded zone |
| 2 | VC260 (`region_roles_f1117`) | seed of F-1117: two roles of one zone |
| 2 | MG003 (`validate_case_mesh_topology*_f1079`, T1) | seed of F-1079: a part joined to nothing |

**D4.** These three groups are optional without a default, so a case without them has no `enabled` key, and a condition `enabled = false` does not
hold on an absent key. In `rules.rs`, `eq false` on an absent `....enabled` key holds: a group that is not there is off. Of the two rule files
only these three conditions read such a key (the others read keys that every resolved case has). The registry's lines stay, since a mutation patch of F-1109 has one as context.

**D5.** `tu_plugin` also holds for the plugin `rsm` with piso or pimple, as `turb.rs::check` has it.

**Not corrected, a follow-up:** the solids rule. SV001 is wrong for the coupled algorithm, and `feature_registry_f1108.rs` holds the text of the
registry's line, so a correction needs an edit of an existing test. Until then `start_run` refuses a conjugate case with a solved flow.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| J4 | a3 | a particle case with simple and none of the three groups, run 3 steps and validated: errors; then each group enabled in it: VC240 | 0; then one naming its condition, 3 of 3 | the goal; F-1109 | 0; 3 | exact | code verification |
| J5 | a3 | the plugin `rsm` with piso, run 3 steps and validated: errors; the plugin `k_omega_sst` with piso: VC240 of `tu_plugin` | 0; 1 | the goal; F-1109 | 0; 1 | exact | code verification |
| W3 | a3 | the 91 cases of class T validated again on the corrected head | errors on exactly the 20 of the table above that are seeds or the follow-up | the table | 20 | exact | code verification |
| B2 | rule 7 | unedited: `rules_w19c`, `feature_registry_f1108` to `f1113`, `f1140`, `f1230`, `validate_case_feature_rules_f1116` | 0 failed | rule 7 | 0 | exact | unchanged default output |

Mutations: MU6, the change of `rules.rs` taken out (caught by J4); MU7, an absent key equals `false` for `enabled` conditions of every value (J4
or B2); MU8, `tu_plugin` holds for every plugin with piso (J5).

J4b, with the code: a unit test of `rules.rs`, that an absent `....enabled` key equals `false` and no other value, and that no other absent key does. It is the
test for MU7.

## Addendum 1: results (2026-12-22)

Written by Claude Opus 5.6 (`claude-opus-5-6`). Nothing above is changed. One run of each check at 370fea5a9, whose code is that of the commit
"F-1270: an optional group ...".

| Id | Limit | Measured | Met |
|---|---|---|---|
| J1 | 0 errors on 7 of 7, each runs 3 steps | 7 of 7 | yes |
| J2 | exactly the 2 MG002 | the 2 | yes |
| J3 | exactly `spare` and `void` | those 2 | yes |
| J4, J4b | 0 errors; 3 of 3 name their condition; as stated | 0; 3 of 3; as stated | yes |
| J5 | 0; 1 | 0; `tu_plugin` | yes |
| W1 | 0 unnamed | 91 cases with errors, all in Amendment 2's table | yes |
| W2 | 0 unnamed | 0 false errors in 242 files | yes |
| W3 | errors on exactly 20 of the 91 | 20 (17 seeds, 3 of the follow-up) | yes |
| D1 | equal bytes | 242 of 242 | yes |
| B1, B2 | 0 failed | 0 failed in 20 test programs; `rcfd-api` lib 169 passed, 5 ignored; `baseline_hashes` 3 passed, 1 ignored | yes |
| Q1 | as stated | `fmt_check` clean; clippy exit 0; `docs_site` 2 passed; 403 of 403 patches apply; F-1034's proposal passes; F-1270's passes against a scratch roadmap that holds F-1270, without the base check, which needs a commit of main that holds the item (`base` is 5c9d1859b until then); `process_report.py --check` only the index | yes, with that exception |

Mutations MU1 to MU8: 8 of 8 caught, each by the test named for it (MU7 by J4b). MU8's first start stopped in the script, before a build: its text
to replace was not unique.

**Notes on the sweep.** J3 failed on its first run, inside the sweep, before Amendment 1 corrected its text. Two more tests failed in the sweep:
`rotor_walls_f1250` (below) and `run_records_adr0734`, which compares the path of `rcfd.exe` and met mixed slashes of the scratch set-up; it passes in E1.
The empty record stays unread; the second run of its program gave 8 cases, one with an error, the `rotr` seed. W3 took the 9 cases of
`participation_checks_f1118` from a new run of that test program, because their folders were gone. The sweep's test programs were not run again
after D4 and D5; the hosted gate covers them. Ignored tests were not run.

**What still fails:** `rotor_walls_f1250`, W3, 2 of its 10 digests, as Amendment 1 says. In a scratch copy with the two values replaced it passes, 2 of 2.

**E1 of F-1034** (a4) passed 62 of 62: ADR 1250 Addendum 6.

Size (actual): done; 0; 1; 1; 900000. The last value is an estimate.

Decision by the registered rule: **done**. The branch turns one existing test red until the question below is answered, so it is not to be merged before.

### Open questions for the maintainer

1. **Two digests of `crates/rcfd-api/tests/rotor_walls_f1250.rs`** (`RECORDED`, entries 2 and 7) hold the two false MG002 of the generated sector. (a) Replace
   both `0x2872_38c1_86d3_91bb` by `0x2940_8f30_0d7c_78bc`, the value already recorded for the annulus; nothing else changes. (b) Keep the test and
   the false MG002, so that `start_run` refuses sliding sectors. Recommended: (a).

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1312, 2026-12-22, done: validate_case gives no MG002 for the two patches a periodic sliding join makes itself (sector generator with or without [mesh.sliding]) and checks a sliding named sector pair on the mesh its run starts on; every other empty patch or zone keeps MG002 (7 of 7 running cases without an error, 3 of 3 seeds). A sweep of 2042 test-written cases and 242 files found two more false refusals, both corrected: VC240 for particles without the optional groups (69 cases) and for the plugin rsm with piso (1); the solids rule SV001 with the coupled algorithm (3 cases) is a follow-up. Reports of the 242 files keep their bytes; 8 of 8 mutations caught. Held for the maintainer: two recorded digests of rotor_walls_f1250.rs hold the false MG002, so that test fails until they are replaced.

> Follow-up: The solids setup rule allows the coupled algorithm's solved flow; deps F-1270, F-1108; acceptance: Every limit not stated here is registered in the ADR before the run. validate_case gives no SV001 and no VC240 on solids for a case with solids and solver.algorithm = coupled whose flow is solved (the 3 cases of coupled_cht that ADR 1312 names), and start_run starts it; solids with a segregated algorithm and an unfrozen flow keep both errors, on at least two seeded cases; the edit of feature_registry_f1108.rs that the changed registry line needs is approved by the maintainer first.

## Answers of the maintainer (2026-12-22)

Question 1: option (a). The maintainer's answer of 2026-12-22 (third list, 7) approves the two values. The lead replaced `RECORDED` entries 2 and 7 of
`crates/rcfd-api/tests/rotor_walls_f1250.rs`; nothing else of that file changed.
