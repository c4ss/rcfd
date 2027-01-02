# Brief: F-1794, the omega solve stops before the interior is solved (lead, 2027-01-01)

Branch: f1794-omega-rows
Items: F-1794
ADR: 1850
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): partial; 0; 0; 1; 69454

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The message gave no size: the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- crates/rcfd-turb/src/sst.rs 40798
- crates/rcfd-api/src/wall_opts.rs 9165

## Task (the lead's message, shortened)

> Register F-1794 / ADR 1850 and test it first. (a) The residual of the interior rows alone when the solve stops, in the first iterations and near the end of a run. (b) The same run with the norm taken over the free rows only (or each row divided by its diagonal): iterations to a given residual, the swing of the 20-cell bend's start, the settled result. (c) epsilon and other fixed rows with the same construction: list where the code does it (also gas solver, and the temperature at fixed cells). A settled result should not change; if it does, say how much. Any cure comes behind a key, off by default, with numbers for the question to the maintainer.

## Goal

The task, as ADR 1850 states it.
