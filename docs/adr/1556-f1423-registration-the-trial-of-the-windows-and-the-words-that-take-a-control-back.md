# ADR 1556: F-1423 registration: the trial of the windows, and the words that take a control back

Status: **REGISTERED 2026-12-25, written before any code and before any run of its checks.** Results go in addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md` version 8,
for the brief `docs/adr/briefs/f1423-windows-trial.md`.
Branch `f1423-windows-trial`, base d0fc1524a. It belongs to F-1423 and follows
[ADR 1552](1552-f1423-registration-one-clock-and-the-person-can-take-over.md); it is no new item.

The brief, the size and the column "margin" were added after the first commit of this record and before any run of its checks; no
limit was changed.

Size (agent): done; 1; 4; 1; 700000

## Why

Two gaps stood between the proof of F-1421 to F-1423 and a trial by the maintainer.

- The repository has no project with a wing that has a flow in time and a stress run, so the first step cannot be followed.
- A call that carries `request` gives a control back. The engine can check only that the same words were not used before; whether
  the person said them it cannot know. An invented request passes, and nothing in the window shows it.

A third was found while reading for this record: `close_window` as a tool asks only for the control `window`. A window whose
camera the person holds can be closed by a tool, the close ends the hold, and the window comes back with Claude's camera,
without any request. ADR 1552 D5 says no tool moves what is held; its check C5 did not try this way. It is mended here.

## Design

**D1, one command.** `node apps/studio-web/scripts/windows-trial.mjs` in a checkout builds the engine and the Studio, makes the
trial project (default: a folder beside the checkout's build output that git ignores), computes both runs through `rcfd-mcp`,
starts the Studio on it and prints how to start Claude there. Node, npm and Rust are needed anyway to build. What is there already
is kept: a second call computes nothing again. `--folder` names another place, `--no-build` and `--no-open` leave steps out.

**D2, the project.** One body, a wing of span 1.0 m and chord 0.4 m with a rounded thickness, as the block mesh of F-1421 bent
to that shape. The flow case takes it out of a block of air, laminar, with a gust: the air's upward speed rises and falls once, so the
lift has its largest value inside the run. The stress case is the same body, held at the root and loaded at the tip. A note in the
project and the page say that the numbers are for trying the windows, not for design.

**D3, the words in the window.** When a call with `request` gives back a control that was held, the engine writes one entry into
`.rcfd/stage.json` and the same sentence into the journal line of that call (`says`, `gave_back`), for example: Claude moves the
camera of window 'wing' again, because it says you asked: "back to the flow". It says "because it says you asked", since that is all
that is known. `list_windows` gives the entries (`stage.taken`), and every open window shows them, whichever window it is about.

**D4, until it is seen.** An entry goes only when the person presses **Seen** or **Take it back** in a window. No time ends it, and
neither a reload, a restart, nor any tool does. Entries are not dropped for new ones.

**D5, taking it back.** One press: the controls of that entry are the person's again, and the clock, the selection and the camera
stand where the person had them; a control the person has touched since stays as it is. The place of a window's frame is not
restored. Commands: `rcfd project window-control <dir> all --seen <id>` and `--back <id>`. They are the person's; no tool has them.

**D6, counting.** `node apps/studio-web/scripts/windows-trial.mjs --requests` lists, from the journal, every request that gave a
control back, with its time and whether it was taken back. The person counts those they never made.

**D7, closing.** `close_window` as a tool is refused while the person holds the window or its camera. The person's own close and
`rcfd project window-close` stay as they are.

**D8, the page.** `docs/windows-trial.md`: build, start, ten steps, what to count, all limits of section 8 of
`docs/studio-consequences.md`, marked as proposed, and what the guard cannot do.

## Checks

Hosted: ubuntu-24.04 and windows-latest.

| Check | What | Limit | Margin | Source | Kind |
|---|---|---|---|---|---|
| T1 | the command on a fresh checkout, without opening | ends with success; both runs finished; computing at most 600 s | expected under 120 s: a factor 5 | the brief: about ten minutes on a normal computer | code verification |
| T2 | the flow run | at least 20 snapshots; the largest lift neither in the first nor in the last | 30 snapshots expected | so that steps 6 and 9 show something | code verification |
| T3 | the same body | corners of patch `wing` and of the solid's box equal to 1e-12 m; every node of the solid's end faces is a node of the block | exact: the same nodes | the brief | code verification |
| T4 | the ten steps by scripted calls and hands, in the packaged Studio on this project | each does what the page says | none: each step or not | the brief | code verification |
| T5 | each way a request gives a control back: `seek`, `play`, `take_control` for clock, selection, camera, window | one entry and one journal line, both with the same sentence and the words as given; none when nothing was held | none: exact | the brief: every time | code verification |
| T6 | the sentence in the window | in every open window at most 1600 ms after the answer (ADR 1543's limit for a mark) | marks took 228 and 307 ms: a factor 5 | same path | code verification |
| T7 | after a reload of the page and further calls of tools | still there; gone after Seen | none: there or not | the brief: until the person has seen it | code verification |
| T8 | Take it back, one press | the controls are held again, the next call of a tool is refused, clock, selection and camera equal what the person had | none: exact | the brief | code verification |
| T9 | the list of requests | as many lines as entries of T5, with the same words | none: exact | the brief | code verification |
| T10 | a tool closes a window whose camera is held | refused with 1004, the files the same bytes | none: exact | ADR 1552 D5 | code verification |
| T11 | existing tests, goldens, planted faults; clippy, fmt, type checks, `process_report.py --check` | pass; none edited but for added rows | none | rules | unchanged default output |

**Planted faults**, each a patch: giving back leaves no entry (T5); a tool may close a window whose camera is held (T10); the
person's camera is not kept for the way back (T8, unit).

## Decision

Met if T1 to T11 are met and every planted fault is caught; else each miss is named with its number. The status of F-1423 stays as
ADR 1552 has it, unless a miss says otherwise.

## Not covered

Whether a sentence leads Claude to the right window (the trial itself). Proof that a request is the person's: that would need the
words to come from the client's own input, which no tool call carries. A client with a shell or a file tool can do by command
what the person does by hand; the page says so.
