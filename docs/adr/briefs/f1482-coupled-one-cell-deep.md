# Brief: F-1482, the coupled solver on a mesh one cell deep (lead, 2026-12-27)

Branch: f1482-coupled-one-cell
Items: F-1482
ADR: 1608
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 96000

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

> The closed box of one row of cells of ADR 1583, without skewness, on which solver.algorithm = coupled diverges at its default linear tolerance of 1e-3 and converges at 1e-10, settles at the default settings, or the set-up refuses or warns of it in one message that names the setting to change. The cause is named and shown by a control that removes only it. Cases that converge today keep their bits.

The bits of cases that converge today are the hard limit, so a changed default is out; a repair that acts only where the linear solve has not reduced enough, or a warning, is in. No edit of existing tests or goldens; hosted runs only, at most two at once.

## Reading list

- docs/process/agent-rules.md 17000
- docs/adr/1583-f1447-registration-the-wall-shear-of-skewed-wall-cells.md 17000
- crates/rcfd-fv/src/coupled.rs 62000
