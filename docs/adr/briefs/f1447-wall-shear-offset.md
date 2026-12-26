# Brief: F-1447, the wall shear of a wall that moves along itself, on skewed wall cells

Branch: f1447-wall-shear-offset
Items: F-1447
ADR: 1583
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; -; -; -; 179004

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

F-1447 (key wall-shear-on-skewed-wall-cells), ADR 1583, acceptance as in the proposal of ADR 1575.

/goal With an opt-in option a velocity linear in position gives the exact wall traction on a skewed wall cell to 1e-10, R2 of ADR 1575 meets 1e-2 with one non-orthogonal corrector and the smoothed mesh, the option is taken in the force and wherever the momentum equation leaves it out, and without it every bit stays; in a draft pull request with green hosted checks.

1. First say who is affected today: walls at rest, turning walls, walls with a wall function, the reported force alone or the flow as well. The wall functions work with a tangential speed at the cell centre; say whether the same offset is missing there, and leave it out by name if it is a different question.
2. Measure on one real fan passage mesh how large the change of torque and force is, with and without the option, at an affordable size. That number goes into the documentation.
3. Read the work on F-1410 first (the wall shear of the channel LES). Do not repair the same thing twice, and do not explain its miss by this one without proof.
4. A key brings an inventory row and pinned counts: check those tests first. No existing test, golden entry or planted fault edited; one planted fault with the offset's sign reversed, caught on Windows and Linux. Branch from origin/main, 2 hosted jobs at a time, 8 job hours.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1575-f1440-registration-the-cosimulation-fluid-in-a-rotating-frame.md 24744
- docs/adr/1313-f1271-registration-the-wall-velocity-stress-in-loads-reports-and-wall-files.md 29476
- crates/rcfd-fv/src/sixdof.rs 39484
- crates/rcfd-fv/src/diffusion.rs 17886
- crates/rcfd-post/src/integrals.rs 31147
- crates/rcfd-post/src/derived.rs 14065
- crates/rcfd-api/src/wall_opts.rs 7160
