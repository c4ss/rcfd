# Brief: F-1332 (lead, 2026-12-23)

Branch: f1332-sv306-from-the-mode
Items: F-1332
ADR: 1414
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): not given; not given; not given; not given; 14341

The lead gave this work as a message, not as a file; the agent filed it here. The lead's words stand under "Task". The goal line and the reading list are the agent's, in the form of [the briefs](README.md).

## Goal

/goal It is measured, before any product code, whether an estimate of the growth of the period-two pressure mode separates the cases of ADR 1377 and ADR 1393 and a held-out set; only if it does, SV306 is given from it, cancellable and cheap.

## Reading list

- docs/process/agent-rules.md 14341

## Task

> Next: F-1332, ADR 1414, "SV306 from the growth of the pressure mode itself, not from angle and Reynolds number". Acceptance: Every limit not stated here is registered in the ADR before the run. Measured in ADR 1393: the rule (steep faces that are viscous) warns on the coarse axial_fan_sector at viscosities 0.04 to 0.2, which settles, and is silent on ramps of 58 and 60 degrees at viscosity 0.1, which the guard stops at iterations 125 and 77, and on the default passage at viscosity 0.0025, whose pressure residual stands at 2.17e-2 from iteration 400. An estimate of the growth factor of the period-two pressure mode of ADR 0084, made on a copy of the solver before the run as SV301 does for the pressure lag, replaces or refines the criterion. It puts every case of ADR 1377 and ADR 1393 on the right side, or the ADR names those it does not. Its cost is stated in iterations of the run and stays below a registered number. The shipped cases stay silent, and default bits stay.
> Read first: ADR 1393, 1377, 0084, 1403 (beside a symmetry plane "averaged" is a second cause of a residual that stands; do not mix the two up), and ADR 1408, where the SV301 estimate is being made cheaper: ask that agent for its stopping rule if you need the same iteration, and do not edit its lines.
> Work in two stages: stage 1 measures, without product code, whether the estimate separates the cases (positive and negative set registered before; then a held-out set, because a fitted rule is what we want to get away from). If it does not separate them, stop there and report; that is a result. Stage 2 only then.
> It must be cancellable and cheap: `rcfd check` must not become slow for a million cells. Base 5de2d407e, new branch f1332-sv306-from-the-mode. Brief and registration alone before code; at least two mutations; no edit of an existing test, golden, mutation patch or recorded value; baseline_hashes never re-recorded; 2 jobs, 2 threads; no push.
