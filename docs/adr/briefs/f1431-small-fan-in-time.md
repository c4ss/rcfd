# Brief: F-1431, the small 120 mm fan in time (lead, 2026-12-25)

Branch: f1431-small-fan-in-time
Items: F-1431
ADR: 1554
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): done; 0; 4; 1; 166407

Written down by the agent from the lead's message, which gave the task as text and not as a file. The size line and the reading list are the agent's.

## Goal

/goal F-1431 is met clause by clause in a draft pull request against main with green hosted checks, or each miss is recorded with its number.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1501-f1394-registration-the-pressure-rise-of-the-small-fan-with-tvd-minmod.md 23766
- docs/adr/0223-f301-registration-consistent-piso-correctors-moving-mesh-lag-estimate-case-key-and-benchmarks.md 60890
- docs/adr/1383-f1314-registration-checkpoint-and-restart-of-the-two-equation-turbulence-state.md 21181
- crates/rcfd-api/tests/small_fan_pressure_f1394.rs 24431
- docs/fan-flow.md 21097

## Task (the lead's message, in short)

1. The acceptance is the text of the roadmap entry. ADR 1554, branch from origin/main.
2. First the cost, from a few measured steps on the hosted machine: time step from the blade passage and the Courant number, length in revolutions and flow-through times, hours per start. The ADR says how the rotor is treated and why that answers the question; a frozen frame in time is fine if the ADR says what it cannot show.
3. At most 2 hosted jobs at a time together with the run of F-1394, at most 60 job hours in all. Above that: stop after the registration, with numbers and a recommendation. Restart files, so that a job that hits its time limit loses nothing.
4. Rules as before; docs/adr/index.md is left alone (ADR 1550).
5. The outlet pressure after a restart is looked at elsewhere (ADR 1553). If the runs restart, check that a restart does not change the result, or start the averaging well after it.
