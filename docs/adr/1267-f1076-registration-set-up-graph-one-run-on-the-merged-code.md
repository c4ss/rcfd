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
