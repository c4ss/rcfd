# Split a body of a mesh in two

`rcfd split` makes two bodies out of one, with the same nodes on both sides of the new face, so that a contact or a tie
can go between them (F-1770,
[ADR 1826](adr/1826-f1770-registration-split-a-body-of-a-mesh-along-surfaces-into-two-with-the-same-nodes.md)). A ring that
is pressed into a part is an example: the part may have been meshed in one piece, and no CAD is needed.

```text
rcfd split part.msh --name ring --out two.msh --cylinder side=0,0,0:0,0,1:20 --plane floor=0,0,12:0,0,1
```

- **The new body** is what lies inside all the surfaces: inside a `--cylinder` (`point:direction:radius`), on the side the
  normal of a `--plane` points to (`point:normal`), inside a closed `--surface` (an `.stl`, `.obj`, `.gltf` or `.glb` file).
  The example takes everything within 20 of the z axis and above z = 12, so the ring has a side and a floor.
- **Lengths** are those of the mesh file. No unit is guessed.
- **`--body`** names the group of cells to split, if the mesh has several.
- **The mesh** can be any that `rcfd check-mesh` reads, of tetrahedra, hexahedra or prisms. The result is a `.msh` file.
- **Names.** The cells become the body `ring`; the rest keeps its name, or is called `body` if it had none. The new faces are
  `ring.side` and `part.side`, `ring.floor` and `part.floor`. Without `side=` they are called `cylinder`, `plane` or
  `surface`. A face is named after a surface only if all its nodes lie on it and it runs along it. Any other new face is in
  `ring.edge` and `part.edge`; leave those without a contact. All other names stay.
- **An outside face that the cut divides**, say `top`, keeps its name over both bodies, so a load on `top` still acts on all of
  it. Its parts are `ring.top` and `part.top`, for a load or a constraint on one body. The command lists them. Solid cases read
  these names; a flow case and `rcfd check-mesh` know a face by one name only, the whole. A name that is there already, from an
  earlier split, keeps its meaning, and the answer says which part got none.

In a solid case file the result is the `[mesh]`:

```text
[mesh]
source = "file"
file = "two.msh"
quadratic = true

[contacts.fit]
surfaces = ["ring.side", "part.side"]
interference = 2.0e-5          # m
```

**What happens to the cells.** If the nodes lie on the surface already, the mesh is split between its cells and nothing else
changes. Otherwise nodes near the surface are moved onto it, edges that still go through it are cut, and bad cells are
repaired. This is done for tetrahedra; other cells must follow the surface. The outside of the part keeps its shape. Ten-node
cells get their middle nodes on the surface; where that would press a thin cell flat, middle nodes beside it bend along. Several
surfaces at once are cut only as far as they bound the new body: what lies behind a plane is left alone. A solid case reads those only with `prisms = true`; `quadratic = true` makes
straight ones, the same on both sides.

**What it says.** The cells, volume and pieces of both bodies, the area of each new face, and the worst cell before and after
(the mean ratio: 1 is regular, 0 is flat). The warning for slivers counts the cells below 0.1 that the split made and gives the
worst ten with number, quality, volume, edges and place. Below 0.01 nothing is written. Slivers come where a surface runs close
along the outside, whose nodes stay where they are: move the surface onto it, or away from it.

**As round as the cells are small.** The new face consists of flat pieces. Compare the volume and area it prints with what you
expect, and mesh finer near the surface if they are too small.

Not covered: the sharp edges of a surface from a file (the faces there cut the corner and go to `edge`; a cylinder and a plane
in one call have an exact one), cutting hexahedra or prisms, and a cut that ends inside a body. Node sets that belong to no
face are left out, with a note.
