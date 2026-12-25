# Brief: F-1411 (lead, 2026-12-25)

Branch: f1411-periodic-scheme-key
Items: F-1411
ADR: 1544
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): not given; not given; not given; not given; 179531

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's.

## Goal

/goal F-1411 is met clause by clause in a draft pull request with every hosted check green, or each miss is recorded with its number.

- An optional key gives the periodic faces the scheme and gradient correction of an internal face (`coupled_non_orth`,
  `coupled_convection`, which the library has) in transient `piso` and `pimple` runs on a mesh at rest. Absent, bits and hashes stay.
- With it and `solver.periodic_ddt_correction` a box flow with `linear_upwind` cannot show where the seam is, on a
  translational and on a rotational pair. A case that does not read the key gives a located error.
- Limits, controls and planted faults are registered and committed before the first run. Tests run on hosted machines only.
- Defaults stay bit-identical; `baseline_hashes.rs`, existing tests, goldens and mutation patches are not edited. The key is
  opt-in. A question about a default goes into the report.
- Small diff. The result is a draft pull request against main; the lead releases it.

## Reading list

- docs/process/agent-rules.md 15042
- docs/process/tolerances.md 2978
- docs/process/pull-requests.md 8363
- docs/adr/1505-f1397-registration-a-key-for-the-time-term-of-periodic-faces.md 20436
- docs/adr/1394-f1322-registration-gradient-schemes-on-the-coupled-faces-of-a-sliding-sector.md 27252
- crates/rcfd-api/src/periodic_ddt_opt.rs 2388
- crates/rcfd-api/tests/periodic_ddt_key_f1397.rs 8698
- crates/rcfd-fv/tests/periodic_ddt_f1397.rs 10276
- crates/rcfd-fv/src/pressure.rs 51887
- crates/rcfd-fv/src/convection.rs 32211
