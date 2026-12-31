# ADR 1760: F-1676 registration: the volume mesher ends with a mesh where its budget of points ran out

Status: **REGISTERED 2026-12-31, written after the diagnosis and before any product code and any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1676-steiner-budget.md` ([the brief](briefs/f1676-steiner-budget.md)) under [agent-rules.md](../process/agent-rules.md), version 10. Base: f1534-land at 9c60ebdbb, which is main 35cb3f8de with pull request 1514.

Size (agent): done; 1; 0; 0; 200000

## Acceptance, by clause

- **a** the diagnosis: how often the mesher fails over a series of general shapes and sizes, and where its points pile up;
- **b** every case of the series gets a mesh, or a clear message that names the place, within a bounded time;
- **c** shapes that gave a mesh before keep it byte for byte, unless this record says why not;
- **d** the pipe of F-1534 at the size 0.02 meets the registered limits of G2 in [ADR 1639](1639-f1534-registration-step-and-iges-files-of-the-family-surface-through-the-user-s-gmsh.md).

## The diagnosis

A program outside the repository ran the unchanged code of the base: `remesh`, then `tetrahedralize`, as `volume_mesh` does. Shapes in millimetres: a box 20 x 30 x 40; a pipe with radii 10 and 20, 50 long; a bent pipe with radii 10 and 16, a quarter turn of radius 40; a ball of radius 10 in a box of 40; a plate 50 x 30 x 2; a pipe with a wall of 2 (radii 18 and 20, 50 long), added because thin walls are common; and the pipe that Gmsh wrote from the STEP file of F-1534, which it writes as the same triangles in STL. 76 sizes from 60 down to 2.8, each 4 % smaller, with `curvature_angle` 0.5, 0.8 and 1.05.

| Shape | Cases | No mesh | of these the surface crosses itself |
| --- | --- | --- | --- |
| box, plate, ball in a box | 684 | 0 | 0 |
| bent pipe | 228 | 3 | 3 |
| pipe | 228 | 36 | 12 |
| pipe of F-1534 | 228 | 8 | 8 |
| pipe with a thin wall (103 cases, then stopped) | 103 | 51 | 33 |

**Cause 1: the remeshed surface crosses itself.** The input is sound. Where an edge is long against the curve or the wall, the remesher makes triangles that cut through others. In the pipe of F-1534 at 0.02 a triangle of the outer wall has all three points on the rim, so it lies flat over the end face. No tetrahedra can hold two triangles that cross, so the mesher halves edges there until its budget is gone: 17700 points on a surface of 154 triangles, all along one side of the pipe at x between 9 and 20 mm. The surface is made in no time; the vain search takes the minute.

**Cause 2: a coarse surface that does not cross itself but has very sharp corners.** 24 cases of the pipe and 18 of the thin one, at 20 to 60 mm: the circles have become triangles whose corners nearly touch. Halving at a sharp corner makes the next edge miss in turn, without end. The error is then the budget, or "duplicate point in tetrahedralisation".

**The time.** The boundary is recovered up to six times, and four of these repeat a step that ended the same way before. With a sound ball of 642 points beside such a corner the error takes 81 s, with 2562 points one single step takes over a minute. So the time is not bounded in practice.

**A trial** in the same program: with smaller edges only where the surface crosses itself, and smaller edges everywhere for cause 2, all 1140 cases of the first five shapes and all 228 of the pipe of F-1534 gave a mesh, after at most 2 more tries. The pipe at 0.02 took 0.1 s for 323 cells, 4.9 % below the volume of its input. The thin pipe needed up to 5 more tries.

## Design

All of it is in `volume_mesh` and what it calls. `remesh` and its results stay.

- **D1, crossings.** `crossings(surface)` lists the pairs of triangles that meet away from their common points, by the exact predicate. It uses a tree of boxes, so it costs little beside the remesher.
- **D2, finer where it crosses.** If the remeshed surface crosses itself, the input is remeshed again. In the box of each triangle concerned the edges are at most half of that triangle's longest edge. With more than 100 such triangles the whole surface gets finer instead, as in D3.
- **D3, finer everywhere.** If the surface is sound and there is still no mesh, or one with faces above the limit of 85 degrees, no edge may be longer than half of the longest one so far.
- **D4, an end.** At most 8 tries more, and none once the surface has more than 8 times the triangles of the first try and 2000. A mesh with faces above the limit is kept as the last resort: if no later try is better, it is returned as today.
- **D5, a bound.** Inside `volume_mesh` the recovery of the boundary ends at 10 points for each point of the surface and 2000. The largest need of a case that succeeded in the diagnosis was 5.2 for each point, on a surface of a few dozen points. `tetrahedralize` by itself keeps its budget.
- **D6, no repeats.** A recovery that ran out of points is not repeated with the same surface, and not for the spaced refinement, which begins with the same recovery. That changes no result, since each repeat ends the same way. It holds for `tetrahedralize` too.
- **D7, an input that crosses itself** is looked for only when the remeshed surface crosses itself. It is refused at once, with the place.
- **D8, the message.** After the last try: what is wrong, near which point, the longest edge there, and the advice to give a smaller size.
- **D9, it is said.** `Volume` tells the number of tries and the smallest edge asked for. The answer of `build_mesh` gets `surface.refined` with both, only when there was more than one try. The recipe is unchanged: the parameters give the same tries again.

**The edges may become smaller than `size_min`** at such places. It is a limit for the curvature, and the mesh would not exist otherwise.

**Clause c by construction, with two exceptions.** The first try is today's. A surface that crosses itself never gave a mesh in the diagnosis. The exceptions: a recovery that needs more than the bound of D5 and would still end well (measured by B1); and a mesh with faces above 85 degrees, for which a better one is now looked for. `build_mesh` refuses such a mesh today, since the mesh check calls it an error.

## Checks

New tests: `crates/rcfd-mesh/tests/volume_tries_f1676.rs` and `crates/rcfd-workspace/tests/volume_tries_f1676.rs`. "Series" is that of the diagnosis; the tests take every fourth size, the program outside the repository all of them.

**Held out,** run once after the code is final: 60 cases each of a pipe with radii 7 and 11 and length 35; a bent pipe with radii 6 and 8 and a third of a turn of radius 30; two balls of radius 6 and 9 in a box 60 x 30 x 30, 2 mm apart; a plate 40 x 40 x 3 with a round hole of radius 8; and a cylinder of radius 10 and length 60. Size from 1.5 to 40 mm, evenly in the logarithm, angle from 0.4 to 1.1, both from a generator that starts at 0x1676.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | b | the series without the thin pipe: cases without a mesh | 0 | acceptance | 0 | 1 | solution verification |
| S2 | b | the thin pipe: cases with neither a mesh nor a message with the place | 0 | acceptance | 0 | 1 | solution verification |
| H1 | b | the held-out cases with neither; cases without a mesh reported | 0 | acceptance | 0 | 1 | solution verification |
| T1 | b | the longest case of S1, S2 and H1 on this machine, four at a time | 30 s | "bounded" | 5 s | 6 | solution verification |
| V1 | b | each mesh: cells positive, volume against its surface, faces above 85 degrees counted | 0; 1e-10; reported | V1 of ADR 1444 | 0; 1e-14 | 1e4 | code verification |
| B1 | c | series and held-out cases, base against head: meshes with no face above 85 degrees that changed | 0 | acceptance | 0 | exact | unchanged default output |
| B2 | c | every existing test, unedited, `baseline_hashes` among them | 0 failed | rule 7 | 0 | exact | unchanged default output |
| G1 | d | the pipe of F-1534 at 0.02 and 1.05 through `build_mesh`, from the triangles that Gmsh wrote | below pi (0.02^2 - 0.01^2) 0.05 by more than 0 and at most 10 % | G2 of ADR 1639 | 6 % | 1.6 | solution verification |
| G2 | d | the same by hand from the STEP file with a real Gmsh, and at 0.02 with the angles 0.5 and 1.0 | as G1 | G2 of ADR 1639 | 6 % | 1.6 | solution verification |
| X1 | b | `crossings`: two boxes that cross; two that lie apart; a pipe; a triangle folded flat onto its neighbour; two triangles in one plane that overlap | some; none; none; that pair; that pair | D1 | as stated | exact | code verification |
| X2 | b | a surface that crosses itself as an input | refused; the place named within the size of the crossing | D7 | as stated | exact | input refused |
| X3 | b | a case with 0 more tries allowed | the message of D8 with a place on the surface | D8 | as stated | exact | input refused |
| D6 | c | the coarse thin pipe straight to `tetrahedralize`: text of the error; points spent | that of the base; reported by hand as time | D6 | equal | exact | code verification |
| R1 | b | `surface.refined` of G1 and of a box; `verify` of G1 | there, with its numbers; not there; equal | D9 | as stated | exact | code verification |

**Planted faults,** a patch each: (1) no try after the first: S1 and G1 must fail. (2) `crossings` looks only at triangles without a common point: X1 must fail.

## Decision rule

A miss of S, H, T, V, B1, G1 or X: not merged as it is, or the ADR says by an amendment what is left out. B2 is the pull request's. Until the whole test list has run: **partial**; then done.

## Not covered

- **How well a coarse mesh fits.** A pipe whose circles become triangles gets a mesh today that holds up to 60 % less than the shape, or with a thin wall 72 % more. These cases keep their mesh by clause c.
- The remesher itself, which makes the crossings. A repair there would change meshes that are good today.
- Other callers of `tetrahedralize`, which get only D6.
- Shapes whose input crosses itself: they are refused, not repaired.

## Amendment 1 (2026-12-31): what the first code showed

Written after the first form of the code had run the series and most of the held-out cases by hand, and before the final code. No limit above changes.

- **D5, a second bound.** Some cases of the thin pipe and of the held-out pipe did not end in minutes, before this change and after it. The recovery had closed in on a corner with edges of 1e-9 to 1e-11 m, and there each further point takes long. [ADR 1468](1468-f1377-registration-the-stl-surface-that-gives-no-mesh-on-linux.md) stops the first recovery at an edge of 1e-6 of the shortest one, but not the later ones. Inside `volume_mesh` this rule now holds for every recovery. B1 measures whether a mesh changes by it.
- **D6, one half only.** The second half stays: the recovery is not repeated for the spaced refinement. The first half would have changed lines that the planted fault of ADR 1468 names, and that file is not to be edited. With the bounds of D5 the repeat costs little.
- **The held-out cases are no longer held out,** since 297 of the 300 were seen: all had a mesh, one of them with a face above 85 degrees; the other 3 were among those that did not end. They now count with the series. **New held-out cases,** run once on the final code, 60 of each and from a generator that starts at 0x2676, with the same ranges of size and angle: a pipe with radii 5 and 14 and length 60; a bent pipe with radii 9 and 12 and half a turn of radius 25; two balls of radius 4 and 11 in a box 60 x 30 x 30, 3 mm apart; a plate 50 x 50 x 2 with a round hole of radius 12; a cylinder of radius 4 and length 50.
- **B1 against a base that does not end.** Each case of the base gets 60 s in total. A base that is still running then counts as one without a mesh, and the number of these is told.

## Addendum 1 (2026-12-31): results

Code: c5f3c0c79; no product code changed after it. By hand on Windows with four cases at a time, and hosted on c9793f32e: **98 passed, 11 ignored** on Windows (52948772515) and on Linux (52948789212), each at the first run. The ignored tests are earlier known misses and long sweeps.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| S1 | 0 without a mesh | 0 of 1368 | yes |
| S2 | 0 with neither | 0 of 228; every one has a mesh | yes |
| H1 | 0 with neither | 0 of 300 new held-out cases; every one has a mesh | yes |
| T1 | 30 s | series 2.8 s; held out 17.6 s (12496 triangles, two tries) | yes |
| V1 | 0; 1e-10; reported | 0 cells not positive; 9.2e-15; two meshes with faces above 85 degrees, below | yes |
| B1 | 0 changed | 0: 1450 cases of the series and 274 held-out ones have the bytes of the base | yes |
| B2 | 0 failed | the named ones pass, those of the mesher among them; the whole list is the pull request's | open |
| G1 | 0 to 10 % low | 323 cells; passed on both systems | yes |
| G2 | 0 to 10 % low | from the STEP file with Gmsh 4.15.2, angle 0.5: 838 cells, 3.0 %; 1.0: 272, 7.8 %; 1.05: 323, 5.9 %; `verify` equal | yes |
| X1, X2, X3, R1 | as stated | as stated, both systems | yes |
| D6 | equal text | equal; the time falls from 16.8 to 8.6 s | yes |

**How often the base gave no mesh:** 134 of the 1596 cases of the series, 5 of them because it was still running after 60 s: thin pipe 87, pipe 36, pipe of F-1534 8, bent pipe 3. Of the new held-out cases 20, 3 of them still running. The first held-out cases, which now only count as seen: 20 of 300 before, 0 now.

**Meshes that changed although the base gave one:** 12 of the series and 6 new held-out ones. Each had 1 to 39 faces above 85 degrees at the base and has none now. This is the second exception of the design.

**Two cases still have such faces:** a plate with a hole, one new held-out case (15 faces) and one of the first ones (7 faces). No later try was better, so they keep the mesh of the base, and `build_mesh` refuses it as it did before. **So for these two the family gives no mesh, but a message with the place of the worst face,** which is what clause b asks for.

**Not run yet:** the three planted faults, and the whole test list.

By the decision rule: **partial** until the pull request has run both; no registered limit is missed.
