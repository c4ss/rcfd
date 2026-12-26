# ADR 1545: F-1239 registration: a following panel's read of its store is its own

Status: **REGISTERED 2026-12-25, written before any code and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's task of 2026-12-25 (given as text: name the cause of the unsteady test `canvas-f1151.spec.ts:193`) and under [the rules](../process/agent-rules.md), version 8. It follows ADR 1053 (F-1151) and ADR 1049 (F-1148). Base: main at bd9fc6036.

Size (agent): done; 0; 0; 1; 400000

## What was read

The test failed twice in CI on Ubuntu, in two different ways. Both traces were read.

**Failure A** (main, run 51735750557, line 341, `[true, false]`). The mesh grid was not lost: the test's own line says that no sample after the choices failed to show them, in either panel. What was false is `c.live`: the run had ended (800 of 800 snapshots) before the choices in panel 1 were made. One click, on "Fixed colour range" in panel 0, took 22.6 s of a run of about 28 s. Playwright finds the button once and tries that same element again until it is shown and still. The panel swaps its two views about every 305 ms (71 intervals, 171 to 607 ms), so the element is out of sight half of the time; Playwright tries every 550 to 600 ms, nearly one whole turn of 610 ms, and met the hidden half again and again. A person does not have this difficulty: they press on a place, not on an element, and a press holds the swap (F-1164). **This is the test's own race.** It is not changed here; the proposed text goes to the maintainer.

**Failure B** (pull request 384, run 51704395939, attempt 1, line 283, 60 s). Panel 1 stayed at snapshot 791 of a finished run whose last is 799, for the 60 s until the end of the test, with one view left. Panel 0, of the same run, showed 799 after 0.13 s. **This is a defect a person sees:** a finished run's panel shows a picture that is not the last, and says nothing.

## The cause of B, from the source

`useFollowedStore` (`renderer/canvas/Canvas.tsx`) names each read of the store `canvas-follow-<run>-<state>/<step>-<tick>`, and cancels by that name when it reads again or goes. `cancelLoads` cancels every waiting read of the window with the name. Two panels that follow the same run count their ticks alike, so they use the same name, and one cancels the other's read. While the run is active the other tries again 250 ms later. Once it has ended there is no next time: the panel keeps what it had.

`useStore` in `renderer/workspace/RunWorkspace.tsx` names its reads in the same way (`ws-store-<run>-…`), and the canvas can hold two `run` panels of one run. `FieldViewport` numbers its views (`field-view-<n>`) and has no such fault.

That B happened in this way is not shown by its trace, which holds no data messages. Check C4 is there for that.

## The repair

Each read of the two hooks gets a name of its own, by a counter in the module, as `FieldViewport` does. Nothing else changes: the times of the reads, what a failed read keeps, and what is drawn.

## Checks

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C1 | new e2e `canvas-follow-f1239.spec.ts`, packaged Studio and rcfd-mcp, every data request 5 s late (the tests' own delay, F-832): panel 0 follows a case, panel 1 its finished run with no snapshot named. While both first reads wait, the next run of the case is started, and panel 0 goes over to it | panel 1 shows the finished run's last snapshot, drawn | the lead's task: a new test that fails without the repair; the time to wait is no limit | as stated | none | code verification |
| C2 | C1 on the base | fails: panel 1 never holds a field view | the lead's task | as stated | none | code verification |
| C3 | the committed mutation, which gives the canvas's reads their old names | C1 fails | rule 16 | caught | none | code verification |
| C4 | hosted Ubuntu, scratch file: runs of 80 snapshots followed by six panels, 60 rounds on the base and 60 on the branch; the main process notes each open, cancel and answer of the data port | branch: no panel left behind the last snapshot 3 s after the end, and no read cancelled by another panel. Base: counts, and for each panel left behind whether its last read was cancelled by another panel | own way of measuring; 3 s is 12 periods of the store's reading (250 ms) | base: a few of 360 panels | none | code verification |
| C5 | the existing Studio tests | pass, none edited; `canvas-f1151.spec.ts:193` named if it fails at line 341 (failure A) | the lead's task | pass | none | unchanged default output |
| C6 | `npm run typecheck`; `process_report.py --check` | pass | rule 7 | pass | none | unchanged default output |

Decision: the repair is `done` if C1 to C3, C5 and C6 are met and the branch's part of C4 is met. If C4 shows no panel left behind on the base, B's cause is named from the source and from C1, and that is said. F-1239 itself stays `partial`: its other tests are not touched here.

## Not covered

- A last read that fails for another reason, a time-out for example, is still not tried again after the run's end.
- Failure A and the text of `canvas-f1151.spec.ts`.

## Addendum 1 (2026-12-25): results

All runs hosted, Ubuntu, packaged Studio.

| Check | Measured | Met |
|---|---|---|
| C1 | 3 of 3 pass on the branch (run 51746362268) | yes, on Ubuntu; both systems in the pull request |
| C2 | fails 3 of 3 on the base (same run) | yes |
| C3 | the committed patch is run by the mutations job of the pull request | see there |
| C4, branch | 60 rounds, 360 panels: 0 left behind, 0 reads cancelled by another panel (same run) | yes |
| C4, base | 60 rounds, 360 panels: 0 left behind; 11 cancels met two or more reads of the same name, all while the run went on | counts only |
| C5 | run by the checks of the pull request | see there |
| C6 | typecheck passes; `process_report.py --check` names only `docs/adr/index.md` as not current, which the lead writes | yes, but for that |

**The estimate of C4 was wrong.** It expected a few of 360 panels left behind on the base, and there was none. A further measurement, not registered beforehand, slowed the page: 120 rounds at 2 times with six panels and 120 rounds at 4 times with four (run 51754641121, base). It gave 0 of 1200 panels left behind and 1 crossed cancel, not for an ended run. So, by the registered rule: **the cause of failure B is named from the source and from C1, not from B's trace.** One panel does cancel another's read in ordinary use (C4, base); that this happened at the end of the run in failure B was not observed.

## How often the test failed

In 257 finished Studio jobs since 2026-12-19 this test failed 13 times. Ten were at line 266 (a choice lost in a swap), all before ADR 1289 came to main, and none since. In the 217 jobs since then (109 Ubuntu, 108 Windows) it failed 3 times, all on Ubuntu: failure A once, failure B once, and once with a page that no longer answered (job 158218615380; probably the hang of F-1382, repaired since, not proven).

## Failure A: a text for the test

Two texts that press with the mouse on the place of the control failed: 4 of 15 (run 51746362268) and 17 of 40 (run 51749753759). The reason is a fault of the Studio, below. A third text finds the control in the view shown and clicks it in one task of the page. It passed **40 of 40** (run 51756955924); the choices in panel 1 were done at most 2.7 s after the first sample. The old text passed 15 of 15 on the base (run 51746362268), with up to 9.7 s, so 40 of 40 alone does not show the difference; the time does.

What the third text gives up: it does not press with a pointer, so it no longer goes through the hold of a press over a swap. This was not the subject of S1.

## Found besides: the controls move under the pointer

When "Mesh grid" is switched on, the note "Finding the face edges…" (`FieldViewport.tsx`, `.fv-tools`) comes in between that button and all the controls after it, and goes when the edges are there. The controls move by 68.7 px. A press made 100 to 170 ms later met the neighbour: "Save the view as PNG…" in place of "Fixed colour range". Without a wait 12 of 20 test runs lost a press; with 300 ms after each press, 0 of 20 (run 51749753759). The place and the width were measured; that the note is what moves them is read from the source. Not repaired here.

Existing tests, goldens and mutation patches edited: none. New F ids: none.

Size (actual): done; 0; 0; 1; about 700000

Decision by the registered rule: the repair is **done** once C3 and C5 are green in the checks of the pull request. F-1239 stays `partial`.

## Open questions for the maintainer

1. May lines 260 to 264 of `canvas-f1151.spec.ts` get the text below? Options: (a) yes; (b) leave them, and accept failure A now and then. Recommendation: (a). No limit, wait or assertion changes.

Old:

```ts
      // the shown view is the panel's first; a locator is found again at each action, so a swap between two is followed
      const shownView = page.locator(`[data-canvas-panel="${i}"] > section.fv`).first();
      await shownView.getByRole('button', { name: 'Mesh grid' }).click();
      await shownView.getByRole('button', { name: 'Fixed colour range' }).click();
      await shownView.locator(`.fv-derived-on[data-derived="${DERIVED[i]!.kind}"]`).click();
```

New:

```ts
      // each choice is made on the view shown at that moment, found and clicked in one task of the page: a locator's click
      // waits for one element, which a swap puts out of sight about half of the time; see ADR 1545, failure A
      const choose = (control: string) =>
        page.evaluate(
          (a) => {
            const buttons = [...document.querySelector(`[data-canvas-panel="${a.i}"] > section.fv`)!.querySelectorAll<HTMLElement>('.fv-tools button')];
            buttons.find((b) => (b.getAttribute('aria-label') ?? b.textContent?.trim()) === a.control)!.click();
          },
          { i, control },
        );
      await choose('Mesh grid');
      await choose('Fixed colour range');
      await choose(i === 0 ? 'Vectors' : 'Streamlines');
```

2. Shall the note "Finding the face edges…" stand after the controls, so that they keep their place? Options: (a) yes, as a small change of its own; (b) leave it. Recommendation: (a).

## For the lead: roadmap entries

> F-1239 stays `partial`; the entry is in `docs/roadmap/proposals/1545-F-1239.json`.
> `docs/adr/index.md` needs the row of ADR 1545.

## Addendum 2 (2026-12-26): both open questions answered

The maintainer said yes to both on 2026-12-26.

1. Lines 260 to 264 of `apps/studio-web/tests/e2e/canvas-f1151.spec.ts` have the new text above, word for word. No limit, wait or
   assertion changed.
2. The note "Finding the face edges…" stands after the last control of `.fv-tools` (`FieldViewport.tsx`), before the messages that
   already stood there. The controls before it should now keep their place while it comes and goes. No test measures that place, and
   it was not measured again.

Checked by the Studio jobs of the pull request that carries this addendum.
