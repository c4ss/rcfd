# Brief: F-1485, the coupled solver holds the mass balance on meshes one cell deep (lead, 2026-12-27)

Branch: f1485-hold-mass-balance
Items: F-1485
ADR: 1613
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 78000

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

> New registration before any new run, which says openly that it starts from commit 0161f4665 and from numbers already seen. The premise that was wrong (no solve is at fault in fluid at rest) is replaced by a check on the outcome: every case that settles today keeps every bit; every case that does not settle today may change, and must then settle or say that it did not. New cases not yet seen decide it, not only the ones already read: other viscosities, aspect ratios, row counts, a stretched mesh, the three boxes B4 did not reach, one with turbulence. C3 (nu 100, one side moving, 3.9e-3 off with no word) is part of the acceptance: it either reaches its solution or is reported, since a wrong answer without a word is worse than a divergence.

## Reading list

- docs/adr/1608-f1482-registration-the-coupled-solver-on-a-mesh-one-cell-deep.md 24000
- crates/rcfd-fv/src/coupled.rs 54000
