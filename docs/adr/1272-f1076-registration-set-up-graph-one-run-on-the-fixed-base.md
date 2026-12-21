# ADR 1272: F-1076 registration: the set-up graph's rows run once on the fixed base

Status: **REGISTERED 2026-12-21, written before any build or run on this base.** Results go in an addendum at the end;
nothing above it is changed after the run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the lead's second message of
2026-12-21, under the brief `docs/adr/briefs/f1076-setup-graph.md` ([the brief](briefs/f1076-setup-graph.md)), and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. It is a follow-up under the item itself
(rule 13). Branch `f1076-setup-graph`, whose merge 8a2969846 holds the lead's branch up to 0cf0230e6.

Size (agent): done; 0; 0; 1; 60000

## Why

The run of [ADR 1267](1267-f1076-registration-set-up-graph-one-run-on-the-merged-code.md) met every row about the graph and
missed row X: `feature_registry_f1112` and `feature_registry_f1113` accepted 71 of 72 solid case files, because their sweep
read `sd09.toml`, a case of F-1080 that is meant to be refused. The base failed the same way. The lead has fixed the base:
0249f177f renames that file to `sd09.toml.refused`, which the sweep does not read, and F-1080's own test reads it under the
new name (ADR 1252, addendum 3). That is a change of the base by its owner, not of the graph, of its tests or of a limit.
By ADR 1267's rule the item stays partial until one unamended run meets every row, so all of them are run again here, and
no earlier result is reused. Before this, [ADR 1261](1261-f1076-registration-setup-graph-in-validate-case.md) missed G2 and P2
once each through defects of the new code.

The code of the graph and its test file are those of ADR 1267 to the byte. Its numbers were known when this was written and
are the estimates.

## Checks

The rows, cases, limits, sources and the negative control of ADR 1267, unchanged. The base is now 0cf0230e6.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| G1 the motion cases g01 to g14: nodes and edges | equal as sets, no duplicate, in every case | acceptance, ADR 1261 G1 | equal | exact | code verification |
| G2 the cases without a motion entry, g15 to g24 (`ring` included) | equal as sets, no duplicate, in every case | acceptance, ADR 1261 G2 | equal | exact | code verification |
| G3 the region nodes of state `mesh` against `inspect_mesh` | equal as sets, every flow case it takes | acceptance, ADR 1261 G3 | equal | exact | code verification |
| G4 every edge joins two nodes, has one of the five roles and names its key; every node has a type of the table | every edge and node | acceptance; ADR 0941 | all | exact | code verification |
| G5 the motion keys of F-1070 and F-1071 | the motion drives each technique | ADR 0941 | present | exact | code verification |
| U1 the reply without `setup_graph`, every page, at the default limit and at 500, on the library code of 0cf0230e6 and on the head: ADR 1261's cases and the example projects' cases | equal JSON, every page | acceptance; tolerances row 1 | equal | exact | unchanged default output |
| U2 `page` with a large graph and with an empty one, without the field, at the limits 200 and 500 | equal at every offset | ADR 1261 U2 | equal | exact | unchanged default output |
| P1 the synthetic reports of ADR 1261 (5 000 regions, a full spec, full diagnostics, a small graph), **each at limit 200 (the default) and at 500** | each page at most 36 000 bytes; kept and omitted add up; no edge without its nodes; the kept nodes are the first of the order | ADR 1007 D10 | at most 35 999 | 1 | code verification |
| P2 every page of U1's head replies, **at the default limit and at 500** | under 36 000 bytes | ADR 1007 D10 | 35 999 | 1 | code verification |
| W1 the project folder before and after every call | no file changed, added or removed | acceptance | equal | exact | unchanged default output |
| T1 `tool_list_f275`, `tool_list_adr0730`, `project_list_f270`, `golden_every_tool_f1001`, `doc_counts_f1021`, unedited; the folder `crates/rcfd-mcp/tests/golden` against 0cf0230e6 | pass; no difference | acceptance; rule 3 | pass | exact | unchanged default output |
| X the existing files, unedited. rcfd-mcp: `validate_case_corrected_f1032`, `validate_case_f1032`, `validate_case_feature_rules_f1116`, `rotor_rules_f1033`, `inspect_mesh_f1023`. rcfd-api: `validate_case_mesh_topology_f1079`, `validate_case_mesh_topology_corrected_f1079`, `validate_case_mesh_topology_landing_f1079`, `solid_rigid_modes_f1080`, `analysis_setup_f1123`, `motions_connectors_f1069`, `rules_w19c`, `feature_registry_f1112`, `feature_registry_f1113`, `feature_registry_f1230`. `--lib` of rcfd-api and rcfd-mcp; `docs_site` of rcfd-cli | pass | rules 3 and 7 | pass | exact | unchanged default output |
| BH `baseline_hashes`, unedited | pass | rule 3; the lead's message | pass | exact | unchanged default output |
| NC the comparison reports an edge removed, a node added, a state changed | a difference each | ADR 1261 NC | 1, 1, 2 | exact | code verification |

How they are run: as in ADR 1267. The test file is not changed. U1's base is recorded again, with the library file
`validate_case.rs` of 0cf0230e6 in place and the part of the test file that does not name the new field; P2 is measured by
the two tests of the file and by a count of the bytes over every page U1's recorder writes.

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
touched here. The false VC200 at `mesh.sliding.rotor_walls` is removed by F-1111 (ADR 1266), not here.

## Addendum 1: results (2026-12-21)

One run, release profile, on the code of 210a0d60e; nothing was amended and no earlier result was reused.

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
| T1 | pass; the golden unchanged | 5 files pass; no difference from 0cf0230e6 | yes |
| X | pass | 15 of 15 files, `--lib` of rcfd-api (161) and rcfd-mcp (18) and `docs_site` pass, 0 failed; `feature_registry_f1112` 6 of 6, `feature_registry_f1113` 7 of 7 | yes |
| BH | pass | 3 passed, 1 ignored | yes |
| NC | a difference each | 1, 1, 2 | yes |

All eight mutations were caught where registered: MU1 G1 (g04, 2 differences); MU2 G1; MU3 G1 and G5; MU4 G1 g02 to g04 and
G2 g16; MU5 G1 g10 and G2 b05 (g19), also G3; MU6 P1, also P2 at 500; MU7 U2; MU8 P2 at 500 alone.

Deviations: none. Of the 356 pages 22, all at `limit` 500 and filled by the spec, hold `setup_graph: null`, as ADR 1261 registered
("The page"); a smaller `limit` gives the graph.

rustfmt and clippy of rcfd-api and rcfd-mcp are clean; every tracked mutation patch (360) applies. `npm test` was not run: no
Studio source is touched.

Size (actual): done; 0; 0; 1; 60000

(The bytes read are an estimate.)

Decision: **done** by the registered rule: every row is met in this one run, with nothing amended.

## Open questions for the maintainer

1. The question of ADR 1261 stands: may the description of `validate_case` name the new field? It changes one existing entry
   of `tools_list_project_f270.json`. (a) Yes, one sentence, and the lead re-records the entry; (b) no, the field stays
   described in `docs/mcp-tools.md` alone. Recommended: (a).

## For the lead: roadmap entries

Status of F-1076: done. No follow-up: the false VC200 at `mesh.sliding.rotor_walls` is F-1111's. Note:

> ADR 1272, 2026-12-21, done: validate_case returns the additive field setup_graph (regions, motions, DOFs, connectors, techniques, pairs, coupling surfaces and linked solid cases as nodes; moves, drives, loads, joins and couples as edges); one unamended run on the base 0cf0230e6 meets every row: the expected graph on 26 of 26 seeded cases, the other fields equal on 356 of 356 pages of 53 cases, pages at most 35 999 bytes (limit under 36 000) at the default limit and at 500, nothing written, the tools-list golden unchanged, 8 of 8 mutations caught. Earlier misses: in ADR 1261 G2 (3 differences in the case ring) and P2 (3 pages of exactly 36 000 bytes), each once, through defects of the new code that were corrected; in ADR 1267 row X, two tests (feature_registry_f1112, feature_registry_f1113) that read F-1080's deliberately refused seed sd09.toml and failed on the base too, until the base renamed it (0249f177f).
