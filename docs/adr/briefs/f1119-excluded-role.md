# Brief: the role `excluded` in the flow, F-1117 and F-1119 (the lead's message of 2026-12-22)

The lead gave this task by message, without a brief file. The agent copied the part that concerns it here before the registration
[ADR 1325](../1325-f1117-registration-the-excluded-role-in-the-flow.md). The lead gave no size: the fifth value is the sum of the reading
list, the others are open.

Branch: f1119-excluded-role
Items: F-1117, F-1119
ADR: 1325
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): not given; not given; not given; not given; 50988

## Goal

> B. Decision 15 of 2026-12-22 with third list item 4, ADR 1325, new worktree and branch f1119-excluded-role off lead-batch10-1222 (39b40d6b8): the flow role `excluded` in the replies, and in crates/rcfd-api/src/validate_case/participation.rs the test an_excluded_zone_that_the_mesh_lost_has_its_role uses the checker's own table (`let with = rules("flow");`) instead of its hand-added rule. The text of decision 15 is in the same memory file: do exactly that, nothing else in existing tests. Read ADR 1281 H1 and ADR 1276 first. Checks: the role in both replies on a real excluded region, none where nothing is excluded, a mutation caught, suites that hand over roles run. CARGO_BUILD_JOBS at most 3; this closes F-1117's gap, so write its proposal.
>
> /goal [...] an excluded flow region has its role in both replies.

Also from the message: the maintainer's answers for F-1231 and F-1193 are entered in ADR 1239 and ADR 1158 on this branch.

## Reading list

- docs/adr/1281-f1119-registration-flow-zone-excluded.md 25655
- docs/adr/1276-f1117-registration-region-roles-per-physics.md 25333
