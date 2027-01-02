# The shape of a part in numbers: `rcfd shape`

`rcfd shape` reads a closed surface and tells how thick its walls are, where a thick place lies beside a thin one, how far
two of its parts are from each other, how much draft its walls have, what is undercut, its least inner radius, its area and
volume, and how round a round region is. Each extreme comes with its place. It judges nothing: whether a wall of 3 mm or a draft of 1 degree will do is a rule of your process.

The definitions, their derivations and the checks are in
[ADR 1675](adr/1675-f1571-registration-a-report-of-the-shape-of-a-closed-surface.md) (F-1571). The library entry is
`rcfd_mesh::shape_report::shape_report`; an agent gets the same report from `inspect_mesh` with
[`shape`](mcp-tools.md#the-shape-of-a-closed-surface-inspect_mesh-with-shape).

```sh
rcfd shape housing.stl --unit mm --within 20 --pull 0,0,1 --between boss,flange
```

| Option | Meaning |
| --- | --- |
| `--unit <length>` | the length the file is in, such as `mm`; always required, never guessed, for glTF too |
| `--within <l>` | give the largest ratio of a thick and a thin place at most this far apart |
| `--pull x,y,z` | give draft and undercut against this direction |
| `--between a,b` | give the least distance of two regions; may come more than once |
| `--round <region>` | give axis, diameter and roundness of this region; may come more than once |
| `--sections <n>` | how many bands of height a round region is cut into, 1 to 50; default 5 |
| `--result <file.vtu>` | for a solid case: move its nodes by the `displacement` of this result first |
| `--spacing <l>` | how close the surface points lie; default: the diagonal of the bounding box divided by 150 |
| `--weld <l>` | join points nearer than this first, for a file whose triangles do not meet exactly |
| `--size <l>` | name the places that are narrow for cells of this size, see below |
| `--json`, `--out <file>` | print the report as JSON; write it to a file |

**Every length goes in and comes out in the unit of the file**, so a place can be found in the drawing.

## What it reads

`.stl` (a region for each solid), `.obj` (each object), `.gltf` and `.glb` (each node), and every mesh or case that
`rcfd check-mesh` reads, of which it takes the boundary, a region for each patch. Two regions of the same name are one.

A solid case (see [Solid case file](solid-case-file.md)) gives the outer faces of its elements, a region for each surface
set. A face in several sets goes to the smallest of them, a face in none to `rest`. With `--result` the report is that of the
deformed part, at the true size of the displacement; a result with another number of points is refused.

The surface must be closed. If it is not, the command ends with exit code 3 and names the number of open edges and the place
of the first. A region need not be closed; it then has no volume of its own.

## What the numbers mean

| Number | Meaning |
| --- | --- |
| least thickness | the shortest way from a surface point, straight inwards, to an opposite wall. A wall is opposite when it faces the way within 45 degrees, so the edge at the foot of a drafted wall does not count as thin |
| greatest thickness | the diameter of the largest ball that fits inside and touches there. Where walls meet it is larger than either: two walls of 10 at a right angle hold a ball of 11.7 |
| thickness ratio | the largest ball divided by the shortest way, their two surface points at most `--within` apart |
| least draft | the smallest angle between the direction and a wall that is not undercut; 0 is a wall along the direction |
| undercut area | what neither of two mould halves that part along the direction can leave |
| undercut area, one way | what a single tool that leaves along the direction, such as a core, cannot leave: it is blocked or faces away. Read it for the region the tool makes |
| least inner radius | of a hollow round face, such as a fillet or a bore; 0 at a sharp inner edge. Beside it stand the length of the sharp inner edges and the least radius that is not 0 |
| roundness | peak to valley: the largest minus the smallest distance of the points from the least squares circle of their band |
| distance | between the triangles of the two regions; 0 where they touch or cross |

The least and greatest of a region are over its own surface points; the walls opposite may belong to any region.

## What a round face needs

**Inner radius.** Triangles are flat, so a round face is a row of facets. Facets that turn by up to 30 degrees from one to the
next count as one round face; a larger turn is a sharp edge. The radius needs **at least three facets for a quarter circle**.
With them it is that of the circle through their corners, and more facets do not make it better. A quarter circle of one or
two facets counts as sharp: radius 0, with its place.

**Roundness.** The command finds the axis itself, from the whole region, which may taper. It then cuts the region into bands
and fits a circle to each. Only the corners of the triangles are used, so flat facets do not count as a fault, but a wave that
the corners miss is not seen: give a turn at least 40 points for each wave in it. A band with fewer than 8 points is left out,
with a note; choose `--sections` so that each band has a row of points. A region that is not round is refused.

```sh
rcfd solid ring.toml --out out
rcfd shape ring.toml --unit m --round bore --result out/result.vtu
```

## Narrow places, before you mesh

`--size` is the cell size you want. The report then lists every place whose width is at most a quarter of it (F-1765,
[ADR 1821](adr/1821-f1765-registration-narrow-places-of-a-surface-before-it-is-meshed.md)), with the width, a point, the length and the region:

| Kind | What it is |
| --- | --- |
| `ledge` | a strip between an outward and an inward edge, as where two parts do not quite meet |
| `groove` | the floor of a slot |
| `bevel` | a strip between two other edges, such as a chamfer |
| `edge` | a sharp edge that is short, and no end of a strip |
| `thickness` | the rim of a plate or a fin. It is usually meant and gives no warning |

The mesher keeps both edges of such a strip, so the cells there get small or flat. If you did not mean the strip, take it out in the
CAD program; if you did, ask for cells of about its width. Nothing is changed or refused.

Edges count as sharp above 40 degrees, as in the mesher. A fillet has none, so it is never named, nor is a strip that lies in one
plane with its neighbours. `build_mesh` with a surface file gives the same list for its `size` as `surface.narrow`, and
`inspect_mesh` gives up to five places as `narrow` for a mesh whose boundary faces are triangles; it takes the size from those faces.
`inspect_mesh` with `shape` takes the same key `size` and gives the same list as the command. In the other two the surface is that of the fluid, so a slot is one in the wall beside it.

## How exact it is

The numbers are those of the triangles. A round face of flat facets is off by the height of its chords, so export it finely
enough. Area, volume and distance are exact for the triangles. Thickness, ratio and undercut are taken at points: a detail
smaller than the spacing can be missed, and a smaller `--spacing` finds it. A ball that is reported fits in the part.

It does not look for a surface that crosses itself. Where a way inside meets a wall from its outside, which happens where
parts overlap or one is inside out, a note gives the number of such points, and they give no thickness.

## Where to go next

* [Interchange formats](interchange-formats.md): the readers and what they refuse.
* [Mesh quality](mesh-quality.md): check a volume mesh.
