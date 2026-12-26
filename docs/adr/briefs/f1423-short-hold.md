# Brief: a short hold on the camera (F-1423, ADR 1566)

From the lead, 2026-12-26; it belongs to F-1423 and is no new item. The lead gave no size: the Size (lead) line is the agent's, from
its registration, and its last value is the sum of the reading list.

Size (lead): done; 0; 0; 0; 96031

**Goal.** Whatever the timing, after a hold is given back the page follows Claude's camera again without a press, and a hold that still
stands is never overridden, shown by a test that forces the order of events, in a draft pull request with green hosted checks.

1. The cause is proven first by a test that fails on main for that reason, its events ordered by the test and not by waiting times. If
   the cause is another one, say so and repair that one.
2. A repair that does not depend on how often the page looks is preferred to a shorter interval. The same pattern is looked for in the
   other things a person can hold (time, field, window, selection), and repaired or named.
3. The other direction, Claude moving something that is held, is a control with a planted fault of its own.
4. No existing test, golden entry or planted fault edited; the old hand pages stay as they are; links only to pages on main;
   `docs/adr/index.md` left alone.
5. Branch `f1423-short-hold`; at most 2 hosted jobs at a time and 4 job hours.

## Reading list

- docs/process/agent-rules.md 15042
- apps/studio-web/src/main/project/together.ts 2087
- crates/rcfd-workspace/src/windows/stage.rs 53522
- docs/adr/1552-f1423-registration-one-clock-and-the-person-can-take-over.md 14902
- docs/adr/1556-f1423-registration-the-trial-of-the-windows-and-the-words-that-take-a-control-back.md 10478
