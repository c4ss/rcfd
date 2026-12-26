# Brief: F-1433 (lead, 2026-12-25)

Branch: f1433-periodic-scheme-scalars
Items: F-1433
ADR: 1562
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): not given; not given; not given; not given; 75041

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's.

## Goal

/goal With solver.periodic_scheme = "internal" the convection of k and omega, the temperature and the scalars takes the scheme's own value and gradient at periodic faces, shown by the shifted box and the sector against the annulus within 1e-8 of each quantity's largest value, in a draft pull request with green hosted checks.

1. Read ADR 1544 and 1557 first. Register every limit, the control ("central" must miss, by how much) and one planted fault before any run. Name each quantity that does not take the scheme on the case schema page or refuse it with a located error; nothing silent.
2. Without the key bits and hashes stay. No existing test, golden entry or planted fault edited; a known-miss test of main that would now pass or fail is a question for the maintainer. Check the tests that pin counts.
3. New worktree from origin/main. If the axis repair of F-1432 is needed, say so before building on it.
4. At most 2 hosted jobs at a time and 8 job hours in all. `docs/adr/index.md` left alone.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1544-f1411-registration-a-key-for-the-scheme-at-periodic-faces.md 17027
- docs/adr/1394-f1322-registration-gradient-schemes-on-the-coupled-faces-of-a-sliding-sector.md 27252
- docs/adr/1302-f1252-registration-k-and-omega-with-the-true-seams-at-the-new-level.md 15720
