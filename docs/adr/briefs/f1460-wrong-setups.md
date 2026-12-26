# Brief: F-1460, wrong set-ups that the engine must name

Item F-1460, ADR 1597, branch `f1460-wrong-setups`, worktree `.claude/worktrees/f1460-wrong-setups`. Rules:
`docs/process/agent-rules.md`, version 8. From the lead, 2026-12-26:

Goal: at least sixteen cases that run but are wrong, each beside its right counterpart, three on the fan and three on solids, show for
each whether the engine names the mistake and with which sentence; no right counterpart gets an error; the share named on the held-back
part is reported; in a draft pull request with green hosted checks.

1. Split into a part to work on and a part held back before looking at what the engine says to either; commit the split first.
2. Mistakes that happened here go into the first part: simplec with a fixed-pressure outlet and backflow without its key, a body force
   against walls without its key, an inlet into a porous zone, an oblique symmetry plane, an open room that swings.
3. Measure the engine as it is. Then repair cheap silent ones of the first part only, each as a warning, not an error; existing warnings,
   goldens and tests stay. Whatever would change them: stop and send the lines to the lead.
4. Six of the cases can later serve the maintainer's trial: mark which, and do not put their answer into a file read during the trial.
5. Hosted jobs only when fewer than about 15 wait, 2 at a time, `ubuntu-24.04`; small cases.

## Reading list

- AGENTS.md 1851
- docs/process/agent-rules.md 15042
- docs/solid-case-file.md 72793

Size (lead): not given; not given; not given; not given; 89686

(The list and the sum were added by the agent, after the runs; the lead's text named only the rules.)
