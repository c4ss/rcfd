# ADR 0965: F-1112 registration: the requirements and conflicts of the solid analyses in the feature registry, taken from the checks the solid case makes today, with the one-analysis-per-case rule, seeded agreement, the solid case files of the repository and an on-and-off round trip of the case text

Status: **REGISTERED 2026-11-30, written before any code of F-1112 and before any run of its checks.** Before this text
nothing of F-1112 was written in the repository and nothing was run; the code was read (below). Results go in the addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1112-registry-solid-analyses.md` ([the brief](briefs/f1112-registry-solid-analyses.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1112-registry-solid-analyses`,
at the brief's commit 174e7342 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1112-registry-solid-analyses-scratch`. Parent: the plan
[ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) (key
`registry-group-solid-analyses`, its A5); the registry of
[ADR 0947](0947-f1108-registration-feature-registry-data-file-and-its-schema-checks.md) and
[ADR 0955](0955-f1108-registration-adr-0947-checks-run-unamended.md); group 1 in
[ADR 0956](0956-f1109-registration-flow-model-requirements-and-conflicts-from-the-checks.md) and
[ADR 0960](0960-f1109-registration-switch-restore-and-adr-0956-checks-again.md); group 2 in
[ADR 0963](0963-f1110-registration-zone-and-patch-feature-conditions-from-the-checks.md), whose form this registration
follows.

Size (agent): done; 0; 0; 2; 350000

## The item

The acceptance of F-1112, as `docs/roadmap.json` holds it (read with a script at 174e7342) and as the brief quotes it,
equal:

> Every limit not stated here is registered in the ADR before the run. As group 1 for the tables of the solid case schema (crates/rcfd-api/src/solid_case.rs), with the one-analysis-per-case rule and the tables refused together (for example [loads] with [rotating]) as conflicts; every solid case file of the repository gives the same results. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Its note asks for ADR 0947's A3b to be run again on the registry it extends.

"As group 1" reads the clauses of F-1109's acceptance (ADR 0956) for this group, as ADR 0963 did: **c1** each feature of
the group is in the registry with its switch, attachment, requirements and conflicts, taken from the checks the code makes
today and cited by file and function; **c2** for each condition, on at least two seeded cases, the registry's rule fires
exactly where the existing check refuses; **c3** the solid case files of the repository: each feature at its default in at
least one, and every file gives the same results (the code's verdict on it unchanged and the registry raising nothing on a
file the code accepts); **c4** turning the feature on and off leaves a case text byte-equal to the original; **c5** the
one-analysis-per-case rule and the tables refused together are conflicts (inside c1 and c2); **c6** defaults keep their
bits, `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

The group is the 15 features whose `group` is `F-1112` in `crates/rcfd-api/rules/feature_registry.json` (F-1108): modal,
buckling, prestressed_modal, rotating, cyclic_modal, harmonic, transient, direct_harmonic, radiated_sound, time_stepping,
fatigue, random_vibration, nonlinear, reduction, superelements. The title's "static" is the default analysis (the off
value of `modal`, `analysis.type = static`) and is no feature; "Coriolis and Campbell" are keys of `[rotating]`; "cyclic"
is `cyclic_modal` here (the constraint `[cyclic]` is F-1113's feature).

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. ADR 0942 in full, ADR 0963 in full; ADRs 0947 and 0955 by a
search for their solid-case text. The acceptance and note of F-1112 in `docs/roadmap.json` (by a script). Code at 174e7342:

- `crates/rcfd-api/src/features.rs` in full; the 28 solid entries and the solid not-features of
  `crates/rcfd-api/rules/feature_registry.json` (by a script), its list boundaries (`conditions_f1110` lines 5 to 64,
  `conditions` 65 to 184); the first lines and hunk headers of the four committed patches `feature_registry_f1108`,
  `feature_registry_f1109`, `feature_registry_f1109_restore` and `feature_registry_f1110` `.mutation.patch`.
- `crates/rcfd-api/tests/feature_registry_f1108.rs` in full; `feature_registry_f1110.rs` lines 1 to 135 and 520 to 1039;
  the test names and global assertions of `feature_registry_f1109.rs` and `feature_registry_f1109_restore.rs` (by a search).
- `crates/rcfd-api/src/rules.rs` lines 1 to 70, 150 to 215 and 440 to 600 (the F-240 grammar and evaluation: a path
  absent from the settings makes a `path` condition false; `ne` with the value `null` holds for any present value; a
  `count` of an absent path is 0).
- `crates/rcfd-api/src/case_text.rs` lines 139 to 205 (`toml_set`: a key of a missing table appends a blank line, the
  header and the key at the end of the text).
- `crates/rcfd-api/src/solid_case.rs`: `schema` (182 to 485), `parse_toml_in` (713 to 785, the order of the checks),
  `given` (813), `semantic_errors` (825 to 1086), `analysis` (1141), the refusals of `build` by a search (1288 to 1600),
  `intermediate_schema` and `split_intermediate` (2117 to 2236), `intermediate_errors` (2318 to 2420),
  `intermediate_analysis` (2423), `nonlinear_schema` and `split_nonlinear` (2645 to 2710), `nonlinear_errors` (2764 to
  2826), the table lists `DYNAMIC_TABLES`, `MODEL_DATA_TABLES` (3025 to 3036), `ADVANCED_TABLES` (4249), `PART2_TABLES`
  and `ALL_ANALYSES` (4785 to 4806), the fields of `dynamic_fields`, `advanced_fields` and `part2_fields` (by a search),
  `dynamic_errors` (3595 to 3891), `advanced_errors` (4474 to 4593), `without_creep_temperature` (5112),
  `coriolis`, `split_campbell`, `campbell_errors`, `part2_table` (5146 to 5214), `part2_errors` (5299 to 5516).
- The solid case files of the repository: a search of every `.toml` file outside `target`, `node_modules` and `.claude`
  for a line opening a material table finds 38 (3 in `bench/speed`, 9 in `crates/rcfd-api/tests/solid_cases`, 26 in
  `crates/rcfd-api/tests/solid_cases_si`), each ending in a newline; 20 of them hold one table of the group, one holds
  two (`direct_harmonic_bar.toml`: `[direct_harmonic]` and `[radiated_sound]`).

**Arithmetic beforehand.** The conditions of D2 number 103 (33 of the one-analysis rule, 33 of the three shared refusals
of the eleven analysis tables, 7 of modal, 9 of reduction, 7 of superelements, 14 others). The seeds of D5 number 312
(D5 counts them). Z4 makes at most 38 times 15 round trips, less those where the feature is already on in the file
(estimate: 21 such pairs, so about 549). No published source is needed: the registry is data about the code's own keys
and checks, compared with the code's own output. No vendor document was read or used (rule 4).

## Design

**D1. What a requirement or conflict is.** As ADR 0963 D1, for the solid case: a refusal that the solid case's checks emit
while the feature is on and that depends on a setting outside the feature's own table: another feature's table, a key of
`analysis`, `solver`, `output`, `loads`, `materials` or `cyclic`, or a count of the entries of a named table.
`enforced_by` is `solid_case.rs::<fn>` of the function that emits the diagnostic. The checks are those `parse_toml_in`
runs on every solid case file before any mesh is built (`semantic_errors` always; `intermediate_errors`, `dynamic_errors`,
`advanced_errors`, `part2_errors` with `campbell_errors` when a table of the extension schema is present;
`nonlinear_errors` with `[nonlinear]`). Refusals of `build` need the mesh and are not covered (below).

**D1'. The settings of a solid case.** Every refusal of the group reads presence by `SolidCase::given` (solid_case.rs,
line 813), which walks the file as parsed by TOML, not the tree with defaults (`[analysis]` is refused with an analysis
table when it is in the file, whatever it holds). So the settings a group 4 condition is evaluated on are the file as
parsed by TOML, as JSON, with no default filled in; a key at its default reads as absent, and each condition is written so
that absent means the default (`solver.method ne direct` is false without the key, as the default is direct). A new
function `solid_settings(text) -> Result<Value, String>` in `features.rs` gives them. The switches of the group work on
this form: an `absent` switch is on when its table is in the file; `modal` when `analysis.type` is `modal`;
`superelements` when it has an entry. The default solid case of A5 (F-1108) is not changed.

**D2. The conditions.** G(t) is `{"path": t, "op": "ne", "value": null}` (the table t is in the file); any(S) is `any` of G
over a set. I = buckling, prestressed_modal, rotating (`INTERMEDIATE_TABLES`, line 2117); D = cyclic_modal, harmonic,
transient (`DYNAMIC_TABLES`, 3026); P = time_stepping, fatigue, random_vibration; ALL = the eleven tables of `ALL_ANALYSES`
(4794), that is I, D, nonlinear, direct_harmonic and P. Prefixes: md modal, bk buckling, pm prestressed_modal, rt
rotating, cy cyclic_modal, hm harmonic, tr transient, dh direct_harmonic, rs radiated_sound, ts time_stepping, fa fatigue,
rv random_vibration, nl nonlinear, rd reduction, se superelements. Each row is cited by the line of the `if` or the loop
that refuses.

The one-analysis-per-case rule. Every pair of tables of ALL is refused by exactly one function, by the tables' sets: I with
I by `intermediate_errors` (2325); I with D and D with D by `dynamic_errors` (3721); nonlinear with I by `nonlinear_errors`
(2820); nonlinear with D by `dynamic_errors` (3726); direct_harmonic with I, D or nonlinear by `advanced_errors` (4535); a
table of P with any other of ALL by `part2_errors` (5356). (With `rotating.coriolis = true` and no table of P,
`part2_errors` refuses rotating's pairs a second time, 5213; the conditions below already fire there.) So each analysis
table has one condition per function that refuses its pairs, its partners the other tables of that function's pairs:

| Ids | Feature | Kind | Condition | Enforced by (line) | Diagnostic path |
|---|---|---|---|---|---|
| bk_one_intermediate, pm_one_intermediate, rt_one_intermediate | the I feature | conflicts | any(I without itself) | `intermediate_errors` (2325) | the later table of the pair |
| bk_one_dynamic, pm_one_dynamic, rt_one_dynamic | the I feature | conflicts | any(D) | `dynamic_errors` (3721) | the later of the pair in name order |
| bk_one_nonlinear, pm_one_nonlinear, rt_one_nonlinear | the I feature | conflicts | G(nonlinear) | `nonlinear_errors` (2820) | the I table |
| bk_one_advanced, pm_one_advanced, rt_one_advanced | the I feature | conflicts | G(direct_harmonic) | `advanced_errors` (4540) | `direct_harmonic` |
| bk_one_part2, pm_one_part2, rt_one_part2 | the I feature | conflicts | any(P) | `part2_errors` (5357) | the P table |
| cy_one_dynamic, hm_one_dynamic, tr_one_dynamic | the D feature | conflicts | any(I, D without itself, nonlinear) | `dynamic_errors` (3721, 3726) | a table of the pair |
| cy_one_advanced, hm_one_advanced, tr_one_advanced | the D feature | conflicts | G(direct_harmonic) | `advanced_errors` (4540) | `direct_harmonic` |
| cy_one_part2, hm_one_part2, tr_one_part2 | the D feature | conflicts | any(P) | `part2_errors` (5357) | the P table |
| nl_one_nonlinear | nonlinear | conflicts | any(I) | `nonlinear_errors` (2820) | the I table |
| nl_one_dynamic | nonlinear | conflicts | any(D) | `dynamic_errors` (3726) | the D table |
| nl_one_advanced | nonlinear | conflicts | G(direct_harmonic) | `advanced_errors` (4540) | `direct_harmonic` |
| nl_one_part2 | nonlinear | conflicts | any(P) | `part2_errors` (5357) | the P table |
| dh_one_advanced | direct_harmonic | conflicts | any(I, D, nonlinear) | `advanced_errors` (4540) | `direct_harmonic` |
| dh_one_part2 | direct_harmonic | conflicts | any(P) | `part2_errors` (5357) | the P table |
| ts_one_part2, fa_one_part2, rv_one_part2 | the P feature | conflicts | any(ALL without itself) | `part2_errors` (5357) | the first P table given |

The three shared refusals of an analysis table: `[analysis]`, `[reduction]` and a superelement in the same file. For each of
the eleven tables of ALL, three conditions `<prefix>_analysis`, `<prefix>_reduction` and `<prefix>_superelements`
(bk, pm, rt, cy, hm, tr, nl, dh, ts, fa, rv):

| Ids | Feature | Kind | Condition | Enforced by (line) | Diagnostic path |
|---|---|---|---|---|---|
| bk_analysis, pm_analysis, rt_analysis | the I feature | conflicts | G(analysis) | `intermediate_errors` (2328) | `analysis` |
| cy_analysis, hm_analysis, tr_analysis | the D feature | conflicts | G(analysis) and not any(I) | `dynamic_errors` (3729) | `analysis` |
| nl_analysis | nonlinear | conflicts | G(analysis) | `nonlinear_errors` (2803) | `analysis` |
| dh_analysis | direct_harmonic | conflicts | G(analysis) | `advanced_errors` (4544) | `analysis` |
| ts_analysis, fa_analysis, rv_analysis | the P feature | conflicts | G(analysis) | `part2_errors` (5362) | `analysis` |
| bk_reduction, pm_reduction, rt_reduction | the I feature | conflicts | G(reduction) | `intermediate_errors` (2335) | the table |
| cy_reduction, hm_reduction, tr_reduction | the D feature | conflicts | G(reduction) | `dynamic_errors` (3736) | the table |
| nl_reduction | nonlinear | conflicts | G(reduction) | `nonlinear_errors` (2803) | `reduction` |
| dh_reduction | direct_harmonic | conflicts | G(reduction) | `advanced_errors` (4551) | the table |
| ts_reduction, fa_reduction, rv_reduction | the P feature | conflicts | G(reduction) | `part2_errors` (5369) | the table |
| bk_superelements, pm_superelements, rt_superelements | the I feature | conflicts | G(superelements) | `intermediate_errors` (2338) | the table |
| cy_superelements, hm_superelements, tr_superelements | the D feature | conflicts | G(superelements) | `dynamic_errors` (3739) | the table |
| nl_superelements | nonlinear | conflicts | the count of `superelements` at least 1 | `nonlinear_errors` (2813) | `superelements` |
| dh_superelements | direct_harmonic | conflicts | G(superelements) | `advanced_errors` (4554) | the table |
| ts_superelements, fa_superelements, rv_superelements | the P feature | conflicts | G(superelements) | `part2_errors` (5372) | the table |

The same refusals seen from modal, reduction and superelements, and the refusals of `semantic_errors`:

| Id | Feature | Kind | Condition | Enforced by (line) | Diagnostic path |
|---|---|---|---|---|---|
| md_solver | modal | conflicts | `solver.method` ne direct | `semantic_errors` (1019) | `solver.method` |
| md_reduction | modal | conflicts | G(reduction) | `semantic_errors` (1065) | `analysis` |
| md_intermediate | modal | conflicts | any(I) | `intermediate_errors` (2328) | `analysis` |
| md_dynamic | modal | conflicts | any(D) and not any(I) | `dynamic_errors` (3729) | `analysis` |
| md_nonlinear | modal | conflicts | G(nonlinear) | `nonlinear_errors` (2803) | `analysis` |
| md_advanced | modal | conflicts | G(direct_harmonic) | `advanced_errors` (4544) | `analysis` |
| md_part2 | modal | conflicts | any(P) | `part2_errors` (5362) | `analysis` |
| rd_analysis | reduction | conflicts | G(analysis) | `semantic_errors` (1065) | `analysis` |
| rd_solver | reduction | conflicts | G(solver) | `semantic_errors` (1065) | `solver` |
| rd_superelements | reduction | conflicts | the count of `superelements` at least 1 | `semantic_errors` (1070) | `superelements` |
| rd_vtu | reduction | conflicts | G(output.vtu) | `semantic_errors` (1077) | `output.vtu` |
| rd_intermediate | reduction | conflicts | any(I) | `intermediate_errors` (2335) | the I table |
| rd_dynamic | reduction | conflicts | any(D) | `dynamic_errors` (3736) | the D table |
| rd_nonlinear | reduction | conflicts | G(nonlinear) | `nonlinear_errors` (2803) | `reduction` |
| rd_advanced | reduction | conflicts | G(direct_harmonic) | `advanced_errors` (4551) | `direct_harmonic` |
| rd_part2 | reduction | conflicts | any(P) | `part2_errors` (5369) | the P table |
| se_reduction | superelements | conflicts | G(reduction) | `semantic_errors` (1070) | `superelements` |
| se_solver | superelements | conflicts | `solver.method` ne direct, not G(reduction) and not `analysis.type` eq modal | `semantic_errors` (1056) | `solver.method` |
| se_intermediate | superelements | conflicts | any(I) | `intermediate_errors` (2338) | the I table |
| se_dynamic | superelements | conflicts | any(D) | `dynamic_errors` (3739) | the D table |
| se_nonlinear | superelements | conflicts | G(nonlinear) | `nonlinear_errors` (2813) | `superelements` |
| se_advanced | superelements | conflicts | G(direct_harmonic) | `advanced_errors` (4554) | `direct_harmonic` |
| se_part2 | superelements | conflicts | any(P) | `part2_errors` (5372) | the P table |
| bk_loads, pm_loads | buckling, prestressed_modal | requires | the count of `loads` at least 1 | `intermediate_errors` (2344) | `loads` |
| rt_loads | rotating | conflicts | the count of `loads` at least 1 | `intermediate_errors` (2353) | `loads.<n>` |
| rt_vtu | rotating | conflicts | G(output.vtu) | `intermediate_errors` (2361) | `output.vtu` |
| cy_cyclic | cyclic_modal | requires | G(cyclic) | `dynamic_errors` (3764) | `cyclic` |
| cy_vtu | cyclic_modal | conflicts | G(output.vtu) | `dynamic_errors` (3788) | `output.vtu` |
| hm_mode_loads | harmonic | conflicts | `harmonic.load` eq mode and the count of `loads` at least 1 | `dynamic_errors` (3803) | `loads.<n>` |
| hm_model_loads | harmonic | conflicts | not `harmonic.load` eq mode, and the count of `loads` 0 | `dynamic_errors` (3819) | `loads` |
| dh_loads | direct_harmonic | requires | the count of `loads` at least 1 | `advanced_errors` (4557) | `loads` |
| rs_direct | radiated_sound | requires | G(direct_harmonic) | `advanced_errors` (4511) | `radiated_sound` |
| rv_base_loads | random_vibration | conflicts | `random_vibration.excitation` eq base and the count of `loads` at least 1 | `part2_errors` (5497) | `loads` |
| rv_force_loads | random_vibration | conflicts | not `random_vibration.excitation` eq base, and the count of `loads` 0 | `part2_errors` (5504) | `loads` |
| nl_solver | nonlinear | conflicts | G(solver) | `nonlinear_errors` (2803) | `solver` |
| nl_bbar | nonlinear | conflicts | `nonlinear.formulation` eq incompatible and the count of `materials` whose `formulation` is bbar at least 1 | `nonlinear_errors` (2792) | `nonlinear.formulation` |

`[loads]` with `[rotating]`, the acceptance's example, is `rt_loads`. Tables of the group with no refusal across tables
today: `transient` (its keys only, 3838 to 3889) and `time_stepping` (its keys only; the materials that need it are
F-1113's), so they have only the rows of the rule and the shared refusals. The code makes no check of `modal` against the
tables of F-1113 beyond these.

**D3. Where the conditions are written.** As ADR 0963 D3: a new optional top-level list `conditions_f1112` of the data
file, inserted as new lines after the closing line of `conditions_f1110` (line 64) and before `"conditions": [`, so that
no existing line changes and the four committed patches keep applying. In `features.rs`: one added line in
`TOP_LEVEL_KEYS` (`"conditions_f1112",`), one added line in `FeatureRegistry::parse` after the merge of
`conditions_f1110` (`merge_group_conditions(&doc, "conditions_f1112", "F-1112", &mut features)?;`), and three functions
appended (D1', D4). The tests of F-1108, F-1109 and F-1110 count only their own lists and stay unedited.

**D4. The round trip of an absent switch.** `switch_set` and `switch_restore` (ADRs 0956, 0960) return nothing for an
`absent` switch, and 13 of the 15 features have one. Two functions are appended to `features.rs`:
`table_switch_set(text, feature, value)`: for an `absent` switch, `toml_set` of each key of the object `value` under the
switch's path (the table is appended at the end of the text, `case_text.rs` 196 to 203); `None` for another switch form or
an empty object. `table_switch_restore(text, original, feature)`: for an `absent` switch whose table `original` does not
hold, every line of a table at the path or under it is removed, each header with one blank line before it; `None` when
`original` holds the table, for another switch form, or when nothing is removed. Modal (a value switch) uses
`switch_set` and `switch_restore`, superelements (an `empty` switch) `switch_set` with a probe entry and `switch_restore`,
as ADR 0963 D6. Probes: buckling `{factors = 2}`, prestressed_modal `{modes = 2}`, rotating `{modes = 2}`, cyclic_modal
`{modes = 2}`, harmonic `{modes = 2}`, transient `{steps = 1}`, direct_harmonic `{loss_factor = 0.0}`, radiated_sound
`{density = 1.2}`, time_stepping `{steps = 1}`, fatigue `{frequency = 1.0}`, random_vibration `{damping_ratio = 0.02}`,
nonlinear `{steps = 1}`, reduction `{modes = 0}`, modal the value `"modal"`, superelements the entry `f1112_probe` with
`{set = "probe"}`. The middle text must parse as TOML, the feature must be on in it and its table must hold exactly the
probe (for superelements one entry more, the probe among them); the last text must equal the original byte for byte. A
file where the feature is already on is not round-tripped for an absent or value switch (the on edit would change
nothing) and is counted as such; superelements adds its probe beside the entries.

**D5. Tests.** A new file `crates/rcfd-api/tests/feature_registry_f1112.rs` (header `ADR 0965`, `F-1112`); helpers
copied from `feature_registry_f1110.rs` (a test file cannot import another's). A seed is a solid case text: the base (a
box of `lengths = [1.0, 1.0, 1.0]` and `divisions = [1, 1, 1]`, one elastic material `steel`) and the snippets of the
tables it holds. "The existing check refuses": `SolidCase::parse_toml_in(text, ".")` returns a diagnostic whose path is
one of the seed's expected paths and whose message holds a fragment copied from the code's message literal (the checking
functions are private; `parse_toml_in` runs every one of D1 and the path and fragment identify the refusal). "The
registry's rule fires": a registry holding only that feature with only that condition reports a violation on
`solid_settings(text)`, and the feature is on there. A seed agrees when both say the same and that is what the seed
expects. Seeds per condition: one violating seed per partner table for the conditions of the rule and of md, rd and se
over a set of tables (110 for the rule, 13 for md, 15 for rd, 13 for se), one violating seed for each other condition;
one holding seed per condition (the feature alone, or with what it requires); and 11 holding seeds where a gate of a
condition fails while its other clause holds: cy_analysis, hm_analysis and tr_analysis with `[buckling]` beside
`[analysis]` (the refusal is then at `[buckling]`'s line, with its name in the message), md_dynamic with `[buckling]`,
se_solver with `[reduction]` and with `analysis.type = modal`, hm_mode_loads with load model and a load, hm_model_loads
with load mode and no load, rv_base_loads with excitation force and a load, rv_force_loads with excitation base and no
load, nl_bbar with formulation full and a bbar material. In all 312 seeds: 143 of the rule (110 violating, 33 holding),
66 of the shared refusals, 20 of md, 24 of rd, 20 of se, 28 of the 14 others and the 11 gate seeds. For the shared refusals and the
analysis refusals of md the fragment names the table (`does not apply: the analysis is [cyclic_modal]`), so a refusal by
another function of the same path does not count.

The solid inventory (Z3): every `.toml` file under `bench/`, `cases/`, `example-projects/` and `crates/*/tests/` (sorted,
`target` and `runs` left out) with a line that opens a table `[materials.`, `[orthotropic_materials.`,
`[viscoelastic_materials.` or `[creep_materials.`; estimate 38 files.

## Checks

The registered run, once each, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-api --release --test feature_registry_f1112 -- --test-threads=1 --nocapture` (Z1, Z2, Z3a, Z3c,
   Z4, N1s);
2. `cargo test -p rcfd-api --release --test feature_registry_f1108 -- --test-threads=1` (DE1);
3. `cargo test -p rcfd-api --release --test feature_registry_f1109 --test feature_registry_f1109_restore --test feature_registry_f1110 -- --test-threads=1`
   (DE4);
4. `cargo test -p rcfd-api --release --lib` (DE2);
5. `cargo test -p rcfd-api --release --test case_hashes_w48u --test w48v_case_hashes --test case_schema_page` (Z3b, DE3);
6. `cargo test -p rcfd-api --release --test baseline_hashes` (B1).

| Id | Clause | Check (test; model it runs on) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| Z1 | c1, c5 | the 15 features whose group is F-1112 are in the built-in registry, each with a switch and at least one `checked_by`; `conditions_f1112` holds exactly the 103 ids of D2, each with `enforced_by` a function of `solid_case.rs`, merged into a feature of the group; ADR 0947's schema and reference problems are 0 for the whole registry (`z1_group_entries_and_conditions`; the built-in registry) | 15 features, 103 conditions, 0 problems | the acceptance (c1, c5) | 15, 103, 0 | 1 | code verification |
| Z2 | c1, c2, c5 | the 312 seeds of D5; on each the feature is on and the registry's rule fires exactly when `parse_toml_in` returns the seed's diagnostic (`z2_registry_fires_exactly_where_the_check_refuses`; seeded solid case texts) | 312 of 312 seeds agree, every condition with at least 2 seeds | the acceptance (c2: "at least two seeded cases", "exactly where") | 312 of 312 | 1 | code verification |
| Z3a | c3 | for each group feature, the number of files of the solid inventory in which it is at its default by `is_on` on `solid_settings` (`z3_features_at_their_default_in_the_solid_files`; the solid inventory of D5) | at least 1 file for each of the 15 features | the acceptance (c3) | 15 of 15 | 1 | unchanged default output |
| Z3c | c3 | every file of the solid inventory: `parse_toml_in` accepts it, and the group's conditions raise no violation on its `solid_settings` (the code accepts it and the registry agrees) (`z3c_solid_files_accepted_and_no_violation`) | at least 38 files, all accepted, 0 violations | the acceptance (c3: "every solid case file of the repository gives the same results") | 38, 38, 0 | 1 | unchanged default output |
| Z3b | c3, c6 | `case_hashes_w48u` and `w48v_case_hashes`, unedited (run 5); `solid_case.rs` is not changed (its diff against 174e7342 empty, shown with `git diff --stat`) | pass; empty diff | the acceptance (c3, c6); rule 3 | pass | 1 | unchanged default output |
| Z4 | c4 | the round trip of D4 on every file of the solid inventory and every group feature off in it (and superelements in every file) (`z4_on_and_off_restores_the_case_text`) | 0 failures, at least 1 round trip per feature | the acceptance (c4) | 0 failures, about 549 round trips | 1 | code verification |
| N1s | c1, c2, c4 | negative controls: (a) `rt_loads` with its kind turned to `requires`: Z2's comparison disagrees on both its seeds; (b) a `conditions_f1112` entry naming the feature `porous` (group F-1110): a parse error naming it; (c) an entry with the id `po_alg` of `conditions_f1110`: a parse error "duplicate id po_alg"; (d) an entry with an unknown key `colour`: a parse error naming it; (e) the round trip given an on edit that changes nothing: reported as not toggled; (f) given a restore that returns the middle text: reported as not byte-equal (`n1_wrong_inputs_are_refused`) | 6 of 6 refused as stated | rule 16 | 6 of 6 | 1 | code verification |
| DE1 | c1, c6 | `feature_registry_f1108` unedited: A1, A2, A3b, A4, A5, N1 pass on the extended registry (A3 stays its ignored record); the run of A3b the item's note asks for (run 2) | 6 passed, 0 failed | ADR 0955's limits; the item's note | 6 passed | 1 | code verification |
| DE4 | c1, c6 | `feature_registry_f1109` (G1, G2, G3a; its two known-miss records stay ignored), `feature_registry_f1109_restore` (G4r, N1r) and `feature_registry_f1110` (Z1, Z2, Z3a, Z4, Z5, N1z) unedited (run 3) | 11 passed, 0 failed | ADRs 0960 and 0963's limits | 11 passed | 1 | code verification |
| DE2 | c6 | `cargo test -p rcfd-api --release --lib` (run 4) | 0 failed | rule 7 | 0 failed | 1 | unchanged default output |
| DE3 | c6 | `case_schema_page` unedited (run 5) | pass | rule 3 | pass | 1 | unchanged default output |
| B1 | c6 | `baseline_hashes` unedited (run 6) | pass | rule 3; the acceptance (c6); the tolerance table, row "Bit-identity of default output" | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. Every limit is exact, so the margins are 1.

Beside these, by rule 7: before the registered run `python scripts/fmt_check.py rcfd-api` and
`cargo clippy -p rcfd-api --all-targets -- -D warnings`; after it `cargo test -p rcfd-cli --release --test docs_site`,
`git apply --check` of the five committed patches (`feature_registry_f1108`, `feature_registry_f1109`,
`feature_registry_f1109_restore`, `feature_registry_f1110`, `feature_registry_f1112`), `python scripts/roadmap_proposals.py
check --start 1141 docs/roadmap/proposals/0965-F-1112.json` and `python scripts/process_report.py --check`. Each is made
once.

**Defaults (rule 3).** No golden, schema, CLI help, tools list, case hash table or `baseline_hashes.rs` is touched; no
additive golden edit is needed. No solver file and no line of `solid_case.rs` is changed. The edited existing files are the
data file (lines added, none changed) and `features.rs` (two lines added, three functions appended); nothing outside the
tests reads the registry or calls the new functions, so no case, mesh or call changes. Z3b, DE2, DE3 and B1 check it.

## Negative controls and mutations (rule 16)

N1s holds the negative controls. Mutations, each run once on a `git archive` copy of the code commit in the scratch
folder made a git repository of its own, with `--target-dir target/mutation`, `git diff --stat` checked before each (one
file changed), run 1 made for each; the copy is deleted after the runs:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | the data file: `rt_loads` counts `loads` at least 2 instead of 1 | Z2 (the violating `rt_loads` seed, one load) |
| M2 | `FeatureRegistry::parse` does not merge `conditions_f1112` (the added call dropped) | Z1, Z2 |
| M3 | `table_switch_restore` keeps the blank line before a removed header | Z4 |
| M4 | the data file: `hm_mode_loads` loses its clause `harmonic.load` eq mode | Z2 (the gate seed: load model with a load) |
| M5 | `table_switch_set` returns the text unchanged | Z4 |
| M6 | the data file: `se_solver` with `eq` instead of `ne` for `solver.method` | Z2 (both `se_solver` seeds) |

M1 is committed as `crates/rcfd-api/tests/feature_registry_f1112.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-api --release --target-dir target/mutation --test feature_registry_f1112 -- z2_registry_fires_exactly_where_the_check_refuses`,
a test that exists and runs (not ignored). Each mutated line is on the path of the check named: Z2's seeds evaluate the
mutated conditions, Z1 and Z2 read the merged list, Z4 calls the two new functions.

## Decision rule

Done for F-1112 if every clause holds in its registered run with no amendment (Z1, Z2, Z3a, Z3b, Z3c, Z4, N1s, DE1 to
DE4 and B1 all met), the defaults are bit-identical (Z3b, DE2, DE3, B1, no golden or table touched) and each mutation M1
to M6 is caught by a registered check that runs; partial otherwise. A mutation that does not compile is not a run and makes
the item partial.

## Not covered

- Refusals of `build` (solid_case.rs 1288 to 1600), which need the mesh: sets that do not exist, the names of
  `reduction.load_patterns` checked against `loads` (about 1553), the radiating surface set (4623).
- Keys read from the raw file outside the schemas, which a condition path cannot name without a schema problem
  (`condition_paths` resolves every path against the solid schemas): `rotating.campbell` ("split" requires coriolis and
  `[cyclic]`, and the axis and origin of `[cyclic]`, `campbell_errors` 5181 to 5204) and `time_stepping.temperature`
  (required with a creep activation, 5341, F-1113's table besides).
- Refusals the grammar cannot state: the names of `fatigue.mean_loads` and `fatigue.alternating_loads` checked against
  `loads` and against each other (5411 to 5421: a count over a list of strings resolves to a path the schema check
  refuses), the harmonic indices of `cyclic_modal` against `cyclic.sectors` (3775: arithmetic), the modes of `harmonic`
  and `transient` against their own keys (own entry).
- Refusals on a feature's own keys only (required keys, ranges, keys of another kind), which stay with `checked_by`.
- The second refusal of rotating's pairs by `part2_errors` with `coriolis = true` (D2): the conditions of rotating fire
  there already; no condition is added for it.

## Open questions for the maintainer

None of these is taken: each concerns the scope of the item (rule 6).

1. **Keys read outside the schemas and lists of names.** (a) Leave them to F-1116, which evaluates the registry against
   the case and its inventory and can read the raw file (recommended: no existing code of `features.rs` changes); (b) a
   registration under F-1112 (rule 13) that teaches `condition_paths` to accept such paths, an edit of existing code.
2. **The refusals of `build`.** (a) Leave them to F-1116's region inventory, where the sets of the mesh are listed
   (recommended); (b) a mesh context for the solid case, as ADR 0963 D4 made one for MRF.

## Addendum 1: results (2026-11-30)

Commits: registration 6be80e3b; data file, `features.rs` and the new test file 01003ca8; the committed mutation patch,
this addendum and the proposal file in the commit after. Each registered run was made once, on 01003ca8, in the worktree,
with `CARGO_TARGET_DIR` the scratch folder's `target` and `CARGO_BUILD_JOBS=8`.

Before the run, by rule 7: `python scripts/fmt_check.py rcfd-api` found formatting differences in the new test file; it
was formatted with `rustfmt` and the check then passed (exit 0). `cargo clippy -p rcfd-api --all-targets -- -D warnings`:
clean (exit 0). Both before the code commit.

| Id | Limit | Measured | Met |
|---|---|---|---|
| Z1 | 15 features, 103 conditions, 0 problems | 15, 103, 0 | met |
| Z2 | 312 of 312 seeds agree, at least 2 per condition | 312 of 312 over 103 conditions | met |
| Z3a | at least 1 file for each of the 15 features | 15 of 15 (38 files; each at its default in 35 to 38; reduction and superelements on in none) | met |
| Z3c | at least 38 files, all accepted, 0 violations | 38 files, 38 accepted, 0 violations | met |
| Z3b | pass; empty diff | `case_hashes_w48u` 1 passed; `w48v_case_hashes` 0 passed, its one test ignored before this work; 0 failed; the diff of `solid_case.rs` against 174e7342 has 0 lines | met |
| Z4 | 0 failures, at least 1 round trip per feature | 546 round trips byte-equal (35 to 38 per feature), 24 pairs with the feature already on not tried, 0 failures | met |
| N1s | 6 of 6 refused as stated | 6 of 6: (a) 0 of 2 `rt_loads` seeds agree; (b) "feature 'porous' is of group F-1110, not F-1112"; (c) "duplicate id po_alg"; (d) "unknown key 'colour'"; (e) "not toggled"; (f) "not byte-equal" | met |
| DE1 | 6 passed, 0 failed | 6 passed, 0 failed (A3 its ignored record); A3b among them | met |
| DE4 | 11 passed, 0 failed | `feature_registry_f1109` 3 passed (2 known-miss records ignored before this work), `feature_registry_f1109_restore` 2 passed, `feature_registry_f1110` 6 passed | met |
| DE2 | 0 failed | 160 passed, 0 failed (4 ignored before this work) | met |
| DE3 | pass | `case_schema_page` 2 passed | met |
| B1 | pass | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met |

The estimate of Z4 was about 549 round trips; 546 were made, as 24 pairs (not 21) had the feature on already: modal is
on in 3 files, which the estimate left out.

**Mutations**, on a `git archive` copy of 01003ca8 made a git repository of its own, `--target-dir target/mutation`, run
1 made for each; `git diff --stat` showed one file changed before each (M1, M4, M6 the data file; M2, M3, M5
`features.rs`), each compiled, the copy was clean after the runs and was deleted.

| Id | Caught by |
|---|---|
| M1 | Z2 (311 of 312: the violating `rt_loads` seed) and N1s (5 of 6: control (a) has 1 of 2 agreeing) |
| M2 | Z1 (103 problems: no condition merged), Z2 (0 of 312) and N1s (3 of 6) |
| M3 | Z4 (473 failures, not byte-equal) |
| M4 | Z2 (311 of 312: the gate seed, load model with a load) and Z3c (1 violation: a solid file with load model and loads) |
| M5 | Z4 (473 failures, not toggled) and N1s (5 of 6: control (f) stops at the toggle) |
| M6 | Z2 (311 of 312: the violating `se_solver` seed) |

Six of six caught, each by a test that runs in the tip. M6 was expected to be caught on both `se_solver` seeds; it was
caught on the violating one only, since with `eq` the holding seed (no `solver.method`, so the default) does not fire
either. M1 is committed as `crates/rcfd-api/tests/feature_registry_f1112.mutation.patch` (its `# expect-fail:` line names
`z2_registry_fires_exactly_where_the_check_refuses`, which runs).

**Deviations.** None in the code or the runs; the count of M6's seeds is recorded above. No limit was changed, no
registered run was repeated, and no test, ignored record, committed patch, golden or table was edited.

**Not run.** Nothing registered was left out.

**Size (actual):** done; 0; 0; 2; 330000.

**Decision by the registered rule: done.** Every clause holds in its registered run with no amendment (Z1, Z2, Z3a, Z3b,
Z3c, Z4, N1s, DE1 to DE4, B1 all met), the defaults are bit-identical (Z3b, DE2, DE3, B1; no golden or table touched, no
line of `solid_case.rs` changed) and M1 to M6 were each caught by a registered check that runs.

### Open questions for the maintainer

Questions 1 (keys read outside the schemas and lists of names) and 2 (the refusals of `build`) stand as registered above,
not taken.

### For the lead: roadmap entries

> Status of F-1112: done.

> ADR 0965, 2026-11-30, done: 103 requirements and conflicts of the 15 solid analyses (the one-analysis-per-case rule, [analysis], [reduction] and superelements with each analysis table, [loads] with [rotating] and the other tables refused together) taken from the checks parse_toml_in makes today, by function and line of solid_case.rs, in a new conditions_f1112 list of the feature registry on the solid file as parsed; 312 of 312 seeds agree with the checks, the 38 solid case files of the repository accepted with no violation, 546 of 546 on-and-off round trips byte-equal, solid_case.rs, hash tables and baseline_hashes unchanged, 6 of 6 mutations caught.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1, option (a), the keys outside the schemas left to F-1116; question 2, option (a), the mesh-dependent refusals of build left to F-1116. Merged at 16921f4f; F-1112 recorded done.
