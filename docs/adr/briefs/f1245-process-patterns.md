# Brief: F-1245 (lead, 2026-12-24)

Branch: f1245-process-patterns
Items: F-1245
ADR: 1488
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 156372

The lead gave this work as a message, not as a file; the agent filed it here. The lead's words stand under "Task". The reading list is the agent's, in the form of [the briefs](README.md).

## Goal

/goal The process scripts read lowercase item names of any length, and a script recounts the Studio inventory from its rows after a merge.

## Reading list

- docs/process/agent-rules.md 14341
- AGENTS.md 1698
- scripts/push_main.py 76960
- scripts/adr_test_index.py 40636
- apps/studio-web/tests/support/capabilities.ts 22737

## Task

> F-1245, ADR 1488: "Lowercase f<digits> branch and file-name patterns of the process scripts match item numbers of ..."; read the whole entry, notes and dependencies in docs/roadmap.json and any earlier work (git log --all --grep F-1245). One more finding for the same scripts, include it if it fits: when two branches each add one case key and git merges both without a text conflict, the counts in apps/studio-web/capabilities/inventory.json and docs/studio-coverage.md are too small by one (seen today with F-1217 and F-1280; 0e824fa76 repaired it by hand); a script in scripts/ that recounts from the rows, with a test, would end that. Rules: brief and registration alone first; no edit of an existing test, golden or mutation patch that is on origin/main (prepare and ask instead); all patches checked; at least two mutations; proposal JSON; hand-back with tip and what is not proven. New branch f1245-process-patterns in a new worktree from lead-batch20-1223 (if the name exists, add -2). No push.
