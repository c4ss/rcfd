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

## Addendum 1, 2026-12-31: the result

Hosted run 52998971103 (Linux, commit 6ab652ec6 of the branch that is not merged).

**M0 holds:** with `mortar`, the default of a case file, the displacements are the same bit for bit with either search in every case that both take. Its only change would be a refusal that falls: the distance now told is too large.

**M1 and M2, `node_to_surface`.** The aside is the largest component. Greatest values over the three loads, each over the greatest displacement or stress:

| Case, default tolerance | Nodes that move | Aside, over the distance | Greatest displacement | Greatest stress | Stress at one place, at the tie | The same away from it |
| --- | --- | --- | --- | --- | --- | --- |
| half ring, 16 on 24 cells, ten-node | 40 of 343 | 0.42 | 2.6e-5 | 4.8e-5 | 1.6 % | 0.02 % |
| half ring, 12 or 16 on 18 to 30 cells, eight-node | 12 to 24 | 0.03 to 0.08 | 1.7e-5 | 1.7e-5 | 0.5 % | 0.02 % |
| slanted 0.3, over by 0.03 of a face, ten-node | 16 of 81 | 1.3 | 0.11 % | 0.06 % | 3.2 % | 0.17 % |
| the same, eight-node | 8 of 25 | 0.3 | 0.11 % | 0.45 % | 0.5 % | 0.2 % |
| slanted 1.0, over by 0.03, eight-node | 8 of 25 | 1.0 | 0.39 % | 1.4 % | 1.4 % | 0.65 % |
| slanted 0.3, over by 0.25, a tolerance of 0.3 of a face, eight-node | 8 of 25 | 0.3 | 1.0 % | 2.9 % | 5.6 % | 1.7 % |

- The aside is at most 1.3 % of a face in the ring and 3.5 % in the slanted blocks with the default tolerance.
- The choice of the method does more than the search: `node_to_surface` and `mortar` differ at one place at the tie by 3 to 8 % in the first five rows and by 6 to 23 % in the last. The repaired search is not nearer to `mortar` in every case.
- **Refusals.** The ring of ten-node cells with 12 on 18 cells, and most of the slanted blocks, were refused with either method though their nodes are within the tolerance. The slanted ten-node blocks with slant 1.0 passed in no case with the search of today.

**M3, no existing test moves.** 31 files with ties and with sectors that do not match ran with the detector and none was ended by it. It ended a tie over an edge with either method and left an even one alone, in a program run beside it. One recorded hash missed on Linux, `b4_i1_and_i2a_keep_their_bits`, which is on the list of hashes recorded on Windows. Not looked at: 19 ignored tests in these files, and four files of beam and shell sectors, which by the code use a search along edges of their own.

**For the maintainer.** The repair changes results of `node_to_surface` with nodes beyond an edge, and takes ties with either method that are refused today. It needs a decision.
