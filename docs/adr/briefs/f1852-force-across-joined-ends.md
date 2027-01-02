# Brief: F-1852, the body force across joined ends (lead, 2027-01-02)

Branch: f1852-force-across-joined-ends
Items: F-1852
ADR: 1908
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-02
Size (lead): not given; not given; not given; not given; 27690

The lead gave this work as messages; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1908](../1908-f1852-registration-the-body-force-across-joined-ends.md).

## Goal

The two joined ends of a steady periodic piece carry the same mass flow, also where the cells at the two ends differ, and a run where they do not says so.

## Reading list

- docs/adr/0071-wave33d-rotating-frame-foundation.md 23101
- docs/adr/0080-wave36a-transient-seam-body-force-pair-mean.md 16219

## Task

First a warning in the report of the run, without any change of results: the sum of the flows of a pair above 1e-3 of the flow names the key and the cell of the pressure reference. It uses one function together with the heat notice of F-1850. Then a key, off by default, that gives joined faces the mean of the pair for the force. The strongest check is that the answer does not depend on the cell of the pressure reference. Further rows: equal bricks as today, `bulk_velocity`, `simple` and `simplec`, and the `acceleration` source against the key, with the part that comes from its wall pressure treatment. Say whether the solvers in time and of a gas have the same part; cure only the steady one. Count the existing tests that a new default would change.
