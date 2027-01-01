# Brief: F-1825, the matrices of the coupled solver hold many exact zeros (lead, 2027-01-01)

Branch: f1825-schur-zeros
Items: F-1825
ADR: 1881
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): partial; 0; 0; 1; 120175

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The message gave no size: the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- crates/rcfd-fv/src/coupled.rs 64793
- crates/rcfd-linalg/src/amg.rs 35891

## Task (the lead's message, shortened)

> The matrix of the coupled solver with 53 % exact zeros: F-1825, ADR 1881. Register it only: what the zeros are (which blocks), what leaving them out should bring by the same measure, and the rule that no result may change. No code until F-1813 is in main.

## Goal

ADR 1881: the registration. Nothing is built before F-1813 (ADR 1869) is in `main`.
