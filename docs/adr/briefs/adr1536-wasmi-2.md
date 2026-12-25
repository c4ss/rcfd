# Brief: ADR 1536, UDF interpreter: wasmi 1.1.0 to 2.x

Branch: wasmi-2
Items: none
ADR: 1536
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): done; 0; 0; 1; 64541

The lead gave this brief as a message; this file is its content, written down by the agent, who also filled in the size and the
reading list.

Goal: rcfd builds and passes on wasmi 2 with every limit on user functions as strict as today, handed back as a draft pull
request against main, or it is stated with reasons that the update should wait. Dependabot's pull request 53 raises wasmi from
1.1.0 to 2.0.6 and does not compile.

- For each setting of today (fuel per call, memory cap, no imports, each WebAssembly proposal switched off, eager or lazy
  compilation, start functions): what wasmi 2 does by default and how the same refusal is kept. A proposal that is new and on by
  default is off, with a test that a module using it is refused.
- Whether fuel is counted differently: a module that fits its fuel today should still fit, or the change is measured and stated.
  Results of the committed example modules stay bit-identical.
- Licence, minimum Rust version and new packages (cargo deny).
- A short ADR with the limits fixed before the first run; at least one setting switched on again as a planted fault, caught by its
  own test. No edit of existing tests, goldens or mutation patches; `baseline_hashes` as they are.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/0782-f856-registration-udf-interpreter-wasmi-1x.md 20975
- crates/rcfd-api/tests/udf_limits_adr0782.rs 5956
- crates/rcfd-api/src/udf.rs 23269
