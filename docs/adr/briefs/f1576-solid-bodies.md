# Brief: F-1576, several bodies in the solid case file: ties and contact with gaps

Branch: solid-bodies
Items: F-1576
ADR: 1677
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 89513

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The acceptance of F-1576, as quoted in ADR 1677, in code that compiles with its tests; the tests run hosted.

1. Find first what the library's ties and contact (`tie.rs`, `contact.rs`) can do, and what only the case file lacks.
2. Registration first: limits before any run, and a planted fault.
3. The branch stands on `solid-temperature` (F-1575, pull request 1526), because both change `solid_case.rs`. Nothing is pushed until 1526 is in main.
4. No edit of an existing test, golden, mutation patch or `baseline_hashes.rs`. Additive inventory rows are allowed.
5. A file named in the case stays inside the sandbox, as in 1526.
6. No test on the lead's machine: check, clippy and fmt only. At most two pull requests.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1669-f1575-registration-temperature-and-steady-conduction-in-the-solid-case-file.md 11000
- crates/rcfd-fem/src/contact.rs 32000
- crates/rcfd-fem/src/tie.rs 6000
- crates/rcfd-api/src/solid_case.rs 24000
