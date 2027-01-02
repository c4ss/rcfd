# Brief: F-1850, heat and steady runs on joined ends (lead, 2027-01-02)

Branch: f1850-heat-across-joined-ends
Items: F-1850
ADR: 1906
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-02
Size (lead): not given; not given; not given; not given; 31513

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

/goal F-1850: a steady run on joined ends at constant density says when its heat balance does not close, and can take the cell across in the matrix.

## Reading list

- crates/rcfd-fv/src/scalar.rs 9000
- crates/rcfd-fv/src/energy.rs 6000
- docs/process/agent-rules.md 16513

## Task

> Steady runs on joined ends at constant density take the cell across from the last iterate for temperature, scalars, k and omega, and res_T says settled with much of the heat missing. First a rule of thumb, checked by a run. Then: the cell across in the matrix for steady runs, behind a key, off by default, with a count of the tests that would move; and a warning at the end that judges the heat balance (walls and sources against the heat taken out), with its limit fixed beforehand, in place of trusting res_T. The part of the slowness that comes from relaxation stays; the docs give the rule and advise energy.relax near 1 on joined ends, if that is stable.
