# Brief: F-1444 (lead, 2026-12-26)

Branch: f1444-porous-inlet
Items: F-1444
ADR: 1582
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; not given; not given; not given; 15042

The lead gave this work as a message, not as a file; the agent filed it here afterwards. The reading list is the agent's.

## Goal

/goal With an opt-in key, a channel that is porous from its inlet on has the exact plug flow in every cell to 1e-6 in steady simple and simplec and in piso and pimple, the pressure drop read at the inlet face is right too, and without the key every case keeps its bits; in a draft pull request with green hosted checks.

## Reading list

- docs/process/agent-rules.md 15042

Then ADR 1572 (F-1428, the diagnosis), ADR 1539 (the same gap for body forces) and ADR 0102 (SIMPLEC at faces of fixed pressure).

## Task, in the lead's words

> Include quadratic resistance, a direction-dependent resistance and an inlet oblique to the axes, or refuse them by name. Without the key, a set-up warning if (P/2)/(1+P) is above 5 percent, only if no existing test's recorded warnings move; else name those tests to me. Check the tests that pin counts first. A planted fault with the wrong sign, caught on Windows and Linux.

Branch from origin/main, 5 job hours.
