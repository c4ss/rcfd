# Brief: F-1599, the simulated time in the windows

Branch: studio-simulated-time
Items: F-1599
ADR: 1684
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 78603

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The points below, written and committed locally, on the branch of F-1532.

1. In every window of a scene, of curves and of the progress of a run: a run in time shows its simulated time as the main number, readable at a glance, in a unit that fits, with the end when the case has one, and the step small beside it. The unit is chosen once.
2. A steady run says "steady, iteration 700 of 800" and that no time passes in it.
3. While a run computes: the simulated time that a minute brings and the time left, where there is an honest basis, else nothing.
4. The slider shows and takes a time. Curves over time use the same unit.
5. `timeNote` and `simulatedTime` are used. A run whose kind is not known says so. Pages worked by hand, MCP answers and stored files do not change.
6. Existing tests that read the old words are listed with exact edits and not edited.

## Reading list

- docs/process/agent-rules.md 16513
- docs/studio-guardrails.md 17551
- docs/adr/1552-f1423-registration-one-clock-and-the-person-can-take-over.md 14902
- docs/adr/1637-f1532-registration-the-screen-that-shows-a-run-while-it-computes.md 10569
- docs/adr/1543-f1422-registration-probes-that-live-in-the-scene.md 16457
- apps/studio-web/src/renderer/scene/Clock.tsx 11611
