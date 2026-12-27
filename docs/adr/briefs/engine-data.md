# Brief: F-1526, the EPA engine data and the TCC-III record (lead, 2026-12-27)

Branch: engine-data
Items: F-1526
ADR: 1632
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 42614

The lead gave this work as a message; the agent filed it here, after the registration was committed. The reading list is the agent's.

## Goal

> Fetch scripts and manifest entries for the US EPA engine data (Honda L15B7) and the TCC-III record named in the plan, after the pattern of the validation-data pack (F-125: validation-data/manifest.json, `rcfd data`). Acceptance: the L15B7 row at 1502 rpm reads 196.5 Nm, 16.5 bar, 139.8 kPa intake; units and column meanings recorded with their place in the source; licence or terms as stated at the source; no data file committed; tests skip with a clear word when the data are absent. Read and record the terms yourself. A small reader gives rows as typed values so that the first torque curve (F-1531) can compare with them.

## Reading list

- AGENTS.md 1851
- docs/process/agent-rules.md 16513
- validation-data/fetch.py 4900
- crates/rcfd-io/src/datapack.rs 13950
- crates/rcfd-io/tests/datapack.rs 5400

## Task

The goal above. The plan is ADR 1628, which is not on main yet.
