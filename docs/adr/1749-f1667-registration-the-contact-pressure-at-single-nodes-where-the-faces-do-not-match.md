# ADR 1749: F-1667 registration: the contact pressure at single nodes where the faces do not match

Status: **REGISTERED 2026-12-31: the trial that looks for the cause, before any code of it and before any run.** The way to repair it is decided and registered by an amendment after the trial. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1667-contact-points.md` ([the brief](briefs/f1667-contact-points.md)). Rules: `docs/process/agent-rules.md`, version 10. Base: the branch of F-1672 ([ADR 1754](1754-f1672-registration-tightening-and-loads-share-one-condensation.md)), which holds the trial branch of the solid items.

Size (agent): done; 0; 0; 0; 151481

## The problem

C5 of [ADR 1732](1732-f1651-registration-a-solid-case-says-when-it-leaves-out-nodes-of-its-mesh-file.md) is a press fit of a shaft in a ring, 32 cells round the quarter, 2 cells along the axis of the shaft on 1 of the ring. The worst nodal pressure is 7.9 % off the closed form (limit 5 %), the mean 5e-6. On the same geometry the worst node is 1.3 % to 8 % off by the order of the nodes in the cells alone. Where the faces match it is 0.6 %.

Read in the code: a contact of second-order faces gives each node of the first surface the average of the gap over its faces, `int Phi_a g dA / int Phi_a dA`, summed with nine points per triangle. The points are those of a square with one side pressed to a corner, so they lie closer to one corner than to the two others. Where a face of the first surface lies over a border between two faces of the other body, the gap and the shape functions opposite have a kink inside it, which nine points see badly.

## The trial

By hand with a local program whose rule is switched, not committed. The cases:

- **C5**, as in ADR 1732, and **C6** (2 cells along the axis on 2).
- Each in five orders: as the test writes the cells, and four in which the nodes of every tetrahedron of both bodies are listed in an even permutation drawn at random (seeds 1 to 4). Geometry, cells and faces are the same.

Four rules on each triangle of the first surface:

| Rule | Points |
|---|---|
| today | the nine points of the load rule |
| alike | 12 points that treat the corners alike, exact to degree 6: two sets of three and one of six, their places and weights solved from the integrals of the monomials |
| many | the triangle in 8 x 8 equal ones, the nine points in each: 576 |
| cut | today's nine points where the whole triangle lies opposite one face; else the triangle in four equal ones, and so on, four times at most |

Reported for each: the lowest and the highest nodal pressure against the closed form, the largest difference of a nodal pressure between two orders, the mean, the points and the time.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1 | the rule is the cause: with "many", the worst node of C5 in every order | `<= 2 %` | 2.5 times under the limit of C5, 4 times under the miss | 1 %, 0.6 % where the faces match | 2 | solution verification |
| R2 | and the largest difference of a nodal pressure of C5 between two orders with "many" | `<= 0.5 %` of the closed form | small beside R1 | 0.2 % | 2.5 | solution verification |

If R1 or R2 misses, the rule is not the cause or not the only one. The record then says so with the numbers, and the item ends there.

If both hold, the way is the cheapest of "alike" and "cut" that brings every node of C5 in all five orders within half its limit, 2.5 %; if neither does, "many" with the fewest divisions that do. The amendment registers its checks: C5, the spread between orders, the mean pressures of ADR 1677 and ADR 1732, a fit whose faces match, the time, the bits of today without the setting, a planted fault.

**The default.** Existing results keep every byte. Whether the repaired rule becomes the default is for the maintainer; this item delivers it as a setting.
