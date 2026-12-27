# Brief: F-1488, the omega production of a wall cell is bounded by the strain when the eddy viscosity vanishes

Branch: f1488-wall-omega-bounded
Items: F-1488
ADR: 1616
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 173262

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The acceptance of F-1488, as quoted in ADR 1616, in a draft pull request with green hosted checks.

1. Registration with limits first. Then the opt-in key, its tests and the measured runs.
2. At most 6 job hours, the fan passage at most 2 of them. One hosted run at a time beside the checks of pull request 1467. Tests hosted only.
3. The default is not changed, no golden, no edit of an existing test. The question about the default comes later, with these numbers.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1614-f1486-registration-why-omega-runs-away-with-upwind.md 26752
- crates/rcfd-turb/src/sst.rs 37723
- crates/rcfd-turb/src/model.rs 40974
- crates/rcfd-api/src/wall_opts.rs 8597
- crates/rcfd-turb/tests/channel_sst.rs 5531
- crates/rcfd-turb/tests/common/plate.rs 9382
- crates/rcfd-api/tests/first_fan_flow_f1312.rs 24652
- crates/rcfd-api/tests/f1452/mod.rs 3138
