# Brief: F-1486, why omega runs away on a coarse sliding ring with the default upwind scheme

Branch: f1486-omega-ring
Items: F-1486
ADR: 1614
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 123091

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The acceptance of F-1486, as quoted in ADR 1614, in a draft pull request with green hosted checks.

1. Registration with limits first, then the control run: the first cell and the first source term that leave their range (does a cell reach the floor of omega?), then the three controls, each removing one thing only.
2. At most 3 job hours, at most 2 hosted runs at once. Tests hosted only.
3. No repair of a default, no golden, no edit of an existing test. A fault in the equations: propose the repair before it is built, since the shipped fan cases use the same model.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1415-f1340-registration-a-runaway-of-the-turbulence-quantities-is-reported.md 21368
- docs/adr/1534-f1340-registration-a-runaway-is-said-wherever-the-end-is-read.md 20266
- crates/rcfd-turb/src/sst.rs 37723
- crates/rcfd-turb/src/sst/moving.rs 14909
- crates/rcfd-api/tests/f1452/mod.rs 3138
- crates/rcfd-api/src/turbulence_range.rs 9174
