"""Write the CalculiX input deck samples of F-1037 (ADR 0954 D9 and D10).

The hand-written decks follow the CalculiX ccx user manual, version 2.22 (G. Dhondt, 2024): section 7 (keyword lines,
parameters, comma-separated data, blanks and letter case without significance), section 5.1 (comment lines start with
two asterisks), sections 7.49 *ELEMENT, 7.53 *ELSET, 7.95 *NODE, 7.100 *NSET and 7.128 *SURFACE (the face labels of
hexahedra and tetrahedra). Their nodes and elements are those of the Exodus samples' Gmsh twins written by
gen_exodus_samples.py (imported, unchanged), so exodus_cantilever_hex8.msh and exodus_tet_two_blocks.msh are their twins.

The Gmsh-written decks (D10) need the Gmsh Python module (written with Gmsh 4.15.2); without it they are not rewritten.

Run from anywhere: python gen_calculix_samples.py [output folder] (default: the folder of this script).
"""

import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import gen_exodus_samples as exo  # noqa: E402

# The ccx manual, section 7.128 (1-based node numbers of each face).
FACES = {
    "C3D8": [(1, 2, 3, 4), (5, 8, 7, 6), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 8, 4), (4, 8, 5, 1)],
    "C3D4": [(1, 2, 3), (1, 4, 2), (2, 4, 3), (3, 4, 1)],
}


def write(path, lines):
    Path(path).write_bytes(("\n".join(lines) + "\n").encode("ascii"))


def element_lines(rows, first=1):
    return ["%d, %s" % (e, ", ".join(str(n) for n in r)) for e, r in enumerate(rows, first)]


def cantilever(out):
    points, blocks, _, _ = exo.cantilever()
    rows = blocks[0][3]
    nx = 20
    lines = ["** cantilever L/h = 20, Hex8 20 x 2 x 2 (F-1037, ADR 0954 D9), written from the ccx manual 2.22",
             "*HEADING", "cantilever of cantilever_hex8.toml", "*NODE, NSET=Nall"]
    lines += ["%d, %r, %r, %r" % (i, p[0], p[1], p[2]) for i, p in enumerate(points, 1)]
    lines.append("*ELEMENT, TYPE=C3D8")
    lines += element_lines(rows)
    lines += ["*ELSET, ELSET=solid, GENERATE", "1, %d, 1" % len(rows)]
    root_n0, root_n1 = 64, 106
    assert points[root_n0 - 1] == (0.0, 0.0, 0.05) and points[root_n1 - 1] == (0.0, 0.1, 0.05)
    lines += ["*NSET, NSET=root_n0", str(root_n0), "*NSET, NSET=root_n1, GENERATE", "%d, %d" % (root_n1, root_n1)]
    xmin = [e for e in range(1, len(rows) + 1) if (e - 1) % nx == 0]
    xmax = [e for e in range(1, len(rows) + 1) if (e - 1) % nx == nx - 1]
    for e in xmin:
        assert all(points[rows[e - 1][n - 1] - 1][0] == 0.0 for n in FACES["C3D8"][5])
    for e in xmax:
        assert all(points[rows[e - 1][n - 1] - 1][0] == 2.0 for n in FACES["C3D8"][3])
    lines += ["*SURFACE, NAME=xmin"] + ["%d, S6" % e for e in xmin]
    lines += ["*SURFACE, NAME=xmax"] + ["%d, S4" % e for e in xmax]
    lines += ["*MATERIAL, NAME=steel", "*ELASTIC", "2.0e11, 0.3",
              "*SOLID SECTION, ELSET=solid, MATERIAL=steel", "*STEP", "*STATIC",
              "*BOUNDARY", "root_n0, 2, 3", "*CLOAD", "xmax, 3, -1.0", "*END STEP"]
    write(out / "calculix_cantilever_hex8.inp", lines)


def tet_two_blocks(out):
    points, blocks, _, _, _ = exo.tet_two_blocks()
    lines = ["** two cubes of six tetrahedra (F-1037, ADR 0954 D9)", "*NODE"]
    lines += ["%d, %d., %d., %d." % (i, p[0], p[1], p[2]) for i, p in enumerate(points, 1)]
    left, right = blocks[0][3], blocks[1][3]
    lines.append("*ELEMENT, TYPE=C3D4, ELSET=left")
    lines += element_lines(left)
    lines.append("*element, type=c3d4, elset=right")
    lines += element_lines(right, len(left) + 1)

    def faces_at(x, rows):
        found = []
        for e, r in enumerate(rows, 1):
            for k, f in enumerate(FACES["C3D4"], 1):
                if all(points[r[n - 1] - 1][0] == x for n in f):
                    found.append((e, k))
        return found

    xmin, mid = faces_at(0.0, left), faces_at(1.0, left)
    assert len(xmin) == 2 and len(mid) == 2
    lines += ["*SURFACE, NAME=xmin"] + ["%d, S%d" % f for f in xmin]
    lines += ["*SURFACE, NAME=mid"] + ["%d, S%d" % f for f in mid]
    lines += ["*NSET, NSET=corner", "1", "*NSET, NSET=x2, GENERATE", "3, 12, 3"]
    assert [points[n - 1][0] for n in (3, 6, 9, 12)] == [2.0] * 4
    write(out / "calculix_tet_two_blocks.inp", lines)


def sets_deck(out):
    """Three unit cubes in a row: comments, blanks, letter case, continuation, GENERATE, set references, notes."""
    def node(i, j, k):
        return 1 + i + 4 * (j + 2 * k)

    lines = ["** sets, references and keywords not read (F-1037, ADR 0954 D9)", "", "*HEADING", "sets deck",
             "*Node, Nset=Nall, SYSTEM=R"]
    for k in range(2):
        for j in range(2):
            for i in range(4):
                lines.append(" %d ,  %d.0 , %d.0, %d.0" % (node(i, j, k), i, j, k))
    rows = []
    for i in range(3):
        rows.append((node(i, 0, 0), node(i + 1, 0, 0), node(i + 1, 1, 0), node(i, 1, 0),
                     node(i, 0, 1), node(i + 1, 0, 1), node(i + 1, 1, 1), node(i, 1, 1)))
    lines.append("*element,type=C3D8")
    lines.append("1, %s," % ", ".join(str(n) for n in rows[0][:4]))
    lines.append("** a comment line inside the element block")
    lines.append("   %s" % ", ".join(str(n) for n in rows[0][4:]))
    lines += ["%d,%s" % (e, ",".join(str(n) for n in r)) for e, r in enumerate(rows[1:], 2)]
    lines += ["*ELSET, ELSET=E1, GENERATE", "1, 3, 2",
              "*ELSET, ELSET=e2", "e1, 2",
              "*ELSET, ELSET=Left", "1",
              "*INCLUDE, INPUT=other.inp",
              "*NSET, NSET=n1, GENERATE", "1, 13, 4",
              "*NSET, NSET=n2", "N1, 2",
              "*ELSET, ELSET=LEFT", "2",
              "*SURFACE, NAME=ends", "1, S6", "3, s4",
              "*Surface, Name=bottom", "E2, S1",
              "*SURFACE, NAME=pts, TYPE=NODE", "n1",
              "*MATERIAL, NAME=m", "*ELASTIC", "1.0e9, 0.3", "*SOLID SECTION, ELSET=e2, MATERIAL=m",
              "*STEP", "*STATIC", "*BOUNDARY", "n1, 1, 3", "*NODE PRINT, NSET=Nall", "U", "*END STEP"]
    write(out / "calculix_sets.inp", lines)


def c3d10(out):
    pts = [(0, 0, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1), (0.5, 0, 0), (0.5, 0.5, 0), (0, 0.5, 0), (0, 0, 0.5),
           (0.5, 0, 0.5), (0, 0.5, 0.5)]
    lines = ["*NODE"] + ["%d, %r, %r, %r" % (i, float(p[0]), float(p[1]), float(p[2])) for i, p in enumerate(pts, 1)]
    lines += ["*ELEMENT, TYPE=C3D10, ELSET=quad", "1, " + ", ".join(str(n) for n in range(1, 11))]
    write(out / "calculix_c3d10.inp", lines)


def gmsh_decks(out):
    try:
        import gmsh
    except ImportError:
        print("gmsh not installed: the Gmsh-written decks are not rewritten")
        return
    os.chdir(out)  # Gmsh writes the file name it is given into the deck's *Heading
    gmsh.initialize()
    gmsh.option.setNumber("General.Terminal", 0)
    gmsh.model.add("box")
    gmsh.model.occ.addBox(0, 0, 0, 2, 1, 1)
    gmsh.model.occ.synchronize()
    gmsh.option.setNumber("Mesh.MeshSizeMax", 0.5)
    gmsh.model.addPhysicalGroup(3, [1], name="solid")
    gmsh.model.mesh.generate(3)
    gmsh.option.setNumber("Mesh.SaveGroupsOfNodes", 1)
    gmsh.write("calculix_gmsh_box.inp")
    gmsh.option.setNumber("Mesh.MshFileVersion", 2.2)
    gmsh.write("calculix_gmsh_box.msh")
    xmin = [t for d, t in gmsh.model.getEntitiesInBoundingBox(-1e-6, -1e-6, -1e-6, 1e-6, 1 + 1e-6, 1 + 1e-6, 2)]
    assert len(xmin) == 1
    gmsh.model.addPhysicalGroup(2, xmin, name="xmin")
    gmsh.write("calculix_gmsh_surface_group.inp")
    print("written with Gmsh", gmsh.__version__)
    gmsh.finalize()


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
    cantilever(out)
    tet_two_blocks(out)
    sets_deck(out)
    c3d10(out)
    gmsh_decks(out)


if __name__ == "__main__":
    main()
