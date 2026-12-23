# Brief: F-1266 (lead, 2026-12-22)

Branch: f1266-h-slit-quality
Items: F-1266
ADR: 1365
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal The default passage with every key of mesh.fan at its default comes to a maximum skewness of at most 4 and a non-orthogonality of at most 70 degrees behind an opt-in key, or what the acceptance gives as the other way out.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json` (on main; this branch's copy does not hold it yet).

## Task, in the lead's words

> Next: F-1266 "Quality of the default h_slit axial fan mesh: skewness 7.57 against the limit of 4", ADR 1365, branch and worktree f1266-h-slit-quality off lead-batch14-1222 (6cd356cb3). It serves the project's main goal, a 120 mm axial computer fan, so the default passage matters most.
>
> /goal Read the item's full acceptance in docs/roadmap.json and meet it: the default passage with every key of mesh.fan at its default comes to a maximum skewness of at most 4 and a non-orthogonality of at most 70 degrees behind an opt-in key, or what the acceptance gives as the other way out. First find out where the bad cells are and why (leading and trailing edge of the slit, tip gap, periodic side) from the generator's formulas, before choosing a remedy; say which remedies you rejected and why. Default bits stay (baseline_hashes unchanged). Watch the smallest cell and the wall distance: quality bought with a much smaller time step or a lost boundary layer is no gain, so register both as rows.
>
> Clean-room: open literature only, no vendor meshes or documents. Order: brief filed with my words, registration alone before code, then code, tests with negative controls, mutation patches. No edits of existing tests; exact text to me if needed. New case key: additive rows are pre-approved. The machine is full: reading and writing only; for the diagnosis you may use an existing release rcfd of batch 13 or 14 if you find one, no build until my word. No push.
