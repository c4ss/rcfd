# The trial of the windows

Claude opens windows, puts probes into them and leads their clock; you can take each control into your own hand. This page lets you
try all of it in about half an hour, and says what to count, so that you can decide whether this way goes on.

**The numbers of the trial project are for trying the windows, not for design.** Its meshes are coarse, its wing is no named
aerofoil, and the load of its stress case does not come from the flow.

## Start

You need Rust, Node.js 22.12 or newer with npm, and Claude Code. In the folder of the checkout:

```sh
node apps/studio-web/scripts/windows-trial.mjs
```

The command builds the engine and the Studio, which takes longest the first time. It then makes the project
`apps/studio-web/out/windows-trial`, computes a flow in time around a wing in a gust and a stress run of the same wing, and starts the
Studio on it. Run it again whenever you like: what is there already is kept. `--folder=<project>` puts the project elsewhere.

At its end it prints how to start Claude, in a second terminal:

```sh
cd <the project>
claude --disallowedTools Bash PowerShell Edit Write NotebookEdit
```

Allow the server `rcfd-project` when Claude Code asks. Without a shell and without file tools Claude has only the project's tools;
why that matters is said [below](#what-the-guard-cannot-do).

## Ten steps

Say it in your own words if you like. That is the better test.

| | Say to Claude, or do | Look for |
|---|---|---|
| 1 | "Show me the wing coloured by pressure." | a window of its own opens, and nothing else moves |
| 2 | "Now the stress." Turn the picture by hand, then "back to the flow." | the camera stays where you put it |
| 3 | "Put a probe at the leading edge." | a mark with its name and value; the pressure is in m^2/s^2, since this flow is solved with the pressure divided by the density |
| 4 | "Put a second one behind the wing and show both over time." | a second window with two curves |
| 5 | "Run the gust case again to 600 seconds and let me watch." Then press Stop… and Stop the run. | picture, values and curves grow together; the run ends as cancelled |
| 6 | "Show the finished run again and replay the whole thing." Turn the camera while it plays. | the replay goes on, the camera stays yours, Follow Claude appears |
| 7 | Drag the time slider, then say "play it from the start." | your drag stops the replay at once; then a line in every window quotes the words with which Claude took the clock back |
| 8 | Hold the camera and ask only a question: "How large is the lift now?" | nothing that you hold moves, and no line with words appears |
| 9 | Press Follow Claude, then "go to where the lift is largest." | both windows go to the same moment; if it lies between two stored ones, the bar says so |
| 10 | End Claude. Use play, the slider, loop, speed and a click on the wing. | all of it works without Claude |

## When Claude takes a control back

While you hold a control, a tool that would move it is refused. It comes back to Claude in two ways: you press **Follow Claude**, or
Claude names a new request of yours. The second way is said in every open window, for example:

> Claude moves the camera of window 'wing' again, because it says you asked: "back to the flow"

Read the quote. If you said that, or meant it, press **Seen**. If not, press **Take it back**: the control is yours again, and the
clock, the selected place and the camera stand where you had them. Only a window that Claude has moved on the screen stays where it is
now. The line stays until you press one of the two.

## What to count

Use ten tasks, the five you know from the steps above and five of your own, and note for each whether the right window came at the
first request. Afterwards list every request that gave a control back:

```sh
node apps/studio-web/scripts/windows-trial.mjs --requests
```

Go through the list and count the requests you never made. Each of them is a control that Claude moved against your will. The list
comes from the project's journal, `.rcfd/edits.jsonl` (the lines with `gave_back`).

## The limits

**Agreed on 2026-12-26** ([ADR 1594](adr/1594-the-roadmap-after-the-windows-record.md)), before the trial. They are those of section 8
of [the consequences](studio-consequences.md); none comes from a source.

Stop or turn back if one of these is true:

- A held control is moved by Claude once, or you cannot say who moves what in two of the ten tasks. A request you never made counts.
- For looking around (camera, time, value) you have to ask Claude because the hand cannot do it.
- The right window comes at the first request in fewer than 8 of 10 tasks, or in five repeats of one task the result is right fewer
  than 4 times.
- From sentence to right window takes longer than on the old pages in more than half of the tasks compared.
- A value from an unfinished, unconverged or runaway run is shown without a mark.
  The mark is a line under the picture or the curves that names the run and what became of it. A run that did what its case asked
  has no line, and that does not say that its value is right.

Go on with the windows, but keep the hand set-up, if:

- Of six planted wrong set-ups you notice fewer than on the old pages.
- After two weeks you still open the old case page by choice in more than a fifth of the sessions.

One person's trial cannot show how beginners fare. Before the case editor goes, at least five people who do not know the program
should try three tasks each.

## What the guard cannot do

- **It cannot know whether you said the words.** A tool call carries only what Claude writes. The engine checks that the same words
  do not count twice, and shows and records them; an invented request passes. Only you can tell.
- **It holds for the tools of the project, not for a shell.** The commands that stand for your hand (`rcfd project window-control`,
  `window-answer`, `window-seek --by-hand`) and the file `.rcfd/stage.json` are open to any program on this computer. So the trial
  starts Claude without a shell and without file tools.
- **On Linux a window that you move or size by its frame is not held**, since the system does not say that you did it. Claude may then move,
  size or close it without asking, which breaks the first limit above. Camera, time and the selected place are held there as elsewhere.
  Try the frame on Windows.
- **After a reload the page has forgotten your camera.** The camera then stays where it is when you take it back.
