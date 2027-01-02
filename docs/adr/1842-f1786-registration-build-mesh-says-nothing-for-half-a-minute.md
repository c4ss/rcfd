# ADR 1842: F-1786 registration: build-mesh says nothing for half a minute

Status: **REGISTERED 2027-01-01, before any measurement for F-1786 and before any code.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1786-build-mesh-says-nothing-for-half-a-minute.md` ([the brief](briefs/f1786-build-mesh-says-nothing-for-half-a-minute.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 33795

## What was found

`rcfd project build-mesh --family surface` with an STL file of half a pipe, 14,336 triangles, took 31 to 33 s in run 53108415645 of F-1779 and wrote nothing meanwhile. Each refinement of the volume took 0.1 s of it. With 8,064 triangles it took 9 to 10 s, with 3,584 about 3 s. The time grows a little faster than the square of the number of edges along a side.

Which step takes the time is not known. Candidates are the remesher of the surface, the search for triangles that cross, the repair of steep faces after the refinement, and the search for the faults of the surface.

## Plan

1. One profile of the release program with `perf` on that surface, `ubuntu-24.04`.
2. If the time is in a loop over all pairs, it gets a search by place. The meshes stay equal to the last bit.
3. Otherwise the step writes a line to the log every 10 s, as the refinement does (ADR 1835 H5).

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| B1 | the share of each step in the time, from the profile | none, reported | a diagnosis | unknown | | code verification (measured only) |
| B2 | after a repair: the meshes of the three pipes, straight and turned, and those of the existing tests | equal to the last bit | the lead's request | equal | exact | unchanged default output |
| B3 | after a repair: the time of the pipe of 14,336 triangles; or, with lines of progress, the longest silence | at most 10 s | the lead's request in F-1779, no step silent for more than about 10 s | unknown | | code verification |

The design of the repair and its planted fault come in an amendment after B1.

## Decision rule

**Done** if B2 and B3 hold and the planted fault is caught.

## Addendum 1 (2027-01-01): the profile, run 53158455643 (`ubuntu-24.04`)

B1, the pipe of 14,336 triangles, straight and turned, each about 33 s:

| Step | Straight | Turned |
|---|---|---|
| the remesher looks for the place of the surface nearest to a point (`closest_on_triangle`, and the loop over the triangles, which the compiler put into `remesh_once`) | 81 % | 75 % |
| the filling of the volume, all of it | about 15 % | about 20 % |

`SurfaceQuery::closest` measures every triangle of the surface for each point it is asked about. That is case 2 of the plan: a search by place.

## Amendment 1 (2027-01-01, before the code and before any run with it)

**D1.** `SurfaceQuery` keeps a `BoxTree` ([ADR 1675](1675-f1571-registration-a-report-of-the-shape-of-a-closed-surface.md) D9) over the triangles and measures only those whose box can hold the nearest place. The answer stays that of the loop over all: the least squared distance as computed, and of equal ones the triangle with the lowest number.

**D2, rounding.** A distance as computed can be a little less than that to the box. So a box counts as near while it is not farther than the best distance plus 1e-6 of the diagonal `D` of the surface. In a triangle of height `h` the place is computed to about `1e-16 (D / h)^2` of its length. For `h` above `1e-4 D` that is 1e-8, a hundredth of the allowance. Thinner triangles are measured for every point, as today, and so are all triangles for a point farther than `D` from the box round the surface.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| B4 | the answer for points on, near and far from a box, a pipe and a surface with needles, on planes of symmetry too, against the least over the triangles taken one by one: place, triangle and weights | equal bits | D1 | equal | exact | unchanged default output |
| B5 | B2 through `build-mesh`: pipes of 3,584, 8,064 and 14,336 triangles, straight and turned, before and after: `content_hash` | equal | B2 | equal | exact | unchanged default output |

B3 is measured in the run of B5. **Planted faults,** committed: M1, of equal distances any triangle may win; M2, a box counts as near only within half the best distance. B4 must catch both.

## Addendum 2 (2027-01-01): results, run 53182228046 (`ubuntu-24.04`)

| Row | Result |
|---|---|
| B2, B5 | **met:** the six pipes have the same `content_hash` before and after. |
| B3 | **met:** the pipe of 14,336 triangles takes 7.3 s straight and 8.6 s turned in all, so no step can be silent for 10 s. Before it took 62 and 58 s in this run, and about 33 s in that of the profile. |
| B4 | **met:** no other answer at 12,836 points over five surfaces. |

| Triangles | Before, straight and turned | After |
|---|---|---|
| 3,584 | 4.8 s, 4.2 s | 1.6 s, 1.4 s |
| 8,064 | 17.1 s, 17.6 s | 1.9 s, 2.6 s |
| 14,336 | 62.5 s, 57.6 s | 7.3 s, 8.6 s |

Both planted faults are caught by B4. Clippy is clean. Of the other tests of `rcfd-mesh` only `nc1_camber_seam_h_refuses_the_reference` of `f726_cgrid_staggered` failed, which makes no such surface and is on the list of known failures on Linux. The job ended that step there, so `surface_volume_f1497` of `rcfd-workspace` was not run in it; the checks of the pull request run it.

By the decision rule the item is **done**. Larger surfaces still take longer than 10 s in all, and then most of it is the filling, which writes a line every 10 s once F-1779 is in main.
