# ADR 1275: F-1075 registration: list_features gives the motion kinds and DOFs, the connector types with their parameters, and the techniques that take a motion

Status: **REGISTERED 2026-12-21, written before any code of F-1075 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1075-list-motions-connectors.md` ([the brief](briefs/f1075-list-motions-connectors.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1075-list-motions-connectors`,
BASE `6079d6da64cb4bb90ad5e843ac7b9a5025a47156` (the brief's commit), scratch folder
`E:/projects/cfd/w49i-work/f1075-list-motions-connectors-scratch`.

Size (agent): done; 0; 1; 1; 330000

(Heavy run: the release build of the binaries and test binaries of rcfd-api and rcfd-mcp.)

## The item

The acceptance of F-1075 in `docs/roadmap.json` at BASE:

> Every limit not stated here is registered in the ADR before the run. The catalogue of list_features (F-1026) gains the motion kinds and DOFs, each connector type with its parameters, and each technique (sliding join, dynamic mesh, rotating frame) with the motion kinds it takes and the regions it needs, each with its validation status and the item that states it; a test fails when a listed path is not in the schema or a listed enumeration differs from the schema's; nothing is written. The tools-list golden changes only by added entries or fields; that golden edit is additive and needs the maintainer's approval.

Clauses: **c1** the motion kinds and DOFs; **c2** each connector type with its parameters; **c3** each technique with the
motion kinds it takes and the regions it needs; **c4** each with its validation status and item; **c5** a test fails on a
wrong path or enumeration; **c6** nothing is written; **c7** the tools-list golden.

## What was read, and measured before the design

Read: ADR 0989 (F-1026) and ADR 1254 with 1055 (F-1114) for the tool; ADR 0941 (the data model, the row of
`list_features`, MO006); ADR 1261 (F-1076) for the same question about a tool's description; the entries of ADRs 1258,
1259 and 1241; the code `feature_catalogue.rs`, `motions.rs`, `frame_motion.rs`, `dynmesh.rs` (`check_region_motion`),
`sim/sliding.rs`, `features.rs`, `settings.rs`; the tests `list_features_f1026.rs`, `list_features_f1114.rs`,
`motions_connectors_f1069.rs`, `region_motion_f1070.rs`, `frame_motion_f1071.rs`. No algorithm is added, so no outside
source is needed.

- `motions` and `connectors` are `not_features` of the registry (its reason: "data that a technique names"), and R1 of
  `list_features_f1114.rs` holds the names in `features` equal to the registry's. So they cannot be entries of `features`.
- L1b of `list_features_f1026.rs` holds the tool's arguments at exactly `case`, `offset`, `limit`. So no new argument.
- The pages of BASE, measured with BASE's binary at the default limit: 26, 5, 18 and 24 entries in 35 488, 33 465, 35 852
  and 23 732 bytes. A page is filled up to the budget of 36 000 bytes, so the new part has to be counted when a page is
  filled. The first entry (`turbulence`) has 1 270 bytes.
- The size of the new part, from a prototype on the output of `rcfd schema`: motions 2 951 and connectors 4 539 bytes with
  the schema's text of every parameter (1 129 and 2 214 without). With about 3 000 for the techniques: 10 500 bytes. The
  part and the first entry take about 12 000 bytes, a third of the budget.

## Design

**D1, place.** Three new keys of the reply, `motions`, `connectors` and `techniques`, on the page with `offset` 0 when
`case` is absent or `flow` (the tables are of the flow case). The other pages do not have them. They are in the page before
the entries are counted, so the page stops earlier and stays under the budget. `features`, `features_total` and every entry
stay as they are; only where a page ends moves.

**D2, facts from the schema.** A new module `rcfd_api::motion_catalogue` walks the schemas of the two tables
(`motions.rs`). The kinds and types are the schema's enumerations of `motions.{name}.kind` and `connectors.{name}.type`. A
parameter is `{path, type, default, values, doc}`: the schema's JSON type, default, enumeration (enumerations only) and
text; an object (`initial`, `inertia_from`, `coupling`, `engage`) is given by its fields. Which parameter belongs to which
kind or type is read from `MOTION_KEYS` and `CONNECTOR_KEYS`, the tables by which the load check refuses a foreign key;
the keys in neither table are common to all.

**D3, DOFs.** The schema has no enumeration of the DOFs. Their names are the two constants of `motions.rs` the checks use,
`rotation` and `translation`. Each has the kinds it goes with and `not_with`, the paths a translation refuses
(`inertia_from`, `initial`); that pair, today a literal in the check, becomes a constant both read.

**D4, techniques.** One table with a row per technique: the registry feature, the key that names the motion, the kinds and
DOFs it takes, the regions the motion needs, and the items. The switch path, attachments, `mesh_needs` and `validation` of
the technique itself come from the registry and from `MESH_NEEDS`. What the code accepts is spread over three checks, not
held as data, so this table is written by hand, as `MESH_NEEDS` is, and K1 holds it against the checks.

| `name` | `motion_path` | takes | item of the motion |
| --- | --- | --- | --- |
| `sliding` | `mesh.sliding.motion` | prescribed and solved rotation | F-1069 |
| `dynamic_mesh` | `dynamic_mesh.region_motion` | prescribed and solved rotation, solved translation | F-1070 |
| `rotating_frame` | `sources.{name}.motion` | prescribed and solved rotation | F-1071 |

**D5, the reply.**

- `motions` {`case_path`, `parameters` (common), `kinds` [{`kind`, `parameters`, `validation`}], `dofs` [{`dof`, `kinds`,
  `not_with`, `validation`}]}
- `connectors` {`case_path`, `parameters` (common), `types` [{`type`, `parameters`, `validation`}]}
- `techniques` [{`name`, `case_path`, `motion_path`, `motions` [{`kind`, `dofs`}], `regions` [{`path`, `region_kinds`,
  `need`}], `attachments`, `mesh_needs`, `validation`, `motion_validation`}]: `validation` is the registry's, of the
  technique; `motion_validation` is that of driving it by a named motion.

**D6, validation.** `{status, items}` as in the registry, "roadmap status when written". The items: fixed F-1069;
prescribed F-1065, F-1069; solved F-1066, F-1069; rotation F-1066, F-1069; translation F-1070; spring, damper and constant
F-1062, F-1069; table, limit and brake F-1063, F-1069; controller F-1064, F-1069; the techniques as in D4. All are `done`.
At BASE the roadmap still says `todo` for F-1070 and F-1071, whose work BASE holds and whose ADRs 1258 and 1259 decided
done by their registered rules; the lead writes the roadmap when the joint gate is read.

**D7, documentation.** The row of `list_features` in `docs/mcp-tools.md`. The tool's description would name the new keys,
but that changes an existing text of `tools_list_project_f270.json`, and c7 and rule 3 allow added entries or fields only.
So the description and the golden stay as they are, and the sentence is an open question, as in ADR 1261.

Choices D1 to D7 are taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation). None changes
a default result, a golden or the scope.

## Checks

New test file `crates/rcfd-mcp/tests/list_features_f1075.rs`, through the tool in process. The schema is read by an
independent walk of its JSON Schema form, as in L4 of ADR 0989. Release profile, `CARGO_BUILD_JOBS=2`; each run once.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| E1 (c1, c2, c5) every listed path (`case_path`, `motion_path`, parameters, `not_with`, regions, attachments) is in the schema; every `values` equals the schema's enumeration at its path and every listed path with an enumeration has `values`; type, default and doc equal the schema's; the kinds and types equal the schema's enumerations in order | 0 problems | acceptance ("a test fails when a listed path is not in the schema or a listed enumeration differs") | 0 | exact | code verification |
| E2 (c1, c2) every field of the two tables is listed, common or of at least one kind or type, and none twice in one list | 0 missing, 0 twice | acceptance ("each connector type with its parameters") | 0 | exact | code verification |
| N1 (c5) E1 on a changed reply: each listed path in turn given a wrong last letter; each enumeration in turn with its last value taken off, then with one added; the last kind and the last type taken off | every change named, 0 problems unchanged | acceptance (c5) | all | exact | code verification |
| K1 (c1, c3) a case per technique, kind (3) and DOF (2), 18 in all, read by `Case::parse_toml`: accepted exactly where the reply lists the pair; a refusal is at the technique's `motion_path` or at the motion's `kind` or `dofs`; a third DOF name is refused | 18 of 18, and the third name | acceptance ("the motion kinds it takes"); ADR 0941 MO006 | 18 | exact | code verification |
| K2 (c2) each parameter key of `connectors` on each type, and of `motions` on each kind, set to a value that is not its default: the load check calls it foreign exactly where the reply does not list it | every pair | acceptance (c2); ADR 1241 "At load" | every pair | exact | code verification |
| K3 (c3) five cases without a needed region: a sliding motion with no region; a sliding table on a mesh without an interface pair; a region on a dynamic mesh's motion; a solved motion with no moving patch; a frame's motion with a region that is not its zone | refused at the region's path, 5 of 5 (the second at a path of `mesh`) | acceptance ("the regions it needs") | 5 | exact | code verification |
| V1 (c4) every kind, DOF, type and technique has a status of `features::STATUSES` and at least one item, every item in the roadmap; the techniques' `validation`, `attachments` and `mesh_needs` equal their entry in `features` | 0 problems | acceptance (c4); L3 of ADR 0989 | 0 | exact | code verification |
| V2 (c4) scratch script, once: every status against `docs/roadmap.json`, or where that says `todo` against the status of the item's proposal file | equal, each | acceptance (c4) | equal | exact | code verification |
| P1 the three keys on the page with offset 0 without `case` and with `flow`; on no later page and on no page of `solid` | as stated on every page | D1 | as stated | exact | code verification |
| P2 every page of the calls without `case`, `flow` and `solid`, at the default limit and at 1 | text under 36 000 bytes | ADR 0989 D6 (the budget); L6 | at most 35 999; page of limit 1 at offset 0 12 000 | 1 | code verification |
| S1 every entry of `features`, in order, and `features_total` and `registry`, from BASE's binary and the head's, without `case`, `flow` and `solid` (scratch script) | equal bytes | the brief ("defaults keep their bits"); tolerances row 1 | 73, 45 and 28 entries equal | exact | unchanged default output |
| W1 (c6) the project folder before and after the calls: L5 of `list_features_f1026.rs`, unedited | 0 files changed | acceptance ("nothing is written") | 0 | exact | unchanged default output |
| T1 (c7) rcfd-mcp `list_features_f1026`, `list_features_f1114`, `tool_list_f275`, `project_list_f270`, `golden_every_tool_f1001`, `doc_counts_f1021`, unedited; the goldens against BASE | pass; files unchanged | acceptance (c7); rule 3 | pass | exact | unchanged default output |
| X1 the files that exercise the changed code, unedited: rcfd-mcp `overset_features_f312`, `setup_graph_f1076`, `validate_case_feature_rules_f1116`; rcfd-api `motions_connectors_f1069`, `region_motion_f1070`, `frame_motion_f1071`, `frame_motion_beside_region_motion`, `feature_registry_f1111`, `planar_pair_tools_f1147 cab_`; `--lib` of rcfd-api and rcfd-mcp; `docs_site` (rcfd-cli) | pass | rules 3 and 7 | pass | exact | unchanged default output |
| Q1 `rustfmt --check` on the tracked files of rcfd-api and rcfd-mcp; clippy of both, `--all-targets -- -D warnings`; `git apply --check` on every tracked `*.mutation.patch`; the proposal check | exit 0; 0 that do not apply | rules 7 and 9; the brief | 0 | exact | code verification |

No shared solver file is touched, so `baseline_hashes` is not run; the hosted gate runs it. No case key and no tool is
added, so the Studio inventory does not change and `npm test` does not apply. `python scripts/process_report.py --check` is
run last.

### Mutations (rule 16)

N1 is the negative control. The mutations are made on a scratch copy of the head, one at a time, and the file is restored:

- MU1 the `motion_path` of `dynamic_mesh` is `dynamic_mesh.motion_name`: E1. Committed as
  `crates/rcfd-mcp/tests/list_features_f1075.mutation.patch`.
- MU2 the last value of every enumeration is left out: E1.
- MU3 the last connector type is left out: E1.
- MU4 `sliding` takes the translation: K1.
- MU5 `against` is listed for `table` only: K2.
- MU6 the three keys are on every page: P1.
- MU7 the three keys are added after the page is filled: P2.

## Decision rule

**done** when every row is met in its registered run, N1 names every change and each mutation is caught by its named check,
with no amendment; **partial** otherwise, with the row that missed kept as an ignored `*_known_miss` record. The hosted gate
is started once at the end and its result is the lead's to read (the brief).

## Not covered

- `mrf`, which refuses every motion (MO006), `six_dof` and `overset`, whose motions are not of `[motions]`, are entries of
  `features` and no rows of `techniques`.
- The solver settings a technique needs with a motion (`pimple`, `rigid` or `smoothing`); the schema's text at
  `motion_path` and the conflicts of the features hold what is stated today.
- A mesh-time refusal (a zone or patch the mesh does not have) is `validate_case`'s.

## Amendment 1 (2026-12-21), after the registered local runs and before a correction of Q1

On the code commit E1, E2, N1, K1, K2, K3, V1, V2, P1, P2, S1, W1, T1 and X1 (but for `docs_site`, which reads this
page) were run once and met. The clippy command of Q1 was run once and gave **exit 101**: one error,
`clippy::needless_lifetimes`, on the helper `list` of the new test file (`fn list<'a>(v: &'a Value) -> &'a [Value]`).
**Q1 is missed as registered and stays missed.**

The gate runs clippy with `-D warnings`, so it is corrected in the commit after this one: the helper's signature becomes
`fn list(v: &Value) -> &[Value]`, the same function. No check, limit, library line or other test line changes. Clippy and
the new test file are then run once on the corrected head and reported beside the miss, as a record of the corrected code.
The mutations are run on a copy of the first code commit, whose library code is the same.

## Addendum 1 (2026-12-21): results

Commits: d6130cbbb (this registration alone), c83c59bf0 (the code), 7661df0eb (amendment 1), 296650bde (its correction and
the committed mutation), then this addendum with the proposal. The registered runs are on c83c59bf0.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| E1 | 0 problems | 0: 62 paths, 39 parameters, 8 enumerations, 3 kinds, 7 types | met |
| E2 | 0 missing, 0 twice | 0 and 0 of 38 fields | met |
| N1 | every change named | 62 of 62 wrong paths, 18 of 18 wrong enumerations, 0 problems unchanged | met |
| K1 | 18 of 18, and the third name | 18 of 18; `sway` refused at `motions.m.dofs` | met |
| K2 | every pair | 187 of 187, 133 of them foreign | met |
| K3 | 5 of 5 | 5 of 5 at the stated paths (the second at `mesh.generator`) | met |
| V1 | 0 problems | 0 | met |
| V2 | equal, each | 15 of 15 rows of D6; F-1070 and F-1071 by their proposals 1258 and 1259 | met |
| P1 | as stated on every page | 156 of 156 pages | met |
| P2 | under 36 000 bytes | largest 35 868; first page 35 734, at limit 1 13 138 | met |
| S1 | equal bytes | 73, 45 and 28 entries equal, with `features_total` and `registry`; 5, 4 and 1 pages (4, 3 and 1 on BASE) | met |
| W1 | 0 files changed | L5 of `list_features_f1026` passed | met |
| T1 | pass; files unchanged | list_features_f1026 5 (4 ignored records), list_features_f1114 5, tool_list_f275 8, project_list_f270 1, golden_every_tool_f1001 1, doc_counts_f1021 4 passed; no golden changed | met |
| X1 | pass | rcfd-mcp: overset_features_f312 1, setup_graph_f1076 11, validate_case_feature_rules_f1116 7, `--lib` 18; rcfd-api: motions_connectors_f1069 25, region_motion_f1070 14, frame_motion_f1071 15, frame_motion_beside_region_motion 1, feature_registry_f1111 9, planar_pair_tools_f1147 cab_ 1, `--lib` 162; `docs_site` 2 passed; 0 failed | met |
| Q1 | exit 0; 0 that do not apply | rustfmt 388 and 81 target files, no difference; **clippy exit 101** (one lint, amendment 1); 0 of 372 patches do not apply; the proposal check exit 0 | **missed** |

On the corrected head 296650bde, as a record: clippy exit 0, rustfmt no difference, the new test file 8 of 8 passed.

| Mutation | Named check | What it printed |
| --- | --- | --- |
| MU1 | E1 | 1 problem, MISSED (N1 and K1 fail too) |
| MU2 | E1 | 8 problems, MISSED (N1 too) |
| MU3 | E1 | 1 problem, MISSED (E2 and N1 too) |
| MU4 | K1 | 1 problem of 18 cases, MISSED |
| MU5 | K2 | 1 problem of 187, MISSED |
| MU6 | P1 | 129 problems, MISSED |
| MU7 | P2 | a first page of 47 236 bytes, twice, MISSED |

**Seen.** `features` of the first page now ends after 19 entries where it ended after 26, so a reader of all features makes
five calls where it made four.

**Deviations.** (1) The clippy miss of amendment 1. (2) Before the registered run, BASE's `rcfd validate` read the three
seed cases of K1 (they load) and one connector with a foreign key, to see that the set-up is not defective. (3) V2 covers
the statuses that D6 states; the `validation` that a technique takes from the registry is one status over its items
(`sliding`: partial, F-303 partial and F-711 done), as the registry holds it, and V1 compares it with the registry's.

**Not run.** `baseline_hashes` and `npm test` (no shared solver file, no Studio source, no key, no tool). The hosted gate
was started once at the end; its result is the lead's to read.

**Decision by the registered rule: partial**, by Q1 alone. Every clause c1 to c7 of the acceptance is met by its checks. The
rule asks for every row in its registered run and without an amendment, and Q1 missed.

Size (actual): partial; 1; 2; 1; 420000

## Open questions for the maintainer

1. May the description of the tool `list_features` name the new keys? It changes one existing text of
   `tools_list_project_f270.json`, which rule 3 does not approve in advance; a client that reads only the tool list learns
   of the keys from the first reply. (a) Yes, and the lead re-records that entry with this sentence before "Filter by
   case": "The first page (offset 0, unless case is solid) also gives motions (kinds and DOFs), connectors (types with
   their parameters) and techniques (the motions each takes and the regions it needs), each with its validation." (b) No:
   the keys stay described in `docs/mcp-tools.md` alone. Recommended: (a), as for the same question of ADR 1261.

## For the lead: roadmap entries

> Status: partial.

> ADR 1275, 2026-12-21, partial: list_features gives on its first page the motion kinds and DOFs, the seven connector types with every parameter of the case schema, and the techniques sliding, dynamic_mesh and rotating_frame with the motions they take and the regions they need, each with status and items; 62 paths and 8 enumerations equal the schema, a wrong path or enumeration is named (80 of 80), the listed motions and parameters are those the load checks accept (18 of 18 and 187 of 187), the 73 features keep their bytes, pages stay under 36 000 bytes, nothing is written and the tools-list golden is unchanged; partial because the registered clippy run stopped on a lint in the new test file, corrected since.

> gap: No clause of the acceptance is missing. The registered clippy run (row Q1 of ADR 1275) stopped on one lint in the new test file and stays missed; it is corrected and clippy is clean on the corrected head. One unamended run of the same checks gives done.

No new item. Under rule 13 the remedy is a registration under F-1075 that runs the table above again, unamended, on the
corrected head; the runs take a few minutes beside the builds.
