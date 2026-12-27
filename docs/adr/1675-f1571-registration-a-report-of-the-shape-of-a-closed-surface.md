# ADR 1675: F-1571 registration: a report of the shape of a closed surface: walls, gaps, draft, undercut, area, volume

Status: **REGISTERED 2026-12-27, written before any code of F-1571 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. There is no brief; the lead gave the task as a message. Rules: `docs/process/agent-rules.md`, version 10. Item F-1571 is new with ADR 1665, which waits in pull request 1521. Branch `shape-report` from main 56ed41d39.

Size (agent): partial; 1; 0; 1; 90000

## The task

The acceptance of F-1571, as proposed: "A tool and a command read a closed surface (STL, OBJ, glTF, or named regions of a mesh file) with its length unit and give, in total and for each named region, with the place of each extreme: least and greatest wall thickness, the ratio of the two within a stated distance, the least distance between two named parts, the draft angle against a given direction, the area that is undercut, the least inner radius, area and volume. A spherical shell of radii 50 and 40 mm whose centres are 5 mm apart gives 5 and 15 mm within 1 percent; two spheres their distance within 1 percent of it; a cone frustum of 1.5 degrees its draft within 0.01 degrees; an angle bracket with an inner radius of 3 mm that radius within 2 percent; a plate of 10 mm beside one of 4 mm the ratio 2.5 within 1 percent; the volume equals that of the triangles to 1e-9. For a named round region it gives size, axis and roundness (peak to valley about the least squares circle) by height: [...] An open surface is refused with the place."

**This registration covers the first of two pull requests**: thickness, ratio, distance, draft, undercut, area, volume, the refusal, and the command. The inner radius and the roundness are the second, with a registration of their own.

## What was read

`rcfd_mesh::surface` (triangles with tags, edge groups, signed volume), `rcfd_mesh::surface_remesh` (`closest_on_triangle`; `thickness`, a ray for each vertex against every triangle, for a size field), the readers `rcfd_io::{stl, obj, gltf}`, `read_mesh` and `convert` of the command line, `inspect_mesh` of the workspace, ADR 1599 and its test. Nothing outside the repository was read: every definition below is elementary geometry and is derived here.

## Design

**D1, input.** `rcfd shape <file> --unit <length>`. `.stl`, `.obj`, `.gltf`, `.glb` by the existing readers; every other name by the reader of the other commands, of which all boundary patches are taken. The regions are the solids, objects, nodes or patches with their names. The unit is always required, also for glTF, as ADR 0184 has it. Every length goes in and comes out **in that unit**, so a place can be found again in the drawing; the report states the unit and the metres in it. `--weld <length>` joins points nearer than that; without it only equal points are joined.

**D2, closed.** Each edge must be walked as often in one direction as in the other. Then the signed volume is that of the solid, also where two bodies share an edge. Otherwise the file is refused, with the number of such edges and the ends and region of the first. A surface whose volume is negative as a whole is turned round, with a note. The volume of a region is given where the region is closed by itself, and is null elsewhere.

**D3, points.** Each triangle is halved across its longest edge until no edge is longer than the spacing, `--spacing`, default 1/150 of the diagonal of the bounding box. A point is the centroid of a piece and carries its area. A triangle that was halved has three points more, without area, 1/1000 of the way from its corners to its centroid, so that a linear change of thickness is seen to its end. More than 5 million points are refused, with the spacing that would do.

**D4, the least thickness is the way straight through.** From the point along the inward normal to the first triangle met. It counts as a wall only if the outward normal there is within 45 degrees of the way: in a drafted part the way from a side near its foot leaves through the foot, and its length goes to zero there without any thin wall. The area without an opposite wall is reported. A way that enters a triangle from outside shows parts that overlap or are inside out; those points are counted in a note and used for nothing.

**D5, the greatest thickness is the diameter of the largest ball inside that touches there.** The straight way would give the length of a plate at its end. For a ball with its centre on the inward normal and touching at p, a surface point q allows at most r = |q-p|^2 / (2 (p-q).n). The radius starts at half the straight way and is cut by the nearest surface point to the centre until no point is nearer than r, so it only falls. On a faceted round face the neighbouring facet cuts the ball too early by an amount that the facets set, not the part. So where the cutting facet is within 30 degrees of the own one, and for the 32 largest balls of each entry, the centre is then moved uphill in the distance to the surface, as long as the ball stays within 2 percent of its radius of p. Every ball reported lies inside the part, so the value is never above the true one by more than rounding.

Where two walls meet the ball is larger than either wall. That is wanted: it is the place that freezes last. For two walls t at a right angle with sharp corners, the ball touches both outer faces and the inner corner: sqrt(2) (t - r) = r, a diameter of 2 sqrt(2) t / (1 + sqrt(2)) = 1.1716 t.

**D6, the ratio** is the largest quotient of a ball's diameter (D5) and a straight way (D4) whose surface points are at most `--within` apart. Without `--within` it is not given.

**D7, the distance** of two named regions, `--between a,b`, is exact for the triangles: vertex to triangle, edge to edge, and zero where they cross. With both nearest points. It may be given more than once.

**D8, draft**, `--pull x,y,z`. The angle of a triangle is asin |n.d|, zero for a wall along d. A point is made by the half of the mould that leaves along +d where n.d > 0 and along -d where n.d < 0; a wall along d (less than 0.001 degrees) by either. It is **undercut** when the way out of that half, from the point moved off the surface by 1e-7 of the diagonal, meets the part again; for a wall along d when both ways do. The least draft is over the points that are not undercut. A second area is for a tool that leaves along +d only, such as a core: what faces away from d by more than that, or is blocked along +d. Give it for the region the core makes.

**D9, code.** `rcfd_mesh::shape_report` (geometry, no files) on a tree of boxes, `rcfd_mesh::box_tree`; `rcfd_io::named_surface` (files to a surface with names); `cmd_shape` of the command line, a table or `--json`, `--out <file>`. No new crate. Serial and deterministic.

**D10, the tool.** The size limit of ADR 1599 and the golden of the tool list decide it: an argument `shape` of `inspect_mesh` needs a changed entry in the project golden, which is not mine to change. This pull request stops at the command, and says in its text what the entry would be and how many bytes it needs. `docs/mcp-tools.md` is changed with it, not before.

## Checks

Limits of 1 percent and 0.01 degrees are those of the acceptance; V6 to V8 take the same 1 percent.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| V1 | shell of 50 and 40 mm, centres 5 apart: least and greatest thickness; the places lie on the line of centres, within 2 mm of it | 1 percent of 5 and of 15 | acceptance | 0.3 percent: the chord height of the facets, 0.01 mm | 3 | code verification |
| V2 | two spheres of 10 and 6, gap 2: the distance | 1 percent | acceptance | 0.2 percent | 5 | code verification |
| V3 | frustum, 96 sides, 1.5 degrees: least draft of the side region; undercut area | 0.01 degrees; 0 | acceptance | 0.0008 degrees, from tan(a) cos(pi/96) | 12 | code verification |
| V4 | plate of 10 beside one of 4, flat below: the ratio within 20; least; greatest | 1 percent of 2.5, 4, 10 | acceptance | 1e-9 | 1e7 | code verification |
| V5 | volume and area of the shell, moved by 1000 in each direction, against the sum over its triangles before the move | 1e-9 relative | acceptance | 1e-12 | 1e3 | code verification |
| V6 | two walls of 10 at a right angle: greatest thickness 11.716 | 1 percent | acceptance; D5 | 0.2 percent | 5 | code verification |
| V7 | the frustum of V3, height 50, radius 20 below: least thickness 2 a cos(1.5)/cos(3 degrees), a the inner radius of the top | 1 percent | acceptance; D4 | 0.1 percent | 10 | code verification |
| V8 | a channel section of closed form: undercut area, two halves; one way | 1 percent | acceptance; D8 | 1e-9 | 1e7 | code verification |
| V9 | the plate of V4 moved and turned: least, greatest, ratio, draft, undercut area as before | 1 percent; 0.01 degrees | acceptance | 1e-6 | 1e4 | code verification |
| V10 | a cube with a triangle missing, and one with a triangle turned: refused, 3 edges, the place being an end of an edge of that triangle | exact | acceptance | exact | exact | code verification |
| V11 | the command: one part as STL, OBJ and GLB gives equal values; a case's box mesh by its patches; names, unit and places; the table has the numbers of the JSON | 1e-6 relative (GLB holds f32); exact | IEEE 754 single precision, 6e-8, on coordinates of 100 with walls of 4 | 3e-6 at most would be a miss; the test's coordinates are whole numbers, so 0 | exact | code verification |
| V12 | the command refuses: no unit, a unit that is no length, an unknown region, an open file, a zero direction; exit codes 2, 2, 2, 3, 2 and a message that names the thing | exact | D1, D2 | exact | exact | code verification |
| Q | the other tests that the pull request's check selects, unedited; rustfmt, clippy, `process_report.py --check` | 0 failed; clean | rules 3 and 7 | 0 | exact | unchanged default output |

**Negative controls.** In V7 the straight ways through the foot are shorter than 1 without the rule of D4 (the test measures them with the rule taken out). In V4 the straight way at the end of the plate is its length, more than 10.

**Planted fault, committed as a patch**: the radius of D5 is left at half the straight way. V4 must fail with a greatest thickness of the plate's length.

## Decision rule

V1 to V12 met: this part is done and F-1571 is **partial** until the inner radius, the roundness and the tool are there. A miss becomes an ignored `*_known_miss` test and is said in the addendum.

## Not covered

The inner radius and roundness (second pull request); the surface of a deformed solid result; surfaces that cross themselves (counted in the note of D4 where a way shows it, not looked for); the regions inside a mesh, such as cell zones; whether a given draft or ratio is good enough for a process, which is the reader's rule.

## Question for the lead

May the entry of `inspect_mesh` in the project golden get the argument `shape`? Recommended: yes, as an additive golden edit of rule 3, once this is merged.

## Amendment 1, 2026-12-27, before any code and any run: the places of V1

"Within 2 mm of the line of centres" is wrong by its own estimate. Near the line the thickness is 5 + 2.5 a^2 mm, a the angle seen from the centre; the facets make 0.013 mm of noise, so the least point may lie at a = 0.07, 3.6 mm from the line on the outer sphere. The limit for both places is 6 mm. The limits on the thicknesses stay.

## Amendment 2, 2026-12-27, before any run: the brief, the case of V11, the entry of the tool

The lead's message is now kept as `docs/adr/briefs/f1571-shape-report.md`, written after the registration and the code; it changes no limit.

V11 reads "a case's box mesh": the case is the square cavity generator, whose volume is the area of its lid times its side of 1. V10 also turns a whole cube inside out and asks for its volume and one note (D2). V3 also asks for the area that one tool cannot leave, the foot, within 1 percent.

D10, the text for the entry of `inspect_mesh`: `,"shape":{"description":"walls, draft, volume of a closed surface instead (docs/mcp-tools.md)","type":"object"}`, 111 bytes of compact JSON by count. The list has about 176 bytes left by the lead's figure, which was not measured again here. So it fits; what stops it is the changed entry in the project golden.

## Amendment 3, 2026-12-27, before any code of it and any run: inner radius, roundness, the argument of the tool

This registers part two, on branch `shape-report-round`, stacked on `shape-report`. Rules version 10. The lead allowed the entry of `inspect_mesh` in the project golden as an additive golden edit.

Size (agent): done; 0; 0; 0; 120000

### Design

**D11, inner radius.** Two facets that turn against each other by up to 30 degrees belong to one round face; by more, they meet in a sharp edge. The corner of a facet gets a normal from the facets of the same round face about that point, each with the weight (e1 x e2) / (|e1|^2 |e2|^2), e1 and e2 the two edges at the point. This is exact for points on a sphere: with P = e / |e|^2 the points P lie in the plane P.c = 1/2, c the way to the centre, and the sum of P_i x P_(i+1) is twice the area vector of a polygon in that plane. It is exact for strips along a cylinder too, however uneven they are: facets of width 2 R sin a and 2 R sin b have weights 1/sin a and 1/sin b and tangential parts -sin a and sin b, which cancel. An edge whose end normals turn by t about r = n1 x n2 then has the radius |x2 - x1 without its part along r| / (2 sin(t/2)), exact on both. It is an inner one where (x2 - x1).(n2 - n1) < 0, n outward. Turns below 0.1 degrees are flat.

**What facets it needs.** An edge between two points that both lie inside the round face, so at least three facets across it, and a turn of at most 30 degrees from each to the next: three facets for a quarter circle. With them the radius is exact when their corners lie on the circle, and it does not get better with more. A point at the end of the round face has a normal between it and the wall, which gives a larger radius, never a smaller one, so it does not count against the least. Triangles that do not lie in rows give an estimate, not a bound.

**A sharp inner edge has the radius 0, with its place.** One sharp edge would hide every fillet, so the report has three things: the least inner radius (0 if there is a sharp inner edge), the length of the sharp inner edges, and the least radius that is not 0, with its place. A quarter circle of one or two facets counts as sharp.

**D12, roundness**, `--round <region>`, with `--sections n` (5). The start of the axis is the direction in which the normals of the region vary least about their mean, by area: for a cylinder and for a cone they do not vary along it at all. Then least squares, in the distance from the axis, of a cone with free place, direction, radius and taper, over the points of the region, each with a third of the areas beside it; Gauss-Newton. Harmonics of second and higher order do not shift it. The length along the axis is cut into n equal bands. In each the least squares circle is fitted to its points, with a taper if they lie at different heights, and the roundness is the largest minus the smallest distance left, peak to valley. A band gives the centre, diameter, roundness with both places, the number of points and the largest gap in angle. A band with fewer than 8 points is left out with a note. Only the corners of the triangles are used: between them a facet is off by its chord, which is not the part's. The corners must sample the harmonics: with m points in a turn the peak of order k is missed by at most (k pi/m)^2 / 2 of itself.

**D13, a solid case and its result.** The file may be a solid case: the outer faces of its elements, a region for each surface set; a face in several sets goes to the smallest, a face in none to `rest`; faces with mid-edge nodes are cut at them. `--result <file.vtu>` adds the point array `displacement` of a run of that case. A count of points other than the nodes of the mesh is refused.

**D14, the tool.** `inspect_mesh` with `shape` {`unit` (required), `within`, `pull`, `between` [[a, b]], `spacing`, `weld`, `round` [names], `sections`, `result`} answers with the report of the command, the regions paged by `offset` and `limit` under the size budget. `case` and `path` as before, exactly one; with `shape`, `path` is any mesh or surface file in the project. Every file named is resolved by the project: `path`, `result`, the mesh file of a case, and the files that a glTF names beside it. An unknown key is refused. Without `shape` the answer is what it was.

### The size of the list

By the calculation of ADR 1599, addendum 2, whose 97 796 bytes the goldens of main still give, since neither the tool list nor the golden has changed there since: pull request 1505 adds 217 bytes, 1511 adds 295, the argument here 111. Together 98 419 of 99 200. If the 22 sentences of ADR 1599 (1 228 bytes) land too, it would be 99 647: that is their question, not this one's.

### Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| V13 | an angle with an inner radius of 3, of 3, 12 and 12 uneven facets: the radius; its place 3 from the centre of the arc; no sharp edge | 2 percent | acceptance | 1e-9 | 1e7 | code verification |
| V14 | the shell of V1: the least inner radius, that of the hollow, 40 | 2 percent | acceptance | 1e-9 | 1e7 | code verification |
| V15 | the angle with a sharp corner, and with two facets for the radius: 0, its place on a sharp edge; the length 40 and 120; no other radius | 0 exact; place and length 1e-9 | D11 | exact | exact | code verification |
| V16 | a bore of 20 in a block, 180 points in a turn, r = 20 + 0.05 cos 2a + 0.03 cos 3a at 5 heights: roundness of each band against the closed form; diameter 40; axis | 1 percent; 1 percent; axis within 0.01 degrees and 0.01 mm | acceptance | 0.14 percent; 1e-6; 1e-9 | 7 | code verification |
| V17 | V16 moved and turned | as V16, and equal to V16 within 1 percent | acceptance | 1e-9 | 1e7 | code verification |
| V18 | a round bore of a solid mesh whose result displaces it by the harmonics of V16, through the `.vtu` writer: roundness | 1 percent | acceptance | 0.2 percent | 5 | code verification |
| V19 | `rcfd solid` runs a ring under pressure in its bore; `rcfd shape` with the result: the growth of each diameter against the mean radial displacement of the bore's nodes in the `.vtu` | 1 percent | acceptance | 1e-4 | 100 | code verification |
| V20 | the tool's answer for a surface, a case and a solid result is the command's `--json`, but for the paging and the file's name | equal | D14 | equal | exact | code verification |
| V21 | the tool refuses: `path`, `result` and a file beside a glTF that lead out of the project, by `..` and on Linux by a symbolic link; no unit; an unknown key; an unknown region | error 1004 for what leads out; an error that names the key else; nothing of the outer file in the text | D14 | exact | exact | code verification |
| V22 | without `shape` the existing tests of `inspect_mesh`, and `project_list_f270`, `golden_every_tool_f1001`, `tool_list_size_f1463`, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

**Planted fault, committed as a patch**: the weights of D11 are left out. V13 with uneven facets must fail.

**Decision rule.** V1 to V22 met: F-1571 is done. A miss is recorded as before.

## Amendment 4, 2026-12-27, before any code of part two and any run: three corrections of amendment 3

- **V15.** Of a quarter circle of two facets only the middle edge turns by more than 30 degrees (45; the ends turn by 22.5), so the sharp length is 40, not 120, and the ends give another radius, which must be 3 or more. A chamfer, one facet, has two edges of 45 degrees: length 80 and no other radius. All three are tested.
- **V13.** The place of a round inner radius is a corner of a facet, which lies on the circle.
- **D14 and V21.** With `shape`, `path` is a surface file anywhere in the project, or a mesh under `meshes/` as before. A glTF that names a file by `..` or an absolute path is refused by its reader before anything is resolved, with error 1003; a symbolic link there is refused by the project, 1004. Everything else that leads out is 1004.

## Addendum 1: results of part one (draft of 2026-12-27, the Windows run is open)

Selected hosted runs of the tests of part one at 96efaf02b: 52147706059 (Linux), ended with success, 14 tests passed, none failed, none ignored; 52147703140 (Windows), not ended when this was written. Part two (V13 to V22) has not been run.

**No measured number was kept.** The tests print them, but the gate drops the output of a test that passes; the artifact of the Linux run holds names, outcomes and times only. A test fails if a value is above its limit, so "met" says that and no more. The estimates and margins of the table are not confirmed.

| Id | Limit | Measured | Linux | Windows |
| --- | --- | --- | --- | --- |
| V1 shell: least, greatest; places | 1 percent; 6 mm (amendment 1) | not kept | met | open |
| V2 gap of two spheres | 1 percent | not kept | met | open |
| V3 frustum: draft; undercut; foot for one tool (amendment 2) | 0.01 degrees; 0; 1 percent | not kept; 0; not kept | met | open |
| V4 stepped plate: ratio, least, greatest | 1 percent | not kept | met | open |
| V5 area and volume, moved | 1e-9 | not kept | met | open |
| V6 ball where two walls meet | 1 percent | not kept | met | open |
| V7 least way in the frustum | 1 percent | not kept | met | open |
| V8 undercut of a channel, two halves; one tool | 1 percent | not kept | met | open |
| V9 moved and turned | 1 percent; 0.01 degrees | not kept | met | open |
| V10 open or turned triangle; cube inside out | exact: 3 edges and the place; volume 1e-9, one note | exact; not kept | met | open |
| V11 formats; case; table against JSON | 1e-6; names exact, volume 1e-9; 1e-6 | not kept | met | open |
| V12 refusals of the command | exit codes 2, 2, 2, 3, 2 and the words | exact | met | open |
| Controls of V4 and V7 | V4: way at the end 120, more than 10; V7: below 1 | not kept | met | open |
| Q the other tests that the check of the pull request selects | 0 failed | | not run | not run |
| Planted fault | V4 fails | | not run | not run |

Q and the planted fault are in the list of the check of pull request 1534. The Linux run also had the 8 tests of `cli.rs`, all passed.

**Deviation: V2 takes 441 s** on the Linux runner, all other tests of the file 36 s together. Rule 7 asks for `#[ignore]` above about two minutes, with a fast test of the same path. The cause has not been measured. A likely one: from near the centre of a sphere every facet is about equally far, so the search for the nearest one cannot leave any out. If so, the command is slow for round solid parts and not only this test.
