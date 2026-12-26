# Brief: F-1448, the stability table with the measured share of the time step, and an onset along a schedule

Branch: f1448-measured-step-share
Items: F-1448
ADR: 1584
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; -; -; -; 83042

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The stability table takes the extrapolated damping and marks a row by the measured share; on Theodorsen's section of ADR 1577 no row is marked and the onset is found, a mock with a set first-order step error gives both back within 1e-10, single runs stay marked as today, and every existing result keeps its bits; in a draft pull request with green hosted checks.

The extrapolation itself is on main (F-1440, ADR 1575, `rcfd_post::aerodamp_extrapolation`) and is not written a second time.

1. The table shows per row whether the share was measured or estimated, so that both kinds never look alike.
2. Close the gap of ADR 1577: a schedule in which rotation and inflow speed change together. Register what the onset then means (the position on the line, by its own parameter, interpolated between neighbouring points) and check it on a mock with a closed form. If it is more than a small addition, leave it out and say so.
3. One planted fault that uses the estimate in place of the measured share, caught on Windows and Linux. No existing test, golden entry or planted fault edited; the tests of F-1053 are existing tests now.
4. One hosted job at a time, 3 job hours.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1577-f1053-registration-aeroelastic-stability-table-and-the-zero-crossing.md 18000
- docs/adr/1575-f1440-registration-the-cosimulation-fluid-in-a-rotating-frame.md 21000
- crates/rcfd-post/src/stability_table.rs 29000
