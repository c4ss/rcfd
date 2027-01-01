# ADR 1821: F-1765 registration: narrow places of a surface before it is meshed

Status: **REGISTERED 2027-01-01, written before any code of F-1765 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1765-narrow-places-of-a-surface.md` ([the brief](briefs/f1765-narrow-places-of-a-surface.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 140113

A shape from a CAD program can have a ledge or a strip that is far narrower than the cells wanted. The mesher keeps its edges, so the cells there become small or flat, and the person sees it only afterwards in the quality numbers, if at all. This item names such places before the mesh is made.

## What is there today

- `rcfd shape` reads a surface file or the boundary of a mesh or case and reports its thickness, draft and volume. It knows no cell size and no ledges: its least thickness goes through the part, not along a face.
- `build_mesh` with the family `surface` refuses a surface that is open or not one sheet; a ledge is neither.
- `inspect_mesh` lists the patches of a mesh. `rcfd check-mesh` judges cells. Neither reads a surface file.

## Design

**D1, the measure.** A new module `rcfd_mesh::narrow`. The surface is cut into faces along its sharp edges, those where the normal turns by more than the feature angle (40 degrees, as in the mesher). From points on each sharp edge, at most half the limit of D2 apart, a straight line runs over the triangles of the face, square to the edge, and unfolds from one triangle to the next. Where it meets another sharp edge of the same face, its length is the width there. It counts only if the two edges are within 30 degrees of parallel: without this every corner of a face would be a narrow place.

**D2, the limit.** A place is narrow when its width is at most a quarter of the cell size asked for. Widths beyond are not looked for, so the time goes with the length of the sharp edges.

**D3, what it is.** The kind comes from the two edges:

| Edges | Faces on both sides of the strip | Kind |
|---|---|---|
| one outward, one inward | any | `ledge` |
| both inward | any | `groove` |
| both outward | facing away from each other, within 45 degrees of opposite | `thickness` |
| both outward | other | `bevel` |

`thickness` is the rim of a plate or a fin. It is a dimension that is usually meant, so it stands in the list and gives no warning; the other kinds give one.

**D4, short edges.** A sharp line between two corners that is at most the limit long is of the kind `edge`, unless it is the end of a strip of D3. Short edges that touch each other are one place. A corner is a point where not exactly two sharp edges meet or where the line turns by more than the feature angle.

**D5, what is told.** For each place the kind, the least width, where that is, the length of the strip, and the names of the groups the strip lies in. Places of one face that follow each other are one. The narrowest come first, twenty at most, with the number of all.

**D6, where.** No new tool, no changed description of one:

- `rcfd shape FILE --unit U --size L`: a section on narrow places, and `narrow` in the JSON. Without `--size` nothing changes. It takes a surface file and the boundary of a mesh.
- `build_mesh`, family `surface`: looked for before the filling, with the `size` of the call. The reply has `surface.narrow` if there is any place. If the mesher fails, its message names the narrowest place that is not a `thickness`.
- `inspect_mesh`: no size is asked for there. The size is that of the boundary itself, the median over its area of the longest edge of a face. The reply has `narrow`, with that size, only if there is a place that is not a `thickness`, and only for a boundary of triangles.

**D7.** Nothing is repaired or refused. Whether a ledge is meant is for the person to say.

## Checks

The shapes are general ones, made in the tests. Lengths are in units of the shape.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| N1 | a block of 2 x 1 x 1 whose top half is set back by 0.05 along one side; size 0.25 | one place: `ledge`, width 0.05 and length 1 within 1e-9, the place on the ledge, the group's name | D1 to D5 | as stated | exact but for rounding | code verification |
| N2 | a block with one edge rounded, radius 0.05 and 0.2, by 3, 6 and 24 facets; size 1 | no place | the lead's task | none | exact | code verification |
| N3 | a plate of 1 x 1 x 0.05; size 0.25 | four places, all `thickness`, width 0.05 and length 1 within 1e-9; no warning | D3 | as stated | exact but for rounding | code verification |
| N4 | N1 with size 0.21 and with 0.19 | named; not named | D2: limits of 0.0525 and 0.0475 | as stated | 5 percent | code verification |
| N5 | N1 turned in space, 1000 times smaller, and with its triangles split twice | the same kind, and width and length within 1e-9 of their size | rounding | equal | exact but for rounding | code verification |
| N6 | prisms over a triangle with corners of 45, 60 and 75 degrees; size 0.5 | no place | D1 | none | exact | code verification |
| N7 | a cube with one corner cut off, 0.05 from it on each edge; size 1 | one place of kind `edge`, width `0.05 sqrt(2)` within 1e-9 | D4 | as stated | exact but for rounding | code verification |
| N8 | a slot 0.05 wide in a block; a bevel of 45 degrees, 0.05 wide; size 0.25 | `groove` and `bevel`, width within 1e-9 | D3 | as stated | exact but for rounding | code verification |
| N9 | `rcfd shape` on the step with `--size`, as table and JSON; and without | the ledge with place, width and group; without `--size` the bytes of today | D6 | as stated | exact | unchanged default output |
| N10 | `build_mesh` with the step and with a plain block; `inspect_mesh` on both meshes | the step is named in both replies; the block's replies have no new key | D6 | as stated | exact | unchanged default output |

The time for a surface of about 200,000 triangles is reported, not judged.

**Planted faults,** committed. M1: every edge counts as sharp (N2 must fail). M2: the two edges may have any angle to each other (N6 must fail). M3: outward and inward edges are not told apart (N1 or N3 must fail).

## Decision rule

**Done** if N1 to N10 hold and the three faults are caught. **Partial** if only N10 misses. A missed row becomes a `*_known_miss`; no limit moves.

## Not covered

- A narrow face whose edges are not sharp, such as a strip that a CAD program left within one plane as a group of its own. The mesher keeps the border of a group, so it costs cells too; but a clean fillet that is its own group looks the same by its borders, and must not be named.
- Two parts that come near each other without touching: `rcfd shape --between` gives their distance.
- Ledges whose edges turn by less than the feature angle.

## Amendment 1 (2027-01-01, while the code was written and before any run)

**D3, which side the material is on.** The surface of `build_mesh` and of `inspect_mesh` bounds the fluid. Seen from there the rim of a plate in the flow has two inward edges and would be called a groove, with a warning, and the slot in a wall a thickness, without one. So the measure is told what the surface bounds: a part (`rcfd shape`) or a fluid (the other two), and "outward" in the table of D3 is meant from the material. A strip whose two edges have the same sense and whose neighbours are not within 45 degrees of opposite is a `bevel`, also where both edges are inward, such as a filled corner.

Row N3 gets the same plate as a hole in a box of fluid: again `thickness` only. N8 gets the slot as the boundary of a fluid: `groove`.

`inspect_mesh` lists five places at most, since its reply has a size budget.

## Addendum 1 (2027-01-01): results

Run 53092266751, `ubuntu-24.04`, on a branch for runs only.

| Row | Result | |
|---|---|---|
| N1 | one `ledge`, 0.05 wide, 1 long, in `sides` | met |
| N2 | none for both radii and 3, 6 and 24 facets | met |
| N3 | four `thickness`, 0.05 wide, 1 long, as a part and in a flow; no warning | met |
| N4 | named with 0.21, not with 0.19 | met |
| N5 | the same within 1e-9 | met |
| N6 | none | met |
| N7 | one `edge` of 0.070711 | met |
| N8 | `groove` and `bevel` for the part, width within 1e-9; the slot of a flow: see below | see below |
| N9 | the ledge in table and JSON, the rest of both unchanged | met |
| N10 | the step named in both replies, no new key for the block | met |

**N8, a fault of the test.** The slot of a flow gave three places where the test asked for one: the floor, 1 long, and the two faces where the fluid in the slot ends, each 0.05 wide and 0.4 long. All three are `groove` with the width of the row, and all three are there: in the drawn shape the slot runs through to both ends. The test now asks for the three. The program and the limit did not change.

**Planted faults:** M1 caught by N2, M2 by N6 and N7, M3 by N1, N3 and N5. N8 failed in all of these runs by the fault above, so it counts for none.

**Time:** a surface of 202,800 triangles took 0.11 s.

The existing tests of `rcfd shape` (4) and of the family `surface` (9) passed in the same run; clippy of the three crates is clean.

After this run the words of a place changed from "a ledge of 0.05 m wide" to "a ledge, 0.05 m wide", and N9 asks for the new ones. The jobs of the pull request run all rows again.

## Addendum 2 (2027-01-01): all rows with the corrected N8

Run 53098085920, `ubuntu-24.04`, on a branch for runs only, with the words changed after the first one. N1 to N10 are met. **Planted faults:** M1 caught by N2, M2 by N6 and N7, M3 by N1, N3, N5 and N8. The existing tests beside them passed again (4 and 9) and clippy is clean. So the item is done by its rule.

Not covered: a finished mesh that `build_mesh` takes for layers (F-1749) is not searched there; `inspect_mesh` does it.
