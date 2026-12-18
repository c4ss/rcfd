# ADR 1238: F-1230 registration: the transient/coupled interface keys of ADR 1109 in the registry conditions of mr_steady, mr_alg and mixing_plane

Status: **REGISTERED 2026-12-18, written before any code of F-1230 and before any run of its checks.** Before this text
nothing was changed, built or run; what was done is the reading below. Results go in addenda at the end; nothing above
them is changed after a run.

Written by Fable 5.2 (`claude-fable-5-2`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1230-registry-transient-coupled-keys.md` ([the brief](briefs/f1230-registry-transient-coupled-keys.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch
`f1230-registry-transient-coupled-keys`, at 6427916ef, the commit of the brief, on base 10d5f7591. Item: F-1230. Scratch
folder `E:/projects/cfd/w49i-work/f1230-registry-transient-coupled-keys-scratch`.

Size (agent): done; 0; 0; 2; 330000

## The acceptance

F-1230 in `docs/roadmap.json`: "Every limit not stated here is registered in the ADR before the run. The registry
entries mr_steady, mr_alg and mixing_plane name sources.<n>.transient_coupled and mixing_plane.transient_coupled in
their conditions; the feature_registry tests ok with no record edited except those three entries."

## What was read

AGENTS.md, the rules and the brief, in full. `crates/rcfd-api/src/features.rs` whole (the registry's parser, `is_on`,
`violations`, `schema_problems`, `condition_paths`). `crates/rcfd-api/src/rules.rs` lines 440 to 585 (the evaluator of
the F-240 grammar). `crates/rcfd-api/src/sources.rs` lines 44 to 110 (`all_mrf_transient_coupled`, `check`),
`crates/rcfd-api/src/mixing_run.rs` lines 41 to 105 (`transient_coupled`, `check`), `crates/rcfd-api/src/sim.rs` lines
2455 to 2475 and 2810 to 2830. `crates/rcfd-api/src/validate_case/feature_rules.rs` lines 1 to 140.
`crates/rcfd-api/rules/feature_registry.json`: the top-level lists, the conditions of the features `mrf` and
`mixing_plane`, both feature records. `crates/rcfd-api/tests/feature_registry_f1110.rs` whole and its
`.mutation.patch`; the count assertions of the other six `feature_registry_*.rs` files (by search). ADR 1109: the
design of the two keys, question Q1 and its answer, the design of `write_omit_default`. ADR 1235 for the form of a
registration. `docs/process/tolerances.md`, the first rows. `.github/workflows/gate.yml`, its inputs.

Facts found:

1. The registry is not only test data. `validate_case` reports every requirement of a feature that is on and does not
   hold as VC240 and every conflict that holds as VC250 (`feature_rules.rs`), and `list_features` lists the conditions.
   No golden or other tracked file outside the registry, `feature_registry_f1110.rs` and its patch holds the text of
   `mr_alg` or `mr_steady` (`git grep`).
2. `mr_alg` (line 48) and `mr_steady` (line 64) are entries of the list `conditions_f1110`, both `requires` of the
   feature `mrf`, both enforced by `sources.rs::check`. The feature `mixing_plane` (lines 515 to 519, group F-1111,
   which is `todo`) has `"requires": [], "conflicts": []`: the registry states none of its checks today.
3. `sources::check`, for each source `n` with `opt_in = (type is mrf and transient_coupled is true)`: (S2) when
   `!(opt_in && alg == "coupled")` and `alg` is none of `simple`, `simplec`, `piso`, `pimple`, the message "momentum
   sources are available with the algorithms simple, simplec, piso and pimple" at `sources.<n>.type`; (S1) otherwise,
   with `piso` or `pimple`, for an `mrf` source that is not `opt_in`, the message "sources are available with the steady
   algorithms (simple, simplec) only"; (S3) with `piso` or `pimple` and `fractional_step`, the fractional-step message,
   whatever the key (`mr_fractional` states it already and stays).
4. `mixing_run::check`, with `opt_in = (transient_coupled and alg in piso, pimple, coupled)`: when `opt_in` and
   `time_advance` is `fractional_step` and `alg` is not `coupled`, a message at `mixing_plane.transient_coupled`;
   otherwise, when not `opt_in` and `alg` is neither `simple` nor `simplec`, the message at `mixing_plane.enabled`.
5. Both keys carry `write_omit_default` (ADR 1109 amendment): `SettingsTree::to_json`, on which the registry is
   evaluated, leaves them out while they are `false`. The evaluator gives `false` for a comparison on a path that is
   not there (`rules.rs`, `lookup` returning `None`), so "the key is not true" is written `{"not": {... "eq" true}}`,
   which holds for an absent key and for `false`.
6. `feature_registry_f1110.rs` does not hold the text of the two conditions; its seeds for `mr_alg` (an `mrf` source
   without the key on `coupled`) and `mr_steady` (the same on `pimple`) are cases the check refuses with and without
   this work. `feature_registry_f1110.mutation.patch` changes the line of `lo_electric` and holds the present line of
   `mr_steady` as a context line, two lines above the changed one.

## Sources

No algorithm and no reference value. The conditions are derived from the two check functions as read (facts 3 and 4),
by the grammar of ADR 0031 as `rules.rs` implements it. No vendor document was read.

## Design

Three lines of `crates/rcfd-api/rules/feature_registry.json` change; nothing else in the file does. No library code
changes. Write W for the condition "no `mrf` source lacks the key":
`{"count": "sources", "op": "eq", "value": 0, "where": {"all": [{"path": "@.type", "op": "eq", "value": "mrf"},
{"not": {"path": "@.transient_coupled", "op": "eq", "value": true}}]}}`.

* `mr_alg`, `requires`: `{"any": [A4, {"all": [{"path": "solver.algorithm", "op": "eq", "value": "coupled"}, W]}]}`,
  where A4 is the present condition (`solver.algorithm` in `simple`, `simplec`, `piso`, `pimple`). Derivation: by S2
  the check refuses an `mrf` source `n` exactly when the algorithm is outside the four and not (`coupled` with the key
  of `n` true); some `mrf` source is refused exactly when the algorithm is outside the four and (it is not `coupled`
  or an `mrf` source lacks the key), the negation of the condition.
* `mr_steady`, `requires`: `{"any": [N2, W]}`, where N2 is the present condition (`solver.algorithm` not in `piso`,
  `pimple`). Derivation: by S1 an `mrf` source is refused exactly when the algorithm is `piso` or `pimple` and the
  source lacks the key.
* `mixing_plane`, its own record: `"conflicts"` gets one condition, enforced by `mixing_run.rs::check`:
  `{"all": [{"path": "mixing_plane.transient_coupled", "op": "eq", "value": true}, {"path": "solver.algorithm", "op":
  "in", "value": ["piso", "pimple"]}, {"path": "solver.time_advance", "op": "eq", "value": "fractional_step"}]}`.
  Derivation: fact 4, first branch. `"requires"` stays empty.

The mixing plane's other algorithm refusal (fact 4, second branch: an algorithm outside `simple`, `simplec` without
the opt-in) is not written here. The registry does not state it today; writing it would add a VC240 line to what
`validate_case` gives for a mixing-plane case without the key on such an algorithm, which rule 3 does not let this work
do and rule 6 does not let it take. It is question Q1 of the addendum, with the recommendation to leave it to F-1111,
the group item of this feature.

What changes for a user: with the key `true`, `validate_case` no longer reports VC240 `mr_alg` or `mr_steady` for an
`mrf` case the check accepts, and reports VC250 for a mixing plane with the key on `piso` or `pimple` with
`fractional_step`, which the check refuses. For a case in which no `mrf` source and no mixing plane holds the key
`true`, each of the three entries evaluates as at the base (check K3), so nothing that does not ask for the capability
changes.

Arithmetic done beforehand, for the limits. The schema's `solver.algorithm` has 6 values and `solver.time_advance` 2:
12 solver points. Source sets, 7: (A) one `mrf`, key absent; (B) one `mrf`, key `false`; (C) one `mrf`, key `true`;
(D) two `mrf`, keys `true` and `false`; (E) two `mrf`, both `true`; (F) one `mrf` with the key `true` and one `porous`
with the key `true`; (G) one `mrf` with the key `false` and one `porous` with the key `true`. 7 x 12 = 84 cases, two
conditions: 168 comparisons. Sets without an `mrf` source holding the key `true`: A, B, G, 3 x 12 = 36 cases, two
conditions: 72 comparisons. Mixing plane: key absent, `false`, `true`, 3 x 12 = 36 cases; without the key 2 x 12 = 24.

## Checks

New test file `crates/rcfd-api/tests/feature_registry_f1230.rs`. A case is built from a JSON seed as
`feature_registry_f1110.rs` builds its seeds (`SettingsTree::from_json`), with no mesh; the registry is evaluated on
`case.tree.to_json()` by a registry holding the one feature with the one condition; the check is the enforcing
function on the same case. "Refuses" for the two `mrf` conditions is a diagnostic at `sources.<n>.type` of a source of
type `mrf` whose message holds the fragment of fact 3 (S2 for `mr_alg`, S1 for `mr_steady`); for the mixing plane, a
diagnostic at `mixing_plane.transient_coupled`. All runs in the release profile, `CARGO_BUILD_JOBS=2`, target directory
in the scratch folder.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K4 | acceptance, first clause. `k4_the_three_entries_name_the_keys`: the paths `condition_paths` semantics give for `mr_alg` and for `mr_steady` (read from the parsed registry: a `count` of `sources` whose `where` reads `@.transient_coupled`) and a condition of `mixing_plane` reading `mixing_plane.transient_coupled`; `schema_problems()` and `reference_problems()` of the built-in registry | 3 of 3 entries name their key; 0 problems | the acceptance of F-1230 | 3 of 3; 0 | exact | code verification |
| E2 | acceptance, second clause. The seven existing files `feature_registry_f1108`, `_f1109`, `_f1109_restore`, `_f1110`, `_f1112`, `_f1113`, `_f1140` (rcfd-api), unedited, at the head | every test ok; a test that fails is compared with row B0, and one that fails with the same message at the base is the base's and is named | the acceptance of F-1230 | all ok | exact | unchanged default output |
| E1 | acceptance, second clause. `git diff 10d5f7591 -- crates/rcfd-api/rules/feature_registry.json` at the head | 3 lines removed and 3 added: the lines of `mr_alg`, `mr_steady` and the `requires`/`conflicts` line of the record `mixing_plane`; no other line | the acceptance of F-1230 ("no record edited except those three entries") | 3 and 3 | exact | unchanged default output |
| B0 | the seven files of E2 at the base's registry (run after this registration is committed and before the registry is edited) | recorded; it is the reference of E2 | rule 3 | all ok | none (a record) | unchanged default output |
| K1 | `k1_mrf_conditions_fire_exactly_where_the_check_refuses`: the 84 cases, `mr_alg` and `mr_steady` | the registry fires exactly where the check refuses, 168 of 168; the feature `mrf` is on in 84 of 84 | facts 3; tolerance table, row "Bit-identity of default output" (exact) | 168 of 168 | exact | code verification |
| K2 | `k2_mixing_plane_conflict_fires_exactly_where_the_check_refuses`: the 36 cases with `mixing_plane.enabled = true` | 36 of 36; the feature is on in 36 of 36; it fires in exactly 2 (key `true`, `piso` and `pimple`, `fractional_step`) | fact 4 | 36 of 36; 2 | exact | code verification |
| K3 | `k3_without_the_key_the_three_entries_evaluate_as_at_the_base`: on the 36 cases of sets A, B, G the present condition of `mr_alg` and of `mr_steady` (their two `when` texts of the base, written in the test) and the new one give the same value; on the 24 mixing-plane cases without the key the feature's conditions give no violation (the base has none) | 72 of 72 equal; 0 violations in 24 cases | rule 3; tolerance table, row "Bit-identity of default output" | 72 of 72; 0 | exact | unchanged default output |
| N1 | negative controls (rule 16), `n1_wrong_registries_are_caught`: the comparison of K1 or K2 on the built-in text with one edit: (a) in `mr_alg`, `coupled` replaced by `compressible`; (b) in `mr_steady`, the `count`'s `eq` replaced by `gt`; (c) in the mixing plane's conflict, `fractional_step` replaced by `iterative`; (d) the base's texts of `mr_alg` and `mr_steady` put back | each of the four gives fewer agreements than the full number (168, 168, 36, 168); each edit's text is found exactly once | rule 16 | 4 of 4 caught | exact | code verification |
| X1 | the committed mutation `crates/rcfd-api/tests/feature_registry_f1230.mutation.patch`, the edit of N1 (a) as a `git diff` of the registry; first line `# expect-fail: cargo test -p rcfd-api --release --test feature_registry_f1230 -- k1_mrf_conditions_fire_exactly_where_the_check_refuses` | the patch applies; the named test fails with it; it is reversed and the tree is clean | rule 16 | fails | exact | code verification |
| E3 | the files that read the registry through `validate_case` and `list_features`: `list_features_f1026` and `validate_case_feature_rules_f1116` (rcfd-mcp), unedited, at the head | every test ok | rule 7 (named existing test files that exercise what changed) | all ok | exact | unchanged default output |
| E4 | `git apply --check` of every tracked `*.mutation.patch` at the head | every patch applies but the two the brief names as stale (`canvas-f1150.spec`, `overset_fingerprints_adr0748`) | the brief | as stated | exact | unchanged default output |
| U1 | `cargo test -p rcfd-api --release --lib features` and `--lib rules` (the unit tests of the registry's parser and of the evaluator) | ok | rule 7 | ok | exact | unchanged default output |
| D1 | `cargo test -p rcfd-cli --release --test docs_site` (this ADR and the proposal are under `docs/`) | ok | rule 7 | ok | exact | unchanged default output |
| F1 | `rustfmt --check` of every tracked `.rs` file of rcfd-api (the brief: `cargo fmt -p` fails here with os error 206); `cargo clippy -p rcfd-api --all-targets -- -D warnings` | no difference; no warning | rule 7; the brief | clean | exact | unchanged default output |
| P1 | `python scripts/roadmap_proposals.py check`; `python scripts/process_report.py --check` | ok; no failure but a generated page that is only not current | rules 7 and 9 | ok | exact | unchanged default output |
| G1 | the one hosted gate on the final head: `git push origin HEAD:refs/heads/gate/f1230-registry-transient-coupled-keys`, `gh workflow run gate.yml --ref gate/f1230-registry-transient-coupled-keys -f os=windows-latest -f shards=4` | every test of `feature_registry_f1230` ok; no failed test (the base's reference is the scheduled gate 50249096049 on main 5c7f29c25, success) | the brief | no failed test | exact | unchanged default output |

`baseline_hashes` is not run: no shared solver file is touched (rule 3), and the registry is read by no run.
`f126_interfaces_transient_coupled` is not run locally: it does not read the registry; the gate runs it.

One existing test-side record is known beforehand to need an edit, and it is this work's only one: the context line of
`mr_steady` in `crates/rcfd-api/tests/feature_registry_f1110.mutation.patch` (fact 6). Without it that patch no longer
applies (E4) and the lead's push script cannot run it. The edit replaces that one context line by the new line of
`mr_steady`; the hunk's changed lines (`lo_electric`) and its `expect-fail` line stay. By the brief it is its own
commit, listed for the maintainer (Q2 of the addendum). If E4 shows another tracked patch whose context holds one of
the three edited lines, the same is done for it, in the same commit, and it is named.

## Mutations (rule 16)

N1 (a) to (d) are the planned mutations, made on the registry text in memory by the test itself, so each is run by the
test run. X1 is (a) committed as a patch. X1 is run once in the worktree, as the lead's push script runs it: `git
apply`, the named test, `git apply -R`, `git status` clean. A scratch copy is not used for it because a copy at another
path rebuilds every workspace crate on the shared machine for a one-line data edit; the deviation from the wording of
rule 16 is stated in the report.

## Decision rule

Done: K4, E1, E2 met (the acceptance), K1, K2, K3, N1, X1, E3, E4, U1, D1, F1, P1 met, and G1 met. Partial: a clause
of the acceptance met and another not, or a registered test a `*_known_miss`. Todo: the grammar cannot state the key
in one of the three entries. While G1 is not read the report says WAITING ON GATE with the run id, and the decision is
the lead's reading of that run.

## Not covered

The mixing plane's algorithm requirement without the key and its other checks (frozen flow, bands, patches): F-1111.
The `sources` refusal of `sim.rs` for the coupled engine with a source that is not an opted-in `mrf` zone (the
conditions `po_alg` and the like state it per feature, unchanged). `docs/roadmap.json`, the ledger and the generated
pages: the lead's.

## Amendment 1 (2026-12-18, before the registry is edited and before any run of K1 to K4, N1, X1, E1 to E4)

Written after the registration's commit 43e6635a9. At this time only the build of row B0 (the seven existing files at
the base's registry) had been started; no file but this ADR was changed.

A fact the registration missed, read in `crates/rcfd-api/src/validate_case/feature_rules.rs` (`diagnostic`): the
message of a VC240 or VC250 diagnostic quotes the condition's `when` as JSON text, and the diagnostic's `with` field
lists every other feature that is on and whose switch path the condition reads. The registration's sentence "nothing
that does not ask for the capability changes" is therefore true of which diagnostics appear and not of their bytes.
For an `mrf` case without the key that the check refuses (on `coupled` or `compressible`: `mr_alg`; on `piso` or
`pimple`: `mr_steady`), `validate_case` gives the same diagnostic as at the base (code VC240, path `sources`, feature
`mrf`, the same condition id, `enforced_by` `sources.rs::check`), but its message quotes the new condition text, and
its `with` field also names the other source features that are on (`porous`, `rotating_frame`, `acceleration`,
`actuator_disk`, `lorentz`), because the new conditions count `sources`. This follows from editing the two conditions
at all, which the acceptance of F-1230 asks for; there is no form of the edit without it. A case that `validate_case`
passes at the base and that does not hold the key passes with the same bytes (K3: no diagnostic appears or
disappears). It is reported as question Q3 of the addendum, for the maintainer to see, with nothing held back for it.

No limit and no check of the registration is changed. One row is added:

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K5 | `k5_validate_case_keeps_the_diagnostics_without_the_key`: `validate_case` semantics by the registry alone: on the 36 cases of sets A, B, G, the list of (feature, kind, condition id, `enforced_by`) of `FeatureRegistry::builtin().violations` restricted to the feature `mrf` equals the list given by a registry in which the base's texts of `mr_alg` and `mr_steady` are put back (the registry of N1 (d)) | 36 of 36 lists equal | rule 3; tolerance table, row "Bit-identity of default output" | 36 of 36 | exact | unchanged default output |

`Violation` holds the feature, the kind and `enforced_by`; the condition id is not in it, so K5 compares (feature, kind,
`enforced_by`) and the number of violations, and K3 gives the per-condition equality. The decision rule counts K5 with
K1 to K3.

## Addendum 1: results (2026-12-18)

Commits: 43e6635a9 (this registration), 9844d7892 (amendment 1), ba2858784 (the three lines of the registry and the
new test file), 57cf8cd8e (the committed mutation), e01fe3196 (one context line of
`feature_registry_f1110.mutation.patch`, alone, for the maintainer), then this addendum with the proposal file. All
local runs in the release profile, `CARGO_BUILD_JOBS=2`, target directory in the scratch folder; clippy in its dev
profile.

| Row | Limit | Measured | Met |
|---|---|---|---|
| K4 | 3 of 3 entries name their key; 0 problems | 3 of 3; `schema_problems` and `reference_problems` 0; the schema has 6 algorithms, as the grid | met |
| E2 | the seven existing files ok, unedited | 34 passed, 0 failed, 4 ignored records (`_f1108` 6 and 1, `_f1109` 3 and 2, `_f1109_restore` 2, `_f1110` 6, `_f1112` 6, `_f1113` 7, `_f1140` 4 and 1), the same as B0; no existing `.rs` file is changed | met |
| E1 | 3 lines removed, 3 added, the three entries only | `git diff 10d5f7591 -- crates/rcfd-api/rules/feature_registry.json`: 3 and 3, at lines 48 (`mr_alg`), 64 (`mr_steady`) and 518 (the `requires`/`conflicts` line of `mixing_plane`) | met |
| B0 | a record | at the base's registry: 34 passed, 0 failed, 4 ignored | recorded |
| K1 | 168 of 168; on in 84 | 168 of 168; 84 | met |
| K2 | 36 of 36; on in 36; fires in 2 | 36 of 36; 36; 2 | met |
| K3 | 72 of 72 equal; 0 violations in 24 | 72 of 72; 0 in 24 | met |
| K5 | 36 of 36 lists equal | 36 of 36, of which 24 hold a violation | met |
| N1 | 4 of 4 caught | (a) 156 of 168, (b) 140 of 168, (c) 32 of 36, (d) the base's texts 150 of 168; 4 of 4 | met |
| X1 | the patch applies; the named test fails | applied; `k1_...` failed with "K1: 156 of 168 comparisons agree"; reversed, `git status` clean but for the patch file, then committed | met |
| E3 | ok | `list_features_f1026` 7 passed (2 ignored records), `validate_case_feature_rules_f1116` 7 passed | met |
| E4 | every patch applies but the two named | before e01fe3196 three did not: the two named and `feature_registry_f1110.mutation.patch` (foreseen); after it the two named only, of 342 tracked patches | met |
| U1 | ok | `cargo test -p rcfd-api --release --lib -- features rules`: 2 passed, 164 filtered out | met |
| D1 | ok | `docs_site` 2 passed (run again after this addendum; the report gives that run) | met |
| F1 | clean | `rustfmt --check --edition 2021` on the 486 tracked `.rs` files of rcfd-api: no difference. `cargo clippy -p rcfd-api --all-targets -- -D warnings`: no warning | met |
| P1 | ok; only a generated page not current | `roadmap_proposals.py check docs/roadmap/proposals/1238-F-1230.json`: "F-1230: todo -> done; note + 744 characters". `process_report.py --check`: one failure, "generated file is not current: docs/adr/index.md", left to the lead (rule 9) | met |
| G1 | no failed test | not read when this was written; the run id is in the report (WAITING ON GATE) | pending |

Deviations and what was not run:

* After the registered run of the new file and before its commit, one `println!` of the mixing-plane comparison was
  shortened (it printed the whole resolved `solver` table on a difference; it now prints the algorithm and the time
  advance). It is on the path of a difference only; no value, case or assertion changed. The committed file ran in X1
  (with the mutation) and runs in G1.
* X1 was run in the worktree, applied and reversed, not on a scratch copy (stated in the registration).
* `baseline_hashes` and `f126_interfaces_transient_coupled` were not run locally (stated in the registration).
* The three edited lines, as committed: `mr_alg` `{"any": [A4, {"all": [algorithm eq coupled, W]}]}`, `mr_steady`
  `{"any": [N2, W]}`, and in `mixing_plane` `"conflicts": [{"when": {"all": [key eq true, algorithm in piso, pimple,
  time_advance eq fractional_step]}, "enforced_by": "mixing_run.rs::check"}]`, with A4, N2 and W as in the design.

Size (agent), actual: done, G1 pending; 0; 0; 3; about 210000

Decision by the registered rule: every row but G1 is met; with G1 met the item is **done**. Until G1 is read: WAITING
ON GATE.

## Open questions for the maintainer

* **Q1.** The mixing plane's algorithm refusal without the key (an algorithm outside `simple`, `simplec`) is still
  not in the registry; only the conflict that reads the key is. Writing it adds a VC240 diagnostic to what
  `validate_case` gives for such a case. (a) leave it to F-1111, the group item of `mixing_plane`, which writes all of
  that feature's requirements with their seeds; (b) add it under F-1230. Recommendation (a).
* **Q2.** Commit e01fe3196 edits an existing test-side record: the context line of `mr_steady` in
  `crates/rcfd-api/tests/feature_registry_f1110.mutation.patch` (1 line; the changed lines of the hunk and the
  `expect-fail` line are as they were). Without it that patch does not apply once `mr_steady` is edited. (a) approve
  it; (b) drop the commit and have the patch remade another way. Recommendation (a).
* **Q3.** For an `mrf` case without the key that the check refuses, the VC240 diagnostic of `mr_alg` or `mr_steady`
  is the same diagnostic, but its message quotes the new condition text and its `with` field may name other source
  features that are on (amendment 1). No test or golden holds that text (E3 ok). (a) accept it as what editing the two
  conditions means; (b) have `validate_case` word the message without the condition text, as a new item.
  Recommendation (a).

## For the lead: roadmap entries

Status proposed: done, once G1 is read with no failed test.

> Note: ADR 1238, 2026-12-18, done: the registry conditions mr_alg and mr_steady hold for an mrf source with sources.<n>.transient_coupled as sources.rs::check accepts it (coupled, piso, pimple), and the feature mixing_plane has the conflict of mixing_plane.transient_coupled on piso or pimple with fractional_step; on all 6 algorithms and 2 time advances the registry fires exactly where the checks refuse (168 of 168 and 36 of 36 comparisons), without the key the three entries evaluate as before (72 of 72), four wrong registries caught; three lines of feature_registry.json changed and no other, the seven existing feature_registry test files ok unedited; one context line of feature_registry_f1110.mutation.patch follows the new line of mr_steady.

No gap (done) and no follow-up item: Q1's option (a) is F-1111, which exists. The same entry is the file
`docs/roadmap/proposals/1238-F-1230.json`.

## Addendum 2: the gate (2026-12-18)

| Row | Limit | Measured | Met |
|---|---|---|---|
| G1 | every test of `feature_registry_f1230` ok; no failed test | run 50279322617 (`gate.yml`, windows-latest, 4 shards) on `gate/f1230-registry-transient-coupled-keys` at d281f27de, the head of addendum 1: conclusion success; the jobs `decide`, the four shards and `complete` success (`issues` skipped); the six tests of `feature_registry_f1230` ok (k1 and k5 in shard 3, k2 and n1 in shard 4, k3 in shard 2, k4 in shard 1) | met |

The run was made once. The gate branch is deleted from origin after this addendum.

Decision by the registered rule: every row is met; F-1230 is **done**. The three questions of addendum 1 stay open for
the maintainer; the roadmap entry and the proposal file are as written there.
