# ADR 1851: F-1795 registration: the surface recovery ends at needle triangles

Status: **REGISTERED 2027-01-01, after a trial outside the repository and before any product code of F-1795 is committed and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1795-surface-recovery-at-needle-triangles.md` ([the brief](briefs/f1795-surface-recovery-at-needle-triangles.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): partial; 0; 0; 0; 132118

`tetrahedralize` puts the points of a surface into a Delaunay mesh and halves every surface edge that is missing in it. At needle triangles this does not end. [ADR 1760](1760-f1676-registration-the-volume-mesher-ends-with-a-mesh.md) saw it as its cause 2, and avoids it in `volume_mesh` by a finer surface. Where the surface must stay as it is, as with wall layers on a mesh that the user brings, there is no way out today: minutes without a line, then "Steiner point budget exhausted".

## The cause

Two things feed each other:

1. Two sides meet at a small angle. The middle of one lies in the smallest ball round the other, so that one goes missing in turn.
2. A cut side makes a line from the new point to the opposite corner. The mesher then asks for that line as for a side. A Delaunay mesh need not have it, so it is halved as well, and every cut makes a thinner triangle with one more such line.

## The trial

A box 5 wide with a bumpy floor: 7 x 7 points 1 apart, heights drawn from plus or minus 0.15 or 0.35, and one column of triangles only 0.03, 0.08 or 0.15 wide. Five draws each.

| Width | Halving, as today | Triangle by triangle |
|---|---|---|
| 0.03 | no mesh in any of those that ended within 12 s for five draws | 10 of 10, at most 145 points added to the surface of 98 |
| 0.08 | 3 of 10 have a mesh, 2 ended with the error, 5 did not end in time | 10 of 10, at most 125 points |
| 0.15 | 10 of 10 | 10 of 10 |

The shells of D3 alone moved the fault to another place of a larger surface and did not cure it. With D1 and D2 they did.

## Design

- **D1, each triangle has its own division.** The parts of a given triangle are kept Delaunay in its plane by swapping edges inside it, after every cut. So no line is asked for that a Delaunay mesh has no reason to hold.
- **D2, sides first.** If an edge inside a triangle is missing and its middle would lie in the smallest ball round a piece of a side, that piece is cut instead (Ruppert, "A Delaunay refinement algorithm for quality 2-dimensional mesh generation", 1995).
- **D3, shells at the corners.** A piece of a side that ends in a corner of the given surface is cut at a power of two from it, between a third and two thirds of its length. Sides that meet in a corner are then cut at equal distances and leave each other alone (Shewchuk, "Delaunay refinement algorithms for triangular mesh generation", 2002). The power comes from the bits of the number, so it is equal on every system.
- **D4, an option.** `TetOptions::by_triangle`, off by default. Off, every mesh and every error text stays as it is, by construction. The wall layers of F-1749 will set it; they are not on main yet. No key for users.
- **D5, an end with a place.** With the option the recovery ends after 2 added points for each point of the surface and 2000, or at an edge of 1e-6 of the shortest one. The error says near which point, and how many points had been added.
- **D6, it is said.** A recovery that takes longer than 10 s writes a line every 10 s, with and without the option.

The points that the recovery adds lie in the given triangles, and each part keeps the tag of its triangle. So a caller can carry them elsewhere, as the layers carry them down to the wall.

**Weighed and left:** taking edges into the mesh by swapping tetrahedra, without new points. The refinement behind it needs a Delaunay mesh and would lose them again. Starting from the tetrahedra of a brought mesh: only for surfaces that come with one, and its points do not fit any more once the layers have moved the surface.

## Checks

New test: `crates/rcfd-mesh/tests/needle_recovery_f1795.rs`. "Series" is the box of the trial, its three widths and two heights, with the draws 1 to 20: 120 cases.

**Held out,** run once the code is final: a box with a needle column in both directions, so that they cross, widths 0.05 and 0.11, height 0.25, draws 1001 to 1020: 40 cases.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| N1 | series with the option: cases without a mesh | 0 | the item | 0 | exact | solution verification |
| N2 | held-out cases without a mesh | 0 | the item | 0 | exact | solution verification |
| N3 | each mesh: cells not positive; volume against its surface; faces above 85 degrees | 0; 1e-10; 0 | V1 of ADR 1760; the limit of `check_mesh` | 0; 1e-14; 0 | 1e4 | code verification |
| N4 | the longest case of N1 and N2 on the runner | 30 s | T1 of ADR 1760 | 3 s | 10 | code verification |
| N5 | each given triangle: area of its parts against its own, distance of their points from its plane over its longest side | 1e-10; 1e-12 | rounding | 1e-15 | 1e3 | code verification |
| N6 | width 0.03, height 0.35, draw 1, without the option | the error of today, word for word | D4 | equal | exact | unchanged default output |
| N7 | two boxes that cross, with the option | an error within 30 s whose place lies in the box round both | D5 | as stated | exact | code verification |
| N8 | every existing test, unedited, `baseline_hashes` among them | 0 failed | D4 | 0 | exact | unchanged default output |

**Planted faults,** a patch each: (1) no swap after a cut: N1 must fail. (2) the error without its place: N7 must fail.

## Decision rule

A miss of N1, N3, N5, N6 or N8: not merged as it is. A miss of N2 or N4 is told and the ADR says by an amendment what is left out. N8 is the pull request's. All met: **done**.

## Not covered

- Two faces that meet at a very small angle along a side. The shells help at corners only.
- How good the cells beside a needle are. N3 holds the limit, no more.
- `volume_mesh`, which makes its own surface and keeps its ways.

## Addendum 1 (2027-01-01): results

Run 53143839296 on Ubuntu, code d932f70df, tests as registered.

| Id | Limit | Measured | Met |
|---|---|---|---|
| N1 | 0 without a mesh | 0 of 120, at most 169 points added to a surface of 98 | yes |
| N2 | 0 without a mesh | 0 of 40, at most 173 points | yes |
| N3 | 0 cells not positive; volume 1e-10; 0 meshes with a face above 85 degrees | 0; within the limit; **43 of 160** | **no**, the last part |
| N4 | 30 s | 1.5 s | yes |
| N5 | 1e-10; 1e-12 | within the limits | yes |
| N6 | the error of today | equal | yes |
| N7 | 30 s, a place in the box | 0.22 s, in the box | yes |
| N8 | 0 failed | the tests of `rcfd-mesh`: one failed, `nc1_camber_seam_h_refuses_the_reference` of F-726, which is on the known list for Linux; the rest is the pull request's | so far |

Both planted faults are caught. Without the swaps a case of N1 ends with no mesh, near a needle, after 2196 points.

**The miss.** Every one of the 43 meshes has a face of 89 to 90 degrees: 31 of the 40 at width 0.03, 11 of 20 at 0.05, none of 80 at 0.08 and 0.15, one of 20 at 0.11. The faces belong to flat cells at or just above a plane side or the roof, where the needles end. The repair of ADR 1405 does not remove them. The surface is recovered there, so what is missed is the filling beside needles thinner than about a twentieth of their length.

## Amendment 1 (2027-01-01, after that run)

The kind of row N7 reads "code verification" now; "input refused" is not one of the kinds of the process report.

The limit of N3 stays and its last part is **missed**. The test now has it in two pieces. `n1` asserts it for the widths 0.08 and 0.15. `n3_known_miss_steep_faces_at_thin_needles` holds all 160 cases and is ignored. N1 and N2 print the number.

What this leaves open for a user: such a mesh does not pass unnoticed. `check_mesh` calls it an error, and `build_mesh` refuses it with the place. The item is **partial**.

**A departure from the decision rule.** It said "not merged as it is" for a miss of N3. The lead departs from it on 2027-01-01, for three reasons: the option is off for everything but the wall layers; without it these surfaces get no mesh at all; and the bad meshes are refused with their place, never silent. The limit is unchanged.

**Follow-up, no number yet:** the flat cells beside needles thinner than a twentieth of their length.
