# ADR 1532: The Studio as windows that Claude opens, and the freeze of its hand-operated pages (record)

Status: RECORDED 2026-12-24 by the lead, from the maintainer's direction and answers of that day. A record of a decision of
scope; it registers no check. The items it enters register their own. It continues
[ADR 0803](0803-the-studio-as-claudes-canvas-record.md); the design is in [the plan](../studio-scenes-plan.md).

## The maintainer's direction (2026-12-24)

"let's plan the deprecation of the self-navigated studio and use simple screens with specific rendering capabilities instead -
displaying a probe and a wing, displaying two probes on a 3d where the user can rotate around and zoom and pan with our
established camera controls, switching between different flow methods of rendering or stress rendering etc, but claude navigates
between them. expand on my idea to ensure it's ai-native and claude/mcp controlled"

"the idea is Claude can open and close wndows with tools and open them with a specific view in mind based on what was asked by
the user - the user is automatically seeing the probes being placed the results being generated and can seek or claude can seek to
a certain location or replay the whole results - claude has full control of everything but can be overwritten by the user to seek
to different spots and explore the results themselves"

## Answers of the maintainer (2026-12-24)

The lead put three questions with a recommendation each; the answer to all three was yes.

1. **Freeze.** The hand-operated pages (case editor, settings, project home, run list, workspace, command palette, help) get fixes
   only for crashes and lost data from now on.
2. **By hand.** Setting up a case by hand goes away in the end and then works only through Claude and the MCP tools. Exploring what is
   shown stays complete, and so does stopping a run.
3. **Seeing the windows.** Claude needs the person's permission once per project before it can see the windows, since such a picture
   goes to the provider of the client's model.

## What follows

- **The proof first.** Three items enter the roadmap: F-1421 (windows and scenes), F-1422 (probes that land live) and F-1423 (one
  clock, and the person takes over). The maintainer tries them; only then is it decided whether the rest of the plan is entered and any
  page is removed.
- **Nothing is removed by this record.** A page goes in its own pull request, after the maintainer has approved the list of the tests
  that go with it.
- **Guardrails.** G23 (Claude drives the canvas) stays and is read with the plan: a window instead of one canvas, and the person's
  hand wins over Claude for the control it touches.

## Not decided here

The scene format, the tool names and every limit are the registrations' to fix. An engine interface changes additively (G4);
`show_view`, `read_view` and `export_view` keep working.
