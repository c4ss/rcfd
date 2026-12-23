# Brief: F-1320 (lead, 2026-12-23)

Branch: f1320-check-only-warnings
Items: F-1320
ADR: 1390
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): not given; not given; not given; not given; 14341

The lead gave this work in one message, not as a file; the agent filed it here. The lead's words stand under "Task". The goal line and the reading list are the agent's, in the form of [the briefs](README.md).

## Goal

/goal The plain output of `rcfd run --check-only` shows the rule diagnostics that `--json` and `rcfd check` show, in the form of `rcfd check`; nothing else changes.

## Reading list

- docs/process/agent-rules.md 14341

## Task

> Next item is F-1320 "rcfd run --check-only shows the rule warnings without --json", ADR 1390. A user who checks a case before a run must see SV301, SV304, SV305 and the like in plain output, not only in JSON. Acceptance (mine, not on main yet): the plain output of `rcfd run --check-only` lists the same codes as --json and as `rcfd check` on the same case, in one form, on stderr or stdout as `rcfd check` does; exit codes, the --json bytes, --quiet and all runs without --check-only are unchanged; compared over all shipped cases and at least one case per code family; a table shows which other command drops warnings in plain output (rcfd check, restart --check-only, study, solid), each either repaired or named with the reason.
> Look first which existing tests or goldens pin the plain output: if one would change, stop with the exact text. The held branches f1295-unknown-options (6390f47a5), f1124-run-setup-in-mode and f1294-check-root change crates/rcfd-cli/src/main.rs too; read their diffs and keep yours small and apart, and test-merge with held-stack-1223 (e0f55d1ed) without committing there.
> Base: your F-1223 tip, so that SV305 is there; new branch f1320-check-only-warnings, brief and registration alone before code. 2 jobs, 2 threads.
