# Brief: F-1490, omega and k do not fall below zero from the old levels of bdf2

Branch: f1490-sst-bdf2-below-zero
Items: F-1490
ADR: 1619
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 142537

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The acceptance of F-1490, as quoted in ADR 1619, in a draft pull request with green hosted checks.

1. Registration with limits first. The cause is found by controls before a repair is chosen. Then the smallest repair, a new test and a planted fault.
2. Defaults stay bit-identical. No edit of an existing test, golden, mutation patch or of `baseline_hashes.rs`. If the cause needs one of these, stop and report.
3. Tests hosted only, one run at a time while the queue is full. At most 4 job hours.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1616-f1488-registration-sst-wall-omega-production-bounded.md 22508
- docs/adr/1614-f1486-registration-why-omega-runs-away-with-upwind.md 27707
- crates/rcfd-turb/src/sst.rs 38392
- crates/rcfd-turb/src/sst/moving.rs 14909
- crates/rcfd-fv/src/ddt.rs 19345
- crates/rcfd-api/tests/f1452/mod.rs 3163
