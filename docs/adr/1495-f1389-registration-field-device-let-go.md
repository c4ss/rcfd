# ADR 1495: F-1389 registration: a field view that has been left lets its graphics device go

Status: **REGISTERED 2026-12-24, written before any code of F-1389 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (claude-opus-5-6), a background agent of the lead. It answers the brief [f1389-field-device-let-go](briefs/f1389-field-device-let-go.md) and follows [the rules](../process/agent-rules.md), version 7. Branch f1389-field-device-let-go from f1403-stop-run-shown, d88360fe2.

Size (agent): done; 1; 2; 1; 171631

## What is known (ADR 1475, amendment 5)

A run workspace makes three WebGPU devices, one for the field view and two for plots. When it is left, all three are destroyed and their canvases unconfigured. After a collection of garbage the queues of the two plots are gone, that of the field view is not, with or without F-1382's repair. What holds it was not looked for. A destroyed device has given its memory on the card back; what stays is the page's own: the renderer, its scene and the field's arrays, for each view left, if it adds up.

## Plan

**Stage 1, the measurement** (gate branch only). In the packaged Studio, over the `tiny` bench project as in R5e:

1. The workspace and another page are changed ten times, with a collection of garbage after each. Counted after 1, 5 and 10: devices of field views and of plots not yet collected; the used heap of the page (`Runtime.getHeapUsage`).
2. After it a snapshot of the page's heap is taken, and for each field-view device still there the shortest way from a root to it is read: each object and the name of the reference. The first reference on it that belongs to the Studio or to a package it uses is the holder.

**The holder is named** if, with this one reference cut in the test's page, the device is collected. If more than one holds it, each is named.

**Stage 2, the repair**, is registered in an amendment before its code. It lets go what the page no longer shows; no view is made, drawn or thrown away at another time.

## Checks

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| V1 | stage 1 names the holder | named by the rule above | the lead | one holder | none | measurement |
| V2 | new e2e: ten changes between the workspace and another page, garbage collected | at most 1 device of a field view left; on the base more than 1, or the 1 is explained by the holder | the lead | 0 or 1 | none | code verification |
| V3 | the same test, the plots | 0 devices left, as today | ADR 1475 | 0 | none | code verification |
| V4 | the page's used heap after the changes 10 and 2, garbage collected | grows by at most 1 MB for each change | own limit | 0.1 MB | 0.9 MB | cost |
| V5 | pictures: every existing golden and picture test of the Studio's jobs on the pull request | pass, none edited | the lead | pass | none | unchanged default output |
| V6 | R5d, R5e and R5f of F-1382, with the repair | pass unchanged | ADR 1475 | pass | none | code verification |
| V7 | the committed mutation that takes the repair away | V2 fails | rules | caught | none | code verification |
| V8 | `npm run typecheck`; the Studio's jobs of ci.yml | pass; known failures (ADR 1475, addendum 3) named if they come | rules | pass | none | unchanged default output |

Decision: `done` if V1 to V8 are met; else `partial` with the misses named.

**Left open:** the same on a real graphics card under Windows. The hosted machines have none.

## Amendment 1 (2026-12-24, after stage 1, hosted run 51598669952, before any code)

Ten changes between the workspace and another page, 31 devices made, garbage collected after each:

| After change | Field-view devices left | Plot devices left | Used heap, MB |
|---|---|---|---|
| 1 | 0 | 0 | 14.9 |
| 2 | 1 | 0 | 16.0 |
| 5 | 1 | 0 | 17.3 |
| 10 | 1 | 0 | 18.3 |

**It does not add up: at most one is left, on the base too.** The acceptance (at most one) is met without a repair.

**The holder.** The shortest way from a root leads through the scope of the module that holds the renderer: the variable `state` of the render loop of `@react-three/fiber` 9.8.2 (`let state;` before `function loop`). The loop puts the state of each root into it and never empties it. So the root drawn last is kept until another field view draws; then that one takes its place. This explains the count of one. The newest published version is the one in use.

**What is still to be shown, before the decision on a repair:**

- The rule of the plan: with this one reference cut, the device is collected. A debugger stops the page where the renderer is released, and sets `state` to undefined.
- How much is kept: the heap and the arrays with it before and after the cut, for the `tiny` project and for one of 100 000 cells.

**Decision rule for stage 2.** If what is kept for 100 000 cells is at most 20 MB, nothing in the Studio is changed: a way around a private variable of another package costs more than it gives, and it would have to draw something. V2 to V4 then become a guard, a new e2e in the pull request with the limits as registered, and V7's mutation is one that makes the Studio itself keep its renderers. If it is more, the repair is registered here first. V6 is unchanged.

## Amendment 2 (2026-12-24, after the cut, hosted run of `gate/f1389-3`, 5fd03d8bc)

With `state` of the render loop set to undefined where the renderer is released, **no** field-view device is left, for both sizes; without the cut one. So the holder is confirmed, and it is the only one (V1).

| Project | Left before the cut (changes 1 to 3) | Left after it | Heap with its arrays before and after, MB |
|---|---|---|---|
| `tiny` | 1, 1, 1 | 0 | 22.8 and 23.6 |
| 100 000 cells | 0, 1, 1 | 0 | 24.7 and 23.7 |

What is kept for 100 000 cells is about 1 to 2 MB, against the 20 MB of the decision rule. Besides, three.js destroys the device when its renderer is released (`WebGPUBackend.dispose`), so what stays is the page's objects and not the memory of the graphics card; read in the source, not measured. **So nothing in the Studio is changed**, by the rule of amendment 1.

The guard: `tests/e2e/field-devices-f1389.spec.ts` with V2, V3 and V4 as registered, at every change. Its mutation makes the field view keep each of its renderers.

## Addendum: results (2026-12-24)

Hosted run 51616198074 (gate commit 6f5331a17; 3 rounds on Ubuntu and on Windows, Chromium's software adapter).

| Check | Result |
|---|---|
| V1 | met: one holder, the variable `state` of the render loop of `@react-three/fiber` 9.8.2; cut, no device is left (amendment 2) |
| V2 | met: 1 device of a field view left after every change, 6 of 6 rounds; 10 or 11 made. The one is explained by V1 |
| V3 | met: 0 devices of plots left |
| V4 | met: 0.29 MB for each change after the second (limit 1) |
| V5 | nothing of the application is changed; the Studio's jobs run on the pull request |
| V6 | R5d, R5e, R5f and R8 passed on both systems |
| V7 | caught: with the mutation 2 devices are left after change 2 and 10 after change 10 |
| V8 | `npm run typecheck` passed; the Studio's jobs run on the pull request |

**So the item's question is answered:** the devices do not add up. The one that stays belongs to the view drawn last and goes when another view draws. It holds about 1 to 2 MB of the page for 100 000 cells, and its device has been destroyed.

**Not proven.** A real graphics card under Windows; the heap still grew by about 0.2 MB for each of the last changes, so whether it levels off after more than ten is not known.

Size (actual): done if the pull request's Studio jobs pass; 1 session; 4 hosted runs; none on this machine.

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> Proposed status: done
> ADR 1495, 2026-12-24, status: done. After ten changes of the workspace at most one device of a field view is left, held by the render loop of @react-three/fiber until another view draws; it does not add up, and a test holds it. Nothing in the Studio is changed.
