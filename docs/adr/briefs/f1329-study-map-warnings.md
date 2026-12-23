# Brief: F-1329 (lead, 2026-12-23)

Branch: f1329-study-map-warnings
Items: F-1329
ADR: 1400
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): not given; not given; not given; not given; 14341

The lead gave this work in one message, not as a file; the agent filed it here. The lead's words stand under "Task". The goal line and the reading list are the agent's, in the form of [the briefs](README.md).

## Goal

/goal `rcfd study`, `rcfd map` and `rcfd workflow run` show the set-up rules that `rcfd check` shows for the cases they run, each once, in plain output and in a new JSON field; `rcfd validate` names `rcfd check` for the computed ones; nothing else changes.

## Reading list

- docs/process/agent-rules.md 14341

## Task

> Then F-1329, ADR 1400, "study, map and workflow run show the rule warnings": acceptance: `rcfd study`, `rcfd map` and `rcfd workflow run` show the same rule codes as `rcfd check` for the case they run, each warning once and not once per design point (with the points it applies to, if they differ), in the plain output and in a new additive field of the JSON output; `rcfd validate` says in its output that computed warnings are shown by `rcfd check`; exit codes, existing fields and tables unchanged. If an existing test or golden pins an output that must change, stop with the exact text; additive golden rows are pre-approved, changed ones are not. At least two mutations.
> Branch f1329-study-map-warnings off f1320-landing; brief and registration alone before code. The machine is at full load: 2 jobs, 2 threads, no builds in a Studio phase that I announce.
