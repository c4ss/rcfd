# Brief: F-1214 (lead, 2026-12-24)

Branch: f1214-overset-linear-error
Items: F-1214
ADR: 1500
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 1; 1; 157771

## Goal

/goal The part of the overset coupling that makes the error of a linear field on the planar B3 with the component translating only is named by runs that give one part at a time its exact value, with each share of E(RT) measured and E printed per class of cell.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1164-f369-registration-the-couplings-share-of-the-linear-field-error-on-b3.md 25373
- crates/rcfd-fv/src/overset.rs 116359

The base is lead-batch20-1223 at a9ab9a151.

## Task, in the lead's words

> Next item: F-1214, ADR 1500: "Overset: the coupling's own error of a linear field on the planar B3 when the component only translates"; read the whole entry, its notes and those of F-369 in docs/roadmap.json, ADRs 0264 and 1164, and any earlier work (git log --all --grep F-1214, unmerged branches too). A diagnosis on small planar cases: each part of the coupling given its exact value one at a time, each share of E(RT) measured, E printed per class of cell. Rules: brief and registration alone first; one thing switched at a time; a wrong guess stays on record; repairs opt-in, defaults keep their bits; no edit of an existing test, golden or mutation patch; a miss stays on record; all patches checked; at least two mutations; proposal JSON; hand-back with tip and what is not proven. New branch f1214-overset-linear-error in a new worktree from lead-batch20-1223 (if the name exists, add -2). The machine is at about 77 %: 1 build job, 2 test threads; wait only for your own processes. No push.

## Standing limits

No edit of an existing test, golden or hash table; no push, no merge into main, no commit trailers.
