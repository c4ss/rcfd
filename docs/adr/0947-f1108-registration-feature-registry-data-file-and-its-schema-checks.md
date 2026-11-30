# ADR 0947: F-1108 registration: a feature registry, a data file of every flow and solid feature with its switch, attachment, requirements and conflicts, and its checks against the schemas

Status: **REGISTERED 2026-11-30, written before any code of F-1108 and before any run of its checks.** Before this text
nothing of F-1108 was written in the repository and nothing was run except a throw-away dump of the four schemas' tables
(below, "Arithmetic beforehand"), whose test file was deleted and is not committed. Results go in the addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1108-feature-registry.md` ([the brief](briefs/f1108-feature-registry.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1108-feature-registry`, at the
brief's commit 5b96221e. Scratch folder `E:/projects/cfd/w49i-work/f1108-feature-registry-scratch`. Parent: the plan
[ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) (key
`feature-registry`, its A5, questions 5 and 6 answered (a) on 2026-11-30).

Size (agent): done; 0; 0; 0; 150000

## The item

The acceptance of F-1108, as `docs/roadmap.json` holds it (read with a script) and as the brief quotes it, equal:

> Every limit not stated here is registered in the ADR before the run. A data file in the format of crates/rcfd-api/rules/setup_rules.json lists features, each with name, case kind (flow, solid, set-up), switch (the existing key or table that turns it on and the value or absence that means off), attachment (the key that names its region and the region kinds it takes: cell zone, patch, face zone, node, element or surface set, or none), requirements and conflicts as F-240 conditions over the resolved settings and the mesh context, the existing check that enforces each (by function or rule id; the registry adds no refusal of its own), and validation status with roadmap ids; a test fails when a registered off value differs from case_schema()'s or the solid schema's default, when a switch or attachment path is not in the schema, or when a table of either schema is neither a feature nor listed as not a feature. Nothing in a case changes; no run changes. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Clauses: **c1** a data file in the format of `setup_rules.json` (a `format`/`version`/`comment` head, a list of entries,
conditions in the grammar of F-240); **c2** each feature has a name, a case kind (flow, solid, set-up), a switch (path and
off value or absence), an attachment (key and region kinds, or none), requirements and conflicts as F-240 conditions,
the enforcing check of each (function or rule id; no refusal of the registry's own) and a validation status with roadmap
ids; **c3** a test fails when an off value differs from the schema default; **c4** a test fails when a switch or attachment
path is not in the schema; **c5** a test fails when a table of either schema is neither a feature nor listed as not a
feature; **c6** nothing in a case and no run changes, defaults keep their bits, `baseline_hashes.rs` and the case and mesh
hash tables pass unedited.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. ADR 0942: the title, A1 to A5 (lines 96 to 135), the risks and
the item notes (270 to 330), questions 1 to 9 (333 to 360), its sources and the answers of 2026-11-30 (379 to 394).
ADR 0944 in full, as the form of a registration. The acceptances of F-1108, F-1109 to F-1114, F-1026 and F-240 in
`docs/roadmap.json` (by a script). Code at 5b96221e:

- `crates/rcfd-api/rules/setup_rules.json` in full (21 rules SV001 to SV013, SV101 to SV105, SV201 to SV203) and
  `crates/rcfd-api/src/rules.rs` lines 1 to 420 and the names of 420 to 620: the grammar (lines 9 to 16), `check_cond`
  (private), `RuleSet::parse` (strict: unknown keys, operators, severities and categories refused), `ids`, `evaluate`
  (a rule using `$mesh.` is skipped without a mesh), `check_case` (settings = `case.tree.to_json()`).
- `crates/rcfd-core/src/settings.rs` lines 20 to 270 and 565 to 600: `Kind` (Bool, Int, Float, Str, Enum, List, Object,
  Named, Command), `Schema` with `optional`, `default_value` (an optional field is left out of its parent's default; List
  gives `[]`, Named `{}`), `schema_at` (named segments match any name).
- `crates/rcfd-api/src/schema.rs` lines 1 to 300 (mesh), 1970 to 2010, 2085 to 2110 (`sources`, its `type` and `zone`),
  2185 to 2215 (`components`), 2320 to 2363 (the end of `case_schema()`), 2444 to 2460 (`property_law`).
- `crates/rcfd-api/src/solid_case.rs` lines 1 to 100, 182 to 500 (`schema()`), 700 to 770 (`parse_toml_in`: the file is
  split into the part `schema()` checks and the tables checked by `intermediate_schema()` and `nonlinear_schema()`),
  2044 to 2220 (`run_solid_case_any`, `INTERMEDIATE_TABLES`, `split_intermediate`), 3013 to 3125, 4236 to 4300, 4772 to
  4960 (the table lists and the set keys), 5325 to 5360 (one analysis per case in `part2_errors`); the names of every
  `fn *_errors`.
- The `pub fn check` of each module of `crates/rcfd-api/src` (by a search: `turb`, `rheology`, `chemistry`, `electric`,
  `phase_change`, `vof`, `particles`, `radiation`, `comp`, `vd`, `scalars`, `properties`, `stats`, `sources`,
  `zone_sources`, `regions`, `cht`, `lumped`, `bc_cat`, `dynmesh`, `mixing_run`, `cosim_case`; `sim/adapt.rs` and
  `sim/sliding.rs` `check`), `udf::load_case_udfs`; `sim/sliding.rs` lines 37 to 70; `dynmesh.rs` lines 300 to 310;
  `cht.rs` the fields of `interfaces_schema`; `particles.rs` lines 285 to 300.
- The test files of the hash tables by name: `crates/rcfd-api/tests/baseline_hashes.rs`, `case_hashes_w48u.rs`,
  `w48v_case_hashes.rs`. The [tolerance table](../process/tolerances.md). The registration lint of
  `scripts/process_report.py` (`checks_table`, `sec_r`).

**Arithmetic beforehand: the tables of the four schemas.** A throw-away test (not committed, deleted after its one run)
walked `case_schema()`, `solid_case::schema()`, `intermediate_schema()` and `nonlinear_schema()` and listed every field of
kind Object or Named at depth 1 and 2 outside named items. The flow schema has 81 such tables (31 at depth 1 and 50 at
depth 2, of which `mesh.transform`, `mesh.box_3d`, `mesh.adapt`, `mesh.sliding`, six of `particles`, two of
`dynamic_mesh`, three of `solver`, `turbulence.periodic_seam` and `cosim` are optional); the solid schemas have 34
(`schema()`: 10, of which `mesh.fan` and `reduction` optional; `intermediate_schema()`: 23 tables at depth 1, all optional
or named; `nonlinear_schema()`: `nonlinear`, optional). Every switch, attachment and table named below was read from that
listing and the source lines above.

No published source is needed: the registry is a data file of the code's own keys, checked against the code's own
schemas. No vendor document was read or used (rule 4).

## Design

**D1. The data file** `crates/rcfd-api/rules/feature_registry.json`, in the form of `setup_rules.json`: an object with
`format = "rcfd-feature-registry"`, `version = 1`, `comment`, `features` (a list) and `not_features` (a list). A feature:

| Key | Content |
|---|---|
| `name` | unique, `[a-z0-9_]+` |
| `case` | `flow`, `solid` or `setup` |
| `group` | the roadmap item that completes its rules (F-1109 to F-1113), or null |
| `switch` | `{"path": P, "off": V}`, V a JSON value, `"absent"` (an optional table) or `"empty"` (a named collection or list with no entry); optionally `"on": V2` (the value that turns it on, for an enumeration whose default is a different variant) or `"variant": {"key": K, "value": V3}` (an entry of the collection whose key K holds V3) |
| `attachments` | a list of `{"path": P, "kinds": [..]}`, kinds from `cell_zone`, `patch`, `face_zone`, `node_set`, `element_set`, `surface_set`; a path ending in `{name}` means the entry's name is the region; an empty list means none |
| `settings` | the tables that hold its settings |
| `checked_by` | the functions that check its settings today, as `<file under crates/rcfd-api/src>::<fn>` |
| `requires`, `conflicts` | lists of `{"when": C, "enforced_by": R}`: C an F-240 condition; a requirement must hold while the feature is on, a conflict must not; R a rule id of `setup_rules.json` or a function as in `checked_by` |
| `validation` | `{"status": S, "items": [F ids]}`, S one of `done`, `partial`, `todo`: the roadmap status of the first item when written |

A not-feature: `{"path": P, "case": K, "reason": text}`. Unknown keys, a duplicate name, an unknown case or region kind, an
off form outside the three, a requirement without `enforced_by` and a condition the F-240 grammar refuses are parse
errors. Conditions are checked by building a one-rule text in the format of `setup_rules.json` around each and parsing it
with `RuleSet::parse` (the F-240 code, unchanged), so the grammar is exactly F-240's.

**D2. The loader**, a new module `crates/rcfd-api/src/features.rs` (and one line `pub mod features;` in
`crates/rcfd-api/src/lib.rs`): `BUILTIN_REGISTRY` (`include_str!`), `FeatureRegistry::parse(text)` and `builtin()`, the
public records, and these pure functions, each returning a list of problems (empty when right):

- `schema_problems()`: for each feature and not-feature, every path (switch, variant key, attachment, settings, the
  paths and count paths of every condition, `@` paths resolved under the counted collection, `$mesh.` paths skipped) is in
  the schema of its case kind; the off value equals the default (D3); an `on` or variant value is one of the enumeration's
  allowed values; a not-feature names a table. A `setup` feature is a problem ("no set-up schema yet"): none is listed.
- `coverage_problems()`: every table of D4 is covered.
- `reference_problems(repo_root)`: every rule id of `enforced_by` is in `RuleSet::builtin().ids()`; every function
  reference names an existing file that holds `fn <name>(`.
- `is_on(feature, settings)` and `violations(settings, mesh)`: the requirements that do not hold and the conflicts that hold
  for the features that are on, each with its `enforced_by`, evaluated by `RuleSet` (a condition that needs `$mesh.` and
  has no mesh is not evaluated). Nothing calls them outside the tests; `validate_case` (F-1116) will.

No case key, schema, rule, MCP tool, CLI command or existing function is changed.

**D3. Defaults.** The flow schema is `case_schema()`. The solid schema is the union of `solid_case::schema()`,
`intermediate_schema()` and `nonlinear_schema()`, a path taken by the schema whose top level holds its first segment.
`"absent"` is right when the node is optional, or when it is a top-level table of `intermediate_schema()` or
`nonlinear_schema()` (`parse_toml_in` takes those out of the file and the default solid case has none). `"empty"` is right
when the default is `{}` or `[]`. A value is right when it equals the node's `default_value()` (numbers compared as `f64`).

**D4. Tables and coverage.** A table is a field of kind Object or Named at depth 1 or 2 of a schema, not inside a named
item (the 81 flow and 34 solid tables above). A table T is covered by a feature of its case kind when a switch or
attachment path is T or lies under T, or a settings entry is T or holds T; by a not-feature when its path is T or holds T.

**D5. The content.** 69 features (41 flow, 28 solid) and 22 not-features (17 flow, 5 solid), written from the code read above. The flow features, by group:
F-1109: `turbulence` (`turbulence.model`, off `laminar`), `energy` (`energy.enabled`), `rheology` (`rheology.model`,
`newtonian`), `chemistry` (`chemistry.model`, `off`), `electric`, `phase_change`, `multiphase`, `particles` (attached by
`particles.walls.{name}` to patches), `radiation` (`radiation.model`, `none`), `compressible_density_based`
(`solver.algorithm`, off `simplec`, on `compressible`), `variable_density` (`fluid.density`, `constant`), `scalars`,
`species`, `viscosity_law`, `conductivity_law`, `specific_heat_law` (`properties.*.law`, `constant`); F-1110: the six
source types `porous`, `rotating_frame`, `mrf`, `acceleration`, `actuator_disk`, `lorentz` (`sources`, off empty, variant
`type`, attached by `sources.{name}.cell_zone` to a cell zone), `zone_sources`, `regions`, `cht_solids` (attached by
`solids.{name}.cell_zone`; requires `solver.frozen_flow = true` by SV001 and `energy.enabled = true` by SV002),
`thermal_interfaces`, `components`, `boundary_conditions` (`boundaries.{name}`, a patch); F-1111: `dynamic_mesh`
(attached by `dynamic_mesh.moving_patches`), `six_dof` (`dynamic_mesh.motion`, on `six_dof`), `mesh_smoothing` and
`layering` (`dynamic_mesh.deformation`, on `smoothing`, `layering`), `sliding` (`mesh.sliding`, absent),
`mixing_plane` (its two patches), `periodic_x`, `periodic_y`, `periodic_z`, `adaptation` (`mesh.adapt`, absent), `cosim`
(absent, `cosim.patch`); no group: `statistics` (conflicts with `solver.algorithm` in `simple`, `simplec`, `compressible`
by SV010) and `udf`. The solid features: F-1112: `modal` (`analysis.type`, off `static`, on `modal`), `buckling`,
`prestressed_modal`, `rotating`, `cyclic_modal`, `harmonic`, `transient`, `direct_harmonic`, `radiated_sound`,
`time_stepping`, `fatigue`, `random_vibration`, `nonlinear` (each absent), `reduction` (absent, `reduction.interface`),
`superelements`; F-1113: `elastic_material` and `hyperelastic_material` (`materials`, variant `kind`),
`orthotropic_materials`, `viscoelastic_materials`, `creep_materials`, `constraints`, `loads`, `rigid_sets`, `supports`,
`linear_constraints`, `solid_properties`, `cyclic`, `mesh_map`. The not-features are the tables of numerics, run control,
data, output and region definition (flow: `mesh`, `physics`, `limits`, `initial`, `registers`, `solver`, `expressions`,
`tables`, `reports`, `convergence`, `output`, `decomposition`, `linear_solver`, `postprocessing`, `restart`, `chain`,
`study`; solid: `mesh`, `node_sets`, `analysis`, `solver`, `output`), each with its reason. The requirements and conflicts
that the group items F-1109 to F-1113 take from the code's checks are left to them: this item lists the three that a rule
of `setup_rules.json` states today (SV001, SV002, SV010). The counts 69 and 22 are this design's; the data file may differ
from them only as the addendum records.

Code: `crates/rcfd-api/rules/feature_registry.json`, `crates/rcfd-api/src/features.rs`, the module line in
`crates/rcfd-api/src/lib.rs`, the test file `crates/rcfd-api/tests/feature_registry_f1108.rs` with its committed
mutation patch, a paragraph in `docs/case-schema.md` (section "Setup rules (F-240)"), and the proposal
`docs/roadmap/proposals/0947-F-1108.json`.

## Checks

The test file `crates/rcfd-api/tests/feature_registry_f1108.rs` (header `ADR 0947`, `F-1108`). Each test prints its
numbers and `met` or `MISSED` before its one assertion. The registered run, once each, in the worktree with
`CARGO_TARGET_DIR` the scratch folder's `target` and `CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-api --release --test feature_registry_f1108 -- --test-threads=1 --nocapture` (A1 to A5, N1);
2. `cargo test -p rcfd-api --release --lib` (DE);
3. `cargo test -p rcfd-api --release --test case_hashes_w48u --test w48v_case_hashes --test case_schema_page` (DE);
4. `cargo test -p rcfd-api --release --test baseline_hashes` (B1).

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | c1, c2, c3, c4 | the built-in registry parses (`FeatureRegistry::builtin`); `schema_problems()` is empty: every switch, variant, attachment, settings and condition path is in its schema, every off value equals the default by D3, every `on` and variant value is allowed (`a1_switches_and_attachments_match_the_schemas`) | 0 problems; at least one flow and one solid feature | the acceptance (c3, c4); the tolerance table, row "Bit-identity of default output" (exact equality of the default) | 0 | 1 | code verification |
| A2 | c5 | `coverage_problems()` is empty: each of the tables of D4 of `case_schema()` and of the solid schema is covered by a feature or a not-feature; the counts of tables (81 flow, 34 solid expected) printed (`a2_every_table_is_a_feature_or_not_a_feature`) | 0 uncovered tables | the acceptance (c5) | 0 | 1 | code verification |
| A3 | c2 | every feature has a case kind, a switch, an attachment list (empty means none), and a validation with at least one item; every item id of a validation and every `group` is an id of `docs/roadmap.json` (read only); every requirement and conflict has `enforced_by`; `reference_problems` is empty: each rule id is in `RuleSet::builtin().ids()` and each function reference is a `fn` of the named file (`a3_every_feature_has_its_fields_and_existing_references`) | 0 problems | the acceptance (c2: "the existing check that enforces each", "validation status with roadmap ids") | 0 | 1 | code verification |
| A4 | c2 | the registry's requirements and conflicts, evaluated by the F-240 engine through `violations`, agree with the rule they cite on seeded settings (`SettingsTree::from_json(case_schema(), ..).to_json()`): the default case (no violation, SV001, SV002, SV010 silent); one solid entry with `frozen_flow = false`, `energy = true` (SV001 and the registry's requirement both fire); with `frozen_flow = true`, `energy = false` (SV002 both); with both true (neither); `statistics.enabled = true` with `simple` (SV010 both) and with `pimple` (neither) (`a4_cited_rules_fire_where_the_registry_rules_fire`) | 6 of 6 seeds agree for each cited rule | the acceptance (c2: "the existing check that enforces each"; the registry adds no refusal of its own) | 6 of 6 | 1 | code verification |
| A5 | c6 | the default flow settings (`case_schema()` default) and the default solid case (`schema()` default, no extension table) have no feature on by `is_on`, and `violations` of the default flow settings is empty (`a5_no_feature_is_on_at_the_defaults`) | 0 features on, 0 violations | the acceptance (c3, c6); the tolerance table, row "Bit-identity of default output" | 0 | 1 | unchanged default output |
| N1 | c3, c4, c5, D1 | negative controls, each a copy of the built-in text with one change: (a) `energy`'s off `true`; (b) its switch path `energy.enable`; (c) an attachment path `sources.{name}.cell_zon`; (d) the not-feature `study` removed; (e) an `enforced_by` `SV999`; (f) a function `cht.rs::no_such_check`; (g) a condition with operator `eqq`; (h) an unknown key in a feature; (i) the variant value `mrf2`; (j) a solid not-feature turned into a feature `analysis` with off `absent`; (k) a duplicate name; (l) a region kind `cell_set`. (a), (b), (c), (i), (j) give a schema problem naming the path; (d) a coverage problem naming `study` and `study.parameters`; (e), (f) a reference problem naming the id or function; (g), (h), (k), (l) a parse error naming the feature (`n1_each_wrong_registry_is_refused_naming_its_cause`) | 12 of 12 refused as stated | rule 16 (a check that cannot fail is no check) | 12 of 12 | 1 | code verification |
| DE | c6 | the existing tests unedited and passing: `rcfd-api --lib`; `case_hashes_w48u`; `w48v_case_hashes`; `case_schema_page` | 0 failed | rule 3; the acceptance (c6) | 0 failed | 1 | unchanged default output |
| B1 | c6 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; the acceptance (c6) | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. Every limit is exact (counts and
equality), so the margins are 1.

Beside these, by rule 7: before the registered run `python scripts/fmt_check.py rcfd-api` and
`cargo clippy -p rcfd-api --all-targets -- -D warnings`; after it `cargo test -p rcfd-cli --release --test docs_site`,
`python scripts/roadmap_proposals.py check --start 1127 docs/roadmap/proposals/0947-F-1108.json` and
`python scripts/process_report.py --check`. Each is made once.

**Defaults (rule 3).** No golden, schema, CLI help, tools list, case hash table or `baseline_hashes.rs` is touched; no
additive golden edit is needed. No shared solver file is changed: the only edited existing file is
`crates/rcfd-api/src/lib.rs` (one module line). Nothing reads the registry outside its tests, so no case, mesh or call
changes. A5, DE and B1 check it.

## Negative controls and mutations (rule 16)

N1 holds the negative controls. Planned mutations, each run once on a `git archive` copy of the code commit in the scratch
folder with `--target-dir target/mutation`, `git diff --stat` checked before each:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | the off-value comparison of D3 skipped | N1 (a), (j) |
| M2 | `coverage_problems` returns no problem | N1 (d) |
| M3 | the path lookup accepts every path | N1 (b), (c) |
| M4 | the rule-id check of `reference_problems` removed | N1 (e) |
| M5 | the allowed-value check of `on` and variant values removed | N1 (i) |
| M6 | the data file: `energy`'s off value `false` changed to `true` | A1, A5 |
| M7 | `violations` reports a requirement when it holds (the negation dropped) | A4 |

M6 is committed as `crates/rcfd-api/tests/feature_registry_f1108.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-api --release --test feature_registry_f1108 -- a1_switches_and_attachments_match_the_schemas`.

## Decision rule

Done for F-1108 if every clause holds in its registered run with no amendment (A1 to A5, N1, DE, B1 all met), the defaults
are bit-identical (A5, DE, B1, no golden or table touched) and each mutation M1 to M7 is caught by a registered check;
partial otherwise. A mutation that does not compile is not a run and is reported as such; it makes the item partial.

## Not covered

The requirements and conflicts that the group items F-1109 to F-1113 take from the code's checks, with their seeded cases
and the on-and-off round trip of the case text; the set-up file (A7, F-1123), which has no schema yet, so no feature of
case kind `setup` is listed; overset (F-1111 lists it as unavailable); the readers `list_features` (F-1026, F-1114),
`set_feature` (F-1115) and `validate_case` (F-1116). Keys read from the raw solid file outside its schemas
(`rotating.campbell`, `activation`, `time_stepping.temperature`) are not switches here. The validation status is copied
from `docs/roadmap.json` at 5b96221e and is not kept current by a test (question 1).

## Open questions for the maintainer

Each was taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation); none changes a default,
a golden, a hash table or the scope.

1. **Validation status: stored or read.** (a) Stored in the data file as the roadmap status when written, with a test
   that its ids exist (recommended: the acceptance asks for it in the data file; a test tying it to the live roadmap would
   fail every merge that moves an item); (b) not stored, read from `docs/roadmap.json` by the readers; (c) stored and
   tested equal to the roadmap. Taken (a).
2. **What a table is for c5.** (a) Fields of kind Object or Named at depth 1 and 2, outside named items (recommended: the
   TOML tables a user writes, with their first level of sub-tables); (b) depth 1 only; (c) every object at any depth.
   Taken (a).
3. **The solid schema.** (a) The union of `schema()`, `intermediate_schema()` and `nonlinear_schema()`, as
   `parse_toml_in` checks a file (recommended); (b) `schema()` alone. Taken (a).

## Amendment 1 (2026-11-30): A3's reading of the roadmap file

Written and committed after the registered run of check 1 (on 322e47f0) and before any corrected run. In that run A1, A2,
A4, A5 and N1 were met and A3 panicked before its comparison: the test read the ids as `doc["items"]`, but the root of
`docs/roadmap.json` is a list of items (962 at 5b96221e), not an object, so `expect("items")` failed. This is a defect of the
test's set-up, not a result of the registry: no reference, id or field was compared. By rule 2 the test
`a3_every_feature_has_its_fields_and_existing_references` stays in the file as an ignored record, unchanged but for its
`#[ignore]` line with this reason, and its run counts as not deciding.

The corrected check, with the same limit, source, estimate, margin and kind as A3:

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A3b | c2 | A3 with the ids read from the root list of `docs/roadmap.json` (each element's `id`); everything else as A3 (`a3b_every_feature_has_its_fields_and_existing_references`) | 0 problems | the acceptance (c2) | 0 | 1 | code verification |

Its run, once: `cargo test -p rcfd-api --release --test feature_registry_f1108 -- a3b_ --test-threads=1 --nocapture`. By
the decision rule registered above ("with no amendment"), F-1108 can no longer be done through this registration: the
outcome is partial whatever A3b gives, and A3b decides whether c2 holds.

## Addendum 1: results (2026-11-30)

Commits: registration 639a5f30; data file, loader, tests and the topic paragraph 322e47f0; amendment 1 c6a4f020; A3 kept
as an ignored record and A3b added e53f8326; the committed mutation 40971982. Each registered run was made once, in the
worktree, with `CARGO_TARGET_DIR` the scratch folder's `target` and `CARGO_BUILD_JOBS=8`: check 1 on 322e47f0, A3b and
checks 2 to 4 on e53f8326 (which changes only the test file).

Before the run, by rule 7: `python scripts/fmt_check.py rcfd-api` found formatting differences in the two new Rust files
only; they were formatted with `rustfmt` before the code commit and the check then passed. `cargo clippy -p rcfd-api
--all-targets -- -D warnings`: clean.

| Id | Measured | Met |
|---|---|---|
| A1 | 69 features (41 flow, 28 solid), 22 not-features; 0 schema problems | met |
| A2 | 84 flow and 32 solid tables; 0 uncovered | met |
| A3 | panicked before its comparison (`expect("items")`: the roadmap file's root is a list); not deciding, kept as an ignored record by amendment 1 | not run as registered |
| A3b | 69 features, 33 with attachments, 3 conditions, 69 references (66 functions and 3 rule ids) checked, every validation item and group a roadmap id; 0 problems | met (amended) |
| A4 | 6 of 6 seeds agree: default none; SV001 by both; SV002 by both; both set none; SV010 by both; `pimple` none | met |
| A5 | 0 features on at the flow and solid defaults; 0 violations | met |
| N1 | 12 of 12 refused as stated, each naming the path, table, id, function, key or kind | met |
| DE | `rcfd-api --lib` 160 passed (4 ignored before this work); `case_hashes_w48u` 1 passed; `case_schema_page` 2 passed; `w48v_case_hashes` 0 passed, its one test ignored before this work; 0 failed | met |
| B1 | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met |

**Mutations**, on a `git archive` copy of e53f8326 made a git repository of its own, `--target-dir target/mutation`, the
whole test file run for each; `git diff --stat` showed one file changed before each (M5 three lines added, the others one
line), each compiled, and the copy was clean after each:

| Id | Caught by |
|---|---|
| M1 | N1 (a) and (j) not refused |
| M2 | N1 (d) not refused |
| M3 | N1 (b) (reported as an off-value problem of the parent table, not as a path not in the schema) and (c) |
| M4 | N1 (e) |
| M5 | N1 (i) |
| M6 | A1 (1 schema problem, `energy.enabled`) and A5 (`energy` on at the defaults) |
| M7 | A4 (3 of 6 seeds differ: SV001 and SV002 exchanged, both reported when both hold) |

Seven of seven caught. M6 is the committed patch `crates/rcfd-api/tests/feature_registry_f1108.mutation.patch`; `git apply
--check` passes for it. The mutation copy was deleted after the runs.

**Deviations.** The design's estimate of the table counts (81 flow, 34 solid) was a miscount of the dump it cites, which
lists 84 and 32; the counts measured are 84 and 32. They were estimates printed beside A2, not limits. A3's set-up defect
and its amendment are above; no limit was changed, no other registered run was repeated, and no test was removed or
loosened.

**Not run.** A3 as registered (not deciding). Nothing else registered was left out.

**Size (actual):** partial; 0; 0; 0; 160000.

**Decision by the registered rule: partial.** Every clause holds (c1 to c6 by A1, A2, A3b, A4, A5, N1, DE and B1), the
defaults are bit-identical and the seven mutations were caught, but c2's check A3 needed amendment 1, and the rule asks for
every clause to hold in its registered run with no amendment.

### Open questions for the maintainer

1. **What to do with the amended check.** (a) Leave F-1108 partial by the rule, with a gap naming the amendment only, and
   let the group items F-1109 to F-1113 re-run A3b with their own registrations (recommended: the rule is applied as
   registered, and the group items run the registry's tests anyway); (b) a new registration that re-runs A1 to A5 and N1
   unamended under rule 13, for done; (c) the lead decides done on the evidence. Not taken: it concerns the status of the
   item.

### For the lead: roadmap entries

> Status of F-1108: partial.

> ADR 0947, 2026-11-30, partial: a feature registry crates/rcfd-api/rules/feature_registry.json (69 features, 41 flow and 28 solid, with switch, off value, attachments, settings, checks, F-240 requirements and conflicts and roadmap items; 22 not-features) and its loader rcfd_api::features; off values equal the schema defaults, every path is in the schemas, all 84 flow and 32 solid tables are covered, cited rules agree on 6 of 6 seeds, 12 of 12 wrong registries refused, 7 of 7 mutations caught; A3 needed amendment 1 (a test read the roadmap root wrongly).

> Gap of F-1108: Every clause holds, but the check of the fields and references (A3) panicked on a test set-up defect and was replaced by A3b under amendment 1; by the registered rule the item is partial. Nothing of the registry is missing; a re-run unamended (rule 13) or the lead's decision closes it.

**After this addendum was written**, each once, on 6f8b4fb7: `cargo test -p rcfd-cli --release --test docs_site` 2 passed;
`python scripts/roadmap_proposals.py check --start 1127 docs/roadmap/proposals/0947-F-1108.json` gave "F-1108: todo ->
partial; gap set; note + 559 characters"; `python scripts/process_report.py --check` gave one failure, the generated
`docs/adr/index.md` not current (left to the lead, rule 9). This paragraph holds no link.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): the scoping questions at the recommended options as taken; the status question: option (a), F-1108 stays partial, and the group items F-1109 to F-1113 run A3b again.

Merged at 4a7c853f.
