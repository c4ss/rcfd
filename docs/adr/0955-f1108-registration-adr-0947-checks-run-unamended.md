# ADR 0955: F-1108 registration: ADR 0947's checks of the feature registry run again on main, with A3 in amendment 1's form from the start and no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-1108 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are ADR 0947's measured numbers from its Addendum 1, not measured again. Results go in
the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1108-feature-registry-unamended.md` ([the brief](briefs/f1108-feature-registry-unamended.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1108-feature-registry-unamended`, at the brief's commit f3c4a578 (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f1108-feature-registry-unamended-scratch`. This is a further registration of
roadmap item F-1108 under rule 13; its parent is
[ADR 0947](0947-f1108-registration-feature-registry-data-file-and-its-schema-checks.md), whose checks it runs again.

Size (agent): done; 0; 0; 0; 110000

## The item and the lead's decision

The acceptance of F-1108 (read from `docs/roadmap.json` by a script; 963 items at f3c4a578), unchanged and equal to the
text ADR 0947 quotes:

> Every limit not stated here is registered in the ADR before the run. A data file in the format of crates/rcfd-api/rules/setup_rules.json lists features, each with name, case kind (flow, solid, set-up), switch (the existing key or table that turns it on and the value or absence that means off), attachment (the key that names its region and the region kinds it takes: cell zone, patch, face zone, node, element or surface set, or none), requirements and conflicts as F-240 conditions over the resolved settings and the mesh context, the existing check that enforces each (by function or rule id; the registry adds no refusal of its own), and validation status with roadmap ids; a test fails when a registered off value differs from case_schema()'s or the solid schema's default, when a switch or attachment path is not in the schema, or when a table of either schema is neither a feature nor listed as not a feature. Nothing in a case changes; no run changes. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Its gap on main: "Every clause holds, but the check of the fields and references (A3) panicked on a test set-up defect
and was replaced by A3b under amendment 1; by the registered rule the item is partial. Nothing of the registry is
missing; a re-run unamended (rule 13) or the lead's decision closes it."

The lead's decision of 2026-11-30 (in the brief): ADR 0947's checks are run again on main, with A3 registered from the
start in amendment 1's form (A3b), the other checks and the mutations M1 to M7 as ADR 0947 registered them, limits
unchanged, no code or data change and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the
maintainer's standing instruction of 2026-11-26 (go with the recommended option always). ADR 0947's clauses are kept:
**c1** a data file in the format of `setup_rules.json`; **c2** each feature with name, case kind, switch, attachment,
requirements and conflicts as F-240 conditions, the enforcing check of each and a validation status with roadmap ids;
**c3** a test fails when an off value differs from the schema default; **c4** a test fails when a switch or attachment path
is not in the schema; **c5** a test fails when a table of either schema is neither a feature nor a listed not-feature;
**c6** nothing in a case and no run changes, defaults keep their bits, `baseline_hashes.rs` and the case and mesh hash
tables pass unedited. Scope that ADR 0947 names as not covered is not this work's.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. ADR 0947 in full (the acceptance and c1 to c6, D1 to D5, the
checks A1 to A5, N1, DE, B1, the mutations M1 to M7, the decision rule, amendment 1 with A3b, Addendum 1 and the answers
of 2026-11-30). The test file on main `crates/rcfd-api/tests/feature_registry_f1108.rs` in full (384 lines). The names
and lines of the functions of `crates/rcfd-api/src/features.rs` (713 lines) and the lines of the seven mutation sites
(below). The first three lines of the committed patch `crates/rcfd-api/tests/feature_registry_f1108.mutation.patch` (its
`# expect-fail:` line names `a1_switches_and_attachments_match_the_schemas`, which exists and is not ignored). The
mutation script of ADR 0947 in its scratch folder (`E:/projects/cfd/w49i-work/f1108-feature-registry-scratch/mutate.py`,
read only), whose seven replacements are the ones run here. ADR 0874's head, for the form. The row "Bit-identity of
default output" of [the tolerance table](../process/tolerances.md).

Two commands were run before this text, neither a registered check: `git apply --check` of the committed patch on
f3c4a578 (it applies), and `git diff --stat 5b96221e HEAD` over `crates/rcfd-api/src`, `crates/rcfd-core/src` and
`crates/rcfd-api/rules`. The second shows that since ADR 0947's base the only change to those trees besides F-1108's own
files is F-1036's Exodus branch in `solid_case.rs` (lines 1220 to 1240, the mesh file reader), which touches no schema.
The region DOFs of F-1062 and F-1063 are in `rcfd-fv`, outside the schemas the registry reads. So no new schema table is
expected; if A2 finds one, that is a result recorded as such, not a reason to change the registry.

No arithmetic beyond the margins (limit over ADR 0947's measured number). No published source is needed (ADR 0947: the
registry is checked against the code's own schemas). No vendor document was read or used (rule 4).

## Design

No design of its own. The design is ADR 0947 D1 to D5; the code is the library, the data file and the test file on main,
none changed. No new test is written: every clause has a test on main (the table below gives the assertion of each), and
A3b, which ADR 0947 added by amendment, is on main as `a3b_every_feature_has_its_fields_and_existing_references` (line 114)
and is registered here from the start. The test A3 (line 70) stays ignored as ADR 0947's record of its set-up defect and is
not run; it is not a check of this registration.

The model of every check is the data file `crates/rcfd-api/rules/feature_registry.json` at f3c4a578 read by
`FeatureRegistry::builtin` (`features.rs` line 381), against `case_schema()` for flow and the union of
`solid_case::schema()`, `intermediate_schema()` and `nonlinear_schema()` for solid (`roots`, line 612). A4 seeds flow
settings through `SettingsTree::from_json(case_schema(), ..).to_json()` (test line 24); A5 uses the flow default and
`SettingsTree::new(solid_case::schema()).to_json()` (line 217).

## Checks

The registered run, each command once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-api --release --test feature_registry_f1108 -- --test-threads=1 --nocapture` (A1, A2, A3b, A4, A5, N1);
2. `cargo test -p rcfd-api --release --lib` (DE);
3. `cargo test -p rcfd-api --release --test case_hashes_w48u --test w48v_case_hashes --test case_schema_page` (DE);
4. `cargo test -p rcfd-api --release --test baseline_hashes` (B1).

Every limit is ADR 0947's (with amendment 1's for A3b), unchanged. Estimates are ADR 0947's measured numbers; every limit
is exact, so each margin is 1. The line is that of the test's one assertion.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | c1, c2, c3, c4 | the built-in registry parses and `schema_problems()` is empty: every switch, variant, attachment, settings and condition path in its schema, every off value equal to the default, every `on` and variant value allowed (`a1_switches_and_attachments_match_the_schemas`, line 47) | 0 problems; at least one flow and one solid feature | ADR 0947 A1: the acceptance (c3, c4); the tolerance table, row "Bit-identity of default output" | 0 (69 features, 41 flow, 28 solid) | 1 | code verification |
| A2 | c5 | `coverage_problems()` is empty: every table of D4 of the flow and solid schemas is a feature or a not-feature; counts printed (`a2_every_table_is_a_feature_or_not_a_feature`, line 65) | 0 uncovered tables | ADR 0947 A2: the acceptance (c5) | 0 (84 flow, 32 solid tables) | 1 | code verification |
| A3b | c2 | every feature has a validation item; every validation item and `group` is an id of the root list of `docs/roadmap.json`; every requirement and conflict has `enforced_by`; `reference_problems` is empty (`a3b_every_feature_has_its_fields_and_existing_references`, line 154) | 0 problems | ADR 0947 amendment 1 (A3b), from A3: the acceptance (c2) | 0 (69 references) | 1 | code verification |
| A4 | c2 | the registry's requirements and conflicts through `violations` and the cited rules SV001, SV002, SV010 through `RuleSet::evaluate` give the same set on six seeded settings (`a4_cited_rules_fire_where_the_registry_rules_fire`, line 210) | 6 of 6 seeds agree | ADR 0947 A4: the acceptance (c2) | 6 of 6 | 1 | code verification |
| A5 | c6 | no feature is on by `is_on` at the flow and solid defaults, and `violations` of the flow default is empty (`a5_no_feature_is_on_at_the_defaults`, line 232) | 0 features on, 0 violations | ADR 0947 A5: the acceptance (c3, c6); the tolerance table, row "Bit-identity of default output" | 0, 0 | 1 | unchanged default output |
| N1 | c3, c4, c5, D1 | the twelve wrong registries (a) to (l) of ADR 0947, each refused naming its cause (`n1_each_wrong_registry_is_refused_naming_its_cause`, line 383) | 12 of 12 refused as stated | ADR 0947 N1: rule 16 | 12 of 12 | 1 | code verification |
| DE | c6 | existing tests unedited and passing: `rcfd-api --lib`; `case_hashes_w48u`; `w48v_case_hashes`; `case_schema_page` (run 2 and 3) | 0 failed | ADR 0947 DE: rule 3; the acceptance (c6) | 0 failed | 1 | unchanged default output |
| B1 | c6 | `baseline_hashes` (run 4) | pass, 0 failed | ADR 0947 B1: rule 3; the acceptance (c6) | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7 and the brief, each once: before the registered run `python scripts/fmt_check.py rcfd-api` and
`cargo clippy -p rcfd-api --all-targets -- -D warnings` (no crate is touched by this work; `rcfd-api` is the crate whose
tests run); after the addendum `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py
check --start 1128 docs/roadmap/proposals/0955-F-1108.json` and `python scripts/process_report.py --check`.

**Defaults (rule 3).** No library, data, test, golden, schema, CLI help, tools list, case hash table or
`baseline_hashes.rs` is touched; the only files of this work are this ADR and its proposal file. A5, DE and B1 check the
bits.

## Negative controls and planned mutations (rule 16)

N1 holds the negative controls. The mutations are ADR 0947's M1 to M7, the same text replacements, each run once on a
`git archive` copy of this branch's head (made a git repository of its own) in the scratch folder, with `--target-dir
target/mutation`; before each run `git diff --stat` shows the one file changed, after it the copy is restored and shown
clean; each runs the whole of `feature_registry_f1108` with `--test-threads=1 --nocapture`. A mutation is reached when a
test that calls the mutated function fails or, if none fails, when the mutated line is on the path of a test that ran (by
the call chain, recorded).

| Id | Mutation (file, line at f3c4a578) | Expected to be caught by |
|---|---|---|
| M1 | the off-value comparison skipped: `if !ok {` to `if false && !ok {` (`features.rs` line 410, in `schema_problems`) | N1 (a), (j) |
| M2 | `coverage_problems` returns no problem: `if !self.covers(case, &t) {` gains `false &&` (line 480) | N1 (d) |
| M3 | the path lookup accepts every path: `Kind::Object(_) => field(s, seg)?,` to `field(s, seg).unwrap_or(s)` (line 640, in `resolve`) | N1 (b), (c) |
| M4 | the rule-id check removed: `} else if !ids.contains(&r.as_str()) {` gains `false &&` (line 521, in `reference_problems`) | N1 (e) |
| M5 | the allowed-value check of `on` and variant values removed: `allowed` returns true for every string (line 595) | N1 (i) |
| M6 | the data file: `energy`'s off value `false` to `true` (`feature_registry.json` line 12), applied as the committed patch `crates/rcfd-api/tests/feature_registry_f1108.mutation.patch` with `git apply` | A1, A5 |
| M7 | `violations` reports a requirement when it holds: `("requires", &f.requires, false)` to `true` (line 555) | A4 |

The committed mutation is ADR 0947's M6 patch, reused as it applies on f3c4a578; no new patch is committed. Its
`# expect-fail:` command (`cargo test -p rcfd-api --release --test feature_registry_f1108 --
a1_switches_and_attachments_match_the_schemas`) names a test that exists and runs.

A mutation that does not compile, or a run that fails for lack of disk space, is not a run and is reported as not run.

## Decision rule

Done for F-1108 if every clause holds in its registered run with no amendment (A1, A2, A3b, A4, A5, N1, DE and B1 all
met in runs 1 to 4), the defaults are bit-identical (A5, DE, B1, no golden or table touched) and each mutation M1 to M7 is
caught by a registered check; partial otherwise. A mutation not run or not caught makes the item partial. A check that
misses is recorded as a miss with its number and cause and is not run again.

## What is not covered

Everything ADR 0947 names as not covered: the requirements and conflicts of the group items F-1109 to F-1113, the set-up
file (F-1123), overset, the readers `list_features`, `set_feature` and `validate_case`, keys read from the raw solid file
outside its schemas, and keeping the validation status current. The test A3 (ignored record) is not run.

## Open questions for the maintainer

None of scope at registration. Any that the run raises go in the addendum.

## Addendum 1: results (2026-11-30)

Commits: registration 477a7489 (alone, the first commit of this work); this addendum and the proposal file after it.
No library, data, test, golden or mutation patch was changed. Each registered run was made once, in the worktree at
477a7489, with `CARGO_TARGET_DIR` the scratch folder's `target` and `CARGO_BUILD_JOBS=8`.

Before the run, by rule 7: `python scripts/fmt_check.py rcfd-api` exited 0 (316 files in 8 batches, no difference);
`cargo clippy -p rcfd-api --all-targets -- -D warnings` exited 0 with no warning.

| Id | Limit | Measured | Met |
|---|---|---|---|
| A1 | 0 problems; at least one flow and one solid feature | 69 features (41 flow, 28 solid), 22 not-features; 0 schema problems | met |
| A2 | 0 uncovered tables | 84 flow and 32 solid tables; 0 uncovered | met |
| A3b | 0 problems | 69 features, 33 with attachments, 3 conditions, 69 references checked; 0 problems | met |
| A4 | 6 of 6 seeds agree | 6 of 6: default none; SV001 by both; SV002 by both; both set none; SV010 by both; `pimple` none | met |
| A5 | 0 features on, 0 violations | 0 features on at the flow and solid defaults; 0 violations | met |
| N1 | 12 of 12 refused as stated | 12 of 12, each naming the path, table, id, function, key or kind | met |
| DE | 0 failed | `rcfd-api --lib` 160 passed, 0 failed, 4 ignored (all ignored before this work); `case_hashes_w48u` 1 passed; `case_schema_page` 2 passed; `w48v_case_hashes` 0 passed, its one tool test ignored before this work | met |
| B1 | pass, 0 failed | `baseline_hashes` 3 passed, 0 failed, 1 ignored before this work | met |

Run 1 gave `6 passed; 0 failed; 1 ignored`, the ignored test being ADR 0947's record A3, as registered.

**Mutations**, on a `git archive` copy of 477a7489 made a git repository of its own, `--target-dir target/mutation`, the
whole test file run for each. `git diff --stat` showed one file changed before each (M5 three lines added, the others one
line changed; M6 applied from the committed patch, `git apply` exit 0), every mutation compiled, and the copy was clean
after each. Each was reached: a test calling the mutated function failed.

| Id | Caught by |
|---|---|
| M1 | N1 (a) and (j) not refused (10 of 12) |
| M2 | N1 (d) not refused (11 of 12) |
| M3 | N1 (b) (reported as an off-value problem of the parent table, not as a path not in the schema, as in ADR 0947) and (c) (10 of 12) |
| M4 | N1 (e) not refused (11 of 12) |
| M5 | N1 (i) not refused (11 of 12) |
| M6 | A1 (1 schema problem) and A5 (`energy` on at the defaults) |
| M7 | A4 (3 of 6 seeds differ: SV001 and SV002 exchanged, both reported when both hold) |

Seven of seven caught. The committed patch stays ADR 0947's
`crates/rcfd-api/tests/feature_registry_f1108.mutation.patch`. The mutation copy was deleted after the runs.

**Deviations.** None. The tables are the 84 flow and 32 solid that ADR 0947 measured: main's changes since its base
(F-1036's Exodus branch, F-1062 and F-1063 in `rcfd-fv`) added no schema table.

**Not run.** A3 (ADR 0947's ignored record, not a check of this registration, as registered). Nothing registered was left
out.

**Size (actual):** done; 0; 0; 0; 105000.

**Decision by the registered rule: done.** Every clause holds in its registered run with no amendment (c1 to c6 by A1,
A2, A3b, A4, A5, N1, DE and B1), the defaults are bit-identical (A5, DE, B1; nothing touched) and M1 to M7 are each caught
by a registered check.

### Open questions for the maintainer

None. No question of scope came up in the run.

### For the lead: roadmap entries

> Status of F-1108: done.

> ADR 0955, 2026-11-30, done: ADR 0947's checks run again on main with A3b registered from the start and no amendment: 0 schema problems over 69 features and 22 not-features, all 84 flow and 32 solid tables covered, 0 field or reference problems, cited rules agree on 6 of 6 seeds, no feature on at the defaults, 12 of 12 wrong registries refused, existing tests and baseline_hashes pass, 7 of 7 mutations caught.

**After this addendum was written**, each once, on 817fe04f: `cargo test -p rcfd-cli --release --test docs_site` 2 passed;
`python scripts/roadmap_proposals.py check --start 1128 docs/roadmap/proposals/0955-F-1108.json` gave "F-1108: partial ->
done; gap removed; note + 412 characters"; `python scripts/process_report.py --check` gave one failure, the generated
`docs/adr/index.md` not current (left to the lead, rule 9). This paragraph holds no link.

## Answers of the maintainer (2026-11-30), written by the lead

No open questions; F-1108 recorded done.

Merged at 25229685.
