# Brief: F-1294 (lead, 2026-12-22)

Branch: f1294-check-root
Items: F-1294
ADR: 1358
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 0; 0; 0; 16039

The lead gave this work in a message; the agent filed the part on F-1294 here, word for word, because no brief file was issued. The lead gave neither a size nor a goal line: both are the agent's, and the size's last value is the sum of the reading list.

## Goal

/goal rcfd check --root confines the same file keys as rcfd run --root, with the same text at the same key, no command takes --root and ignores it, and every output without --root keeps its bytes.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

## Task

(1) Next item, small: F-1294 "Plain rcfd check uses --root or refuses it", phase 8, deps F-1274, ADR 1358, branch f1294-check-root off 611b77117. A flag that promises confinement and is ignored without a word is worse than none. Prefer using it: rcfd check --root confines the same file keys as rcfd run --root and refuses at the same key with the same text; if a form of check cannot do that, it refuses the flag by name. Look for every other subcommand that accepts --root and ignores it, list them in the registration and treat them alike. Without --root every output keeps its bytes. CLI help: additive lines only; any other edit of an existing test or golden comes to me as exact text.
Order: brief filed with my words, registration alone before code, then code, tests with a negative control, a mutation patch. WRITE ONLY; I give the build word. One target folder per source tree.
