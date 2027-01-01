# ADR 1805: F-1749 registration: prism layers on the named walls of a mesh that is brought

Status: **REGISTERED 2026-12-31, written before any code of F-1749 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1749-layers-on-named-walls.md` ([the brief](briefs/f1749-layers-on-named-walls.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): partial; 3; 0; 0; 116385

The complaint: a user brings a finished tetrahedral mesh of a shape with a mirror plane, an inlet and an outlet, and wants layers on the walls only. Nothing here does that. They wrote a script of their own.

## What there is (read from the code, not run)

| Part | What it does | What is missing |
|---|---|---|
| `tetrahedralize_with_layers` (F-1523, [ADR 1627](1627-f1523-registration-prism-layers-around-any-closed-surface.md)) | one direction and one height per wall point, heights that give way with the reason, an envelope that is filled with tetrahedra, cells between envelope and wall, a report | refuses a shell of which only some regions are chosen; one stack for all; takes a surface and not a mesh |
| `build_mesh`, family `surface` (F-1497, [ADR 1623](1623-f1497-registration-a-closed-surface-becomes-a-volume-mesh-from-the-project-tools.md)) | a surface file to a mesh in the project; the parameter name `layers` is kept free for this | the parameter; a mesh as the file |
| `import_mesh`, `check_case_mesh` | list the groups with warnings | no look at how plane a group is |

A shell cut by planes needs three things more: the direction of a point on the rim between wall and plane; a plane whose outline has moved inwards; and the side faces of the layers, which lie on the plane and belong to its group.

## Part 1: layers

New function `layers_on_groups(surface, wanted: tag -> WallLayers, options, names)` in `boundary_layers.rs`. `tetrahedralize_with_layers` stays as it is, with its refusal and its bits: an existing test holds both.

**D1. A brought mesh** gives its boundary: triangles with their groups as they are, not remeshed. The inside is filled anew by `tetrahedralize`, whose sizes follow the surface. **What is lost: a refinement inside the volume that the surface does not show.** The answer gives the number of cells before and after. The other way, to push the walls into the finished mesh and keep its inside, is the alternative of ADR 1627 and is not built here. Refused by name: a group with faces that are not triangles, a mesh with more than one cell zone, inner faces with a name.

**D2. A group without layers that touches a wall** is plane or it is not. Plane means all its points lie within 1e-9 of its extent from one plane. Beside a group that is not plane the layers stop at the rim (new reason: "beside a group that is not plane").

**D3. Direction on the rim.** The offset `d` solves `n . d = 1` for the wall triangles as before, among the vectors with `m . d = 0` for the normal `m` of each plane at the point. For one plane this leaves two directions, for two planes (mirror and inlet) the line where they meet, for three none: the layers stop. The limit of 70 degrees between `d` and each wall normal stays. A wall that goes on into a plane without an edge (a plate behind a free strip) has no such `d`; the layers stop there. For a plane square to an axis the component of `d` along the axis is set to 0, so the coordinate keeps its bits.

**D4. The plane within its new outline.** The points of the rim have moved in the plane. Points on an edge between two planes keep their share of the length of that edge. The points inside a plane become the weighted mean of their neighbours with the mean value weights of the triangulation as it was (Floater, "Mean value coordinates", 2003): with an outline that has not moved they stay where they are, and with a convex one no triangle can turn over. For others it is checked, exactly; where one turns over, the heights at the nearest rim points are halved (new reason: "no room in the plane"). The count of triangles stays.

**D5. Side faces** of the layers on a rim belong to the plane's group.

**D6. A stack for each group.** Heights at a point that two walls share are the smaller of the two first heights and the smaller of the two totals. **Different counts:** where walls of `n` and `m > n` layers meet, the shared points have `m` levels; on the side with `n` the last cell takes all levels from `n` up, and has the faces of its neighbour's layers on that side. So the count asked holds on both sides up to the edge. Points away from the edge have the levels of their own wall.

**D7. The report** as before for each wall: area, share with the full stack, heights, and for each reason the points, the least height and its place. New: for each plane, the largest distance of its points from it.

**D8. The way in.** `build_mesh`, family `surface`: a new parameter `layers`, an object with one entry for each group, `{"wall": {"first": 1e-4, "growth": 1.2, "count": 8}}`, and `file` may name a mesh that `import_mesh` reads. With a mesh the parameters of the remesher and `unit` are refused; heights are in the unit of its coordinates. `layers` with a surface file works too, after the remesher. It is recorded in the recipe only when it is given (ADR 1623). **The tool list does not change, not by a byte:** `params` is a free object, and a wrong key is answered with the valid ones.

## Part 2: a group that is nearly plane

It lands first, by itself. It is a warning and stops nothing.

**D9. The rule.** `D` is the diagonal of the box round the group. The plane is the one of up to 64 of its largest faces that has the most points of the group within `t = 1e-6 D`; on equal counts the first. A point farther off than `t` is *off*. The warning comes when all of these hold:

- at least one point is off;
- at least half of the points are on the plane;
- every point that is off is nearer to the plane than 0.2 of the longest edge of the group at that point.

| Number | Reason |
|---|---|
| 1e-6 of the size | seven digits, as single precision and most text files write them, give 1e-7 to 1e-6 of the size; that is rounding and no fault |
| half of the points | a curved group has few points on one plane: on a cylinder those of a line or two, on a sphere three or four |
| 0.2 of the edge | a face turns by about 11 degrees then. A step, a chamfer or a boss is farther off than that somewhere, and is a shape; a group with one is not named |

Not named, though it might be a fault: a point moved by more than a fifth of its edge, and a plane of which more than half has moved. Named, though it might be meant: a dent flatter than a fifth of a cell.

**D10. The words:** "group 'mirror' is nearly plane: 3 of 812 points lie off its plane, the farthest by 2.1e-4 at (..); if it is meant to be plane, as a mirror plane is, put them back". In `import_mesh` a warning with code `nearly_plane_group` and the fields `name`, `points`, `of`, `distance`, `place`, `normal`; in `check_case_mesh` the same object under `nearly_plane`, a key that is there only when there is one.

## Shapes

Made by the tests; no mesh family. A shape is meshed by `tetrahedralize`, written as a Gmsh file, read back, and that mesh is the one brought.

- **pipe:** half of a round pipe, radius 0.5, length 4, cut by the mirror plane; 32 sides on the half circle, 32 along; groups `wall`, `mirror`, `inlet`, `outlet`. Layers on `wall`: 0.01, 1.2, 6 (0.0993 in all, about twice the edge of a triangle on the rim). Also turned by an angle that no axis has.
- **bend:** the same half pipe through 90 degrees, radius 1.5 of its middle line; `outer` with 0.01, 1.2, 6 and `inner` with 0.005, 1.3, 9.
- **step:** a channel of 4 x 1 x 1 with a sharp step down of 0.5 at x = 1, cut by a mirror plane; layers on `floor` (the step with it): 0.01, 1.2, 6; roof and side without.
- **wedge:** the wedge of ADR 1627 (edges of 30, 75 and 75 degrees) standing on the mirror plane; layers on it.

## Checks

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| L1 | every shape: volume and the area of each group against the surface brought; names | 1e-10 relative; equal | the brief; ADR 1627 V1 | 1e-14 | 1e4 | code verification |
| L2 | every shape: points of each plane, measured in the mesh | square to an axis: the same bits in that coordinate; turned pipe: 1e-13 of its size | the brief; D3 | 0; 1e-15 | exact; 100 | code verification |
| L3 | every shape: `check_mesh` without errors, volumes above 0, each face at most 85 degrees; the largest angle of a wall face | 85 degrees | the brief; `Thresholds::non_orthogonality_error` | 60 to 85 | 1 | solution verification |
| L4 | every shape: share of inner faces above 70 degrees | that of the mesh brought, or 1 percent if larger | ADR 1627 V3 | below | 1 | solution verification |
| L5 | share of the wall's area with the full stack, counted in the mesh and as reported | pipe and turned pipe 100 percent; bend 100 percent; step at least 90 percent; the two numbers equal to 1e-12 | pipe and bend have no corner on a wall and room for the stack; step: by hand, one row of triangles at each concave edge may be lower | 100; 100; 95 | -; -; 5 points | code verification |
| L6 | first height away from places the report names, measured from the wall | 1 percent of the height asked, for each group its own | ADR 1627 H1 | 0.1 percent | 10 | solution verification |
| L7 | bend: layers over each wall face | 6 on `outer`, 9 on `inner`, up to their edge | D6 | equal | exact | code verification |
| L8 | wedge: the points without layers | those of the 30 degree edge and no others, the one on the mirror plane included, with reason and place | ADR 1627 R1 | equal | exact | code verification |
| L9 | twice the same: `content_hash`; `tetrahedralize_with_layers` on the sphere of ADR 1627 against main | equal | rule 3 | equal | exact | unchanged default output |
| L10 | refused with the cause: a quadrilateral group, two cell zones, a group that is not there, a bad stack; `unit` with a mesh | names the cause | D1, D8 | as stated | exact | code verification |
| L11 | the tool: a mesh imported, `build_mesh` with `layers`, verified, and used by a case; a recipe without `layers` keeps its bytes; the tool list | runs; equal bytes; equal bytes | D8 | as stated | exact | code verification |
| W1 | flow in the pipe, laminar, Re 100 on the diameter, the parabola at the inlet; friction force on the middle half of the wall (a group of its own), divided by that of Hagen and Poiseuille for the flow rate measured: with layers | within 3 percent of 1 | the bound the lead accepted for the plate of F-1523 | 1 percent; the 64 sides alone take 0.2 to 0.4 | 3 | code verification |
| W2 | the same on the mesh brought | its error is at least twice that of W1 | the brief: layers must improve it; two so that chance does not pass | 5 to 10 percent | 2 | code verification |
| P1 | nearly plane: a mirror plane of 21 x 21 points, one point moved by 1e-5 of its size and by 0.1 of its edge; three points | named, with number, distance within 1e-9 and place | D9 | as stated | exact | code verification |
| P2 | silent: the plane as it is; written with seven digits; a point moved by half an edge; a cylinder, a sphere, a sphere so large that its cap rises by 1e-3 of its size; a plane with a chamfered rim; the shapes above | no warning | D9 | none | exact | code verification |
| P3 | `import_mesh` and `check_case_mesh` with such a mesh, and without | the object of D10; without: the answer has the bytes of today | D10 | equal | exact | unchanged default output |

**Planted faults,** committed. M1: the direction on the rim is not held in the plane, so points leave the mirror plane (L2 must fail). M2: the last cell takes one level where the counts differ (L7 or L3 must fail). M3: the share of points on the plane is not asked for (P2 must fail). M4: distances above 1e-6 are measured against the longest edge of the whole group in place of the edge at the point (a row of P2 with one large face beside small ones must fail).

## Decision rule

Part 2 is met if P1 to P3 hold and M3, M4 are caught. Part 1 is met if L1 to L11, W1 and W2 hold and M1, M2 are caught; the item is then **done**. If only W2 misses because the mesh brought is already good, the item is **partial** and the numbers are reported. A missed row becomes a `*_known_miss`; no limit moves.

If the 85 degrees of L3 cannot be held at the rim, that is reported before anything else is built on it.

## Order

1. Part 2, a pull request by itself.
2. Part 1 in the library with L1 to L10, a second one.
3. The way in and the flow case (L11, W1, W2), with the second one or after it.

## Not covered

- The inside of a mesh that is brought is made anew (D1).
- Meshes with hexahedra, polyhedra or prisms, and layers on both sides of an inner wall.
- More than one direction at a sharp edge (F-1523, part 3), and a plate that begins within a plane (its part 2 with the Blasius friction). The item F-1523 stays partial; its part 4 is met by D8 for surfaces.

## Amendment 1 (2026-12-31, before any code and any run)

**A. The answers of the lead to the open questions of the registration.**

1. The inside is made anew (D1), and **the size wanted at a place is the local edge length of the mesh that was brought**. The filling can take it: its test for a cell that is too large (`is_bad` in `tetmesh.rs`) gets one more bound, the size at the centroid of the cell, with the factor `1 / sqrt(2)` that F-1527 (ADR 1631 D2, a pull request that is open) has for its boxes. The size at a place is the mean edge length of the brought cell that holds it, or of the nearest one by centroid. The cells themselves do not survive; a refinement inside does, roughly. A new row, L12: a box with edges of 0.1 whose middle third in each direction has edges of 0.05: in the new mesh the mean edge in the middle is at most 0.75 of the mean edge outside it, and each of the two is within a factor of 1.5 of that of the brought mesh. Without the size field (planted fault M5) L12 must fail.
2. Layers stop at the rim of a group that is not plane, and the report names that group.
3. The pressure loss of the half pipe (W1) is reported, not judged: another item looks at that value on tetrahedra.
4. No description of a tool changes. A wall group without layers is not pointed out by `import_mesh`: a file does not say with certainty which group is a wall.

**B. D9 has two weak places, found by reading it again before the code.**

- *The candidates.* A face with a point that is off its plane is a little larger than its neighbours in an even mesh. The 64 largest faces are then all tilted as soon as about a dozen points are off, and nothing is named. Now: the 32 largest faces, and 32 more spread evenly over the list of faces.
- *Rounded coordinates.* The plane of one small face of a mesh with rounded coordinates is tilted by more than `t` over the size of the group. Now: the best candidate is fitted by least squares to the points within `t` of it, and again while the number of such points grows, eight times at most. And rounding goes with the size of the coordinates, not of the group: `t` is 1e-6 of the larger of `D` and the largest coordinate.

A further condition: at least ten points lie on the plane. A strip of two or three faces that bends has half of its points on one plane as well.

Rows: P1 gets a case with 40 of the 441 points off, each by 1e-4 of the size; P2 gets the plane with seven digits also turned in space and moved by three times its size, and a strip of two quadrilaterals bent by five degrees. It also gets a floor that is plane over 8 of its 21 columns and then rises as a circle of radius 30 times its size: the sphere's cap is silent already by the ten points, so M3 needs this row.

## Amendment 2 (2026-12-31, before the code of part 1 and before any run with it)

**The 85 degrees at the rim, by hand.** The angle of a side face is that between the line from its cell's centre to its own centre and the plane's normal. For a right triangle with the legs `a` (off the rim) and `b` (along it) its tangent is `(b/6)/(a/3)`: 52 degrees for the pipe (0.049 and 0.125), 27 for equal legs. What adds to it is the lean of the column in the plane, and that comes only from a wall that is not square to the plane; pipe, bend and step are square to it. At 45 degrees between wall and plane the sum is still below 85 for triangles of that shape. So nothing speaks against D3; the runs decide, with L3 as it is.

**Four places where the rows and the design did not fit each other:**

1. *L5, bend.* The heights may grow by at most half the edge from point to point (F-1523). `inner` is 0.160 high and `outer` 0.099, so the points of `inner` in the first rows beside `outer` are lower: by hand 0.099, 0.124, 0.148, and full from the fourth row of 17. The limit is now: `outer` 100 percent, `inner` at least 75 percent (by hand 13 of 16 rows, 81 percent, less for the areas), and every point of `inner` that is lower is named by the report.
2. *D6, D7.* A point that two stacks share has a stack that neither asked for. It counts as full when it has that common stack, and the report names it with a reason of its own: "shares its points with the layers of another group". L6 leaves out the faces with such a point.
3. *D4.* What is kept along an edge between two planes, and averaged inside one, is the displacement and not the place. In exact numbers that is the same; in floating point a point that does not move keeps its bits, and the coordinate square to the plane too. The means are iterated until a sweep changes nothing above 1e-7 of the largest displacement; whether a triangle turns over is then checked exactly on what came out.
4. *D1, size field.* The size at a place is that of the brought cell with the nearest centroid, also where another cell holds the place: one search in place of two, and the same within a cell.

Also refused with the cause: a brought mesh with a periodic pair, whose two sides would no longer match.

## Amendment 3 (2027-01-01, after the first hosted run of the rows, run 53053947397, and before the change of the code)

The run had L10 and every row of pipe and step met, with the largest angle 84.1 and 69.1 degrees: D3 holds the 85 degrees at the rim, in the pipe by little. Missed were L12 (0.0583 in the middle, 0.0730 outside, a ratio of 0.80 against 0.75) and the full stack of bend and turned pipe: the inside could not be meshed with the heights asked, so all were halved. The turned pipe got 69,646 tetrahedra where the straight one got 23,200. No limit moves. Three changes:

1. *D1, the size at a place* is the **longest** edge of the brought cell with the nearest centre, not the mean one; the bound on the circumradius stays this length times `1 / sqrt(2)`. By hand: a wall triangle with legs of 0.049 and 0.125 has the circumradius 0.067, and the mean edge of the cells on it, near 0.08, allows 0.057. Every cell on such a triangle is then too large for ever, and the filling splits the surface again and again. With the longest edge, 0.134, it allows 0.095; a triangle without an obtuse angle has at most the longest edge over `sqrt(3)` or, with a right angle, over 2, so the surface brought never asks for a split by itself. In L12 the bound for even cells is 0.97 of the mean edge in place of 0.71. Whether this also cures bend and turned pipe is not known; the next run says.
2. *L8, the test:* it counted the points of the sharp edge in the shape as drawn. The filling that made the mesh brought had split that edge once. The row stands as written, "those of the 30 degree edge"; the test now takes the points from the mesh brought.
3. *L9:* the hash of the sphere, `5569c39629e12ecb`, is measured with the code of main at bde202011 in the same run; the new code gave the same.

## Amendment 4 (2027-01-01, before the code of its points and before any run of the rows L13 and L14)

Run 53059684263 missed L5 and L6 (bend and turned pipe with half heights), L8 (a fault of the test) and L12 (0.0799 in the middle against 0.0766 outside); the fillings of the pipe took up to 760 s. Its base was older than F-1676. Nothing of the limits moves.

1. *D1, the size at a place* becomes the **circumradius** of the brought cell with the nearest centre, and a new cell there may not have a larger one. A flat cell has a large sphere, so it counts with at most its longest edge over `sqrt(2)`, the bound of amendment 3. Why this one: the filling tests the circumradius, so it is compared with its own kind and needs no factor. A triangle of the surface is a side of a brought cell, whose circumradius is at least its own; so the surface never asks for a split by itself, which was the aim of amendment 3.

   *What was known when this was written:* a trial of four factors on the longest edge with the box of L12. Ratio of middle to outside: 0.92 with 0.71, 0.83 with 0.64, 0.78 with 0.58, and 0.72 with 0.5. For the cells of that box the circumradius is 0.5 of the longest edge, so L12 is expected to pass by little, and it is no independent check of this choice. Hence two more rows:

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| L13 | the straight pipe, brought with cells of about 0.05 in a box of 0.3 x 0.3 x 0.6 about the middle of its inside and its usual cells elsewhere; layers as in L1 | mean edge in the box and outside it each within a factor of 1.5 of the brought one; the ratio of the two at most 1.25 times the brought ratio | the first as L12; the second: a refinement may lose a quarter of its contrast | unknown | | code verification |
| L14 | the same in the bend, the box about the middle of its arc | as L13 | as L13 | unknown | | code verification |

   The box of L12 is judged by its own limits, unchanged. If L12 passes and L13 or L14 does not, the measure has failed.

2. *C1, a kink.* F-1747 found that the line between two columns at a kink can cross their common face many layers away from it. The report gives for the whole mesh the largest such lever, with its place and the number of faces above 1. C1: two stacks of bricks that meet at a kink of 0, 30, 60 and 90 degrees: none for 0, and else the closed form for thin bricks, `a sin(turn) / (2 h)` with the edge `a` along the wall and the height `h`, within 1 percent for `h = a / 1000`, at the place of the kink. It is told, not judged: equal heights beside a kink do not lower it, since it is about the edge length times the sine of the turn over the height.
3. *L8, the test:* the edge of 30 degrees lies between `upper` and `base`; the test asked `lower` for it, which ends at another edge. It now asks the two that have it.
4. *A smaller height is never silent.* Where the inside cannot be meshed with the heights asked and all are halved, the report has the message of the mesher beside the reason, also when it is that the points ran out.
5. *Time.* The time of a filling at a given number of cells is measured and written here, for the shapes of the rows and for one mesh of 0.2 to 0.5 million cells. It is reported, not judged.

## Amendment 5 (2027-01-01, after time measurements of the filling with a program outside the tests, runs of this machine and 53095545297; before any run of the rows with it)

Two causes of the slow and failed fillings. Neither touches a limit or a row.

1. *The filling runs away before it finds its way.* The mesher may add 100 points for each point of the surface. In the straight pipe its first refinement adds points without end and stops at that number; then it begins again with spaced points (ADR 1444) and gives the mesh. The first try is nearly all of the time. In a mesh that is brought the number of points wanted is known, so there the bound is 10 points for each point of the surface, or 4 times the points of the brought mesh if that is more. For every other mesh it stays. Where the points run out in both tries the heights are halved and the report says it in the mesher's words (amendment 4, point 4); where the second try gives the mesh, it is the one that the large bound gives too.
2. *Diagonals in the bare planes.* The layers push the points of a plane beside them together. A diagonal there that was a good one before need not be one after, and with coordinates that are rounded, as in a pipe turned in space, the recovery of the surface then halves edges without end. So the triangles of the planes beside the layers get the Delaunay diagonals before the filling (ADR 1468 has the exchange). Points, planes and groups stay. A triangle under layers never changes.

What was measured, heights as asked, one filling on `ubuntu-24.04`, the time with that of bringing the mesh left out:

| Shape | Tetrahedra brought | Cells in the new mesh | Main of 2027-01-01 with the layers | With 1 | With 1 and 2 |
|---|---|---|---|---|---|
| straight pipe | 16,397 | 42,803 | over 200 s (on another machine; 450 to 760 s before F-1676) | 13.7 s | 13.8 s |
| turned pipe | 30,181 | 84,930 | stopped after 400 s, the points ran out after 344 s | 31.7 s, heights halved | 20.9 s, full heights |
| bend | 8,269 | 31,290 | 3.2 s on another machine | not run | 1.5 s |

Without 2 the turned pipe has no full stack, so L5 would fail there.

## Amendment 6 (2027-01-01, before its code and before any run with it)

A filling whose first try ends without a mesh and whose second one, with spaced points, gives it (ADR 1444), says so in one line of the log: the seconds that the first try took and why it ended. So a slow filling can be explained later. It is a line of the log at the level `Info` and not a value of the answer, since a time would make two answers to equal input differ. It holds for every filling, not only with layers; no mesh changes. Where both tries fail the error is that of the first, as before.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T1 | the straight pipe of L1, whose first try runs out of points (amendment 5) | the line is there | the lead's request | there | | code verification |

## Amendment 7 (2027-01-01, after run 53098290000 and before the next one)

The run met L1 to L7, L9, L10, L12, L13, L14 and C1. L8, one half of L11, W1 and W2 have no result yet. The program and the limits do not change; two tests were wrong.

1. *L8.* Point 3 of amendment 4 was wrong. The edge of 30 degrees lies between `upper` and `lower`, as the row had it first. The test looked a group up by its place in the list that the shape was made from, but the reader of the file orders the groups by itself; so under the name `lower` it read the report of `top`. It now takes the place from the mesh and asks `upper` and `lower`. The program takes the names from the mesh too, so its reports had the right ones.
2. *L11, a surface file.* The test put the roof and the two sides of a box into one group. That group is not plane, so the layers stop at its edge, as the lead decided (amendment 1, A2), and the floor had its full stack on 48 percent of its area. The three are groups of their own now.
3. *W1 and W2* were cut after 45 minutes. The filling of the same pipe had ended in the test beside it, so it is the flow calculation that was still running. The test now prints its progress; iterations and time are looked at before anything is decided.

## Amendment 8 (2027-01-01, before its code and before any run with it)

The fault of the test in L11 can happen to a user too: several plane faces in one group are not plane together, and the layers stop there. The reason was told, but not what helps. Now `surface.layers.notes` has one line for each such group, with its name and the advice to give each plane face a group of its own. Without such a group the key is absent.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T2 | the box of L11 with the roof and both sides in one group `sides`, and with three groups | one line that names `sides`; no line | the lead's request | as stated | exact | code verification |

## Amendment 9 (2027-01-01, before its code and before any run with it)

F-1788 ([ADR 1844](1844-f1788-registration-wall-layers-at-sharp-edges-and-corners.md)) is built on this branch, since nothing of part 1 is on main. Two rows are touched:

1. *L8.* The edge of 30 degrees gets layers now. The row stays, with a sharper wedge: 12 degrees at the edge in place of 30, for which the best direction is 84 degrees from both sides and the limit is 80. The points without layers must be those of that edge and no others. The wedge of 30 degrees becomes a row too: no point without layers, and L1 to L4 as for the others.
2. *T2.* The box with the roof and both sides in one group is refused now; the test asks for it with `"incomplete": "allow"`, and also that it is refused without, with the name `sides`.

## Amendment 10 (2027-01-01, after run 53107967338 and before any result of W3 and W4)

The run met every row but W1 and W2. **W1 and W2 are missed.** The flow with layers did not come to rest: 3000 iterations in 5113 s without the residuals of 1e-6, and W2 was not reached. No friction was printed, so none is known. Both stay as the test `w1_w2_known_miss`, which runs only when asked for.

The case used `linear_upwind` with its usual gradient. That may not settle on tetrahedra, which F-1570 (ADR 1670) had found before, and there is a key of the case for it: `linear_upwind_gradient = "point_neighbours"`. Two new rows use it, with layers and without; limits, tolerances and the cap of 3000 iterations are those of W1 and W2. The test prints residuals, friction and flow every 100 iterations. `docs/meshing.md` tells users which gradient such a mesh needs.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| W3 | as W1, with `point_neighbours` | within 3 percent of 1 | that of W1 | 1 percent | 3 | code verification |
| W4 | as W2, with `point_neighbours` | its error is at least twice that of W3 | that of W2 | 5 to 10 percent | 2 | code verification |

What this does to the decision rule: it asked for W1 and W2, so F-1749 is **partial** at best until the lead says otherwise, also if W3 and W4 hold.

## Addendum 1 (2027-01-01): results of part 1

Rows L, T and C1 from run 53197233787, the flow from run 53124788358, both on `ubuntu-24.04`.

| Row | Result |
|---|---|
| L1, L2 | **met:** volumes and areas to 1e-13, planes to the same bits, the turned pipe to 2e-14. |
| L3 | **met** for the shapes of this record, 73.7 to 84.9 degrees. The wedge of 30 degrees, which amendment 9 added, has 85.33: a known miss of ADR 1844. |
| L4 | **met,** at most 0.8 percent of the faces above 70 degrees. |
| L5, L6, L7 | **met:** the pipes 100 percent, the step 90.3, the bend 100 outside and 77.8 inside. |
| L8 to L14, T1, T2, C1 | **met.** |
| W1, W2 | **missed** with the usual gradient (amendment 10). |
| W3 | **met:** with layers and `point_neighbours` the friction is 1.0296 times that of Hagen and Poiseuille, 3 percent is the limit. The pressure loss is 0.997. |
| W4 | **met:** without layers the friction is 1.130 times as large, an error 4.4 times that of W3. The pressure loss is 1.077. |

The flow converged after 165 iterations with layers and 140 without. The three planted faults are caught.

The pressure loss is reported and not judged. Because W1 and W2 are missed, the item is **partial**.
