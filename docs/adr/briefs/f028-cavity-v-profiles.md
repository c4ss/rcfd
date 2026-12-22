# Brief: F-028, the v profiles of the cavity at Re 400 and 1000 (the lead's message of 2026-12-22)

The lead gave this task by message, without a brief file. The agent copied it here before the registration
[ADR 1331](../1331-f028-registration-the-cavity-v-profiles-at-re-400-and-1000.md). The lead gave no size: the fifth value is the sum of the
reading list, the others are open.

Branch: f028-cavity-v-profiles
Items: F-028
ADR: 1331
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): not given; not given; not given; not given; 39540

## Goal

> F-028, whose gap from your audit makes the lid-driven cavity milestone "not met": the v profile is compared at Re 100 only. ADR 1331, new worktree and branch f028-cavity-v-profiles off origin/main (7e7b98342). Compare v on the horizontal centreline at Re 400 and 1000 with the reference that docs/reference-data.md records; use the item's own limit (acceptance and ADRs of F-028) and the meshes of the u comparison, all registered before the first run. Watch for known misprints in the printed table: use only what the repository's reference file or an open source you have read supports, cite it, and say which points are left out and why before you see results. If the limit is missed, record the miss with the mesh trend; no change of limit, mesh or point set afterwards. A new test file, no edit of an existing test.
> The CPU is at 100 % and a push run is testing: CARGO_BUILD_JOBS=2, few test threads. If the item becomes done, say what docs/milestones.json and the README row should then say, but leave both to me.
>
> /goal F-028's v profiles at Re 400 and 1000 are measured against the reference with the registered limit, whatever the result.

## Reading list

- docs/adr/0060-wave30b-incompressible-validation.md 26984
- docs/adr/0064-wave31c-reference-reading.md 12556
