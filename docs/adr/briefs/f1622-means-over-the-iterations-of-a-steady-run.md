# Brief: F-1622, means over the iterations of a steady run (lead, 2026-12-27)

Branch: iteration-means
Items: F-1622
ADR: 1703
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 146000

The lead gave this work as a message; the agent filed it here together with the registration. The reading list and its total are the agent's.

## Goal

A steady run whose flow keeps cycling should be read as a mean over whole cycles, and not from its last state. The case behind it repeats itself every 83 iterations; one report moves by 0.1 % about its mean and another by 3 %.

First check whether rcfd has this already. If not: an opt-in table that averages reports and chosen fields from iteration N on (or over the last N), and writes for each report the mean, the smallest and the largest value and, if it can be told honestly, the period. The mean fields go into the .vtu beside the last state, under names of their own. The same table for runs in time if that costs nothing. Say what a mean over the iterations of a steady run is and is not (it is no time average). A restart goes on with the sums or refuses. Defaults and all present files stay bit for bit unchanged.

Checks: closed forms (a report with a known series), one planted fault, refusals.

## Reading list

- docs/process/agent-rules.md 17000
- docs/run-control.md 40000
- crates/rcfd-api/src/stats.rs 9000
- crates/rcfd-api/src/sim.rs 40000
- crates/rcfd-api/src/sim/restart.rs 30000
- crates/rcfd-post/src/monitors.rs 10000
