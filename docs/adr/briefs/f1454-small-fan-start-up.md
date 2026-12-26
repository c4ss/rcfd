# Brief: F-1454, which flow the small 120 mm fan reaches by itself (lead, 2026-12-26)

Branch: f1454-small-fan-start-up
Items: F-1454
ADR: 1593
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): done; 0; 0; 1; 155114

Written down by the agent from the lead's message, which gave the task as text and not as a file. The size line and the reading list are the agent's.

## Goal

/goal It is said, from starts that belong to neither flow, which of the two flows of the small fan the calculation reaches by itself, and whether a detour to a lower and a higher flow rate comes back to the same flow; in a draft pull request with green hosted checks.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1554-f1431-registration-the-small-fan-in-time.md 15827
- docs/adr/1259-f1071-registration-a-rotating-frame-whose-speed-comes-from-a-motion.md 27276
- docs/adr/1579-f1439-registration-the-mean-over-a-long-time-behind-the-free-standing-fan.md 23210
- crates/rcfd-api/src/frame_motion.rs 19139
- crates/rcfd-api/tests/small_fan_in_time_f1431.rs 26436
- docs/fan-flow.md 28184

## Task (the lead's message, in short)

1. The start-up run first (rotor speed and flow grow together), then the uniform start, then the two detours. A report after the first two; the lead then decides on the detours.
2. The start-up time from what a real 120 mm fan needs if a run can afford it; if not, by which factor it is shorter, and two lengths, since the answer may hang on it.
3. Beside every steady number: steady `simplec` without `solver.simplec_boundary_compensation` is not to be trusted at an outlet with backflow (ADR 1579, addendum 1).
4. At most 40 job hours, 2 jobs at a time, ubuntu-24.04, the first job when fewer than about 15 jobs wait. The restart follow-up of ADR 1554 is given to another agent.
