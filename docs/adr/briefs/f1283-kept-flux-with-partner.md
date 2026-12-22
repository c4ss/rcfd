# Brief: F-1283 (lead, 2026-12-22)

Branch: f1283-kept-flux-with-partner
Items: F-1283
ADR: 1342
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 0; 0; 0; 74496

The lead gave this work in a message; the agent filed it here, word for word, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Goal

/goal The combination is either shown to work at registered limits, or its fault is recorded with its cause.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1292-f1251-registration-sliding-step-keeps-the-interface-flux-at-rest.md 19028
- docs/adr/1327-f1257-registration-case-key-of-the-kept-interface-flux.md 17858
- docs/adr/1332-f1279-registration-the-periodic-partner-key-with-bdf2-a-dynamic-mesh-and-the-implicit-coupling.md 21571

## Task

Next: the untested combination you found, as F-1283, ADR 1342, new worktree and branch f1283-kept-flux-with-partner off 744161af5: a sliding sector with solver.periodic_partner = "implicit" and mesh.sliding.keep_interface_flux = true, with euler and with bdf2. Propose title, deps (F-1257, F-1279) and acceptance text yourself. At the least: the case file equals the library run bit for bit; a rotor at rest equals the same sector without [mesh.sliding]; the turning sector equals the full annulus within a limit you register, with the settings of ADR 1332 for that comparison; a negative control for each of the two keys. Read ADRs 1292, 1327 and 1332 first, and register limits and mutations before any run. If a fault shows, record it and amend before you fix it.
Write registration and tests only and do not compile until I send word.
