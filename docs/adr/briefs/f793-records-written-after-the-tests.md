# Brief: F-793 (lead, 2026-12-24)

Branch: f787-primary-adr-rules
Items: F-793
ADR: 1454
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 166228

The lead gave this work as a message, not as a file; the agent filed it here. The lead's words stand under "Task". The reading list is the agent's, in the form of [the briefs](README.md).

## Goal

/goal The acceptance of F-793 is read against the maintainer's answer to question 1 of ADR 0704; what the answer allows is built and tested, and what it rules out is measured and put to the maintainer, not built.

## Reading list

- docs/process/agent-rules.md 14341
- scripts/adr_test_index.py 40636
- docs/adr/1453-f787-registration-the-primary-adr-of-a-file-that-no-adr-registered.md 13949
- docs/adr/0704-f786-registration-a-second-reader-for-the-primary-adr-samples.md 38089
- docs/adr/0705-f769-registration-adrs-for-the-five-feature-groups-that-no-adr-describes.md 22993
- docs/adr/0706-f769-registration-assistant-setup-helpers-and-the-workflow-engine.md 15564
- docs/adr/0707-f769-registration-the-f040-wall-function-channel.md 7786
- docs/adr/0708-f769-registration-the-shipped-turbulence-and-compressible-examples-through-the-binary.md 5006
- docs/adr/0709-f769-registration-the-mesh-generator-parameters.md 3722
- docs/adr/0710-f769-registration-tables-called-from-expressions.md 4142

## Task

> Next, light work, scripts only: F-787 (ADR 1453), then F-793 (ADR 1454), which rest on the same rule; F-788 is not yours. Acceptance and notes in docs/roadmap.json; the maintainer answered ADR 0704 Q1 with (a) on 2026-11-18: the primary of a test file that no ADR registered beforehand is the ADR that decided its checks, else none. Use that answer no further than its text. One branch f787-primary-adr-rules in a new worktree from lead-batch20-1223, one brief and one registration per item, each committed alone before its runs, reading list under 194023 bytes each. Existing unit tests, goldens and mutation patches on main are not edited: if one pins the old primary, give file, line, old and new text and stop there; list every file whose primary changes. `--primary registered`, `--primary p0679` and the attribution data of gate_attribute.py stay bit-identical. Keep each script run to about a minute where the result allows it. No cargo builds unless a check needs one (the machine is full), then at most 2 jobs. At least two mutations per item; proposal JSON for both; hand-back with tip and what is not proven. No push.
