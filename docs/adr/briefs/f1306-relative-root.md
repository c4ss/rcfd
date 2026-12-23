# Brief: F-1306 (lead, 2026-12-23)

Branch: f1306-relative-root
Items: F-1306
ADR: 1375
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 16039

The lead gave this work in three messages, not as a file; the agent filed them here. The lead's words stand under "Task", in their order; "[...]" marks a passage
left out, by the lead's order, because it describes the fault more closely than a public file should before the correction is on main. It is restored then. The size
line, the goal and the reading list are the agent's, in the form of [the briefs](README.md).

## Goal

/goal With --root given as a relative path, rcfd-mcp and rcfd serve refuse and accept exactly what they do with the same folder given as an absolute path, and the folder limit judges the path that is opened.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

## Task

> F-1306 "The folder limit holds for a relative --root", deps none, phase as F-1264, ADR 1375, branch and worktree f1306-relative-root off lead-batch15-1222 (727bc508a), so that it can go with batches 14 and 15.
>
> Acceptance: With `--root` given as a relative path, rcfd-mcp and rcfd serve refuse exactly what they refuse with the same folder given as an absolute path, and accept exactly what they accept then, for every tool and file key that takes a path; results are bit for bit the same; without `--root` nothing changes.
>
> Smallest change: make the root absolute once, where it is set, and let the check judge the path that is opened, not a second join; say in the ADR which of the two closes it and why both or one. Look at every setter of the root (rcfd-mcp main, --project implying --root, rcfd serve, the TCP path), and at a change of the current folder after start.
>
> Tests: a table over the tools, relative against absolute, with these roots: `proj`, `.`, `..`/x, `./proj/`, and one with a drive but no slash on Windows (`C:proj`). [...] solid_run's output names included: show them, you had only read them. Negative controls, one committed mutation patch.
>
> Existing tests: none edited; messages of refusals may print the root, so check that no golden moves. You may build this one here now (2 jobs, 2 test threads), reusing a target folder of the same tree only. Order: brief, registration alone, code, run. [...] Public repository: neutral branch name and commit titles ("root as an absolute path") [...]. Do not push.

> F-1306 closes both causes, each with a check that fails when only the other is corrected [...]. The table covers every tool with two and three levels up, reads and writes. Show in it what an unexpanded or relative ${CLAUDE_PROJECT_DIR} would do. README.md:139 keeps its command, since it becomes safe as written; no README change before the fix is on main.

> F-1306 then covers three things, each with its own check: the second join, the cancelled `..`, and the drive form on Windows, also under `--project` alone, under the plugin's command line, and for solid_run's output names. Judge a drive form by where the system opens it, and refuse it plainly if it cannot be judged. Look for other users of `lexical` or of the same pattern of taking `..` out by name, on main and on the branches f1294-check-root and f1296-root-relative-mesh; name each with its verdict.
