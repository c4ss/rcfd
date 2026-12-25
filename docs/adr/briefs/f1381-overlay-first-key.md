# Brief: F-1381 (lead, 2026-12-24)

Branch: f1381-overlay-first-key
Items: F-1381
ADR: 1472
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 1; 0; 144463

The lead gave this work in a message; the agent filed it here because no brief file was issued. The lead gave no size: it is the agent's, and its last value is the sum of the reading list.

## Goal

/goal F-1381, ADR 1472: "No overlay of the Studio loses a key pressed right after it opens". Acceptance, every other limit registered before the run: every overlay (popovers, dialogs, menus, command palette, confirmation of stop or delete, canvas panels of ADR 0803) is listed from the source with its ways of opening; for each, Escape, Tab and the key that confirms, sent in the same task as the opening and before the focus has moved, act on the overlay or are kept for it, and never act on the page behind it or on nothing; a confirmation that destroys something is never confirmed by the key that opened it; after closing, the page is not inert and the focus is back on the opener; one shared route instead of a repair per overlay where the code allows it. Forced orders as in F-1372, first shown to fail on the base where they do. No existing test, golden or mutation patch edited; additive inventory rows allowed.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1463-f1372-registration-an-escape-right-after-a-number-was-pressed.md 12471
- apps/studio-web/src/renderer/commands/PaletteHost.tsx 1655
- apps/studio-web/src/renderer/commands/CommandPalette.tsx 25945
- apps/studio-web/src/renderer/history/DecisionPanel.tsx 3020
- apps/studio-web/src/renderer/runs/RunControls.tsx 20217
- apps/studio-web/src/renderer/runs/RunExtras.tsx 19441
- apps/studio-web/src/renderer/ui/Select.tsx 2973
- apps/studio-web/src/renderer/workspace/TimePanel.tsx 27948
- apps/studio-web/src/renderer/provenance/registry.ts 16452

## Task

Rules as before (docs/process/agent-rules.md, current version), with the change of 2026-12-24: no test on the maintainer's machine, tests run hosted and in a draft pull request based on f1389-field-device-let-go.
