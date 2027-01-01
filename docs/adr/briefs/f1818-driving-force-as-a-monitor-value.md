# Brief: F-1818, the driving force of a channel at a given mean speed as a monitor value (lead, 2027-01-01)

Branch: f1818-driving-force
Items: F-1818
ADR: 1874
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): done; 1; 1; 1; 334239

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The message gave no size: the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- crates/rcfd-fv/src/simple.rs 106411
- crates/rcfd-api/src/schema.rs 193239
- docs/adr/1811-f1755-registration-a-channel-driven-at-a-fixed-mean-speed-does-not-settle.md 15098

## Task (the lead's message, shortened)

> A user drives a periodic pipe with solver.bulk_velocity and misses the force it applies as a value in monitors.csv, to check it against the friction on the wall. One monitor value for the driving force per volume, off unless asked for, for the plain and the damped control, steady and in time. Registration before code, one test that force times volume equals the wall friction in a settled laminar channel within a registered limit, one planted fault.

## Goal

ADR 1874, every row of its table.
