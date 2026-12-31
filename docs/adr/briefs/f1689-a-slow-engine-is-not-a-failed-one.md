# Brief: F-1689, a slow engine is not a failed one (lead, 2026-12-31)

Branch: studio-slow-start
Items: F-1689
ADR: 1773
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): done; 0; 0; 0; 98324

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The message gave no size: the Size (lead) line is the agent's. What the message tells of a user's project (its size and its times) is left out.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1625-f1521-registration-the-studio-as-screens-only.md 18757
- crates/rcfd-workspace/src/studio.rs 8515
- crates/rcfd-project/src/watch.rs 6534
- apps/studio-web/src/main/screens.ts 6285
- apps/studio-web/src/main/project/session.ts 41720

## Task (the lead's message, shortened as said above)

> F-1689 (ADR 1773), "Studio as screens gives up when the first reading of a project takes over 30 s". Rules: own worktree from origin/main; registration before code; tests hosted only.
>
> Seen with `rcfd-studio --screens <project>`, first start of a freshly installed version: a box "The windows of the project cannot be shown. The engine could not read <project>: tools/call: no reply within 30000 ms". Until OK is pressed Studio stays alive without the project, and `rcfd project window-open` only answers that no Studio has it open. The second start minutes later was quick. Cause unknown: cold files, a virus scan of new programs, or bringing back a window with a large field store. Find out what the first call really does (does any part grow with the number or size of runs, and can it be left for later?); do not trust the guess.
>
> Wanted: (1) a slow engine is not a failed one: go on waiting while the engine is alive, show that it is reading, and try again by itself; a real error still says so at once; (2) no box that holds Studio up without the project: after a final failure it ends or offers to try again, and does not count as open; (3) window-open/open_window says "a Studio is up but still reading" or "could not read the project: why" instead of "no Studio"; no changed tool descriptions (size limit); (4) a general check with a slow engine stood in, and a planted fault.
>
> Existing tests are not edited. One draft PR.

## Goal

Points 1 to 4 of the task, as ADR 1773 states them.
