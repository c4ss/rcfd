# Brief: F-1445 (lead, 2026-12-26)

Branch: f1445-porous-edge
Items: F-1445
ADR: 1588
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; not given; not given; not given; 15042

The lead gave this work as a message, not as a file; the agent filed it here afterwards. The reading list is the agent's.

## Goal

/goal The cause of the 0.56 to 1.44 at the edge of a porous zone inside a channel is named and shown by a control that removes only it, and an opt-in repair brings every cell to 1e-6 of the plug flow with simple, simplec and piso, or it is shown why that cannot be; defaults keep their bits; in a draft pull request with green hosted checks.

## Reading list

- docs/process/agent-rules.md 15042

Then ADR 1572 (F-1428, the diagnosis), ADR 1582 (F-1444, the inlet) and ADR 0193 (the same kink for body forces).

## Task, in the lead's words

> 1. The face between a cell with a resistance and one without has a kink in the pressure; the linear value at the face and the Rhie-Chow term both feel it. Separate the two before you repair.
> 2. Also a jump between two resistances, a graded mesh across the edge, a quadratic resistance, a turned channel. porous_jump and a fan zone only if they share the code.
> 3. One key for the user if it can be had: consider whether porous_inlet_gradient should cover both, before 1397 is merged and its name is fixed. Tell me your choice.
> 4. The same caution as before with pinned counts and recorded warnings. ubuntu-24.04, 2 hosted jobs at a time, 5 job hours. Agent a3003697 works on F-1446 (resistance outlet, boundary key) in the same files: keep apart. Branch f1445-porous-edge after 1393, stacked on f1444-porous-inlet if you need its code.
