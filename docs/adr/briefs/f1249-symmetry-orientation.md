# Brief: F-1249 (lead, 2026-12-26)

Branch: f1249-symmetry-orientation
Items: F-1249
ADR: 1573
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): done; 0; 0; 1; 16893

## Goal

/goal With an opt-in the runs G0 and T0 of ADR 1262 agree after 10 steps to 1e-8 in velocity and pressure, sliding and with zero speed, while the defaults keep their bits; in a draft pull request with green hosted checks.

## Reading list

- AGENTS.md 1851
- docs/process/agent-rules.md 15042

Then ADR 1262, F-531, F-1331, F-1333 (its record ADR 1406 waits for the maintainer) and F-1031's NA case.

## Task, in the lead's words

1. First find out how much of the 6.5e-2 and 1.9e-1 the work on f1333 already removes, and do not build it a second time: if this item is that key plus a rest, say so and build only the rest, in a form that stands without the other branch.
2. Say which of the two orientations was right today, against a case with an exact answer, so that a user knows what the default does to them, and whether a warning exists for it.
3. Register limits, controls and one planted fault (caught on Windows and Linux) before any run. No existing test, golden entry or planted fault edited; check the tests that pin counts (registry, settings, keys) before you report; additive inventory rows are allowed.
4. Branch from origin/main, at most 2 hosted jobs at a time, 8 job hours.
