# Brief: F-1376 (lead, 2026-12-24)

Branch: f1376-fan-sector-iteration
Items: F-1376
ADR: 1467
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 0; 33869

The lead gave this work in a message; the agent filed it here word for word, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

A steady iteration of a fan sector costs less, with the same bits.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1462-f1225-registration-one-pressure-matrix-per-step-with-periodic-faces.md 14852

## Task

F-1225 is taken in as done and merging into batch 20; very good work, also the harder reading of the base. Next item: F-1376, ADR 1467: "A fan sector's steady iteration costs less, with the same bits". The maintainer's 120 mm fan is a sector with ROTATIONAL periodic faces, k-omega SST, steady SIMPLEC in the rotating frame, and its fine meshes take many hours; your saving is not shown there. Acceptance, every other limit registered before the run: the time of one steady iteration of a small shipped fan sector and of one with at least 100 000 cells is measured by part (assembly, momentum block solve, pressure matrix and hierarchy, AMG cycles, gradients, turbulence, wall distance, monitors); what is built more than once from the same inputs, or sorted where it need not be, is shared or built by row; baseline_hashes and the fan tests keep every bit; the mean iteration on the 100 000 cell sector is at most a registered share of the base's (choose it from the measured parts before the code is written, not after), base and branch in turns on hosted runners as in F-1225. If the parts show that no saving of at least 10 percent is to be had without changing bits, say so with the table and stop: name what would help at the price of other bits as a question. F-1133 (GPU pressure solve) and F-1185 (parallel scaling) are others' items; do not do their work, but let the table show the share they could reach. New branch f1376-fan-sector-iteration in a new worktree from your tip merged with lead-batch20-1223. Rules as before; at most 2 build jobs and 2 test threads locally; gate branches of your own, deleted afterwards; hand-back with tip and what is not proven.
