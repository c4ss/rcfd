# Brief: F-1309 (lead, 2026-12-23)

Branch: f1309-numbering-key
Items: F-1309
ADR: 1409
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 81496

Written down by the agent from the lead's message of 2026-12-23, which is the order.

## Goal

/goal An optional case key, off when absent, calls `Simulation::set_independent_of_numbering`, and the smoothing inside `RotorDeformation` takes its planes by the same switch, with every existing case keeping hash, text and bits.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1353-f1268-registration-numbering-independence-on-every-path.md 43286
- crates/rcfd-api/tests/numbering_case_f1268.rs 19193

Then, as needed, ADR 1386 amendment 2 (the restart entry) and ADR 1404 (how keys are added). The base is ccc79032e, the tip of lead-batch19-1223.

## Task

- Acceptance: every limit not stated here is registered in the ADR before the run. An optional key, absent by default, calls `Simulation::set_independent_of_numbering`; a case with it gives the bits of the library run, the solvers that ADR 1353 refuses give
  located errors, a case without it keeps its bits. The smoothing inside `RotorDeformation` takes the planes by the same switch: a rotor tilted in its reference position and deformed gives the same result within 1e-12 for two renumberings.
- Restart files: say what happens when a run is continued with the other value, by the rule of ADR 1386 amendment 2: an entry only when the value is not the default; a missing entry means off.
- F-1308 (the default) is not part of this.
- Brief and registration alone before code; at least two mutations; no edit of an existing test, golden or recorded value (additive rows of schema, inventory and hash tables are approved); `baseline_hashes` is never re-recorded.
- 2 build jobs, 2 test threads, an own target folder. Nothing is pushed.
