# Brief: F-1084 (lead, 2026-12-22)

Branch: f1084-sprung-flap
Items: F-1084
ADR: 1362
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal Read the item's full acceptance in docs/roadmap.json and meet it: the moment M(theta) from fixed-angle runs, the equilibrium angle of the sprung flap against the intersection of that curve with the spring, and the divergence speed or stiffness the acceptance names, on the smoothed dynamic mesh of ADR 0941 D10. The reference is the solver's own curve, so register a mesh and time-step check beside it, and say in the ADR that this proves consistency of the coupling, not agreement with a measurement.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, ADR 0941, 1258 and 1260 and the item's entry in `docs/roadmap.json`.

## Task

The lead's words of 2026-12-22, filed by the agent:

- Next: F-1084 "A torsionally sprung flap in a stream: equilibrium and divergence against the solver's own moment curve", ADR 1362, branch and worktree f1084-sprung-flap off be2bcb4f1 (batch 13).
- Keep the runs small enough that the registered set ends within about an hour with 2 threads; if that is impossible, tell me the estimate first. Order: brief filed with my words, registration alone before code, then code and tests with a negative control, mutation patches. Write only until my build word. No edits of existing tests, goldens or baseline_hashes. One target folder per source tree. No push.

The standing rules are those of `docs/adr/briefs/f1271-wall-velocity-consumers.md` ([that brief](f1271-wall-velocity-consumers.md)), section Task. Scratch folder:
`E:/projects/cfd/w49i-work/f1084-sprung-flap-scratch`.
