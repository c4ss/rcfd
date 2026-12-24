# ADR 1451: F-1367 registration: the Studio says that a run diverged

Status: **REGISTERED 2026-12-24, written before any code of F-1367 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1367-studio-says-diverged.md) (`docs/adr/briefs/f1367-studio-says-diverged.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1367-studio-says-diverged` at b8d306c9f (lead-batch20-1223, which holds F-1357), scratch folder `E:/projects/cfd/w49i-work/f1367-scratch`.

Size (agent): done; 0; 1; 0; 250000

## The acceptance, by clause

(a) The sentence beside the pictogram says that the run diverged and gives the message of the engine, for a session. (b) From the brief: the same wherever the Studio shows the end of a run. (c) A run that ended well keeps its words and looks. (d) Existing tests, goldens and patches are not changed. (e) At least one mutation. (f) A real diverged run in the packaged app, with a screenshot.

## What was read

The Studio shows the end of two kinds of run.

1. **A session of the service** (`run.status`: `failed`, `error`, `diverged: true`): the plots and their state line (`plots/`, `dev/PlotsDev.tsx`), the facts of the settings page, and the words that say what an action would lose. All say `failed`. The state line has the message; the sentences of the plots have not.
2. **A run of a project** (`run_status`). The runner's state is `failed` and its reason is `the solver ended in state 'diverged' (exit 6): <message> (log: <path>)`. The solver's own finish event has `state: diverged` and the message as `reason`. The runs table cuts the reason after one line, which can end before the message; the home table, the canvas table, the list and the bands of the workspace say only "Failed".

## Design

No new pictogram, state, colour or filter: a diverged run is a failed run, with the broken cross and the word Failed (DESIGN.md: failure red never without the word). What is added is a second word and the message. A failure is an exception, so its words are visible (G22).

**D1, a session.** A failed session's sentence gets the reason after a colon, and `diverged` in the place of `failed` when `diverged` is true: "No residuals: session s1 diverged before it recorded any: <message>." Without `error` the sentence is as before. The state line says "Failed · diverged" and keeps the message beside it. A plot that has lines gets no second note: the state line above it says it. The settings facts say "failed, diverged: <message>", the loss words "failed, diverged".

**D2, a run of a project** diverged when its state is `failed` and its finish event says `diverged`. The note in the runs table and the text under "Why it ended" are "Diverged: <message>", the message being that of the finish event. The runner's full reason stays in the history below and in Log and events. The state mark there stays "Failed", for the note beside it says the rest.

**D3, where no note stands beside the mark** (home, canvas table, workspace list, band ends) the mark says "Failed, diverged" ("failed, diverged · it 10" on a band) and the message is the tooltip; on a band also the accessible description. "Before it failed" in the time panel becomes "before it diverged".

**D4.** Without a finish event of `diverged`, or with a state other than `failed`, every text is as before.

**Not here**: lists that have the state word only (`session.list`, `list_runs` in the command palette): the engine does not tell them that a run diverged. The drawing of the plots (`linePlot.ts`, F-1364). The engine.

## Checks

"Well" is every end but a divergence that has a finished, converged, stopped or cancelled state.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| W1 | a | unit: words of a diverged session, with residuals or not, feed ready or unavailable; of a failed one with and without `error` | the sentence says diverged only when `diverged` is true, and has the message whenever there is one; without `error` the text of b8d306c9f | acceptance, D1 | as stated | exact | code verification |
| W2 | b | unit: note, mark, band label, settings facts and loss words of a diverged run and of a failed one | as D1 to D3; no log path and no "exit 6" in the note | D2, D3 | as stated | exact | code verification |
| W3 | c | unit: the functions of `plots/words.ts`, `runs/model.ts`, `workspace/model.ts` and `loss.ts` against those of b8d306c9f, for every state with and without reason, finish, `converged`, step 0 and later, `diverged` absent | 0 differences | D4 | 0 | exact | unchanged default output |
| P1 | a, f | the packaged app and a real `rcfd serve`: a cavity whose Courant guard trips, by `run.start`, once with lines and once at step 1 | the state line has "Failed · diverged" and the message of `run.status`, and a plot without lines has D1's sentence; screenshot | acceptance | as stated | exact | code verification |
| P2 | b, f | the packaged app and the runner: the same case as a run of a project; home, runs table, selected run, workspace | D2 and D3 at each place, the message that of `events.jsonl`; no text runs out of its box (scroll width at most client width + 1 px, but for the note's one-line cut); screenshots | brief | as stated | 1 px of rounding | code verification |
| P3 | c | the packaged app of b8d306c9f against that of the tip, on one folder with a converged run and one session that ended well: `outerHTML` of home, runs, workspace and plots, without clock times and generated ids | equal; the base against itself must be equal too, else the member that differs is named and left out | acceptance | equal | exact | unchanged default output |
| R1 | c, d | unedited: the unit project; of e2e `plots`, `runs`, `workspace`, `word-budget`, `a11y`, `quiet-f1152`, `quiet-f1153`, `packaged-solid-run-f1003` | 0 failed; a failure is shown on the base too | rule 3 | 0 | exact | unchanged default output |
| Q | d | typecheck, `process_report.py --check`, `docs_site`, `git apply --check` of all tracked mutation patches | clean, but for generated pages | rules 7, 9 | clean | exact | code verification |

### Mutations

MA `diverged` is ignored in the session's words: W1. MB the message is left out of the session's sentence: W1. MC a project run's finish state is not looked at: W2. MD every failed run is called diverged: W2. ME a run that finished gets the note too: W2 or W3. **MA and MC are committed beside the test.**

## Decision rule

**done** when every row is met in its registered run and every mutation is caught. A miss becomes an ignored `*_known_miss` and the item is **partial**.

## Addendum 1 (2026-12-24): results

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| W1 | as registered | the sentence says diverged only with `diverged: true` and has the message whenever there is one; without `error` the old text | yes |
| W2 | as registered | so for note, mark, band and loss words; the settings facts are read in P1 | yes |
| W3 | 0 differences | 0 in 528 ends (24 of a session, 504 of a run), against a record written by the modules of b8d306c9f | yes |
| P1 | as registered | Courant guard at step 10 and at step 1: state line "Failed · diverged" and the message of `run.status`; a steady guard: D1's sentence in the plot without lines | yes, see Deviations |
| P2 | as registered | home, runs table, selected run, workspace list and band: as D2 and D3, the message that of `events.jsonl`, no text out of its box | yes |
| P3 | equal | home, runs and plots equal, and the base equal to itself; workspace equal to the base's first run. Left out, since the base differs from itself there: the drawing times, the service's port, and the place of the `style` attribute of one canvas | yes |
| R1 | 0 failed, or shown on the base | unit 584 passed, 29 skipped, 1 failed, and that one fails on the base too (below); e2e 41 passed, 4 skipped, 0 failed | yes |
| Q | clean | typecheck and `docs_site` clean; `process_report.py --check` names `docs/adr/index.md` only; all 557 tracked mutation patches apply | yes |

The failure on both: `capabilities.spec.ts` line 175, "the committed inventory is what the engine reports now". `rcfd-mcp --runner-max-cells` came with F-1359 (ADR 1439) and has no row in `apps/studio-web/capabilities/inventory.json`. It is not of this item and is left as it is.

**Mutations**: MA and MB caught by W1, MC by W2, MD and ME by W2 and W3. MA and MC are committed as `diverged-f1367.spec.mutation.patch` and `diverged-f1367.project.spec.mutation.patch`.

### Deviations

- P1 failed in its first run, by the test and not by the Studio: a transient run always records `dt` and `courant`, so neither of the two registered cases has a plot without lines. The steady case of `service_diverged_f1357.rs` was added for that sentence. No limit and no code of the Studio was changed for it.
- W3 compares a failed session without `error`: with `error` its sentence gets the reason, as D1 says.
- `plots/words.ts` takes the type `RunState` from `ui/pictogramPaths.js` and no longer from `ui/index.js`, so that a test can import the file. It is a type only.

Size (actual): done; 0; 1; 0; about 300000

**Decision: done.** Every row is met and every mutation is caught.

### Not shown

- Only the packaged app on Windows, at 1440 by 900, in the light theme.
- A run on a remote site, and a diverged run in a canvas table; the canvas uses the table of the home.
- The tooltip needs the pointer; on a band the message is also the accessible description, in the home table and the workspace list it is not. The runs table and the selected run have it as text.
- A steady run that records no monitor says "diverged before it recorded any", as a failed one said before; such a run would not have recorded any later either.

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> Proposed status of F-1367: done.

> ADR 1451, 2026-12-24, done: where the Studio shows the end of a run, it says that the run diverged and gives the message of the engine. A session of the service: the state line says Failed · diverged beside the message, and the sentence of a plot without lines, the settings facts and the words on what an action would lose say it too; the sentence of a session that failed for another reason now gives that reason. A run of a project: the note in the runs table and the reason of the selected run are "Diverged: <message>", taken from the solver's finish event, in place of the runner's sentence, which the table cut before the message; the home table, the workspace's list and its bands say "Failed, diverged" with the message as tooltip. The state stays failed, with its pictogram, colour and filter. Checked in the packaged app with real diverged runs. The pages of runs that ended well have the same HTML as before, but for timings and the port. Lists that hold only the state word (the session list, the command palette) still say failed. Five of five mutations caught.

> Follow-up `lists-say-diverged`: The engine's lists of sessions and runs tell a diverged run from a failed one. Every limit not stated here is registered in the ADR before the run. session.list and list_runs give the state word only, so the Studio's session list and command palette say failed for a run that diverged. Both answers have diverged: true for such a run and are unchanged for every other; the two lists of the Studio say it. Existing tests are not changed. At least one mutation.

> For F-1359: the inventory row of `rcfd-mcp --runner-max-cells` is missing (`npm run capabilities`); `capabilities.spec.ts` is red without it when an engine is there.
