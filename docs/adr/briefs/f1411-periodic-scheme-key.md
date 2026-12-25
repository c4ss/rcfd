# Brief: F-1411, a case key for the convection scheme at periodic faces on a mesh at rest

From the lead, 2026-12-25; given as text, put down here by the agent. Branch `f1411-periodic-scheme-key`, ADR 1544, rules
`docs/process/agent-rules.md`, version 8.

- An optional key gives the periodic faces the scheme and gradient correction of an internal face (`coupled_non_orth`,
  `coupled_convection`, which the library has) in transient `piso` and `pimple` runs on a mesh at rest. Absent, bits and hashes stay.
- With it and `solver.periodic_ddt_correction` a box flow with `linear_upwind` cannot show where the seam is, on a
  translational and on a rotational pair. A case that does not read the key gives a located error.
- Limits, controls and planted faults are registered and committed before the first run. Tests run on hosted machines only.
- Defaults stay bit-identical; `baseline_hashes.rs`, existing tests, goldens and mutation patches are not edited. The key is
  opt-in. A question about a default goes into the report.
- Small diff. The result is a draft pull request against main; the lead releases it.
