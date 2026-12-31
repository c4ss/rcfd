# The shape of a part in numbers: `rcfd shape`

`rcfd shape` reads a closed surface and tells how thick its walls are, where a thick place lies beside a thin one, how far
two of its parts are from each other, how much draft its walls have, what is undercut, and its area and volume. Each extreme
comes with its place. It judges nothing: whether a wall of 3 mm or a draft of 1 degree will do is a rule of your process.

The definitions, their derivations and the checks are in
[ADR 1675](adr/1675-f1571-registration-a-report-of-the-shape-of-a-closed-surface.md) (F-1571). The library entry is
`rcfd_mesh::shape_report::shape_report`. There is no MCP tool for it yet, and inner radius and roundness are not reported yet.

```sh
rcfd shape housing.stl --unit mm --within 20 --pull 0,0,1 --between boss,flange
```

| Option | Meaning |
| --- | --- |
| `--unit <length>` | the length the file is in, such as `mm`; always required, never guessed, for glTF too |
| `--within <l>` | give the largest ratio of a thick and a thin place at most this far apart |
| `--pull x,y,z` | give draft and undercut against this direction |
| `--between a,b` | give the least distance of two regions; may come more than once |
| `--spacing <l>` | how close the surface points lie; default: the diagonal of the bounding box divided by 150 |
| `--weld <l>` | join points nearer than this first, for a file whose triangles do not meet exactly |
| `--json`, `--out <file>` | print the report as JSON; write it to a file |

**Every length goes in and comes out in the unit of the file**, so a place can be found in the drawing.

## What it reads

`.stl` (a region for each solid), `.obj` (each object), `.gltf` and `.glb` (each node), and every mesh or case that
`rcfd check-mesh` reads, of which it takes the boundary, a region for each patch. Two regions of the same name are one.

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
| distance | between the triangles of the two regions; 0 where they touch or cross |

The least and greatest of a region are over its own surface points; the walls opposite may belong to any region.

## How exact it is

The numbers are those of the triangles. A round face of flat facets is off by the height of its chords, so export it finely
enough. Area, volume and distance are exact for the triangles. Thickness, ratio and undercut are taken at points: a detail
smaller than the spacing can be missed, and a smaller `--spacing` finds it. A ball that is reported fits in the part.

It does not look for a surface that crosses itself. Where a way inside meets a wall from its outside, which happens where
parts overlap or one is inside out, a note gives the number of such points, and they give no thickness.

## Where to go next

* [Interchange formats](interchange-formats.md): the readers and what they refuse.
* [Mesh quality](mesh-quality.md): check a volume mesh.
