# Brief: F-1434 (lead, 2026-12-25)

Branch: f1434-sa-newton-study
Items: F-1434
ADR: 1558
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): not given; not given; not given; not given; 65299

The lead gave this work as a message, not as a file; the agent filed it here, shortened. The reading list is the agent's.

## Goal

/goal F-1434 is met clause by clause in a draft pull request against main with green hosted checks, or each miss is recorded with its number.

## Reading list

- docs/process/agent-rules.md 15042
- docs/process/tolerances.md 2978
- docs/adr/1484-f1384-registration-sa-destruction-term-with-the-derivative-of-fw.md 20609
- docs/adr/1541-f1420-registration-sa-wall-mode-without-the-step-at-y-plus-5.md 26670

In part: ADR 0110, 0760, 0770, 0772, 1476 and 1530; the case files under docs/investigations.

## Task

> The acceptance is the text of the follow-up of ADR 1541. It is a study with a recommendation; no default changes. List the committed steady Spalart-Allmaras cases first, with their estimated cost, and register which ones run; budget 20 job hours, at most 1 hosted job at a time. Include one 3D case and one with a rotating frame if there is one within the budget. Say how robust newton is from a cold start, and name each test and recorded value that a change of the default would move, with old and new value where the runs give it, so that the maintainer can decide from the table alone. Identify the cell of the two-iteration cycle after amendment 4 of ADR 1541 if the runs show it at no extra cost. docs/adr/index.md is left alone (ADR 1550).
