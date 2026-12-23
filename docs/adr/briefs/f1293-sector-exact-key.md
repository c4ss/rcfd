# Brief: F-1293 (lead, 2026-12-22)

Branch: f1293-sector-exact-key
Items: F-1293
ADR: 1357
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 0; 0; 0; 55295

The lead gave this work in a message; the agent filed the part on F-1293 and the decision it rests on here, word for word, because no brief file was issued. The lead gave no goal line and no size: the goal is the item's title and the lead's two additions put in that form, and the Size (lead) line is the
agent's, its last value the sum of the reading list.

## Goal

A case key for the coupled faces of a sliding sector that equal the annulus's, to the follow-up in docs/roadmap/proposals/1350-F-1284.json; its combination with the carried interface defect measured and allowed with its number or refused by name; sector against annulus on a second mesh or Reynolds number.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1350-f1284-registration-the-velocity-excess-of-a-sector-at-the-interface-seam.md 18420
- docs/adr/1327-f1257-registration-case-key-of-the-kept-interface-flux.md 17858

## Task

The question on the default is a lead decision by the standing instruction, your recommendation: the default stays, the case key comes first, and the ADR says that the evidence is one mesh and one Reynolds number.

Next: F-1293 "A case key for the coupled faces of a sliding sector that equal the annulus's", phase 9, deps F-1284, ADR 1357, branch and worktree f1293-sector-exact-key off a63f5b0ab, with the acceptance of your follow-up. Two additions of mine:

- State and check what happens together with F-1289's key (carry_interface_defect, branch f1289-carry-defect-key 7e982b32a, agent a544b8d9b8a3d6abd): you found the carried defect makes a sector's excess 2.6 times larger while the wrap pairs get none. Register the combination, measure it, and either allow it with its number or refuse it by name.
- One accuracy check on a second mesh or Reynolds number, sector against annulus, so that the claim does not rest on one set-up.

Additive golden rows of the flow schema and an additive inventory row are pre-approved; any other edit of an existing test comes to me as exact text. Order: brief filed with my words, registration alone before code, then code, tests, mutation patches. WRITE ONLY; I give the build word. One target folder per source tree.
