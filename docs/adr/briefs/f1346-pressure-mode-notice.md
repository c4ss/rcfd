# Brief: F-1346 (lead, 2026-12-23)

Branch: f1346-pressure-mode-notice
Items: F-1346
ADR: 1421
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): not given; not given; not given; not given; 14341

The lead gave this work as a message, not as a file; the agent filed it here. The lead's words stand under "Task". The goal line and the reading list are the agent's, in the form of [the briefs](README.md).

## Goal

/goal A steady run whose pressure swings with a period of two iterations and grows says so once, and `rcfd check` judges the pressure mode from the cells around the steep faces if that is wrong less often than today's SV306.

## Reading list

- docs/process/agent-rules.md 14341

## Task

> F-1346, ADR 1421, "SV306 from the growth of the pressure mode near the steep faces, and a notice during the run". Acceptance: Every limit not stated here is registered in the ADR before the run. (1) At rcfd check the estimate of ADR 1414 is made on the cells around the steep faces only; on the labelled and the held-out cases of ADR 1414 plus a new held-out set of at least ten cases, whose predictions are committed before their flows run, it is wrong less often than today's SV306, warns on no shipped case, and costs at most a registered time on a million cells; if it holds it replaces today's rule, if not, today's rule stays and the ADR says why. (2) During a steady run a period-two growth of the pressure mode is noticed from quantities that the run has anyway, and the run says once at which iteration, near which patch or cells, and that pressure_flux = face_flux (the key as it is named) cures it; the two ramps of 58 and 60 degrees at 0.1 are caught, no settling case is. Results, hashes and exit codes keep every bit.
> Do (2) first: it is the cheaper one and catches what (1) cannot see. If an existing test pins the text of SV306, do not edit it, give me old and new text. New branch f1346-pressure-mode-notice off lead-batch20-1223. Brief and registration alone before code; at least two mutations; no edit of an existing test, golden, mutation patch or recorded value; 2 jobs, 2 threads; no push.
