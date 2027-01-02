# ADR 1905: F-1849 registration: a cycle that goes on from its file does not tighten the preloads again

Status: **REGISTERED 2027-01-02, written before its code and before any run of it.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1849-a-cycle-goes-on-without-tightening-again.md` ([the brief](briefs/f1849-a-cycle-goes-on-without-tightening-again.md)). Rules: [agent-rules.md](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 10. Base: branch `f1827-how-the-sides-move`, which is not in `main`.

Size (agent): done; 0; 0; 0; 120000

Read: [ADR 1873](1873-f1817-registration-a-cycle-goes-on-from-its-last-pass.md), [ADR 1883](1883-f1827-registration-how-the-sides-of-a-contact-move.md) amendment 3; `solid_case/states_contact.rs`, `contact/keep/cycle.rs`, `contact/condense.rs`, `preload.rs`.

## What happens today

A case with preloads, friction and `state_path = "cycle"` first tightens its sections, a contact solve of its own with friction. Then come the passes. A run with `--continue-from` starts from the end of the last state, which is in the file. It still solves the whole tightening, and then takes only little of it.

Measured by hand before this registration with the program of today: two bolted blocks of ten-node tetrahedra with friction 0.15, two states, 2 threads, other work on the machine. Seconds.

| Case | Tightening | One pass, mean | 4 passes | 2 more from the file |
| --- | --- | --- | --- | --- |
| small, `condense = "off"` | 6.3 | 9.5 | 44.7 | 26.1 |
| small, `condense = "on"` (268 of 2121 unknowns) | 1.4 | 2.2 | 11.1 | 4.5 |
| larger, `condense = "off"` | 134 | 219 | 1013 | not measured |

So a tightening costs about 0.6 of a pass here.

## What the passes take from it

- **The length to lock and the force found** of each section, for the locked model and the report. In the file since form 3.
- **Two numbers for each load step**, which only the report of points between two faces reads. In the file since form 3.
- **The condensed bodies,** where the bodies are condensed and a temperature does not change their stiffness. They are made under the constraints of the tightening, and other constraints give other last digits. They need no contact iteration.
- Where a temperature changes the stiffness, the first pass condenses anew and nothing of them is used.
- **Nothing else:** not the displacements, the contact forces, the slip or the load.

## Decisions

- **D1** With a file that has the tightening, no contact solve of the tightening is made. The sections are locked at the lengths in the file.
- **D2** With condensed bodies of unchanged stiffness, the bodies are condensed once under the constraints of the tightening, and the passes use them as before. With a stiffness that a temperature changes, this is left out, and the report keeps its reason for condensing in the first pass.
- **D3** A file of form 2, or one without the tightening in a case that has preloads, tightens as today, and a line says so and why. No new form of the file.
- **D4** Before the first pass the numbers of the file are held against what is known without a solve: the end of the last state must have each section at its length, and the force found must be the preload that the case asks for, each within 1e-6 of the largest. Otherwise the file is refused, and the message names the tightening. This takes the place of the comparison of ADR 1883 D12, which needs the second tightening.
- **D5** A line says that the tightening is taken from the file.
- **D6** No key and no option. A run without `--continue-from` does not change.

## Checks

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A bolted blocks, 3 passes and 2 more from the file against 5 passes, `condense` off and on: displacements, stresses, and the report without its times, its counts of work and its entry `continued` | the same bits | ADR 1873 | equal | exact | code verification |
| B the same with a modulus that depends on the temperature, `condense = "on"` | the same bits | D2 | equal | exact | code verification |
| C contact iterations of the tightening in the continued runs of A and B | 0 | D1 | 0 | exact | code verification |
| D the same file written as form 2: goes on with the bits of 5 passes, and its line says that the preloads are tightened again | met | D3 | met | exact | code verification |
| E a length, or a force, in the file changed by 1e-5 of itself: refused, and the message names the tightening | met | D4 | met | 10 to the limit of 1e-6 | code verification |
| F the same, changed by 1e-8: goes on, and no displacement is farther from that of 5 passes than this share of the largest | 1e-6 | D4 | 1e-8 | 100 | code verification |
| G by hand, the small case above, off and on: the time before the first pass of the continued run over that of the program before | 0.25 | the item asks that two passes cost two passes | 0.05 off, 0.1 on | 5 and 2.5 | code verification |

**Planted faults:** the sections locked at the length 0 (A); the bodies condensed without the constraints of the tightening (A, `condense = "on"`); the comparison of D4 left out (E).

**Decision rule.** Done when A to G hold. If A or B misses only with condensed bodies, D1 stays for the cases without them, the others tighten as today, and the item is partial.

**Existing tests.** None is changed. Check M of ADR 1883 (`solid_case_tightening_f1827.rs`) asked for the same bits after a length changed by 1e-8, which can not hold once the length of the file is used. Its amendment 4 changes that before its first result. The same amendment adds row N, the same bits from an unchanged file, and N must hold here as it is.

## Not covered

`state_path = "separate"`, which has no file. A single static case with a preload, whose file is another one. Contact without friction, where no cycle is run.

For the lead: roadmap entries

> F-1849: a cycle with friction that goes on from its file takes the tightening of its preloads from the file and does not solve it again.
