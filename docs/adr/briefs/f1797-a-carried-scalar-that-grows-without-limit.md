# Brief: F-1797, a carried scalar that grows without limit (lead, 2027-01-01)

Branch: f1797-scalar-runaway
Items: F-1797
ADR: 1853
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 64000

The lead gave this work as a message; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1853](../1853-f1797-registration-a-carried-scalar-that-grows-without-limit.md).

## Goal

A carried scalar that grows without limit in a steady run or in time is never silent, and where a lower relaxation cures it, rcfd lowers it by itself.

## Reading list

- crates/rcfd-fv/src/scalar.rs 21000
- crates/rcfd-api/src/scalars.rs 43000

## Task

Find the cause first, on meshes of the agent's own. Then two parts, judged separately. A: the residual of every scalar in the log, and a run whose scalar grows without limit ends at once with exit code 6 and a message that names the scalar, iteration, largest value, range of boundary, start and source values, the cause in plain words and the remedy. Status file and MCP answer as well; what counts as without limit is written down first. `monitors.csv` is written while the run goes. B: the relaxation goes down by itself, is told in the log, does not change a settled result, and runs that do not grow keep every bit. Look whether temperature, species and the turbulence quantities have the same weakness. Correct the sentence in the documentation that relaxation 1 is right because the problem is linear, and say there that the residual does not show the growth.
