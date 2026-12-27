# Brief: F-1451, the fan numbers again with the key of `simplec` (lead, 2026-12-26)

Branch: f1451-fan-numbers-with-key
Items: F-1451
ADR: 1590
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): done; 0; 25; 0; 110958

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave a ceiling of 25 job hours and no other size: the rest of the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 15042
- docs/fan-flow.md 24653
- docs/adr/1412-f1338-registration-the-small-fan-with-an-outlet-in-radial-equilibrium.md 23368
- docs/adr/1501-f1394-registration-the-pressure-rise-of-the-small-fan-with-tvd-minmod.md 26790
- docs/adr/1465-f1374-registration-which-jet-leaves-the-fan-free-or-along-the-wall.md 21105

## Task (the lead's message)

> Order by risk: the short duct 15.6 Pa, the wall jet 15.3 Pa, the 17.4 Pa behind "up to 4 Pa lower", F-1394's pair, then the renewed exchange with the room for 21.4 Pa. FAN-01 is not yours: agent a88f9425 repeats F-880 with the key. Register limits for "at rest" and the expected direction before each run; start two of the cases also from another state, since without the key the start decides. If a conclusion turns round (for example which duct length or plate is better), say so to me at once and not at the end.
>
> The default stays a question for the maintainer, after F-1451 and F-1446 (agent a3003697 finds the reason why one kind of outlet breaks down with the key). Do not prepare it.
>
> Cost: at most 25 job hours, 2 jobs at a time together with the long mean; ubuntu-24.04.

## Goal

/goal Every fan number on the list that a user could rely on is repeated with solver.simplec_boundary_compensation = true and stands in one table, old and new, with what changes in the conclusions; in a draft pull request with green hosted checks.
