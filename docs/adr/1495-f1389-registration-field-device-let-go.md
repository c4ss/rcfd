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
