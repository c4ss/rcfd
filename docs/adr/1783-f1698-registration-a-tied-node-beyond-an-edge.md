# ADR 1783: F-1698 registration: a tied node beyond the edge of the other surface

- Status: accepted (registration of a measurement; no change of a result)
- Date: 2026-12-31
- Item: F-1698

## Context

F-1679 found that the search of the nearest point of a face sets the coordinates of a point beyond the face back to its edge. That is a point of the edge, though not the nearest one unless the edges are square to each other. A heat contact now takes the nearest point of the edge. The rows of a tie and of a sector whose two sides do not match use the same search, and it was left there: a repair changes results.

Read from the code, before any run:

- **`method = "node_to_surface"`** ties a node to the point the search gives. A node beyond the edge is tied a little aside.
- **`method = "mortar"`, the default of a case file,** takes its weights from integrals over the part that both surfaces share. The search serves it only for the tolerance and for the reported distances. So its rows cannot change; a tie can only be refused that is within its tolerance.
- A sector of shells has a search along edges of its own, which is exact for straight ones.

## What is measured

No product code changes in this item. A branch that is not merged can switch the search.

- **M1, how far aside,** in m and as part of the distance over the edge, and **M2, what it does** to the greatest displacement, to the displacements everywhere (greatest difference over the greatest displacement) and to the greatest von Mises stress, in the whole model and without the cells at the tie. Both searches, `node_to_surface`; `mortar` with both must be the same bit for bit. The difference between the two methods is given beside it, as the size of what the method itself does.
- **The cases,** ten-node tetrahedra and eight-node hexahedra where the shape allows it:
  - a half ring on a half ring with 12 and 18 cells around, so that nodes of the finer circle lie beyond the chords of the coarser one, default tolerance: the usual way to such nodes;
  - two slanted blocks, one shifted over the slanted edge by 0.98 of the default tolerance: the most that passes without a key;
  - the same shifted by 0.25 of the mean face size, with a tolerance of 0.3 of it.
  - Each under a pull and under a force across.
- **M3, the existing tests** that the repair touches: the same branch ends a test in which a tied node would move, a refusal would fall or a named distance would change. For those that are touched, by how much their values move.

**What follows.** More than 1 % in the first case is told at once. The repair itself is a changed result: it goes to the maintainer as a question with the list of M3, or behind a key.

## Checks

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| M0 `mortar` with either search: displacements | bit for bit | the reading above | equal | exact | unchanged default output |
| M1, M2, M3 | none, a measurement | - | - | - | characterisation |

## Not covered

- Curved edges of the master surface under a tie, and sectors: only by M3.

For the lead: roadmap entries

- F-1698: a proposal is written with the result.
