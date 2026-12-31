# Brief: F-1532, the screen that shows a run while it computes

Branch: studio-progress-screen
Items: F-1532
ADR: 1637
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 112529

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The points below, in a draft pull request stacked on the one of F-1521.

1. One kind of window shows a run while it computes: residuals and watched values growing live, state, step and time so far, the time left if the engine has a basis for it, and what is unusual in words the engine already gives.
2. `open_window` opens it. No navigation. The person can zoom the curves and take over as in the other windows.
3. The kind is made so that later screens (engine maps, torque curves, a run history) can be the same kind with other series: named series over a named axis with a unit, limits as lines, one sentence of state.
4. The change of the tool's description and its golden is a separate exact patch below 500 bytes. The pull request is green without it.
5. Existing tests stay unedited.

## Reading list

- docs/process/agent-rules.md 16513
- docs/studio-guardrails.md 17551
- docs/adr/1533-f1421-registration-named-windows-each-with-one-scene.md 17578
- docs/adr/1543-f1422-registration-probes-that-live-in-the-scene.md 16457
- docs/adr/1552-f1423-registration-one-clock-and-the-person-can-take-over.md 14902
- docs/adr/1595-f1456-registration-every-value-of-a-run-says-its-state.md 15986
- docs/adr/1625-f1521-registration-the-studio-as-screens-only.md 13542
