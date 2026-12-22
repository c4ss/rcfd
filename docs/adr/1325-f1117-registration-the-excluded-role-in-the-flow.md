# ADR 1325: F-1117 registration: an excluded cell zone has the role `excluded` in the flow

Status: **REGISTERED 2026-12-22, written before any code of this ADR and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1119-excluded-role.md` ([the brief](briefs/f1119-excluded-role.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1119-excluded-role`, base 39b40d6b8, scratch folder
`E:/projects/cfd/w49i-work/f1119-excluded-role-scratch`.

Size (agent): done; 0; 0; 1; 150000

## What is missing

F-1117's acceptance asks for the role "excluded where the exclusion key of cfd-excluded-region does", in the replies of `inspect_mesh`
and `validate_case`. The key is `mesh.exclude.zones` (F-1119, [ADR 1281](1281-f1119-registration-flow-zone-excluded.md)). Its row in the
table of [ADR 1276](1276-f1117-registration-region-roles-per-physics.md) was held (ADR 1281 D9), because an existing test counts the
rows. [ADR 1306](1306-approved-edits-registration-held-test-golden-and-description-edits.md) tried it and took it out again (its amendment 3), because a second existing test adds the
same rule by hand. Today an excluded zone has the state `excluded` and no role.

## The approval

- **Decision 15**, the maintainer's answer of 2026-12-22: the row `("excluded_zones", "excluded")` in `ROLE_FEATURES`; in
  `e2_every_role_feature_is_in_the_registry` the count `(2, 1)` becomes `(3, 1)`; the `#[ignore]` of
  `h1_the_zone_has_the_role_excluded` goes.
- **The maintainer's answer of 2026-12-22, third list, 4**: `an_excluded_zone_that_the_mesh_lost_has_its_role` uses the checker's own table
  instead of its hand-added rule.

Each is used no further than its text. No other line of an existing test changes, comments included.

## What was read

The two ADRs of the reading list, ADR 1306 (its amendment 3 and addendum), `participation.rs` whole, `excluded_zone_f1119.rs` whole, the
parts of `inventory.rs` and `validate_case/setup_graph.rs` that hold an excluded zone, F-1117 in `docs/roadmap.json`. ADR 1281 and ADR 1306
have already run H1 with this row and saw it pass, so its estimate is known. Nothing was built or run for this ADR.

## Design

One row in one table. `derive` is already prepared (ADR 1281 D9): a rule with the role `excluded` adds the zones it names that the mesh no
longer has. No new key, code or field. The sentence on roles in `docs/mcp-tools.md` names the flow role `excluded`.

The new test is `crates/rcfd-mcp/tests/excluded_role_f1117.rs`. Its mesh is a box of 6 x 4 x 4 cells with three cell zones that hold all
cells between them: `left`, `core` (an inner block) and `rest`. Four cases: `core` excluded; the same with a solid on `left`; no
`[mesh.exclude]`; an empty list. The tools are called in process.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| H1 | the role in both replies | `h1_the_zone_has_the_role_excluded`, no longer ignored | pass | ADR 1281 H1 | pass | exact | code verification |
| P1 | the role on a real excluded region | new test: with `core` excluded, `validate_case`'s graph and `inspect_mesh` both give `core` `{"flow": "excluded"}`, `left` `fluid` (`solid` in the second case) and `rest` `fluid`; no VC260 | 0 differences, the two replies equal | F-1117 acceptance | 0 | exact | code verification |
| P2 | none where nothing is excluded | new test: without the table and with an empty list, `core`, `left` and `rest` are `fluid` in both replies, and the text `excluded` is in no region of either | 0 differences | the brief | 0 | exact | code verification |
| U1 | nothing else changes | `u_record_the_replies` of `region_roles_f1117.rs` (F-1117's recorder; none of its cases excludes a zone) on the base code and on the final code, files compared | byte-equal, more than 0 files | F-1117 acceptance ("gives the bytes it gave before") | equal | exact | unchanged default output |
| L1 | the unit tests of the table | `--lib` of `rcfd-api`: `e2` with `(3, 1)`, `an_excluded_zone_that_the_mesh_lost_has_its_role` with the checker's own table | all pass | decision 15; third list, 4 | pass | exact | code verification |
| X1 | suites that hand over roles or excluded zones | `rcfd-api`: `mesh_exclude_f1119`, `participation_checks_f1118`, `analysis_setup_f1123`, `solid_case_excluded_sets_f1120`, `solid_case_load_only_rigid_f1122`; `rcfd-mcp`: `excluded_zone_f1119`, `region_roles_f1117`, `rigid_role_f1121`, `setup_graph_f1076`, `inspect_mesh_f1023`, `inspect_mesh_list_f1023`, `validate_case_f1032`, `golden_every_tool_f1001` | all pass, no golden edited | rule on existing tests | pass | exact | code verification |
| M1 | a mutation | the row taken out of the table: P1 fails; committed as `excluded_role_f1117.mutation.patch` | caught | the rules | caught | exact | code verification |
| Q1 | quality | `cargo fmt --check` and clippy with `-D warnings` of `rcfd-api` and `rcfd-mcp`; `docs_site`; `process_report.py --check`; the two committed patches that touch `participation.rs` still apply | clean; `docs/adr/index.md` alone may be named (the lead's file) | the rules | clean | exact | code verification |

**Decision rule.** F-1117 is done if every row is met. If a row of X1 fails because an existing test expects the zone to have no role, the row
of the table is not kept against it: the failure and the edit it would need are recorded, and F-1117 stays partial.

**Not covered.** `baseline_hashes` (no solver file is touched); the Studio, which reads no role; roles by `all`, `box` or `register`, which name no
region (ADR 1276).
