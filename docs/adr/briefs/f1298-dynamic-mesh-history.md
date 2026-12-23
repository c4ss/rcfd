# Brief: F-1298 (lead, 2026-12-22)

Branch: f1298-dynamic-mesh-history
Items: F-1298
ADR: 1363
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal Meet the acceptance of your follow-up, with one more clause that I add as lead (the item is not on main yet): a flap that only comes to rest must not be summarised as spin_up. Find out by reading why the rule of ADR 1260 fires there. If its registered rule has to change, keep every outcome that existing tests and existing runs get, register the new rule before code with the F-1084 flap as one case and a real spin-up as the other, and say what changes for users. If it cannot be told apart from the history alone, record both facts in the summary instead of guessing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, ADR 1258, 1260 and 1362.

## Task

The lead's words of 2026-12-22, filed by the agent:

- Next, write only: F-1298 "A run on a dynamic mesh records the history and the outcome of its motions", deps F-1072 and F-1084, ADR 1363, branch and worktree f1298-dynamic-mesh-history off your tip.
- A case without a solved motion keeps its files byte for byte. Order: brief filed with my words, registration alone before code, then code, tests with negative controls, mutation patches. No edits of existing tests or goldens; exact text of any you would need to me. I give the build word. No push.

The acceptance of the follow-up, from `docs/roadmap/proposals/1362-F-1084.json`:

> Every limit not stated here is registered in the ADR before the run. A run with dynamic_mesh.region_motion, prescribed or solved rotation, rigid or smoothed mesh, explicit or strong coupling, writes results/motions/<name>.csv and summary.json with the columns and rules of ADR 1260, and read_metrics returns the summary; coupling_iterations and coupling_residual_nm are those of the run's coupling records. For the sprung flap of ADR 1362 the recorded history equals the one its test makes, row by row to round-off, and the summary has runaway at 0.7 times the slope of the moment and not at 1.3 times. A solved translation is recorded with its own units or refused by name in the registration. Flow, mesh and motion keep their bits; a run without a motion writes exactly the files it wrote before; the files that a dynamic-mesh run with a motion gains are named.

The standing rules are those of `docs/adr/briefs/f1271-wall-velocity-consumers.md` ([that brief](f1271-wall-velocity-consumers.md)), section Task. Scratch folder:
`E:/projects/cfd/w49i-work/f1298-dynamic-mesh-history-scratch`.
