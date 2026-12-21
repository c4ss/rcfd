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
