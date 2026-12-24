# Brief: F-1081 (lead, 2026-12-24)

Branch: f1081-diagnostics-ts
Items: F-1081
ADR: 1480
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 1; 1; 190052

The lead gave this work in a message, not as a file; the agent filed it here. The lead's words stand under "Task"; the size line and the reading list are the agent's, in the form of [the briefs](README.md).

## Goal

/goal `validate_case` warns, with the time step that meets the limit, when a solved motion turns too far in a step, when a connector's or the coupled frequency has too few steps per period, when an explicit coupling is unstable, and when a turning mesh is too fast for two pressure correctors; every shipped case stays silent or its message is justified.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/0941-solved-region-motion-connectors-and-setup-diagnostics-scoping-record.md 54525
- docs/adr/1274-f1067-registration-sub-iterated-coupling-of-a-solved-rotation.md 31607
- docs/adr/1319-f1077-registration-motion-diagnostics-in-validate-case.md 24537
- docs/adr/1455-f1276-registration-the-limit-of-two-pressure-correctors.md 23751
- crates/rcfd-api/src/validate_case/motion_checks.rs 17916
- crates/rcfd-api/src/rotor_rules.rs 16099
- crates/rcfd-fv/src/potential.rs 5578

## Task

> F-1081, ADR 1480: "Diagnostics TS: time step against rotation per step, connector and coupled frequencies, ..."; read the whole entry, notes and dependencies in docs/roadmap.json (say which open points of partial dependencies touch you) and any earlier work (git log --all --grep F-1081). New facts that belong in it: F-1276 (ADR 1455, in batch 20): two pressure correctors on a turning pair stay bounded with Euler up to a Courant number of about 7 and grow at 7.5; BDF2 with central convection grows from about 0.3 to 0.5 whatever the correctors (F-1380, ADR 1471, being looked into on f1380-bdf2-central-growth: no diagnostic for that one before its result). Do not repeat what SV301 already says. Every shipped case must stay silent or its message be justified one by one. Rules: brief and registration committed alone first; reading list under 194023 bytes; no edit of an existing test, golden or mutation patch that is on origin/main (pinned lists of diagnostics codes are such tests: if one needs a new entry, prepare the edit and ask, do not make it); additive inventory rows allowed; all patches checked at the end; at least two mutations; proposal JSON; hand-back with tip and what is not proven. New branch f1081-diagnostics-ts in a new worktree from lead-batch20-1223 (if the name exists, add -2), own CARGO_TARGET_DIR, at most 1 build job and 2 test threads, one cargo command at a time. No push.
