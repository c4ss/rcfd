# ADR 1277: F-1075 registration: the checks of ADR 1275 run again, unamended, on the corrected code

Status: **REGISTERED 2026-12-21, written before any run of its checks. No code is written under it.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1075-list-motions-connectors.md` ([the brief](briefs/f1075-list-motions-connectors.md)) and the lead's
order of 2026-12-21 for one re-run under rule 13, and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1075-list-motions-connectors`, HEAD
`4cb8396907f624dd0c2003322f8f1b26d9208a24`, scratch folder
`E:/projects/cfd/w49i-work/f1075-list-motions-connectors-scratch`.

Size (agent): done; 0; 1; 0; 30000

(Heavy run: the seven mutation builds.)

## Why

[ADR 1275](1275-f1075-registration-motions-connectors-and-techniques-in-list-features.md) decided partial for F-1075: every
clause of the acceptance was met by its checks, and row Q1 was missed, because its one clippy run gave exit 101 (one lint,
`needless_lifetimes`, in the new test file). The lint was corrected in 296650bde. **That miss stands on record** and is not
replaced by anything here. This registration runs the same table once on the corrected code.

**Taken unchanged from ADR 1275:** the acceptance and its clauses c1 to c7, the design D1 to D7, BASE
`6079d6da64cb4bb90ad5e843ac7b9a5025a47156`, every check, limit and source, the mutations MU1 to MU7 with their named
checks, and what is not covered. No source and no test is changed. Known beforehand: the results of ADR 1275's addendum 1,
which are the estimates below, and that clippy gave exit 0 on 296650bde.

## Checks

The text of each row is that of ADR 1275; the short form here names it. Release profile, `CARGO_BUILD_JOBS=2`; each run
once, light test programs side by side.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| E1 (c1, c2, c5) paths, enumerations, types, defaults and texts equal the schema | 0 problems | acceptance; ADR 1275 E1 | 0 | exact | code verification |
| E2 (c1, c2) every field of the two tables listed, none twice in one list | 0 missing, 0 twice | acceptance; ADR 1275 E2 | 0 of 38 | exact | code verification |
| N1 (c5) each wrong path and enumeration is named | every change named, 0 problems unchanged | acceptance; ADR 1275 N1 | 62 and 18 | exact | code verification |
| K1 (c1, c3) technique, kind and DOF against `Case::parse_toml` | 18 of 18, and the third name | acceptance; ADR 1275 K1 | 18 | exact | code verification |
| K2 (c2) each parameter key on each type and kind against the load check | every pair | acceptance; ADR 1275 K2 | 187 | exact | code verification |
| K3 (c3) five cases without a needed region | refused at the region's path, 5 of 5 (the second at a path of `mesh`) | acceptance; ADR 1275 K3 | 5 | exact | code verification |
| V1 (c4) status, items, and the registry's fields of a technique | 0 problems | acceptance; ADR 1275 V1 | 0 | exact | code verification |
| V2 (c4) the statuses of D6 against the roadmap or the item's proposal (scratch script) | equal, each | acceptance; ADR 1275 V2 | 15 of 15 | exact | code verification |
| P1 the pages that hold the three keys | as stated on every page | ADR 1275 D1 and P1 | 156 of 156 | exact | code verification |
| P2 every page | text under 36 000 bytes | ADR 0989 D6; ADR 1275 P2 | at most 35 868 | 1 | code verification |
| S1 the entries of `features`, `features_total` and `registry`, BASE's binary against HEAD's (scratch script) | equal bytes | the brief; tolerances row 1; ADR 1275 S1 | 73, 45 and 28 entries | exact | unchanged default output |
| W1 (c6) L5 of `list_features_f1026.rs` | 0 files changed | acceptance; ADR 1275 W1 | 0 | exact | unchanged default output |
| T1 (c7) rcfd-mcp `list_features_f1026`, `list_features_f1114`, `tool_list_f275`, `project_list_f270`, `golden_every_tool_f1001`, `doc_counts_f1021`; the goldens against BASE | pass; files unchanged | acceptance; ADR 1275 T1 | pass | exact | unchanged default output |
| X1 rcfd-mcp `overset_features_f312`, `setup_graph_f1076`, `validate_case_feature_rules_f1116`; rcfd-api `motions_connectors_f1069`, `region_motion_f1070`, `frame_motion_f1071`, `frame_motion_beside_region_motion`, `feature_registry_f1111`, `planar_pair_tools_f1147 cab_`; `--lib` of both; `docs_site` (rcfd-cli) | pass | rules 3 and 7; ADR 1275 X1 | pass | exact | unchanged default output |
| Q1 `rustfmt --check` on the tracked files of rcfd-api and rcfd-mcp; clippy of both, `--all-targets -- -D warnings`; `git apply --check` on every tracked `*.mutation.patch`; the proposal check | exit 0; 0 that do not apply | rules 7 and 9; ADR 1275 Q1 | 0 | exact | code verification |

`docs_site` and the proposal check run with the results addendum in the tree. `python scripts/process_report.py --check` is
run last.

Mutations (rule 16), the text of ADR 1275, each alone on a `git archive` copy of the commit of this registration: MU1, MU2
and MU3 by E1, MU4 by K1, MU5 by K2, MU6 by P1, MU7 by P2. MU1 is the committed patch.

## Decision rule

**done** for F-1075 when every row is met in its registered run, N1 names every change and each mutation is caught by its
named check, with no amendment of this ADR; **partial** otherwise, naming the row that missed.

The hosted gate run 50928324737 is on HEAD. The commits of this ADR touch only `docs/`, so by the lead's order no other gate
is started; its result is the lead's to read.

## Not covered

What ADR 1275 does not cover.
