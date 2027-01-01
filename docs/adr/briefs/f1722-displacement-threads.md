# Brief: F-1722, the displacement solve does not lose with threads

Branch: f1722-displacement-threads
Items: F-1722
ADR: 1787
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; -; -; -; 26513

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The solve of the mesh displacement is never slower on several threads than on one, with the same bits.

1. Measure first: assembly, preconditioner, sweeps, product, vector loops and gradient at 1, 2 and 4 threads; and one solve per motion against a solve in every step.
2. Keep the matrix and the preconditioner over the passes and the steps. If the measurement shows that the set-up costs nothing, drop this and say so.
3. Choose serial or parallel once per solve.
4. The limits of 2 and 3 are registered after 1 and before their run.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1679-f1594-registration-the-moving-compressible-step-on-several-threads.md 10000
