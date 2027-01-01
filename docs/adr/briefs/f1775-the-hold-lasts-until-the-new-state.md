# Brief: F-1775, the hold lasts until the new state is read (lead, 2027-01-01)

Branch: hold-until-read
Items: F-1775
ADR: 1831
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): done; 0; 0; 0; 123823

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The message gave no size: the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1552-f1423-registration-one-clock-and-the-person-can-take-over.md 14902
- apps/studio-web/src/main/project/together.ts 2087
- apps/studio-web/src/main/project/session.ts 42537
- apps/studio-web/tests/unit/clock-f1423.spec.ts 10688
- apps/studio-web/tests/unit/hold-f1423.spec.ts 10985
- apps/studio-web/tests/e2e/clock-f1423.spec.ts 26111

## Task (the lead's message, shortened)

> Registration first, with the rows: (a) the unit test: a read of the replay under way, and a page that says ready, while the command ends: no state from before the key is shown; (b) the planted fault (hold lifted too early) is caught; (c) the hold ends even if the new read fails or a page never says ready (the 5 s timer), so that a window cannot stay held for ever. Write in the ADR that the cause is from reading and logs, until (a) has shown it. No existing test, no limit. Note the 192 to 281 ms (nine jobs; ADR 1831 has more) on Windows until the other window shows the chosen place as a finding, not as part of the repair.

## Goal

The task, as ADR 1831 states it.
