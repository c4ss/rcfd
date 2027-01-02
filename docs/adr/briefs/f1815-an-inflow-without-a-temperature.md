# Brief: F-1815, an inflow without a temperature

Branch: f1815-inflow-without-temperature
Items: F-1815
ADR: 1871
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): done; 0; 0; 0; 24767

## Reading list

- docs/process/agent-rules.md 16513
- crates/rcfd-api/src/setup_slips.rs 8254

## Task

The task as the lead gave it on 2027-01-01, in short. ADR number 1871, rule number SV333. The lead gave it in a message and the agent filed it here; the Size (lead) line is the agent's.

With the energy equation on, an inflow without a temperature is almost always a slip, and nothing said so. First read what the program does there today and whether `validate` has a rule for it. Likely answer: a warning that names the patch. Report also whether a temperature below 0 K in a run is noticed anywhere.
