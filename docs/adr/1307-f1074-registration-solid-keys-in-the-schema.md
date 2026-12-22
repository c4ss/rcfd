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

## Addendum 1: results (2026-12-22)

Part A is on the branch `f1307-solid-keys-in-schema`. Part B is on the local branch `f1307-held-main-keys`, not merged and not pushed.

### Part A

| # | Limit | Run 1 | Run 2 |
|---|---|---|---|
| K1 | 20 of 20 | 20 | 20 |
| K2 | 0 | 0 | 0 |
| G1 | 3 of 3 | 3 | 3 |
| D1 | 6 of 6 | 6 | 6 |
| E1 | 0 differences | 0 (after amendment 2) | 0: 665 hashes compared, 152 texts with a moved key |
| E2 | 0; 0 | 0; 0 | 0; 0 of 564 refused texts |
| S1 | 0 | 0 | 0: 99 texts, 74 runs, 78 hashes compared |
| R1 | all | 29 of 29 | 29 of 29 |
| P1 | 0; all | 0; all | 0; all |
| T1 | 0 failed | **missed**: Z5 of `feature_registry_f1113` | 0 failed: 819 passed, 82 ignored |
| I1 | 0 | 0; no row added | the same binary |
| W1 | 0; pass | **missed**: the row of `mesh.prisms` named `rotating.campbell` | 0; pass |

E1 in run 2 has one report that differs, that of a case with `transient.speed_history.run`: the run's name is in the text and in the report. Read by hand,
the two reports differ in that name and the folder only, and the `.vtu` is equal. Two texts exist only on part A, those of the new variant of Z5.

E2, listed as registered. Two texts with `campbell = true` or `1` are no longer told `cyclic` (line 22) beside the wrong type. The message
differs in 12 texts: in 8 the list of known keys has the new ones; the others are `patterns` with a string ("expected a list"), `correlation` with a text
entry, and `prestress` and `indefinite_retry` with a 1 ("expected boolean, got 1").

I1: the Studio inventory has no keys of the solid case, so nothing in `inventory.json` changes.

**Mutations: 5 of 5 caught.** MU1 by E1 (3 hashes), MU2 by E1 (5 hashes), MU3 by R1, MU4 by K1, MU5 by Z5 of `feature_registry_f1113`, which is the
attachment half of P1. MU1 and MU2 also change G1. For MU1 the comparison was made stricter first: a moved key that the text does
not name no longer excuses another hash; run 1 and run 2 stay at 0 with it.

Clippy of `rcfd-api`, `rcfd-cli` and `rcfd-mcp` and `rustfmt --check`: exit 0. `git apply --check`: 410 of 410.

**Existing files edited**, each in its own commit, all under decision 14 of the maintainer's answer of 2026-12-22 (the four keys of ADR 1300 under its
second list, 1): the digests in `solid_case_nl_transient_f1142.rs`, `solid_case_nonlinear_default_bits_f973.rs`,
`solid_node_set_selectors_f1028.rs` and `solid_rigid_modes_f1080.rs`; the count in `participation.rs`; Z5 of `feature_registry_f1113.rs`.
`rigid_role_f1121.mutation.patch` is made again with the same mutation.

**Decision.** Run 1 missed two rows, neither by a fault of the library. In run 2 every row of part A holds, and MU2 to MU5 are caught. By the
registered rule: **F-1074 is done.**

### Part B (held)

Three runs. Every number is of the third unless it says otherwise.

| # | Limit | Measured |
|---|---|---|
| K1-B, R1-B | 25 of 25; all | 25; all |
| K2-B | 0 | 0; `BESIDE_SCHEMA` is gone |
| G1-B, D1-B | 3 of 3; 6 of 6 | 3; 6 |
| E1-B, S1-B | 0 differences | 0: 444 and 76 hashes compared, 373 and 3 texts with a moved key (one report with a run's name, as in part A) |
| E2-B | 0; 0 | 0; 0; 23 messages differ |
| P1-B, W1-B | 0; pass | 0; pass |
| I1-B | 0 | not run |
| T1-B | the four tests fail and no other | **missed**: a fifth unlisted test fails too (below) |

Run 1 missed P1-B as well: the switch `off: []` of `excluded_sets` was not a form the registry can read, and with `"empty"` `list_features` gave the case path
`mesh.excluded_sets.{name}`, which does not exist. Run 2, with the catalogue changed, still failed R2 of `list_features_f1114.rs`. In run 3 the registry
takes `[]` as an off value, and R3 of the same test, which is on the list, needs one edit: the JSON schema states no default for a list. After that
edit only the two `list_features` tests were run again; no source file changed. MU6 is caught by D1-B, MU7 by `excluded_role_f1120`.

Listed tests edited on that branch: the digests in f1142, f973, f1028, f1080 and `solid_case_elastic_bbar_f1010.rs`, the count in
`participation.rs`, R3 of `list_features_f1114.rs`. `rigid_role_f1121.mutation.patch` is made again.

**The five tests that hold part B**, none edited:

| Test, line of the assertion | Recorded | With part B |
|---|---|---|
| `f616_superelement_case_default_bits.rs:128` | `0x9ba8b6704ad39156` | `0x61d0fca07e1a2df3` |
| `solid_case_reduction_keys_f889.rs:228` | `0xf862fb8bab2a7b2e` | `0xf5070ab70806de07` |
| `solid_case_fan_blade_f593.rs`, G1 of `g_schema_and_page` | `0x63a6750369373db1`, `0x651773d18d5ae4d3` | `0x40cf3574584258e6`, `0xb6874c06ff0079f4` |
| `solid_case_hyperelastic_f621.rs`, G1 of `g_schema_and_page` | `0x53f5197c56f13b31`, `0x141ad94ab6711d53`; old `0xad07dd1bff61e36e`, `0xd16716c53a786d56` | `0x0cb46a7f18987096`, `0x4b67cef20921ff84`; old `0xef9ef0a89201f91b`, `0x7d272583ceea64bf` |
| `validate_case_shell_default_bits_f1247.rs:127`, entries 1 to 3 | `0xe8d5d86414f566ed`, `0x46d994953655586d`, `0x61802e6433946e3e` | `0x4f42ba70cd5a9488`, `0x45a005413b930b18`, `0x6fc28c82da9025f7` |

The fifth was not found before the runs. `validate_case` lists the defaults a case leaves open, and the keys of `[shell_sections]` now have some. The
diagnostics and the set-up graph of its cases are equal.

### Keys read beside the schema that nobody named

Left where they are: `[analysis] type = "random"`; `[mass_properties]`; `creep_materials.<name>.activation`; `time_stepping.temperature`.

Size (actual): done; 0 further registrations, 2 amendments; 0 heavy runs; 1 new question; about 80310 bytes of diff.

## Open questions for the maintainer

1. May part B re-record the digests of the five tests above?
   - (a) Yes, these digests only, to the values in the table; then `f1307-held-main-keys` is merged. **Recommended**: the additive check G1-B shows
     that the schema gains only the named keys, and E1-B that no case changes.
   - (b) Yes, and the four schema digests are removed, since `solid_main_keys_in_schema_f1120.rs` checks the same.
   - (c) No: the keys of the main tables stay beside the schema.

## For the lead: roadmap entries

The proposal is `docs/roadmap/proposals/1307-F-1074.json`, named `<adr>-<item>.json` as `scripts/roadmap_proposals.py` states it.

> F-1074: done.

> Goal of the brief: not met in full. The keys of the main tables (`mesh.prisms`, `mesh.excluded_sets`, `load_only`, `shell_sections`, `strengths`, `torque_free`, `rotations`) wait for question 1.
