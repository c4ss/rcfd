# Brief: F-1521, the Studio runs as screens only: Claude opens them, no home and no navigation

Branch: studio-screens-only
Items: F-1521
ADR: 1625
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 102079

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The six points below, in a draft pull request with green hosted checks.

1. A start in screens mode shows no main window, no home and no navigation, not even for a moment. The open windows of the project come up; with none, nothing appears but one small sign, or nothing at all with a way to end it: decide with a reason.
2. Closing one screen does not touch the others. The process ends by a registered rule and never leaves a process behind.
3. `open_window`, what follows `show_view`, and `place_probe` work from a client without a Studio open: the tool starts the Studio in screens mode when its program is beside the engine or named by an option of rcfd-mcp; if there is none the answer stays 1002 and says what to do. Only the program of that known place is started, never one of the project folder or `PATH`. Two calls at once start one Studio. The answer waits for the registered canvas, with a limit.
4. Progress of a running calculation has a screen of its own kind, opened by the same tool. If that is big, do 1 to 3 and scope the rest as a follow-up.
5. The person can do in a screen what ADR 1552 gives. No new navigation.
6. The start without the option keeps its behaviour and every existing test stays unedited. The ADR lists which tests and pages would have to change to make screens the only way, page by page, with a recommended order. A planted fault is caught.

## Reading list

- docs/process/agent-rules.md 16513
- docs/studio-scenes-plan.md 16181
- docs/adr/1532-the-studio-as-windows-claude-opens-record.md 2897
- docs/adr/1533-f1421-registration-named-windows-each-with-one-scene.md 17578
- docs/adr/1543-f1422-registration-probes-that-live-in-the-scene.md 16457
- docs/adr/1552-f1423-registration-one-clock-and-the-person-can-take-over.md 14902
- docs/studio-guardrails.md 17551
