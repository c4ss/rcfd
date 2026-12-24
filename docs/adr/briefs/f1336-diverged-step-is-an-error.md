# Brief: F-1336 (lead, 2026-12-23)

Branch: f1336-diverged-step-is-an-error
Items: F-1336
ADR: 1410
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 1; 0; 16039

The lead gave this work in a message, not as a file; the agent filed it here. The lead's words stand under "Task"; the size line and the reading list are the agent's, in the form of [the briefs](README.md).

## Goal

/goal A step whose flow has diverged is an error of `step_explicit` that names the step, the time and the divergence; the caller's mesh and angle stay those of the last good step; a case run ends with the message it has today, and runs that do not diverge keep every bit.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

## Task

> F-1336, "A step that diverged is an error of step_explicit", ADR 1410, acceptance as in your proposal. Additions: look at every caller of step_explicit and step_implicit (case run, service, MCP, adaptive loop, solid coupling, tests) and say for each what the user sees today and after, exit code and message included; an existing test that relies on Ok after divergence is reported with its text, not edited.

> Base 4d47944a8 or later, new branch f1336-diverged-step-is-an-error. Brief and registration alone before code; at least two mutations; no edit of an existing test, golden or recorded value; baseline_hashes never re-recorded; own target folder per source tree; build rcfd-runner before the rcfd-mcp tests; 2 jobs, 2 threads; no push. It is for the batch after 19.

The acceptance of the proposal:

> Every limit not stated here is registered in the ADR before the run. rcfd_fv::motion_mesh::step_explicit returns Ok today when the flow has diverged, and the clock of the solver stands still. It returns an error that names the step, the time and the divergence, and the caller's mesh and angle stay those of the last good step; the implicit step (step_implicit) and the dynamic mesh are looked at for the same and mended or shown right; a case run in the service still ends with the message it has today; runs that do not diverge keep every bit. At least two mutations.
