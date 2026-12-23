# Brief: F-1297 (lead, 2026-12-23)

Branch: f1297-link-parent
Items: F-1297
ADR: 1374
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 16039

The lead gave this work in two messages, not as a file; the agent filed them here. The lead's words stand under "Task"; "[...]" marks what belongs to other items. The size line and the reading list are the agent's, in the form of
[the briefs](README.md).

## Goal

/goal Resolve paths as the system does (link first, then ..), in the one place that holds the sandbox rule; an accepted case keeps its bits; negative controls; a mutation caught hosted.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

## Task

> /goal Then F-1297: brief filed with my words, registration alone before code, code, tests with negative controls (a link that stays inside is still accepted, results with unchanged bits), a mutation caught hosted, the same sweep on the project tools and on rcfd run/restart/check with --root, not only the two solid tools. Resolve paths as the system does (link first, then ..), in the one place that holds the sandbox rule; say what Windows does with the same text. No edits of existing tests; exact text to me. Delete your gate branches afterwards.

> Start F-1297 (ADR 1374), but on another base, so that it can land without the maintainer's word on F-1264: make the worktree f1297-link-parent again from lead-batch16-1223 (ee62a9bc5), merge fd3914acb, move your brief over. Scope there: everything on main that judges a path by name before a link: solid_check, solid_run, and what your table names (analysis_setup.rs, meshes.rs, case.rs's missing file, edit_hook.rs if it can be led past its guard). `rcfd run/restart/check` with --root are not on main; give that sweep as a second, small commit on f1296-root-relative-mesh, or say that F-1296's link tests cover it already.
> /goal as given: one place holds the rule, links are followed first, then `..`; an accepted case keeps its bits; negative controls; a mutation caught hosted. Order: brief, registration alone, code, hosted proof on Linux, with the Windows run of the same tests here (2 jobs, 2 threads).
> Titles and branch names stay neutral. [...] No push but gate branches.
