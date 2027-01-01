# Brief: F-1756, time steps that did not settle are said

Branch: f1756-unsettled-steps
Items: F-1756
ADR: 1812
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; -; -; -; 14314

Given by the lead on 2027-01-01. When a time step of the variable-density solver uses up its passes without reaching the tolerance, the program gives no message, and the run ends as finished.

- Check first whether that is so: the gas solver laminar and turbulent, at rest and on a moving mesh, the constant-density solvers in time and the density-based one. One table.
- One warning for a run, not for a step: how many steps of how many, the first and the worst with time and last residual, and what helps. In the log, in the run record and in what the status tools return. One line in the log at the first occurrence.
- Results stay bit for bit and the state stays `finished`. No limit at which the run fails. No warning where a fixed number of passes is meant.
- If an existing test or golden text would change by the further warning: stop.
- A planted fault that counts nothing. Hosted tests only.

## Reading list

- crates/rcfd-api/src/held_back.rs 3492
- crates/rcfd-api/src/loose_tolerance.rs 4798
- docs/adr/1804-f1748-registration-a-run-whose-time-stands-still-ends.md 6024
