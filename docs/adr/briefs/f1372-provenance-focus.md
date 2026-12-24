# Brief: F-1372 (lead, 2026-12-24)

Branch: f1372-provenance-focus
Items: F-1372
ADR: 1463
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 1; 0; 132288

The lead gave this work in a message; the agent filed it here, word for word but for the lead's remarks on another item, because no brief file was issued. The lead gave no size: it is the agent's, and its last value is the sum of the reading list.

## Goal

/goal F-1372, ADR 1463: "A focused provenance button of the runs view keeps the focus".

Seen in CI 51486113861 (second attempt, ubuntu, Xeon 6975P-C): apps/studio-web/tests/e2e/provenance.spec.ts:252, press() at line 60: target.focus(), then toBeFocused fails 14 times over 5 s with "inactive" on the button "Provenance of lid_drag" of aside.rv-run. The first attempt and other runs passed. Batch 20 at that commit (0f0881cba) had changed no Studio source, so it is an older race: probably the panel is drawn again (or the element replaced) after the focus was set. Find out by a test that forces the order. If a person can lose the focus that way, it is a real fault: fix the app, not the test. If it is only the test's race, say so and give the edit of the existing test as a question for the maintainer.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/0845-f1000-registration-escape-until-focus.md 13759 (lines 1 to 160 only)
- docs/adr/0871-f1004-registration-kk3-escape-with-the-focus-lost.md 10418 (lines 1 to 120 only)
- apps/studio-web/tests/e2e/provenance.spec.ts 25617
- apps/studio-web/src/renderer/provenance/registry.ts 16150
- apps/studio-web/src/renderer/provenance/Provenance.tsx 22079
- apps/studio-web/tests/unit/provenance-focus-f1000.spec.ts 5560
- apps/studio-web/tests/e2e/provenance-gap-f1000.spec.ts 4803
- apps/studio-web/tests/e2e/provenance-unfocused-f1004.spec.ts 4845
- apps/studio-web/src/renderer/settings/KeyRow.tsx 13018

## Task

Same rules as before (docs/process/agent-rules.md, current version); new branch f1372-provenance-focus from the then current lead-batch20-1223, own worktree and node_modules; gate branches of the agent's own, deleted afterwards; no other push. At most 2 build jobs locally. Hand-back with tip and what is not proven.
