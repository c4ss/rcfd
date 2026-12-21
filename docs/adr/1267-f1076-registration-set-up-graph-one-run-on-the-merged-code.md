# ADR 1267: F-1076 registration: one unamended run of the set-up graph on the merged code

Status: **REGISTERED 2026-12-21, written before any build or run on the merged code.** Results go in an addendum at the
end; nothing above it is changed after the run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the lead's message of
2026-12-21 on the report of ADR 1261, under the brief `docs/adr/briefs/f1076-setup-graph.md`
([the brief](briefs/f1076-setup-graph.md)), and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. It is a follow-up under the item itself (rule 13). Branch
`f1076-setup-graph`, whose merge 0712eccd5 holds the landings up to 7879b083a.

Size (agent): done; 0; 0; 1; 150000

## Why

[ADR 1261](1261-f1076-registration-setup-graph-in-validate-case.md) met every row, but two of them only after a correction
of the new library code: G2 (3 differences in the case `ring` on the first run) and P2 (3 pages of exactly 36 000 bytes on
the second). [The lead's process](../process/lead-process.md), "Status by the registered rule", lets an amended item be done
when the amendment corrected a defective set-up. These corrected the code, and the rule of ADR 1261 says partial when any
row misses. So the item is partial until this one run, with nothing amended, meets every row. The code has also changed
since: F-1079 and F-1080 add the diagnostics `MG...` and `SD...` to the same reply, and they share its budget with the graph.

The numbers of ADR 1261 were known when this was written; that is what the estimates are. The merge placed the two additions
side by side in `validate_case.rs` and in one row of `docs/mcp-tools.md`, and changed neither.

## Checks

The cases, the expected graphs, the limits, their sources and the negative control are those of ADR 1261, unchanged. The
base is now 7879b083a. Kinds by rule 14.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| G1 the motion cases g01 to g14: nodes and edges | equal as sets, no duplicate, in every case | acceptance, ADR 1261 G1 | equal | exact | code verification |
| G2 the cases without a motion entry, g15 to g24 (`ring` included) | equal as sets, no duplicate, in every case | acceptance, ADR 1261 G2 | equal | exact | code verification |
| G3 the region nodes of state `mesh` against `inspect_mesh` | equal as sets, every flow case it takes | acceptance, ADR 1261 G3 | equal | exact | code verification |
| G4 every edge joins two nodes, has one of the five roles and names its key; every node has a type of the table | every edge and node | acceptance; ADR 0941 | all | exact | code verification |
| G5 the motion keys of F-1070 and F-1071 | the motion drives each technique | ADR 0941 | present | exact | code verification |
| U1 the reply without `setup_graph`, every page, at the default limit and at 500, on the library code of 7879b083a and on the head: ADR 1261's cases and the example projects' cases | equal JSON, every page | acceptance; tolerances row 1 | equal | exact | unchanged default output |
| U2 `page` with a large graph and with an empty one, without the field, at the limits 200 and 500 | equal at every offset | ADR 1261 U2 | equal | exact | unchanged default output |
| P1 the synthetic reports of ADR 1261 (5 000 regions, a full spec, full diagnostics, a small graph), **each at limit 200 (the default) and at 500** | each page at most 36 000 bytes; kept and omitted add up; no edge without its nodes; the kept nodes are the first of the order | ADR 1007 D10 | at most 35 999 | 1 | code verification |
| P2 every page of U1's head replies, **at the default limit and at 500** | under 36 000 bytes | ADR 1007 D10 | 35 999 | 1 | code verification |
| W1 the project folder before and after every call | no file changed, added or removed | acceptance | equal | exact | unchanged default output |
| T1 `tool_list_f275`, `tool_list_adr0730`, `project_list_f270`, `golden_every_tool_f1001`, `doc_counts_f1021`, unedited; the folder `crates/rcfd-mcp/tests/golden` against 7879b083a | pass; no difference | acceptance; rule 3 | pass | exact | unchanged default output |
| X the existing files, unedited. rcfd-mcp: `validate_case_corrected_f1032`, `validate_case_f1032`, `validate_case_feature_rules_f1116`, `rotor_rules_f1033`, `inspect_mesh_f1023`. rcfd-api: `validate_case_mesh_topology_f1079`, `validate_case_mesh_topology_corrected_f1079`, `validate_case_mesh_topology_landing_f1079`, `solid_rigid_modes_f1080`, `analysis_setup_f1123`, `motions_connectors_f1069`, `rules_w19c`, `feature_registry_f1112`, `feature_registry_f1113`, `feature_registry_f1230`. `--lib` of rcfd-api and rcfd-mcp; `docs_site` of rcfd-cli | pass | rules 3 and 7 | pass | exact | unchanged default output |
| BH `baseline_hashes`, unedited | pass | rule 3; the lead's message | pass | exact | unchanged default output |
| NC the comparison reports an edge removed, a node added, a state changed | a difference each | ADR 1261 NC | 1, 1, 2 | exact | code verification |

How they are run: the test file `crates/rcfd-mcp/tests/setup_graph_f1076.rs` gets one added test,
`p1_and_u2_at_both_limits`, for the combinations of report and limit that P1 of ADR 1261 left out; nothing in it is
edited. P2 is measured twice: by the two tests of the file on the seeded cases, and by a count of the bytes over every page
that U1's recorder writes, example projects included. U1's base is recorded with the library file `validate_case.rs` of
7879b083a in place and the part of the test file that does not name the new field.

Mutations, each on the worktree with the file restored after it; a mutation that no test catches is a miss of its row:
MU1 (G1 g04; the committed patch), MU2 (G1), MU3 (G1, G5), MU4 (G1 g02, G2 g16), MU5 (G1 g10, G2 g19), MU6 (P1), MU7 (U2) as in
ADR 1261, and MU8 (P2 at limit 500) of its addendum 2.

`rustfmt --check` and clippy with `-D warnings` of rcfd-api and rcfd-mcp, `git apply --check` of every mutation patch and
`python scripts/process_report.py --check` are run as the brief says and are not rows.

## Decision rule

Done when every row above is met in this one run, with no amendment of this record, the code or the tests. Anything else is
partial: a miss is kept with its limit, diagnosed and reported, and not corrected under this record. The hosted gate is
started once at the end; its result is the lead's to read.

## What is not covered

As in ADR 1261. The question whether the tool's description may name the field is with the maintainer; the golden is not
touched here. The error VC200 at `mesh.sliding.rotor_walls`, older than the item, stays as it is, and its follow-up is
proposed again.

## Addendum 1: results (2026-12-21)

One run, release profile, on the code of 2aea91deb; nothing was amended.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| G1 | equal as sets | 14 of 14 cases, 0 differences | yes |
| G2 | equal as sets | 12 of 12 cases, 0 differences (`ring`: 15 nodes, 2 edges) | yes |
| G3 | equal as sets | 26 of 26 cases | yes |
| G4 | every edge and node | 362 nodes, 159 edges, 40 cases | yes |
| G5 | the motion drives each technique | 0 differences | yes |
| U1 | equal JSON, every page | 53 cases, 356 pages, 0 differ | yes |
| U2 | equal at every offset | equal at 200 and at 500 | yes |
| P1 | at most 36 000 bytes | largest 35 990 at 200 and 35 990 at 500 | yes |
| P2 | under 36 000 bytes | largest 35 999 of the 356 pages; of the seeded cases 21 213 at the default limit, 35 999 at 500 | yes |
| W1 | no file changed, added, removed | 0, 0, 0 | yes |
| T1 | pass; the golden unchanged | 5 files pass; no difference from 7879b083a | yes |
| X | pass | 13 of 15 files, both `--lib` (161 and 18) and `docs_site` pass; **`feature_registry_f1112` 5 passed, 1 failed; `feature_registry_f1113` 6 passed, 1 failed** | **no** |
| BH | pass | 3 passed, 1 ignored | yes |
| NC | a difference each | 1, 1, 2 | yes |

All eight mutations were caught where registered: MU1 G1 (g04, 2 differences); MU2 G1; MU3 G1 and G5; MU4 G1 g02 to g04 and
G2 g16; MU5 G1 g10 and G2 b05 (g19), also G3; MU6 P1, also P2 at 500; MU7 U2; MU8 P2 at 500 alone.

Diagnosis of the miss: the failing test is `z3c_solid_files_accepted_and_no_violation` in both files. It reads every solid
case file under `bench`, `cases`, `example-projects` and `crates/*/tests` and expects all to be accepted. It finds 72 and
accepts 71. The one refused is `crates/rcfd-api/tests/solid_rigid_modes_f1080/sd09.toml` ("analysis.free_free: applies to
type = modal"), a seeded case of F-1080 that is meant to be refused, landed by 23f8d95c6. It has nothing to do with the
graph: with the `validate_case.rs` of 7879b083a in place, which has no `setup_graph`, both tests fail with the same 71 of 72
(a run for the diagnosis, outside the table). So the merged code of the lead's branch fails them too. The same conflict arose with
F-1116's invalid cases and was settled by leaving their folder out of the sweep by name (ADR 1113).

No `*_known_miss` test is added: the two tests that fail exist already, and they are not edited.

Deviations: none in the checks. The bytes over all pages were counted by a script in the scratch folder, as registered. Of the
356 pages, those at `limit` 500 that the spec fills hold `setup_graph: null`, as ADR 1261 registered.

rustfmt and clippy of rcfd-api and rcfd-mcp are clean; every tracked mutation patch applies.

Size (actual): partial; 1; 0; 2; 150000

(The bytes read are an estimate.)

Decision: **partial** by the registered rule, since row X is missed. Every row about the graph itself is met in this one run.

## Open questions for the maintainer

1. How are the two sweeps to treat F-1080's invalid cases? (a) Leave the folder `solid_rigid_modes_f1080` out by name in
   `feature_registry_f1112.rs` and `feature_registry_f1113.rs`, as ADR 1113 did for F-1116; this edits two existing tests.
   (b) Move the text of `sd09.toml` into F-1080's test source, so that no such file exists; this edits one existing test and
   keeps the sweeps whole. Recommended: (b) if `sd09` is the only refused file, which this run shows (71 of 72 accepted).
   Either way the change belongs to F-1080, and a further registered run of these rows follows it.
2. The question of ADR 1261, whether the description of `validate_case` may name the new field, is still open.

## For the lead: roadmap entries

Status of F-1076: partial. Note:

> ADR 1267, 2026-12-21, partial: one unamended run on the merged code of 7879b083a meets every row about setup_graph (the expected graph on 26 of 26 seeded cases, the other fields equal on 356 of 356 pages, pages at most 35 999 bytes at the default limit and at 500, nothing written, the golden unchanged, 8 of 8 mutations caught) and misses row X in two existing tests, feature_registry_f1112 and feature_registry_f1113 (z3c), which fail the same way without setup_graph; in ADR 1261 G2 (3 differences in the case ring) and P2 (3 pages of exactly 36 000 bytes) were each missed once through defects of the new code and met after corrections.

Gap:

> Row X of ADR 1267 is missed: z3c_solid_files_accepted_and_no_violation of feature_registry_f1112 and feature_registry_f1113 accepts 71 of 72 solid case files, since it reads F-1080's deliberately invalid tests/solid_rigid_modes_f1080/sd09.toml. The library code of 7879b083a fails the same way. Once that is settled, one unamended registered run of the rows of ADR 1267 is missing.

Follow-up (the lead numbers it), key `sliding-rotor-walls-not-a-patch`, deps F-1116, as in ADR 1261:

> validate_case raises no VC200 for mesh.sliding.rotor_walls, which is an enumeration and not a patch

> Every limit not stated here is registered in the ADR before the run. The feature registry no longer lists mesh.sliding.rotor_walls as an attachment to a patch; validate_case gives 0 diagnostics at that path on the 15 seeded sliding cases g01 to g13, g15 and g16 of ADR 1261, and ok true on those of them that have no other error; a check over the registry finds 0 attachments whose key is an enumeration in the schema; every other diagnostic of F-1032's and F-1116's seeded cases keeps its code, path and text.
