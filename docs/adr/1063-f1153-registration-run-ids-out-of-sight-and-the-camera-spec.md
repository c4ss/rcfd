# ADR 1063: F-1153 registration: run ids out of sight on the Canvas, a journaled change in the reading, and the camera spec

Status: **REGISTERED 2026-12-05, written before any code of this registration and before any run of its checks.**
What was done before this text: reading (below). No check of this registration was run and no code of it is written.
Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. A further registration under F-1153
(rule 13), on the lead's instruction of 2026-12-05 after [ADR 1058](1058-f1153-registration-canvas-panels-through-the-quiet-slots.md)
came out partial. It answers the brief `docs/adr/briefs/f1153-canvas-panels-quiet-slots.md`
([the brief](briefs/f1153-canvas-panels-quiet-slots.md)) and ADR 1058's questions Q5 and Q6, both option (a), taken on
the maintainer's standing instruction of 2026-11-26 (go with the recommended option always), and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6, and G3, G17 and G22 of
`docs/studio-guardrails.md` ([the guardrails](../studio-guardrails.md)). Branch `f1153-canvas-panels-quiet-slots`; base
`e2ec9595` (`e2ec9595c`, the head of ADR 1058's work), the base of every comparison of the files this work changes.
Scratch folder `E:/projects/cfd/w49i-work/f1153-canvas-panels-quiet-slots-scratch` (`r2/` for this work).

## The item and what this registration covers

F-1153's acceptance is quoted in ADR 1058 and is unchanged. ADR 1058 addendum 2 left: E2o_a1 missed with 9 findings,
each a text the engine wrote that `canvas/` shows as it is (5 process steps' texts `run r-…: …`, 4 layouts' titles
`…: cases/<case>.toml (r-…)`); M4 was not caught (no view of the E2 set held a journaled change); B2 missed on
`canvas-f1150.spec.ts` S1 (`held [true, false]`), undiagnosed. The lead's instruction:

1. diagnose `canvas-f1150.spec.ts` against base 53edc37e and e2ec9595;
2. Q5 (a): in `canvas/`, the run id in those step texts and layout titles is said to readers only, the exact text in
   the provenance; the engine's text is unchanged;
3. Q6 (a): a view holding a journaled change is added to the reading, so that a change line is drawn and E2o reaches
   it; M4 is run again with its one named catcher;
4. E2o_a1's check with its limit unchanged, every existing canvas spec (15 files) and the named unit specs.

The whole-page E2 still waits for F-1152 (ADR 1058 Q1 (a)); it is not run here.

## What was read

ADR 1058 whole with its addenda and amendments; the lead's instruction; `canvas/Canvas.tsx`, `canvas/model.ts`,
`ui/slots.tsx`, `ui/Quiet.tsx` (whole, in ADR 1058's work); the readers of what this changes: `canvas-f977.spec.ts`,
`packaged-solid-run-f1003.spec.ts` and `structural-run-f990.spec.ts` (the title by `textContent`, `startsWith`),
`canvas-f978.spec.ts` (the step's text as `li > button`'s `textContent`, strict, and the journal helper `edit`),
`export-view-f996.spec.ts` (`:scope > button`'s `textContent`, `:scope > p.cv-change`, `:scope > p.cv-step-fact`),
`canvas-f979.spec.ts` (`edit_case` with `read_project_file`'s hash, and the setting panel's change line); the head of
`canvas-f1150.spec.ts` (its S1, E1 to E3); ADR 1058's readings `run-a1/quiet.json` (the 9 texts). Bytes read: about
60 000. No source outside the repository; the design follows from G22 Layer 1 and the code read.

## Design

**R1, run ids to readers only** (`canvas/model.ts`, `canvas/Canvas.tsx`). `runIdParts(text)` (pure) splits a text into
parts `{ text, hidden }`: a run id (`r-` eight digits `T` six digits `-` four hex digits, the form of every run id of the
project), with the parentheses round it when it stands in them and the one space before those, is a hidden part;
the rest are shown parts; the parts joined are the text unchanged. The process step's text in its pick button and the
canvas title (`h2.cv-title`) render each shown part as it is (the title's through `SlotLabel`) and each hidden part in
`Quiet` (`sr-only`, which the reader treats as not shown), so their `textContent` is unchanged. Where a text holds a
run id, its exact text is in a `SlotProvenance` (a collapsed `details`, one click away, G17): after the title, a sibling
of the `h2` (`data-title`), and in the step after the pick button (`data-text`), not a `button`, so the pick button stays
the step's one direct-child button. Panel titles are not changed.

**R2, a journaled change in the reading** (new spec `tests/e2e/quiet-f1153-r2.spec.ts`). The seven views of ADR 1058
in the same order, then an eighth, `v4-changed`: `edit_case` of `cases/cavity-re100.toml` `physics.nu` to 0.005 with a
reason (the hash from `read_project_file`, as `canvas-f978.spec.ts` has it), then `show_view` of a setting panel and a
mesh panel of that case, read once its change line is drawn (a `.cv-change[data-who="edit_case"]` in the setting
panel). Each view is read masked by ADR 1058 amendment 1's `maskForeign()` and judged by `judgeWide`, as E2o_a1.

## Checks (rule 14)

Unit: `npx playwright test tests/unit/quiet-f1153-r2.spec.ts --project=unit`. E2e after `npm run build` and `npm run
package:dir` of the code commit: `npx playwright test tests/e2e/quiet-f1153-r2.spec.ts --project=electron` with
`RCFD_F1153_OUT` set to the scratch folder's `r2/run`, once; its readings asserted in one last test, a soft assertion
each. A missed limit is held as `*_known_miss` with its limit intact (rule 2).

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| D0 | `canvas-f1150.spec.ts`, the whole file, 3 runs on base 53edc37e and 3 on e2ec9595, each from its own `git archive` copy with a fresh `npm ci`, `npm run build` and `npm run package:dir`, run one after another, never two at once; a run passes if the file exits 0 | rule: at least 1 of 3 failing on e2ec9595 and 0 of 3 on the base: the cause is in this work (find it, fix it in `canvas/` or `field/`, and its check is registered by an amendment); at least 1 of 3 failing on both: not this work's (recorded, that part stops); 0 of 3 failing on e2ec9595: not reproduced (recorded with ADR 1058's miss) | the lead's instruction of 2026-12-05 | not reproduced or both | — | unchanged default output |
| U5 | c1, c1w: `runIdParts` on `run r-20261028T152641-f8c2: none to queued` (shown `run `, `: none to queued`; hidden `r-20261028T152641-f8c2`), on `Heat transfer: cases/heated-cavity-ra1e4.toml (r-20261028T152641-3900)` (shown `Heat transfer: cases/heated-cavity-ra1e4.toml`; hidden ` (r-20261028T152641-3900)`), on `Cavity` (one shown part); the parts joined equal the text for those and the 9 texts of ADR 1058's E2o_a1; `longNumbers` of each of the 9 texts' shown parts is empty | as stated; 0 | F-1153's acceptance; ADR 1058 E2o_a1 | holds | exact | code verification |
| U6 | c2, c3 static: `Canvas.tsx` calls `runIdParts(` at least twice (title and step), renders `<Quiet` and `<SlotProvenance`; ADR 1058's U3 unchanged passes | as stated; pass | F-1153's acceptance (c3); ADR 1058 U3 | holds | exact | code verification |
| E2o_r2 | c1, c1w on what `canvas/` and `field/` draw: the seven views of ADR 1058 and `v4-changed`, read masked (`maskForeign`) by `judgeWide`; guard: the mask set at least 1 element in `v1-seven-kinds` and its masked reading differs from the whole one, and `v4-changed`'s setting panel holds a `.cv-change[data-who="edit_case"]` | 0 findings; guard holds | F-1153's acceptance; ADR 1058 E2o_a1 (limit unchanged) | 0 | exact | code verification |
| E7 | c2, provenance: in `v2-live-forms`, each step whose text holds a run id has a `details.gl-audit` with `data-text` equal to the step's text from `read_view` `process`; in each layout view whose title holds a run id, a `details.gl-audit[data-title]` equal to the title (`h2.cv-title`'s `textContent`); the step's pick button's `textContent` is `<phase> <text>` | all equal | F-1153's acceptance (Q5 (a): the exact text in the provenance) | holds | exact | code verification |
| B3 | c4, c5: unit `quiet-f1153`, `quiet-f1153-r2` and ADR 1058's B2 unit list; e2e every `canvas-*.spec.ts` (15 files), `export-view-f980`, `export-view-f996`, `reason-f273`, `reason-f273-a1`, `packaged-solid-run-f1003`, `structural-run-f990`; `npm run typecheck`, `npm run build`, `npm run package:dir` | pass, exit 0 | rule 2; rule 7; the lead's instruction | pass, unless D0 finds f1150 not this work's | — | unchanged default output |
| B4 | c5: `git diff --stat e2ec9595 <head>`: only `canvas/`, the new test files, this ADR, its proposal and its mutation patch; nothing in `crates/`, no existing spec | as stated | rule 3; the lead's instruction (no existing spec edits beyond X1 to X7) | holds | exact | unchanged default output |
| L4 | `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1154 docs/roadmap/proposals/1063-F-1153.json`; `python scripts/process_report.py --check` | pass (the last: only a generated file not current may fail) | rules 7, 9 | pass | exact | unchanged default output |

No crate is touched: no `cargo fmt`, `clippy` or `baseline_hashes` (B4 shows nothing in `crates/`). Order: D0 (before
any code), the code, typecheck, U5 and U6, build and package, the e2e run (E2o_r2 and E7, once), the mutations, B3, B4,
L4.

### Negative controls and mutations (rule 16)

U5's controls (texts with and without a run id) are the negative controls. Each mutation is type-checked, then run once
on a `git archive` copy of the code commit with a fresh `npm ci` (and for an e2e catcher a fresh build and package),
applied by a script that stops unless the mutated text is present before and absent after.

- **M6** (committed as `apps/studio-web/tests/unit/quiet-f1153-r2.spec.mutation.patch`): `runIdParts` marks no part
  hidden. Catcher U5 (`# expect-fail: cd apps/studio-web && npx playwright test tests/unit/quiet-f1153-r2.spec.ts
  --project=unit --grep U5`).
- **M4** (ADR 1058's, again): a canvas change line (`ChangeLine`) loses `hidden`. Catcher E2o_r2 (`v4-changed`: a
  visible `<p class="cv-change"`).
- **M7**: the step's text is rendered as the whole text again (no `Quiet`). Catcher E2o_r2 (`v2-live-forms`: a long
  number).

## Size

Size (agent): partial; 0; 3; 0; 60000

(Expected partial: D0 is expected to find `canvas-f1150` failing on both or not reproduced, which leaves B3 missing on it;
heavy runs: D0's six runs, the e2e run, M4 and M7's.)

## Decision rule

**done** for F-1153 by this registration if every check of the table is met in its registered run, D0 included (its
outcome "not this work's" or "not reproduced" leaves B3 to decide on the files it runs), and M6, M4 and M7 are each
caught by their named catcher, with no amendment of this ADR; **partial** otherwise, with the numbers. The whole-page
E2 is not part of this rule (ADR 1058 Q1 (a)).

## Not covered

- The whole-page E2 (after F-1152).
- Run ids in texts other than the canvas title and the process steps' texts (panel titles, change lines in the audit
  layer, the exported page).

## Addendum 1 (2026-12-05): results

Registration 2ef3ed33; code b2a2d4bf (R1, R2 and the specs); mutation patch bcd80bfd (M6; the head of the registered
runs). Logs and readings in the scratch folder's `r2/`. No amendment of this ADR.

| Id | Limit | Measured | Met |
|---|---|---|---|
| D0 | the registered rule | 0 of 3 runs failed on base 53edc37e and 0 of 3 on e2ec9595 (each `held [true, true]`, 1 passed, each copy's `npm ci`, build and package exit 0): not reproduced | met (outcome: not reproduced) |
| U5 | as stated; 0 | as stated; 0 | met |
| U6 | as stated; pass | as stated; ADR 1058's U3 pass | met |
| E2o_r2 | 0 findings; guard | 0 findings over the eight views; mask set in every view, every masked reading differs from the whole one; `v4-changed`'s setting panel held `edit_case`'s change line | met |
| E7 | all equal | 14 of 14 equal (5 steps' pick texts, 5 steps' `data-text`, 4 layout titles' `data-title`) | met |
| B3 | pass, exit 0 | typecheck, build, package exit 0; unit 120 passed, 1 skipped (ADR 1056's U4_known_miss); e2e 21 files, 47 passed, 12 skipped (the ignored records of `canvas-f1146`, `canvas-f979`, `canvas-f986`, `canvas-f986-a1`, `reason-f273`, skipped in ADR 1058's B2 run too), 0 failed; `canvas-f1150` passed (`held [true, true]`) | met |
| B4 | as stated | `git diff --stat e2ec9595 <head>`: `canvas/Canvas.tsx`, `canvas/model.ts`, the two new specs, the patch, this ADR (and this proposal); nothing in `crates/`, no existing spec | met |
| L4 | pass | `docs_site` 2 passed; `roadmap_proposals.py check --start 1154`: F-1153 todo to done; `process_report.py --check`: only `docs/adr/index.md` not current | met |

Mutations, each type-checked and run on a `git archive` copy of b2a2d4bf with a fresh `npm ci` (M4 and M7 with a fresh
build and package, one copy): **M6** caught by U5 (applied from the committed patch); **M4** caught by E2o_r2
(`v4-changed`: a visible `<p class="cv-change" data-who="edit_case"`, and its `pid`); **M7** caught by E2o_r2
(`v2-live-forms`: the 5 step texts as long numbers). ADR 1058's M4, not caught there, is caught here.

Deviation: the code was written while D0 ran (its six runs used `git archive` copies of the two fixed commits, so the
code could not reach them); nothing of it was committed, built or run before D0 had finished.

The whole-page E2 of ADR 1058 is still to be run after F-1152 is merged (ADR 1058 Q1 (a)); it is not part of this rule.

Size (actual): done; 0; 9 (D0's six runs, the e2e run, M4 and M7's, B3's e2e); 0; 70000.

**Decision by the registered rule: done.** Every check met with no amendment, D0 "not reproduced", and M6, M4 and M7
each caught by its named catcher.

## For the lead: roadmap entries

> Status of F-1153: done.

> ADR 1063, 2026-12-05, done: run ids in the canvas title and process steps are said to readers only with the exact text in the provenance; what canvas/ and field/ draw holds the widened quiet invariant with 0 findings over the seven views and a view holding a journaled change; M4, M6 and M7 caught; canvas-f1150's S1 miss of ADR 1058 not reproduced (0 of 3 failures at base and head); the whole-page E2 follows F-1152.

> Follow-ups: none.
