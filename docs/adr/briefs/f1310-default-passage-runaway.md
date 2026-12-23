# Brief: F-1310 (lead, 2026-12-23)

Branch: f1310-default-passage-runaway
Items: F-1310
ADR: 1377
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal Meet the item's acceptance: the cause, shown by runs that change one thing at a time, not by plausibility.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap/proposals/1365-F-1266.json`.

## Task, in the lead's words

> Next: F-1310 "The flow on the default h_slit fan passage runs away: the cause, and whether capped span cells should be the default", ADR 1377. Its acceptance is in docs/roadmap/proposals/1365-F-1266.json, the measurement in ADR 1365 F1. Branch and worktree f1310-default-passage-runaway off lead-batch16-1223 (ee62a9bc5).
>
> /goal Meet it: the cause, shown by runs that change one thing at a time, not by plausibility. Before you register, read what the repository already knows of growing SIMPLE runs on skewed meshes (ADRs 0065, 0068, 0072, the FAN-01 notes in docs/milestone-fan.md) and name rival explanations with the run that would tell them apart. Use the coarsest mesh that still shows the growth, and say how you know that it is the same growth. Runs in parallel, a few minutes each; say what the whole programme costs.
>
> A change of a default or of recorded results is the maintainer's: list what would move, change nothing. If the solver reports a result from a growing run without a message, propose that as an item.
>
> Write the brief and the registration now; no build and no run until my word. No push.

The standing rules are those of `docs/adr/briefs/f1271-wall-velocity-consumers.md`, section Task. Scratch folder: `E:/projects/cfd/w49i-work/f1310-default-passage-runaway-scratch`.

## Acceptance, as in the proposal

> Every limit not stated here is registered in the ADR before the run. Measured in ADR 1365 F1: the axial_fan_sector passage with every key of mesh.fan at its default (138192 cells), run with the shipped set-up, has growing residuals from iteration 100 on, a torque of 1.6 N m and a pressure rise of 174 Pa at iteration 300; with span_grading = capped the velocity residual falls (torque -0.036 N m, pressure rise -7.7 Pa at iteration 300, not converged). The ADR names the cause, shown by runs that change one thing at a time: at least the skewness of the faces behind the trailing plane, the cell size jump along the span and the solver settings are separated, and the cells where the error grows first are located. Whether the solver stops the growing run with a clear message or reports a result is stated; if it reports one, that is proposed as an item of its own. The capped run is taken to convergence, or the reason why it does not converge is given. For the maintainer's decision, nothing is switched by this item: the ADR lists what making capped the default of mesh.fan.span_grading would move (every shipped case, example project, test, golden and registered hash that uses the h_slit passage without the key, with old and new values) and the change of torque and pressure rise on each shipped fan case, and recommends for or against. Default bits stay.
