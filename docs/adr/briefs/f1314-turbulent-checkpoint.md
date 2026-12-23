# Brief: F-1314 (lead, 2026-12-23)

Branch: f1314-turbulent-checkpoint
Items: F-1314
ADR: 1383
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal A run with a two-equation turbulence model can be stopped, saved and continued, and gives the bits of the
uninterrupted run.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named in the registration. The base is ea73601cf, the tip of lead-batch17-1223.

## Task, in the lead's words

> F-1314, new, ADR 1383, branch and worktree f1314-turbulent-checkpoint off lead-batch17-1223 (its present tip): "Checkpoint and restart of the k-omega SST and k-epsilon state". Today a run with these models cannot be saved and continued; F-030 is marked done but refuses them.
>
> Acceptance for the brief: a steady and a transient run with each two-equation model of the code that is stopped, saved and restarted gives the bits of the uninterrupted run (or, where the present laminar and Spalart-Allmaras restarts are not bit-exact, the same rule as theirs); wall-function and transition variables included; rotating frame and periodic seams, the offset one too; files written before stay readable and unchanged for runs without these models; an older rcfd refuses a new file by name; the paths users take (rcfd restart, runner, MCP, --restart-from) are covered; what is still refused is listed.
>
> /goal Meet it. Order: brief, registration alone, code, tests with negative controls, mutation patches. Build word: 2 jobs, 2 test threads. If an existing test asserts the refusal, do not edit it: tell me its name and lines, that is the maintainer's. No push.

## Standing limits

No edit of an existing test, golden or hash table; no re-recording of `baseline_hashes`; defaults keep their bits; no push,
no merge, no commit trailers. Two build jobs, two test threads, one cargo command at a time, no timing measurement.
