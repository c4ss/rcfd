# ADR 0966: F-1113 registration: the requirements and conflicts of the solid model data in the feature registry, taken from the checks the solid case makes today, with the set kind each attaches to, the solid case files of the repository and an on-and-off round trip of the case text

Status: **REGISTERED 2026-11-30, written before any code of F-1113 and before any run of its checks.** Before this text
nothing of F-1113 was written in the repository and nothing was run; the code was read (below). Results go in the addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1113-registry-solid-model-data.md` ([the brief](briefs/f1113-registry-solid-model-data.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1113-registry-solid-model-data`, at the brief's commit b410f52b (equal to `origin/main` when this was written). Scratch
folder `E:/projects/cfd/w49i-work/f1113-registry-solid-model-data-scratch`. Parent: the plan
[ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) (key
`registry-group-solid-model-data`, its A5); the registry of
[ADR 0947](0947-f1108-registration-feature-registry-data-file-and-its-schema-checks.md) and
[ADR 0955](0955-f1108-registration-adr-0947-checks-run-unamended.md); group 1 in
[ADR 0956](0956-f1109-registration-flow-model-requirements-and-conflicts-from-the-checks.md) and
[ADR 0960](0960-f1109-registration-switch-restore-and-adr-0956-checks-again.md); group 2 in
[ADR 0963](0963-f1110-registration-zone-and-patch-feature-conditions-from-the-checks.md); group 4 in
[ADR 0965](0965-f1112-registration-solid-analysis-conditions-from-the-checks.md), whose form this registration follows
and whose `solid_settings`, `table_switch_set` and `table_switch_restore` it reuses.

Size (agent): done; 0; 0; 2; 320000

## The item

The acceptance of F-1113, as `docs/roadmap.json` holds it (read with a script at b410f52b) and as the brief quotes it,
equal:

> Every limit not stated here is registered in the ADR before the run. As group 4 for the model-data tables of ADR 0866 and the material tables, with the set kind each attaches to; the shell sections of F-1040 enter the registry in that item's merge or after it, not here. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Its note asks for ADR 0947's A3b to be run again on the registry it extends.

"As group 4" reads the clauses of F-1112's acceptance (ADR 0965) for this group: **c1** each feature of the group is in
the registry with its switch, attachment, requirements and conflicts, taken from the checks the code makes today and cited
by file and function; **c2** for each condition, on at least two seeded cases, the registry's rule fires exactly where the
existing check refuses; **c3** the solid case files of the repository: each feature at its default in at least one, and
every file gives the same results (the code's verdict on it unchanged and the registry raising nothing on a file the code
accepts); **c4** turning the feature on and off leaves a case text byte-equal to the original; **c5** the tables refused
together (for example `[loads]` with `[rotating]`) are conflicts (inside c1 and c2). F-1113 adds **c6** the set kind each
attaches to: every attachment's registered region kinds are the kinds of set the code looks the name up as; **c7** the
shell sections of F-1040 are not entered here; **c8** defaults keep their bits, `baseline_hashes.rs` and the case and
mesh hash tables pass unedited.

The group is the 13 features whose `group` is `F-1113` in `crates/rcfd-api/rules/feature_registry.json` (F-1108):
elastic_material and hyperelastic_material (the variants `kind` of `materials`), orthotropic_materials,
viscoelastic_materials, creep_materials (the material tables), constraints, loads, rigid_sets, supports,
linear_constraints, solid_properties (`properties`), cyclic and mesh_map (the model-data tables of ADR 0866,
`MODEL_DATA_TABLES`, solid_case.rs line 3029, with the two named tables of the base schema). Their switches and
attachments are F-1108's entries and are not changed here; c6 checks the attachments against the code.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. ADR 0942 in full, ADR 0965 in full. The acceptance and note of
F-1113 in `docs/roadmap.json` (by a script). Code at b410f52b:

- `crates/rcfd-api/src/features.rs` in full; the 13 entries of the group and the not-features of
  `crates/rcfd-api/rules/feature_registry.json` (by a script), its list boundaries (`conditions_f1110` lines 5 to 64,
  `conditions_f1112` 65 to 169, `conditions` 170 on); the first line of `feature_registry_f1112.mutation.patch`.
- `crates/rcfd-api/tests/feature_registry_f1112.rs` lines 1 to 140 and 400 to 941; the uses of `violations` and
  `edited` in `feature_registry_f1108.rs` lines 170 to 260 and the other three registry test files (by a search).
- `crates/rcfd-api/src/rules.rs` lines 1 to 70 and 435 to 600 (the grammar and evaluation: a path absent from the
  settings makes a `path` condition false; a `count` of an absent path is 0; a list index in a path is walked by the
  engine, but `features.rs::resolve` refuses a path below a list, so a condition cannot read `mesh.origin.0`).
- `crates/rcfd-api/src/case_text.rs` lines 139 to 205 (`toml_set`).
- `crates/rcfd-api/src/solid_case.rs`: `schema` (182 to 485), `parse_toml_in` (713 to 785), `given` (813),
  `semantic_errors` (825 to 1086), `mesh` and `build` (1187 to 1440, the set look-ups of materials 1327, constraints
  1372, loads 1406 and 1410), `split_intermediate` (2204), `intermediate_errors` (2318 to 2420), `nonlinear_schema`
  (2645 to 2700), `nonlinear_errors` (2764 to 2826), `nonlinear_formulation` (2830), `MODEL_DATA_TABLES` and
  `dynamic_fields` (3026 to 3232), `mapped`, `properties`, `model_data` (3399 to 3592), `dynamic_errors` (3595 to
  3891), `advanced_fields` (4252 to 4340), `orthotropic_materials` (4412), `advanced_errors` (4474 to 4593),
  `PART2_TABLES` and `ALL_ANALYSES` (4785 to 4806), the material keys of `part2_fields` (by a search),
  `without_creep_temperature`, `rate_required`, `coriolis`, `split_campbell`, `campbell_errors`, `part2_table`,
  `rate_materials`, `part2_errors` (5112 to 5516), and a search of every refusal message ("does not apply", "requires",
  "runs only").
- `crates/rcfd-fem/src/builders.rs` lines 60 to 140 (`hex_box`: the element set `all`, the node sets `all` and the six
  faces, the six surface sets of the faces).
- The solid case files: the search of ADR 0965 D5 finds the same 38 files at b410f52b (list in the scratch folder), all
  tables written as `[table]` or `[table.name]` headers, none with `rotating.campbell`.

**Arithmetic beforehand.** The conditions of D2 number 9; the seeds of D5 number 23; the attachment variants of D6
number 16 over 14 attachments, two builds each, 32. Z4 makes at most 38 times 13 round trips, less those where an
`absent` switch is already on (cyclic in 1 file, mesh_map in 4): about 489. No published source is needed: the registry is
data about the code's own keys and checks, compared with the code's own output. No vendor document was read or used
(rule 4).

## Design

**D1. What a requirement or conflict is.** As ADR 0965 D1: a refusal that the solid case's checks emit while the
feature is on and that depends on a setting outside the feature's own table. The checks are those `parse_toml_in` runs
on every solid case file before any mesh is built; refusals of `build` need the mesh and are not conditions (but c6 reads
`build` for the set kinds, D6). The settings are those of ADR 0965 D1' (`solid_settings`: the file as parsed, no default
filled in), and each condition is written so that absent means the default.

**D2. The conditions.** G(t) is `{"path": t, "op": "ne", "value": null}`. Prefixes: ld loads, hy hyperelastic_material,
vm viscoelastic_materials, cm creep_materials, cc cyclic, mm mesh_map. Each row is cited by the line of the `if` or the
loop that refuses, at b410f52b:

| Id | Feature | Kind | Condition | Enforced by (line) | Diagnostic path, message fragment |
|---|---|---|---|---|---|
| ld_rotating | loads | conflicts | G(rotating), not G(buckling) and not G(prestressed_modal) | `intermediate_errors` (2353; the gate `table != "rotating"` at 2343, the first table of `INTERMEDIATE_TABLES` given) | `loads.<n>`, "the pre-stress of a rotating part" |
| ld_harmonic_mode | loads | conflicts | `harmonic.load` eq mode | `dynamic_errors` (3803) | `loads.<n>`, "the load of [harmonic] is M phi_mode" |
| ld_random_base | loads | conflicts | `random_vibration.excitation` eq base, not G(time_stepping) and not G(fatigue) | `part2_errors` (5497; `part2_table` takes time_stepping, then fatigue, then random_vibration) | `loads`, "does not apply with excitation = base" |
| hy_bbar | hyperelastic_material | conflicts | `nonlinear.formulation` eq incompatible and the count of `materials` whose `formulation` is bbar at least 1 | `nonlinear_errors` (2794) | `nonlinear.formulation`, "a block has one formulation" |
| vm_time_stepping | viscoelastic_materials | requires | G(time_stepping) | `part2_errors` (5335) | `viscoelastic_materials.<n>`, "runs only on [time_stepping]" |
| cm_time_stepping | creep_materials | requires | G(time_stepping) | `part2_errors` (5335) | `creep_materials.<n>`, "runs only on [time_stepping]" |
| cc_modal | cyclic | requires | G(cyclic_modal) | `dynamic_errors` (3701) | `cyclic`, "requires [cyclic_modal]" |
| mm_box_only | mesh_map | conflicts | `mesh.source` eq file, or `mesh.generator` eq fan_blade | `dynamic_errors` (3609) | `mesh_map`, "applies to the box generator only" |
| mm_hex20 | mesh_map | conflicts | `mesh_map.hex20` eq true, `mesh.element` ne hex8, and neither clause of mm_box_only | `dynamic_errors` (3611) | `mesh_map.hex20`, "upgrades a hex8 box" |

`[loads]` with `[rotating]` is ld_rotating, the refusal of ADR 0965's rt_loads seen from loads; ld_harmonic_mode,
ld_random_base and hy_bbar likewise mirror hm_mode_loads, rv_base_loads and nl_bbar, each with the gate the code applies
from that side. The ids of F-1112 are not reused. Features with no refusal across tables in the checks before the mesh:
elastic_material, orthotropic_materials, constraints, rigid_sets, supports, linear_constraints, solid_properties: their
checks read their own keys only (`semantic_errors` 937 to 1008, `advanced_errors` 4489 to 4508, `dynamic_errors` 3639 to
3691). The code makes no check of these tables against an analysis table.

Where the code makes a check across tables that the grammar or the settings cannot state, no condition is written:

- the exception of `cc_modal`: `[cyclic]` without `[cyclic_modal]` is accepted when `rotating.campbell` is "split"
  (`split_campbell`, 5153), a key read from the raw file outside the schemas, which a condition cannot name (ADR 0965,
  question 1, left to F-1116). cc_modal therefore fires on such a file while the code accepts it; N1m (g) records this
  one seed as the known over-report, and no solid case file of the repository holds the key;
- the polar map's inner radius, `mesh.origin[0]` positive (3629): a list element, which `resolve` refuses;
- "required: at least one [materials.<name>] table" unless a table of the other material kinds is given (897): a
  requirement of the case that holds while no feature of the group is on, so no feature carries it;
- `creep_materials.<n>.activation` needs `time_stepping.temperature` (5341): both keys are read from the raw file outside
  the schemas (`without_creep_temperature`, 5112).

**D3. Where the conditions are written.** As ADR 0965 D3: a new optional top-level list `conditions_f1113` of the data
file, inserted as new lines after the closing line of `conditions_f1112` (line 169) and before `"conditions": [`, so that
no existing line changes and the five committed patches keep applying. In `features.rs`: one added line in
`TOP_LEVEL_KEYS` (`"conditions_f1113",`) and one added line in `FeatureRegistry::parse` after the merge of
`conditions_f1112` (`merge_group_conditions(&doc, "conditions_f1113", "F-1113", &mut features)?;`). No new function and
no new rule kind is needed: `solid_settings`, `switch_set`, `switch_restore`, `table_switch_set` and
`table_switch_restore` serve as they are. The tests of F-1108 to F-1112 count only their own lists and stay unedited;
before the code commit a script confirms that every string the existing tests pass to their `edited` helper still occurs
exactly once in the extended file.

**D4. The round trip.** As ADR 0965 D4. The `empty` switches (eleven: the two variants of `materials` and the nine named
tables) use `switch_set` with one probe entry `f1113_probe` and `switch_restore`; the `absent` switches use
`table_switch_set` and `table_switch_restore`. Probes: elastic_material `{kind = "elastic"}`, hyperelastic_material
`{kind = "hyperelastic"}`, orthotropic_materials, viscoelastic_materials, creep_materials and solid_properties
`{element_set = "all"}`, constraints, loads, rigid_sets, supports and linear_constraints `{set = "probe"}`, cyclic
`{sectors = 4}`, mesh_map `{kind = "rotate_z"}`. The middle text must parse as TOML and the feature must be on in it; for
an `empty` switch it holds the probe entry and one entry more than the original, for an `absent` switch its table holds
exactly the probe; the last text must equal the original byte for byte. A file where an `absent` switch is already on is
not round-tripped and is counted as such; an `empty` switch adds its probe beside the entries.

**D5. Tests of the conditions.** A new file `crates/rcfd-api/tests/feature_registry_f1113.rs` (header `ADR 0966`,
`F-1113`); helpers copied from `feature_registry_f1112.rs`. A seed is the base of ADR 0965 D5 (a box of
`lengths = [1.0, 1.0, 1.0]`, `divisions = [1, 1, 1]`, one elastic material `steel` without `kind`) with the snippets of
the tables it holds; a seed may replace the line `[mesh]` by `[mesh]` and one or two keys (`source = "file"` with
`file = "m.msh"`, `generator = "fan_blade"`, `element = "tet4"`). "The existing check refuses" and "the registry's rule
fires" are as ADR 0965 D5 (the diagnostic's path among the seed's paths and the fragment in its message; a registry
holding only that feature with only that condition, the feature on). The 23 seeds:

| Condition | Violating | Holding | Gate (holding) |
|---|---|---|---|
| ld_rotating | load, rotating | load | load, buckling, rotating |
| ld_harmonic_mode | load, harmonic with load mode | load, harmonic (load model) | none |
| ld_random_base | load, random_vibration with excitation base | load, random_vibration (force) | load, random_vibration base, time_stepping |
| hy_bbar | hyperelastic material with bbar, nonlinear incompatible | the same with nonlinear full | hyperelastic material without bbar, nonlinear incompatible |
| vm_time_stepping | viscoelastic material | viscoelastic material, time_stepping | none |
| cm_time_stepping | creep material | creep material, time_stepping | none |
| cc_modal | cyclic | cyclic, cyclic_modal | none |
| mm_box_only | rotate_z map on `source = "file"`; the same on `generator = "fan_blade"` | rotate_z map on the box | none |
| mm_hex20 | hex20 map on `element = "tet4"` | hex20 map on the hex8 box | hex20 map on `source = "file"` with `element = "tet4"` |

**D6. The set kind of each attachment (c6).** For each attachment of the group (14: one per feature but mesh_map, which
has none, and two of cyclic) and each value of the key that selects the kind (loads: traction, pressure, nodal_force;
supports: spring, foundation; 16 variants), two seeds that `parse_toml_in` accepts are built with `SolidCase::build`: (i)
the attachment names `nosuch`: `build` must refuse at the attachment's path with a message `<kind words> 'nosuch' does
not exist`, and the kind it names (`node set`, `surface set`, `element set`) must be one of the attachment's registered
kinds; (ii) the attachment names a set of that kind on the box (`picked`, a `[node_sets.picked]` of the whole box, for a
node set; `xmax` for a surface set; `all` for an element set): `build` must give no "does not exist" at that path. For
each attachment, the kinds named over its variants must equal its registered kinds. The code that looks the names up:
materials `build` 1327, orthotropic `orthotropic_materials` 4420, viscoelastic and creep `rate_materials` 5235,
constraints `build` 1372, loads `build` 1406 and 1410, linear constraints, rigid sets, cyclic and supports `model_data`
3491 to 3591, properties `properties` 3436. Seeds that need it carry what `parse_toml_in` requires (`[time_stepping]` for
the rate materials, `[cyclic_modal]` for `[cyclic]`).

The solid inventory (Z3) is that of ADR 0965 D5; estimate 38 files.

## Checks

The registered run, once each, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-api --release --test feature_registry_f1113 -- --test-threads=1 --nocapture` (Z1, Z2, Z3a, Z3c,
   Z4, Z5, N1m);
2. `cargo test -p rcfd-api --release --test feature_registry_f1108 -- --test-threads=1` (DE1);
3. `cargo test -p rcfd-api --release --test feature_registry_f1109 --test feature_registry_f1109_restore --test feature_registry_f1110 --test feature_registry_f1112 -- --test-threads=1`
   (DE4);
4. `cargo test -p rcfd-api --release --lib` (DE2);
5. `cargo test -p rcfd-api --release --test case_hashes_w48u --test w48v_case_hashes --test case_schema_page` (Z3b, DE3);
6. `cargo test -p rcfd-api --release --test baseline_hashes` (B1).

| Id | Clause | Check (test; model it runs on) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| Z1 | c1, c5, c7 | the 13 features whose group is F-1113 are in the built-in registry, each with a switch and at least one `checked_by`, none a shell section; `conditions_f1113` holds exactly the 9 ids of D2, each with `enforced_by` a function of `solid_case.rs`, merged into a feature of the group; ADR 0947's schema and reference problems are 0 for the whole registry (`z1_group_entries_and_conditions`; the built-in registry) | 13 features, 9 conditions, 0 problems | the acceptance (c1, c5, c7) | 13, 9, 0 | 1 | code verification |
| Z2 | c1, c2, c5 | the 23 seeds of D5; on each the feature is on and the registry's rule fires exactly when `parse_toml_in` returns the seed's diagnostic (`z2_registry_fires_exactly_where_the_check_refuses`; seeded solid case texts) | 23 of 23 seeds agree, every condition with at least 2 seeds | the acceptance (c2: "at least two seeded cases", "exactly where") | 23 of 23 | 1 | code verification |
| Z3a | c3 | for each group feature, the number of files of the solid inventory in which it is at its default by `is_on` on `solid_settings` (`z3_features_at_their_default_in_the_solid_files`) | at least 1 file for each of the 13 features | the acceptance (c3) | 13 of 13 | 1 | unchanged default output |
| Z3c | c3 | every file of the solid inventory: `parse_toml_in` accepts it, and the group's conditions raise no violation on its `solid_settings` (`z3c_solid_files_accepted_and_no_violation`) | at least 38 files, all accepted, 0 violations | the acceptance (c3) | 38, 38, 0 | 1 | unchanged default output |
| Z3b | c3, c8 | `case_hashes_w48u` and `w48v_case_hashes`, unedited (run 5); `solid_case.rs` is not changed (its diff against b410f52b empty, shown with `git diff --stat`) | pass; empty diff | the acceptance (c3, c8); rule 3 | pass | 1 | unchanged default output |
| Z4 | c4 | the round trip of D4 on every file of the solid inventory and every group feature (`z4_on_and_off_restores_the_case_text`) | 0 failures, at least 1 round trip per feature | the acceptance (c4) | 0 failures, about 489 round trips | 1 | code verification |
| Z5 | c6 | the 32 builds of D6; for each of the 14 attachments the kinds the code names equal its registered kinds (`z5_attachments_take_the_set_kind_the_code_looks_up`; seeded solid case texts built on the box) | 32 of 32 builds as stated, 14 of 14 attachments equal | the acceptance (c6: "with the set kind each attaches to") | 32, 14 | 1 | code verification |
| N1m | c1, c2, c4, c6 | negative controls: (a) `ld_rotating` with its kind turned to `requires`: Z2's comparison disagrees on its 3 seeds; (b) a `conditions_f1113` entry naming the feature `buckling` (group F-1112): a parse error naming its group; (c) an entry with the id `rt_loads` of `conditions_f1112`: a parse error "duplicate id rt_loads"; (d) an entry with an unknown key `colour`: a parse error naming it; (e) the round trip given an on edit that changes nothing: reported as not toggled; (f) given a restore that returns the middle text: reported as not byte-equal; (g) the split Campbell seed of D2 (`[rotating]` with coriolis and campbell "split", `[cyclic]`, no `[cyclic_modal]`): `parse_toml_in` accepts it and cc_modal fires, the known over-report; (h) the registry with the kinds of `constraints.{name}.set` turned to `surface_set`: Z5's comparison reports that attachment unequal (`n1_wrong_inputs_are_refused`) | 8 of 8 as stated | rule 16 | 8 of 8 | 1 | code verification |
| DE1 | c1, c8 | `feature_registry_f1108` unedited: A1, A2, A3b, A4, A5, N1 pass on the extended registry (A3 stays its ignored record); the run of A3b the item's note asks for (run 2) | 6 passed, 0 failed | ADR 0955's limits; the item's note | 6 passed | 1 | code verification |
| DE4 | c1, c8 | `feature_registry_f1109` (3; its two known-miss records stay ignored), `feature_registry_f1109_restore` (2), `feature_registry_f1110` (6) and `feature_registry_f1112` (6) unedited (run 3) | 17 passed, 0 failed | ADRs 0960, 0963 and 0965's limits | 17 passed | 1 | code verification |
| DE2 | c8 | `cargo test -p rcfd-api --release --lib` (run 4) | 0 failed | rule 7 | 0 failed | 1 | unchanged default output |
| DE3 | c8 | `case_schema_page` unedited (run 5) | pass | rule 3 | pass | 1 | unchanged default output |
| B1 | c8 | `baseline_hashes` unedited (run 6) | pass | rule 3; the acceptance (c8); the tolerance table, row "Bit-identity of default output" | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. Every limit is exact, so the margins are 1.

Beside these, by rule 7: before the registered run `python scripts/fmt_check.py rcfd-api` and
`cargo clippy -p rcfd-api --all-targets -- -D warnings`; after it `cargo test -p rcfd-cli --release --test docs_site`,
`git apply --check` of the six committed patches (`feature_registry_f1108`, `feature_registry_f1109`,
`feature_registry_f1109_restore`, `feature_registry_f1110`, `feature_registry_f1112`, `feature_registry_f1113`),
`python scripts/roadmap_proposals.py check --start 1141 docs/roadmap/proposals/0966-F-1113.json` and
`python scripts/process_report.py --check`. Each is made once.

**Defaults (rule 3).** No golden, schema, CLI help, tools list, case hash table or `baseline_hashes.rs` is touched; no
additive golden edit is needed. No solver file and no line of `solid_case.rs` is changed. The edited existing files are the
data file (lines added, none changed) and `features.rs` (two lines added); nothing outside the tests reads the registry,
so no case, mesh or call changes. Z3b, DE2, DE3 and B1 check it.

## Negative controls and mutations (rule 16)

N1m holds the negative controls. Mutations, each run once on a `git archive` copy of the code commit in the scratch
folder made a git repository of its own, with `--target-dir target/mutation`, `git diff --stat` checked before each (one
file changed), run 1 made for each; the copy is deleted after the runs:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | the data file: `ld_rotating` loses its clause not G(buckling) | Z2 (the gate seed: load, buckling, rotating) |
| M2 | `FeatureRegistry::parse` does not merge `conditions_f1113` (the added call dropped) | Z1, Z2 |
| M3 | the data file: `vm_time_stepping` requires G(fatigue) instead of G(time_stepping) | Z2 (the holding seed with time_stepping) |
| M4 | the data file: `mm_hex20` with `mesh.element` eq tet10 instead of ne hex8 | Z2 (the violating seed on tet4) |
| M5 | the data file: the kinds of `constraints.{name}.set` (F-1108's entry) turned to `surface_set` | Z5 |
| M6 | the data file: `hy_bbar` counts materials whose `formulation` is full instead of bbar | Z2 (the violating seed) |

M1 is committed as `crates/rcfd-api/tests/feature_registry_f1113.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-api --release --target-dir target/mutation --test feature_registry_f1113 -- z2_registry_fires_exactly_where_the_check_refuses`,
a test that exists and runs (not ignored). Each mutated line is on the path of the check named: Z2's seeds evaluate the
mutated conditions through `condition` and `registry_fires`, Z1 and Z2 read the merged list, Z5 reads the attachment
kinds of the built-in registry.

## Decision rule

Done for F-1113 if every clause holds in its registered run with no amendment (Z1, Z2, Z3a, Z3b, Z3c, Z4, Z5, N1m, DE1
to DE4 and B1 all met), the defaults are bit-identical (Z3b, DE2, DE3, B1, no golden or table touched) and each mutation
M1 to M6 is caught by a registered check that runs; partial otherwise. A mutation that does not compile is not a run and
makes the item partial.

## Not covered

- Refusals of `build` that need the mesh beyond the set look-ups of D6: a property on part of a block or on a block that
  already has one (`properties`, 3462 to 3470, also against `[nonlinear]`'s incompatible formulation and a bbar
  material), the library's refusals of a constraint, support or cyclic pairing (`model_data`), a material on an element
  set that already has one.
- The checks of D2's list that no condition states (the split Campbell exception, the polar inner radius, the case's
  requirement of a material, the creep activation's temperature).
- Refusals on a feature's own keys only (required keys, ranges, keys of another kind), which stay with `checked_by`.
- `is_on` on `solid_settings` sees elastic_material only where a material writes `kind = "elastic"`: the schema default
  of `kind` is elastic, so a material without the key is elastic in the code but reads as off in the registry. No
  condition of elastic_material exists, so no result here depends on it; question 1 asks where it is settled.
- The shell sections of F-1040 (c7): they enter with that item.

## Open questions for the maintainer

None of these is taken: each concerns the scope of the item (rule 6).

1. **A variant whose value is the schema default.** (a) Leave it to F-1116, which evaluates the registry on the case with
   its defaults (recommended: no existing function changes); (b) a registration under F-1113 (rule 13) that gives the
   solid settings the defaults of a named entry's `kind`.
2. **The checks no condition states (D2's list).** (a) Leave them to F-1116 with the keys outside the schemas of ADR 0965
   question 1 (recommended); (b) a registration under F-1113 that teaches `resolve` list indices and raw keys, an edit of
   existing code.

## Addendum A: amendment before the code (2026-11-30)

Written and committed after the registration and before any code commit or run of a registered check. While writing the
test of Z5, the attachments of the group were counted again from the registry: eleven features with one attachment each
(elastic_material, hyperelastic_material, orthotropic_materials, viscoelastic_materials, creep_materials, constraints,
loads, rigid_sets, supports, linear_constraints, solid_properties), two of cyclic and none of mesh_map, which is 13. The
registration's description of D6 ("one per feature but mesh_map, which has none, and two of cyclic") gives 13; the number
14 written beside it, in the arithmetic beforehand, in D6 and in the limit of Z5, is a slip of counting. The limit of Z5
is corrected to "32 of 32 builds as stated, 13 of 13 attachments equal", and the test is written with that limit. No other
limit, seed, condition or check changes; the 16 variants and 32 builds stand. By the registered decision rule ("with no
amendment"), this amendment makes the outcome partial even if every check is met; the addendum of results states it.

## Addendum 1: results (2026-11-30)

Commits: registration 07a97791; addendum A (the amendment of Z5's count) 2a1339b1, before any code; data file,
`features.rs` and the new test file f77bcf79; the committed mutation patch, this addendum and the proposal file in the
commit after. Each registered run was made once, on f77bcf79, in the worktree, with `CARGO_TARGET_DIR` the scratch
folder's `target` and `CARGO_BUILD_JOBS=8`.

Before the run, by rule 7: `python scripts/fmt_check.py rcfd-api` found formatting differences in the new test file; it
was formatted with `rustfmt` and the check then passed (exit 0). `cargo clippy -p rcfd-api --all-targets -- -D warnings`:
clean (exit 0). The limit of Z5 in the test was then changed from 14 to 13 by addendum A (two numbers of one line; the
formatting check passed again, exit 0). All before the code commit.

| Id | Limit | Measured | Met |
|---|---|---|---|
| Z1 | 13 features, 9 conditions, 0 problems | 13, 9, 0 | met |
| Z2 | 23 of 23 seeds agree, at least 2 per condition | 23 of 23 over 9 conditions | met |
| Z3a | at least 1 file for each of the 13 features | 13 of 13 (38 files; at its default in 1 to 38; elastic_material on in none, constraints on in 37) | met |
| Z3c | at least 38 files, all accepted, 0 violations | 38 files, 38 accepted, 0 violations | met |
| Z3b | pass; empty diff | `case_hashes_w48u` 1 passed; `w48v_case_hashes` 0 passed, its one test ignored before this work; 0 failed; the diff of `solid_case.rs` against b410f52b has 0 lines | met |
| Z4 | 0 failures, at least 1 round trip per feature | 489 round trips byte-equal (34 to 38 per feature), 5 pairs with an absent switch already on not tried, 0 failures | met |
| Z5 (as amended by addendum A) | 32 of 32 builds as stated, 13 of 13 attachments equal | 32 of 32, 13 of 13 (materials, the three material tables and properties: element sets; constraints, rigid sets and linear constraints: node sets; loads and supports: node and surface sets by their kind; cyclic low and high: surface sets) | met |
| N1m | 8 of 8 as stated | 8 of 8: (a) 0 of 3 `ld_rotating` seeds agree; (b) "feature 'buckling' is of group F-1112, not F-1113"; (c) "duplicate id rt_loads"; (d) "unknown key 'colour'"; (e) "not toggled"; (f) "not byte-equal"; (g) the split Campbell seed accepted and cc_modal fires; (h) constraints named node sets only, unequal to surface_set | met |
| DE1 | 6 passed, 0 failed | 6 passed, 0 failed (A3 its ignored record); A3b among them | met |
| DE4 | 17 passed, 0 failed | `feature_registry_f1109` 3 passed (2 known-miss records ignored before this work), `feature_registry_f1109_restore` 2, `feature_registry_f1110` 6, `feature_registry_f1112` 6 | met |
| DE2 | 0 failed | 160 passed, 0 failed (4 ignored before this work) | met |
| DE3 | pass | `case_schema_page` 2 passed | met |
| B1 | pass | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met |

The five existing committed patches and the new one pass `git apply --check` on the tip of the code.

**Mutations**, on a `git archive` copy of f77bcf79 made a git repository of its own, `--target-dir target/mutation`, run
1 made for each; the copy was clean after the runs and was deleted.

| Id | Caught by |
|---|---|
| M1 | Z2 (22 of 23: the gate seed, load, buckling, rotating) and N1m (7 of 8: control (a) has 1 of 3 agreeing) |
| M2 | Z1 (9 problems: no condition merged), Z2 (0 of 23) and N1m (4 of 8) |
| M3 | Z2 (22 of 23: the holding seed with time_stepping) and Z3c (1 violation: `visco_relaxation_cube.toml`) |
| M4 | Z2 (22 of 23: the violating seed on tet4) |
| M5 | Z5 (31 of 32 builds, 12 of 13 attachments: constraints named node sets, registered surface sets) |
| M6 | Z2 (22 of 23: the violating seed) |

Six of six caught, each by a test that runs in the tip. M1 is committed as
`crates/rcfd-api/tests/feature_registry_f1113.mutation.patch` (its `# expect-fail:` line names
`z2_registry_fires_exactly_where_the_check_refuses`, which runs).

**Deviations.** (1) Addendum A, before the code: Z5 counts 13 attachments, not 14. (2) M5: the scratch script's first
attempt selected the feature's first line, which in the data file does not hold the attachment, so the edit was refused
and `git diff --stat` showed no file changed; the test then ran on the unmutated copy (7 passed), which is not a run of
M5. The selector was corrected to the attachment's line, `git diff --stat` showed one file changed, and M5 was run once;
both logs are in the scratch folder. No limit was changed after a run, no registered run was repeated, and no test,
ignored record, committed patch, golden or table was edited.

**Not run.** Nothing registered was left out.

**Size (actual):** partial; 1; 0; 2; 330000.

**Decision by the registered rule: partial.** Every check is met in its registered run (Z1, Z2, Z3a, Z3b, Z3c, Z4, Z5,
N1m, DE1 to DE4, B1), the defaults are bit-identical (Z3b, DE2, DE3, B1; no golden or table touched, no line of
`solid_case.rs` changed) and M1 to M6 were each caught by a registered check that runs; but the rule asks for "no
amendment", and addendum A amended Z5's limit before the code. A registration under F-1113 (rule 13) that runs ADR 0966's
checks, Z5 at 13, unamended would decide done.

### Open questions for the maintainer

Questions 1 (a variant whose value is the schema default) and 2 (the checks no condition states) stand as registered
above, not taken.

### For the lead: roadmap entries

> Status of F-1113: partial.

> ADR 0966, 2026-11-30, partial: 9 requirements and conflicts of the 13 solid model-data features ([loads] with [rotating], harmonic load mode and base excitation, the bbar material with the incompatible formulation, the rate materials on [time_stepping], [cyclic] on [cyclic_modal], [mesh_map] on the hex8 box) from the checks parse_toml_in makes today, in a new conditions_f1113 list; 23 of 23 seeds agree, 38 solid files accepted with no violation, 489 of 489 round trips byte-equal, 13 of 13 attachments take the set kind build looks up, 6 of 6 mutations caught; partial only for an amendment of Z5's count before the code.

> Gap of F-1113: every check of ADR 0966 met and 6 of 6 mutations caught, but Z5's limit was amended before the code (13 attachments, not 14), and the registered rule makes any amendment partial; a registration under F-1113 (rule 13) that runs ADR 0966's checks, Z5 at 13, unamended closes it. Left open: the split Campbell exception, the polar inner radius, the case's material requirement, the creep temperature, elastic_material read off without kind.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1, option (a); question 2, option (a); both left to F-1116. The partial status is answered with ADR 0967, ADR 0966's checks registered again with Z5 at 13 from the start (rule 13).

Merged at e1b9829d.
