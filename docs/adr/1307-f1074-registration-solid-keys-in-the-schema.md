# ADR 1307: F-1074 registration: the solid keys read beside the schema move into it

Status: **REGISTERED 2026-12-22, written before any code of this move and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1307-solid-keys-in-schema.md` ([the brief](briefs/f1307-solid-keys-in-schema.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1307-solid-keys-in-schema`, base
a9c7aedb8 (the fixed commit of every comparison below), scratch folder
`E:/projects/cfd/w49i-work/f1307-solid-keys-in-schema-scratch`.

Size (agent): done; 0; 0; 1; 60000

## The authority, and where it ends

Decision 14 of the maintainer's answer of 2026-12-22: one merge moves the solid keys read beside the schema into it, with registry
entries, re-records the schema digests and edits the listed tests. The maintainer's answer of 2026-12-22, second list, 1 adds `run`, `motion`,
`file` and `flow_case` of `[transient.speed_history]`. The brief lists the tests that may be edited; "a test not in this list that breaks
is reported, not edited".

**Four tests that are not in the list pin the main schema.** Found by reading, before any code:

| Test | What it pins |
|---|---|
| `f616_superelement_case_default_bits.rs`, `s1_schema_without_the_keys` | the digest `S1` of `schema()` less `superelements` and `reduction` |
| `solid_case_reduction_keys_f889.rs`, `s1_schema_without_the_new_keys` | the digest `S1` of `schema()` less three keys of `[reduction]` |
| `solid_case_fan_blade_f593.rs`, `g_schema_and_page` | the digests `S1_F616` and `S1_F889` of `schema()` less F-593's additions |
| `solid_case_hyperelastic_f621.rs`, `g_schema_and_page` | four such digests |

Any key added to `schema()` breaks all four. None pins `intermediate_schema()` or `nonlinear_schema()`. So the move has two parts:

- **Part A**, the keys of the analysis tables, which are in `intermediate_schema()` and `nonlinear_schema()`. Only listed tests change. It is on
  this branch. The keys of F-1074 are all in it.
- **Part B**, the keys of the main tables, in `schema()`. It is written and checked, and kept on the local branch `f1307-held-main-keys`
  on top of part A until the maintainer has answered for the four tests. They are not edited there either.

## The keys read beside the schema

Every place of `SolidCase::parse_toml_in` that takes a key out before the schema check:

| Taken out by | Keys | Here |
|---|---|---|
| `fatigue_fields::without_fields` | `fatigue.fields` | A |
| `nl_retry::without_retry` | `nonlinear.indefinite_retry` | A |
| `without_campbell` | `rotating.campbell` | A |
| `speed_history::without_speed_history` | `transient.speed_history` with `times`, `speeds`, `axis`, `origin`, `coriolis`, `spin_softening`, `prestress`, `run`, `motion`, `file`, `flow_case` | A |
| `random_keys::without_keys` | `random_vibration.table`, `stress_table`, `patterns`, `correlation` | A |
| `rigid_region::without_element_sets` | `rigid_sets.<name>.element_set` | A |
| inline | `mesh.prisms` | B |
| `excluded_sets::without_key` | `mesh.excluded_sets` | B |
| `load_only::split` | `load_only.<name>.element_set` | B |
| `shell_sections::split` | `shell_sections.<name>` with its eight keys (`ply_stresses`, `criteria`, `vtu_plies` among them), `constraints.<name>.rotations`, `strengths` of `materials` and `orthotropic_materials`, `loads.<name>.torque_free` | B |
| `random_keys::without_analysis` | `[analysis] type = "random"` | not named: left, reported |
| `mass_props::split` | `[mass_properties]` | not named: left, reported |
| `without_creep_temperature` | `creep_materials.<name>.activation`, `time_stepping.temperature` | not named: left, reported |

`split_intermediate` and `split_nonlinear` also take tables out, for `intermediate_schema()` and `nonlinear_schema()`, which the registry and
`list_features` read as schemas of the solid case. That stays. `mesh.fan` is in `schema()` already.

## What was read

`crates/rcfd-api/src/solid_case.rs` (`schema`, `intermediate_schema`, `nonlinear_schema`, `dynamic_fields`, `part2_fields`,
`parse_toml_in`, `semantic_errors`) and its ten modules; `crates/rcfd-core/src/settings.rs` (`optional`, `hash_omit_default`,
`write_omit_default`, `coerce`); `case.rs` (`collect_errors`); `features.rs`, `feature_catalogue.rs`,
`validate_case/participation.rs`, `rules/feature_registry.json`; the listed tests and the four above; the mutation patches that name
these files; `docs/solid-case-file.md`; ADRs 0920, 1121, 1153, 1270, 1271, 1278 to 1300 for the keys. No external source was read.

**Run beforehand**: the existing tests of the solid case on a `git archive` copy of the base with a recorder in `parse_toml_in` and
`run_solid_case_any`, which writes the settings, the hash, the diagnostics and the digests of the results of every text. This is the base side of E1.

## Design

**D1. No new default.** A table is `.optional()`; a scalar or a list has `write_omit_default` and `hash_omit_default`. So a file without the key
has the settings text and the hash it had. A file with the key has the key in its settings, which it did not have before; that is the move
itself, and E1 compares such a file with the key taken out of its settings.

**D2. The readers stay.** The functions that take keys out go. The readers of the values stay, on the file the schema has checked, as every key whose presence
counts is read today (`SolidCase::given`). What a reader refused, it still refuses.

**D3. Places and texts.** An error of the schema inside a list is told at the key, not at the item, which has no line. The texts that existing tests name stay:
`expected a file name` for the two tables, the place `(i, j)` for the correlation. Other wrong types get the text of the schema. With
a wrong type only the schema's errors are told, as for every other key.

**D4. Registry.** Part A: `rigid_sets` gets the attachment `rigid_sets.{name}.element_set` (element set); the other keys lie in tables that are
settings of features already. The row of `BESIDE_SCHEMA` for it goes. Part B: the features `excluded_sets`, `load_only` and `shell_sections`,
each with the group of its item (as `excluded_zones` has F-1119), and `BESIDE_SCHEMA` goes.

## Checks

New tests: `solid_keys_in_schema_f1074.rs` (part A) and `solid_main_keys_in_schema_f1120.rs` (part B), both in `rcfd-api`. Every row is made for each
part on its own commit; the part is in the Id (`K1` of part B is `K1-B`).

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K1 | keys in the schema | each named key is in the JSON schema at its path with its type and a description | every key (A: 20) | the maintainer's list | all | exact | code verification |
| K2 | not beside it | functions of the table above for the part that are still in the sources | 0 | the goal of the brief | 0 | exact | code verification |
| G1 | additive | the schemas with the part's keys taken out have the digests of the base | 3 of 3 | digests of the base (`R0_SCHEMAS`) | 3 | exact | unchanged default output |
| D1 | defaults | the settings text and the hash of the default tree of each schema equal the base's | 6 of 6 | recorded on the base | 6 | exact | unchanged default output |
| E1 | equal loading and results | every text the existing tests parse, recorded on the base and on the part: accepted or refused alike; settings with the moved keys taken out equal; hash equal for a text without a moved key; report and files of a run equal | 0 differences | the brief, "what must hold" | 0 | exact | unchanged default output |
| E2 | equal diagnostics | the same record, refused texts: each is refused on the part, at a path and line it had on the base; paths no longer told beside a wrong type (D3) and differing messages are listed | 0 texts without such a path; 0 paths lost without a wrong type | the brief; D3 | 0 | exact | code verification |
| S1 | shipped cases | the tracked solid case files and the example of `docs/solid-case-file.md`: as E1, by a program that loads each and runs those that load | 0 differences | the brief | 0 | exact | unchanged default output |
| R1 | refusals at the key | for each moved key a wrong type, for each moved table an unknown key: refused at the path with its line | every row | the brief | all | exact | code verification |
| P1 | registry | `schema_problems`, `coverage_problems` and `reference_problems` are empty; the attachments of D4 are in `list_features` | 0; all | `feature_registry_f1108.rs` | 0; all | exact | code verification |
| T1 | existing tests | the tests of `rcfd-api`, `rcfd-cli`, `rcfd-mcp` and `rcfd-workspace` that name the solid case, the registry, `list_features` or roles, and the `--lib` tests of the four, unedited except for the listed edits | A: 0 failed. B: the four tests above fail and no other | rule 3; the brief | as stated | exact | unchanged default output |
| I1 | inventory | `npm run capabilities` with `RCFD_BIN` of this branch: rows removed or changed | 0 | the standing answer of 2026-12-17 | 0 | exact | code verification |
| W1 | page | `docs/solid-case-file.md` calls no key of the part outside or beside the schema; `docs_site` passes | 0; pass | the brief | 0; pass | exact | code verification |

No row is a validation: nothing is compared with a measurement. No solver file changes; `baseline_hashes` is left to the gate.

**Mutations** (rule 16), each on a `git archive` copy with a `CARGO_TARGET_DIR` of its own:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | `fatigue.fields` without `hash_omit_default` and `write_omit_default` | D1 cannot see it (the table is optional): E1 or an existing test of default bits; if none, it is reported as survived |
| MU2 | `transient.speed_history` is not optional | an unedited test of `[transient]` or E1 |
| MU3 | an error in a list is told at the item | R1 |
| MU4 | `flow_case` is not in the schema | K1 (committed as `solid_keys_in_schema_f1074.mutation.patch`) |
| MU5 | the attachment of `rigid_sets` is left out of the registry | P1 |
| MU6 (B) | `load_only` is not optional | D1-B |
| MU7 (B) | `excluded_sets` is left out of `ROLE_FEATURES` | the unedited `excluded_role_f1120` |

**Committed mutation patches.** A patch whose context moves is made again with the same mutation and the same test, in a commit of its own,
as e0839ec62 did for `rigid_role_f1121.mutation.patch`; each is listed in the results.

### The registered run

Release, `CARGO_BUILD_JOBS=2`: every row once on part A, then on part B, the mutations, `rustfmt --check` on the tracked `.rs` files of the
touched crates, clippy of them with `--all-targets -- -D warnings`, `git apply --check` on every tracked `*.mutation.patch`,
`scripts/roadmap_proposals.py check`, `scripts/process_report.py --check`. Then one hosted gate, on part A.

## Decision rule

**F-1074 is done** if every row of part A holds in the one run and MU2 to MU5 are caught: its only open part was the schema rows of its keys.
**Partial** if a row is missed or one of them survives. **Todo** if the run cannot be made. Part B decides nothing about F-1074; its rows are reported, and it waits for the maintainer whatever
they say. The goal of the brief, every named key in the schema, is not met on the branch until part B is merged.

## What is not covered

The four places that are not named. Refusals of `load_only` and `shell_sections` as conflicts in the registry: they stay in the readers, named by
`checked_by`. Forms of the Studio for the new keys.

## Amendment 1 (2026-12-22, before the registered run)

**G1, the source of the third digest.** The row names `R0_SCHEMAS`. Its third number, `0x8deda5eb44dc1225`, is the digest of
`nonlinear_schema()` less the keys of F-1142, not of the base's whole schema, which is `0x36e93dbbbab4ed76`, printed by the test on the
unchanged base copy. G1 takes the base's own number. The limit, 3 of 3 against the base, stays. The first two numbers of the base
are those of `R0_SCHEMAS`.

## Amendment 2 (2026-12-22, after run 1 of part A, before run 2)

Run 1 of part A missed two rows; both are recorded as misses.

- **T1**: Z5 of `feature_registry_f1113.rs` failed: the new attachment `rigid_sets.{name}.element_set` had no variant there. The test is
  on the maintainer's list and is edited in its own commit (one variant; the counts 32 to 34 and 13 to 14).
- **W1**: the row `[mesh]` of `docs/solid-case-file.md` still said "read outside the schema, as `rotating.campbell` is". The words on
  `rotating.campbell` are taken out; those on `mesh.prisms` stay true until part B.

**The comparison program of E1** reported 2 texts with other settings and hash and 1 other report. It is corrected as follows, and no limit changes:

- A test that writes an absolute path of its own folder, or the name of a run (`r-<time>-<hex>`), has another setting on each copy. Paths and
  run names are now replaced in the settings too, and the hash of such a text is not compared. The report of such a run names the run and
  is read by hand.
- `mode_wall_f1051` runs one case in several threads into one folder, so the recorder read a `result.vtu` that another thread had just
  truncated (the digest is that of an empty file). Its runs are recorded with one test thread.

No source file of the library changes. The whole run of part A is repeated on the corrected commit. The mutations are made once: they change
the same sources in both runs.
