# Brief: F-1260 (lead, 2026-12-22)

Branch: f1260-turbulent-wall-load
Items: F-1260
ADR: 1351
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal Read the item's full acceptance in docs/roadmap.json and meet it: MovingMesh::load takes the solver's face viscosity when one is set, as SlidingJoin::load does, and the recorded load of a six-DOF body and of a solved motion with k-omega SST equals the moment and force the acceptance names. Say in the ADR how it meets F-1271's wall-velocity option, and which existing results change: laminar runs must keep their bits. If runs with SST and a moving wall change by default, state exactly which and why, and take the way the acceptance prescribes; if it prescribes none, make it an opt-in.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

The lead's words of 2026-12-22, filed by the agent:

- Next item: F-1260 "The fluid load of a moving wall with the turbulent wall shear", ADR 1351, new branch and worktree f1260-turbulent-wall-load off be2bcb4f1 (batch 13; it holds your F-1271 and F-1048's case keys).
- Order: brief filed with my words, registration committed alone before any code, then code, tests with at least one negative control, mutation patches. WRITE ONLY: do not compile or run, the machine is full; I give the build word. No edits of existing tests, goldens or baseline_hashes; name any you would need. No push. Standing rules as before. Your F-1278 still waits for the maintainer; leave it untouched.

The standing rules are those of `docs/adr/briefs/f1271-wall-velocity-consumers.md` ([that brief](f1271-wall-velocity-consumers.md)), section Task. Scratch folder:
`E:/projects/cfd/w49i-work/f1260-turbulent-wall-load-scratch`.
