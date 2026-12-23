# Brief f1335-lag-estimate-stops: the pre-run pressure-lag estimate stops when its question is settled

Branch: f1335-lag-estimate-stops
Items: F-1335
ADR: 1408
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): not stated; not stated; not stated; not stated; 73043

Filed by the agent with the lead's words; the lead's message gave no size and no reading list. The last value of the size is the sum of the reading list, which the agent wrote.

## Goal

/goal Meet the acceptance of F-1335 with the three additions below.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/0156-job48v-adaptive-pressure-correctors.md 57004

## Task

F-1335, deps F-1303, ADR 1408. Base lead-batch19-1223 at ccc79032e, without F-1281 and F-1303, so that it can land alone; the conflicts with the held branch f1303-cancel-in-lag-estimate are named in the addendum.

Acceptance: Every limit not stated here is registered in the ADR before the run. In a check of a transient case of 1.5 million cells the pressure-lag estimate takes at most a third of the time it takes today, measured in pairs on the same machine. SV301 is given for the same cases as before on the set-ups of ADR 0154, ADR 0160 and ADR 1384 A10b, and where it is given its number differs by at most 5 %. The adaptive corrector control and the in-step check keep their bits; `baseline_hashes` passes unedited.

Additions of the lead:

1. The decision, whether SV301 is given, must not change on any tracked case: list the tracked cases by their distance to the threshold, and near the threshold go on iterating until the bound decides. An early stop may use a proven or registered bound on the error, not just a small change between two iterations, since power iteration can stand still on a wrong value.
2. The printed number may differ by at most 5 %, and then the text says "about". If a test or golden pins the text or number, stop with its exact text.
3. No bit of any flow result changes. A run that uses the estimate for anything but the message is named and keeps its bits.

Brief and registration alone before code; at least two mutations; 2 jobs, 2 threads; timing pairs one after the other, each arm the same number of threads; at most three heavy runs without asking. No push.
