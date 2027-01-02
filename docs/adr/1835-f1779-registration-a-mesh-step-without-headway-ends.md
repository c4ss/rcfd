# ADR 1835: F-1779 registration: a mesh step without headway ends with a message

Status: **REGISTERED 2027-01-01, before any measurement for F-1779.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1779-a-mesh-step-without-headway-ends.md` ([the brief](briefs/f1779-a-mesh-step-without-headway-ends.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 45020

## What was found

Run 53098290000 of F-1749 made the tetrahedral mesh of half a straight pipe, 14,336 triangles, with `tetrahedralize` and its defaults, without layers. It had not ended after 1400 s and had said nothing. The same pipe turned in space took 118.5 s together with writing and reading the file and had 120,538 cells.

**The cause is not known.** The fillings with layers of F-1749 were slow because the first refinement added points until its limit, 100 for each point of the surface, and the second one with spaced points gave the mesh (ADR 1805, amendment 5). That may be so here; no measurement says it yet.

## What is known from reading the code

- `tetrahedralize` and the volume part of the family `surface` (`volume_mesh`) use the same refinement and the same limit of points. What F-1676 bounded there is the recovery of the surface, not the refinement. So a user of `build_mesh` or `rcfd project build-mesh` with a surface file **can probably reach it**, and up to eight more tries with finer edges may follow. The family makes the surface again with even triangles first, which may avoid it. Row D3 decides.
- With a Gmsh script the mesh is Gmsh's own; this mesher does not run. `rcfd` has no command `mesh`; its commands that make a mesh of a surface are those two.
- A case with `[dynamic_mesh.remeshing]` fills a box with it once, at the start.
- Nothing is written while it runs.

## Measurements

A program on a branch for runs only, `ubuntu-24.04`, one thread, each case at most 600 s. The mesher gets lines for this branch that print, and change no result.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| D1 | half a pipe, straight and turned, with 32, 40, 48 and 64 edges round and steps along in proportion: for the first and the second try the time, the rounds, the points and the cells still bad, about every 5 s | none, reported | a diagnosis | unknown | | code verification (measured only) |
| D2 | where the last 1000 points before the end of a try lie: the smallest box around them, the shortest distance to the nearest point before them, and why their cells were split (radius over shortest edge, or size) | none, reported | a diagnosis | unknown | | code verification (measured only) |
| D3 | the same surfaces as an STL file through `rcfd project build-mesh --family surface`, with a size equal to their edges: time, and which try gave the mesh | none, reported | a diagnosis | unknown | | code verification (measured only) |
| D4 | where the time of a round goes: the search for bad cells, the insertion, the sorting of cells into inside and outside | none, reported | a diagnosis | unknown | | code verification (measured only) |

**What would show which cause.** Points that grow evenly while the bad cells do not fall, in a small box with ever shorter distances: a refinement that runs away at a place. Points all over the volume: a size that cannot be met. Few points and much time: a search that is slow, so not a question of headway at all.

## What is wanted, not yet designed

1. A step that makes no headway ends, with a message that names the place and the reason.
2. No step of the mesher is silent for more than about 10 s.
3. Meshes that are made today stay as they are to the bit. A smaller default limit of points would change that, so it is the maintainer's decision; the first thing to design is a limit on headway.

The repair gets its design, rows and planted faults in an amendment, after the lead has seen the numbers.

## Decision rule

This registration is **todo** until the repair is done. The measurements decide the rank only: first if D3 shows that a user reaches it, later if not.

## Addendum 1 (2027-01-01): the measurements

Run 53108415645, `ubuntu-24.04`. "Least distance" is that from a new point to the nearest old one, among the last 1000 points of a try. The pipe has a radius of 0.5 and a length of 4.

**D1 and D2, the mesher alone:**

| Pipe, edges round | First try | Least distance | Second try, spaced points | Whole call |
|---|---|---|---|---|
| straight, 32 | ends after 0.1 s | 6e-3 | 0.0 s | 2.6 s |
| straight, 40 | gives up after 593 s with 288,120 points | 9e-19, median 2e-18 | 0.1 s, 2014 points | stopped at 600 s |
| straight, 48 | 401,043 points after 532 s, not ended | not seen | not reached | stopped at 600 s |
| straight, 64 | 413,074 points after 452 s, not ended | not seen | not reached | stopped at 600 s |
| turned, 32, 40, 48 | ends after 0.2, 0.9 and 1.7 s | 2e-3 or more | 0.2, 0.8 and 0.8 s | 8.3, 18.1 and 30.0 s |
| turned, 64 | ends after 74.3 s | 3e-15 | 12.4 s | 152.4 s |

- **The cause is shown for the straight pipe with 40 edges:** the first try runs away. After a few rounds about 600 cells are bad; from about round 85 on the points and the bad cells nearly double from round to round, 1,308,722 bad cells at the end. The last 1000 points are 1e-18 from the nearest one, which is the rounding error and not a length. They lie along the wall over most of the length, not at one spot. The pipes with 48 and 64 edges grow in the same way; their last points were not seen, as the program was stopped.
- **The turned pipe with 64 edges runs away too, at one spot:** its last 100 points lie in a box of 1e-9. It ends by itself after 80 rounds, and the mesh is that of the second try.
- The second try never ran away in the cases that reached it.

**D4:** nearly all of the time of a refinement is the insertion of points; search and sorting take under 1 s in all cases.

**D3, the same surfaces as STL files through `rcfd project build-mesh`,** with 32, 48 and 64 edges: all six gave a mesh, and each refinement took 0.1 s or less. The remesher makes even triangles, and with them nothing ran away. The whole call took 3, 9 and 33 s for the straight pipe and 3, 10 and 31 s for the turned one. So most of that time is in another step, which was not measured, and that step is silent for longer than 10 s as well.

**Can a user reach it?** Not seen through a surface file without layers. With `layers` (F-1749) the surface under the layers is uneven. A finished mesh has the small limit of points there, and its first try still ran out after 15 s in the straight pipe. A surface file with `layers` has the large limit, so by reading it can run as long as the cases above. This was not measured.

**What it means for the repair, a proposal:** a try ends as soon as a new point lies nearer to an old one than a very small part of the shortest edge of the surface. In the tries above that gave the mesh, no such point was seen among the last 1000. That stops the runaway within seconds and needs no smaller limit of points. A mesh that is made today with such points in it would change, so the first row of the repair has to compare the meshes of today.

## Amendment 1 (2027-01-01, before the code of the repair and before any run with it)

The lead has seen the numbers and asked for the repair of the proposal. The rows of the repair are below; D1 to D4 stay as they are.

**H1, the ending.** A try of the refinement ends when the point that it is about to add lies nearer to a corner of the cells it replaces than `d`. It then fails like a try that ran out of points, so the second try with spaced points follows, as ADR 1444 has it.

**H2, the distance `d`, by reasoning.** In a Delaunay mesh the centre of a cell's sphere has no point nearer than the radius, and only cells with a radius of more than twice their shortest edge are split. So a refinement in order makes no edge shorter than the shortest that is there. Much shorter ones come only where the cells are not Delaunay, after flips or at the surface, and then each makes a shorter one. Two bounds follow:

- *from above:* `d` has to be far below the shortest edge `L` of the surface, so that a narrow place or a flat cell, which can rightly need points a good deal nearer than `L`, is not taken for a runaway. A millionth of `L` is that, and it is the number by which the recovery of the surface already tells halving without end (ADR 1468 D2).
- *from below:* `d` has to be far above the rounding error, or the distance says nothing. Coordinates of a body of size `D` are rounded to about `1.1e-16 D`; a centre is the result of some dozens of operations. So `d` is at least `64 x 2.2e-16 x D`.

`d = max(1e-6 L, 1.4e-14 D)`. The second bound counts only where the body is more than 7e7 times as large as its shortest edge.

**H3, for whom.** Only where a second try follows, that is with `limit_face_angle` on, which is the default. Without it nothing changes. `TetOptions::stop_without_headway`, on by default, switches the ending off; it is there so that the meshes can be compared.

**H4, what is told.** The reason names the place, the distance and the shortest edge of the surface. If the second try gives the mesh, the report has it as `first_try`, the reply of `build_mesh` as `surface.first_try`, and the log has it with the time lost. If neither gives a mesh, it is the error.

**H5, progress.** The refinement writes a line to the log every 10 s with the points added and the cells still to improve.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| E1 | the meshes of today with and without the ending: box, cube, ball, torus, cylinder, pipes and half pipes up to 32 edges round, straight and turned, with a size and with sweeps, as a test; on a branch for runs only also the 57 sizes each of the shapes of ADR 1760 through `volume_mesh` | equal points, cells and surface, bit for bit | the lead's request | equal | exact | unchanged default output |
| E2 | half a straight pipe with 40, 48 and 64 edges round | each has a mesh without errors; `first_try` names a place inside the box round the pipe | the lead's request; time reported, each cut at 600 s | a minute or less | | code verification |
| E3 | the same turned in space | the mesh without the ending, bit for bit | as E1 | equal | exact | unchanged default output |
| E4 | a surface file of the pipe with `layers` on its wall through `build_mesh`, before and after, once F-1749 part 1 can be used with it | after: a mesh, or a refusal with the place; time reported, each cut at 600 s | the lead's request | | | code verification |
| E5 | the existing tests | pass, none edited | rules | pass | exact | unchanged default output |

**Planted faults,** committed. M1: the ending never comes (E2 with 40 edges must fail). M2: `d` is a tenth of `L` instead of a millionth (E1 must fail).

If a mesh of E1 or E3 changes, the work stops there and the lead is told which and how.

**Decision rule.** **Done** if E1 to E5 hold and both faults are caught. The step of `build-mesh` that is silent for 30 s is F-1786, not this item.

## Addendum 2 (2027-01-01): results of the repair, run 53119741478 (`ubuntu-24.04`)

| Row | Result |
|---|---|
| E1 | **met:** every mesh of the test is equal with and without the ending, and none of the 342 cases of the sweep changed. In half pipes with a size the first try now ends early where it ran out of points before, and the second gives the same mesh. |
| E2 | **met:** 40, 48 and 64 edges round give 26,776, 39,411 and 72,734 cells in 8.3, 13.8 and 34.3 s, second try included. With 40 edges the first try took 593 s before (addendum 1, another run). The place is inside the box round the pipe in each. |
| E3 | **met:** 47,400, 71,627 and 120,538 cells, equal with and without. With 64 edges the first try ends after 33.5 s and the second gives the mesh. |
| E4 | **open:** it needs `layers`, which is not on main yet. |
| E5 | **met but for one test that fails without this too:** the existing tests of the mesher and of what uses it pass, none edited. In `rcfd-mesh` `nc1_camber_seam_h_refuses_the_reference` of `f726_cgrid_staggered` failed. It makes no tetrahedra, and the list of known failures on Linux has it since F-1311 (`docs/investigations/f1311-linux-gate/skip-list.tsv`). |

Both planted faults were caught, M1 by E2 and M2 by E1. Clippy is clean.

## Addendum 3 (2027-01-01): row E4, run 53163373467 (`ubuntu-24.04`)

Half a straight pipe as an STL file through `build-mesh` with four layers on its wall, in a trial merge with the branch of ADR 1805. "Before" is the same program with the fault M1, so without the ending.

| Edges round | Size asked | After | Before | Mesh |
|---|---|---|---|---|
| 40 | 0.11 | 2 s | 3 s | 10,549 cells, the same `content_hash`, steepest face 71.8 degrees |
| 64 | 0.07 | 13 s | 13 s | 28,772 cells, the same `content_hash`, steepest face 72.8 degrees |

**E4 is met:** each has a mesh. The first try did not run away here, with the ending or without: a surface file is given new triangles before it is filled, and the layers lie between them and the filling. So this row shows that the ending does no harm there, and not that it was needed.

By the decision rule the item is **done**: E1 to E5 hold, and both faults are caught.

## Amendment 2 (2027-01-02, before any run with its row)

In the job of the pull request (job 164755720897, Windows) E1 passed with the fault M2 in it, so the fault was not caught. In run 53119741478 (Ubuntu) it was: E1 ended there at the half pipe with sweeps, the 24th of its 33 meshes, and the 23 before it had not changed. The probable reason for the difference is that sine and cosine of the two systems differ in the last digit, which gives the refinement other points; this was not looked at further. So E1 sees a `d` that is too large only by chance. No clock is in it.

E1 stays as it is. The size of `d` gets a row that looks at it directly, in the test of E2, whose first try runs away on both systems. M2 names that test now.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| E6 | the distance that `first_try` names in E2 with 40 edges | at most a millionth of the shortest edge of the surface, and 5 percent for the two digits of the message | H2 | 3e-17 | 1e8 | code verification |

With M2 the try ends at the first distance below a tenth of that edge. The distances of a runaway shrink from round to round, so this is expected far above a millionth of it; the run has to show it, on Ubuntu and on Windows.

## Addendum 4 (2027-01-02): row E6, run 53233850118 (`ubuntu-24.04` and `windows-latest`)

| System | Distance at the end of the first try | Limit | With the fault M2 | With the fault M1 |
|---|---|---|---|---|
| Ubuntu | 1.4e-17 m | 3.8e-8 m | 3.1e-3 m, caught | caught |
| Windows | 1.8e-16 m | 3.8e-8 m | 5.5e-4 m, caught | caught |

**E6 is met,** and both faults are caught on both systems. The two systems do take other points, as the places and the numbers of cells differ (26,776 and 26,465 cells for the same pipe). The item stays **done.**
