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
    # ADR 0961 D9: the same model as MSH 2.2 (the twin of the deck above), then with the physical surface only
    gmsh.write("calculix_gmsh_surface_group.msh")
    gmsh.model.removePhysicalGroups([(3, 1)])
    gmsh.write("calculix_gmsh_surface_only.inp")
    print("written with Gmsh", gmsh.__version__)
    gmsh.finalize()


# ADR 0957 (F-1037): decks whose surfaces use every face label, S1 to S6 and S1 to S4, with their MSH 2.2 twins.

def boundary_labels(points, rows, table):
    """(element, label, face nodes) of every face of `rows` that belongs to one element only, in element order."""
    count = {}
    for r in rows:
        for f in table:
            k = tuple(sorted(r[n - 1] for n in f))
            count[k] = count.get(k, 0) + 1
    out = []
    for e, r in enumerate(rows, 1):
        for k, f in enumerate(table, 1):
            nodes = tuple(r[n - 1] for n in f)
            if count[tuple(sorted(nodes))] == 1:
                out.append((e, k, nodes))
    return out


def label_surfaces(found, labels):
    lines, groups = [], []
    for k in range(1, labels + 1):
        faces = [(e, nodes) for e, kk, nodes in found if kk == k]
        assert faces, "label S%d holds no face" % k
        lines += ["*SURFACE, NAME=S%d" % k] + ["%d, S%d" % (e, k) for e, _ in faces]
        groups.append(("S%d" % k, [nodes for _, nodes in faces]))
    return lines, groups


def every_face_hex8(out):
    """The cantilever of calculix_cantilever_hex8.inp with one surface per face label, S1 to S6 (ADR 0957 E1)."""
    points, blocks, _, _ = exo.cantilever()
    rows = blocks[0][3]
    lines = ["** cantilever Hex8 20 x 2 x 2, one surface per face label (F-1037, ADR 0957 E1), from the ccx manual 2.22",
             "*NODE, NSET=Nall"]
    lines += ["%d, %r, %r, %r" % (i, p[0], p[1], p[2]) for i, p in enumerate(points, 1)]
    lines.append("*ELEMENT, TYPE=C3D8")
    lines += element_lines(rows)
    lines += ["*ELSET, ELSET=solid, GENERATE", "1, %d, 1" % len(rows)]
    found = boundary_labels(points, rows, FACES["C3D8"])
    lo = [min(p[a] for p in points) for a in range(3)]
    hi = [max(p[a] for p in points) for a in range(3)]
    # Figure 57 on an axis-aligned box: faces 1 to 6 are z low, z high, y low, x high, y high, x low
    side = {1: (2, lo), 2: (2, hi), 3: (1, lo), 4: (0, hi), 5: (1, hi), 6: (0, lo)}
    for e, k, nodes in found:
        a, ext = side[k]
        assert all(points[n - 1][a] == ext[a] for n in nodes), (e, k)
    assert len(found) == 168
    surf_lines, groups = label_surfaces(found, 6)
    write(out / "calculix_every_face_hex8.inp", lines + surf_lines)
    exo.write_msh(out / "calculix_every_face_hex8.msh", points, [("solid", 5, rows)], groups)


def every_face_tet4(out):
    """The twelve tetrahedra of calculix_tet_two_blocks.inp, node orders permuted so that the boundary faces carry every
    label S1 to S4, one surface per label (ADR 0957 E2)."""
    points, blocks, _, _, all_rows = exo.tet_two_blocks()
    klein = [(0, 1, 2, 3), (1, 0, 3, 2), (2, 3, 0, 1), (3, 2, 1, 0)]
    rows = [tuple(r[i] for i in klein[e % 4]) for e, r in enumerate(all_rows)]

    def vol(t):
        p = [points[n - 1] for n in t]
        u = [[p[i][k] - p[0][k] for k in range(3)] for i in (1, 2, 3)]
        return (u[0][0] * (u[1][1] * u[2][2] - u[1][2] * u[2][1]) - u[0][1] * (u[1][0] * u[2][2] - u[1][2] * u[2][0])
                + u[0][2] * (u[1][0] * u[2][1] - u[1][1] * u[2][0]))

    assert all(vol(r) > 0 for r in rows)
    n_left = len(blocks[0][3])
    lines = ["** two cubes of six tetrahedra, one surface per face label (F-1037, ADR 0957 E2)", "*NODE"]
    lines += ["%d, %r, %r, %r" % (i, p[0], p[1], p[2]) for i, p in enumerate(points, 1)]
    lines.append("*ELEMENT, TYPE=C3D4, ELSET=left")
    lines += element_lines(rows[:n_left])
    lines.append("*ELEMENT, TYPE=C3D4, ELSET=right")
    lines += element_lines(rows[n_left:], n_left + 1)
    found = boundary_labels(points, rows, FACES["C3D4"])
    assert len(found) == 20
    surf_lines, groups = label_surfaces(found, 4)
    write(out / "calculix_every_face_tet4.inp", lines + surf_lines)
    exo.write_msh(out / "calculix_every_face_tet4.msh", points,
                  [("left", 4, rows[:n_left]), ("right", 4, rows[n_left:])], groups)


# ADR 0959 (F-1135): the decks of ADR 0957 under the other names the ccx manual 2.22 gives the same shapes (section 7.49:
# C3D8R, C3D8I, F3D8 and DC3D8 for C3D8; F3D4 and DC3D4 for C3D4), each differing from its twin only in the lines named.

def same_shape(out):
    hex8 = (out / "calculix_every_face_hex8.inp").read_bytes().decode("ascii").split("\n")
    tet4 = (out / "calculix_every_face_tet4.inp").read_bytes().decode("ascii").split("\n")
    assert hex8[191] == "*ELEMENT, TYPE=C3D8"
    assert tet4[14] == "*ELEMENT, TYPE=C3D4, ELSET=left" and tet4[21] == "*ELEMENT, TYPE=C3D4, ELSET=right"

    def put(name, twin, lines, changed):
        assert len(lines) == len(twin) + (1 if name == "mixed_hex8" else 0)
        if name != "mixed_hex8":
            diff = [i for i in range(len(twin)) if lines[i] != twin[i]]
            assert diff == changed, (name, diff)
        (out / ("calculix_same_shape_%s.inp" % name)).write_bytes("\n".join(lines).encode("ascii"))

    for ty in ("C3D8R", "C3D8I", "F3D8", "DC3D8"):
        lines = list(hex8)
        lines[0] = "** the cantilever deck of calculix_every_face_hex8.inp with TYPE=%s (F-1135, ADR 0959)" % ty
        lines[191] = "*ELEMENT, TYPE=%s" % ty
        put(ty.lower(), hex8, lines, [0, 191])
    lines = list(hex8)
    lines[0] = "** the cantilever deck of calculix_every_face_hex8.inp, elements 41 to 80 C3D8R (F-1135, ADR 0959)"
    first = 192 + 40
    assert lines[first].startswith("41, ") and lines[first - 1].startswith("40, ")
    lines.insert(first, "*ELEMENT, TYPE=C3D8R")
    assert lines[1:first] == hex8[1:first] and lines[first + 1:] == hex8[first:]
    put("mixed_hex8", hex8, lines, None)
    lines = list(tet4)
    lines[0] = "** the tetrahedral deck of calculix_every_face_tet4.inp with TYPE=F3D4 (F-1135, ADR 0959)"
    lines[14] = "*ELEMENT, TYPE=F3D4, ELSET=left"
    lines[21] = "*ELEMENT, TYPE=F3D4, ELSET=right"
    put("f3d4", tet4, lines, [0, 14, 21])
    lines = list(tet4)
    lines[0] = "** the tetrahedral deck of calculix_every_face_tet4.inp with TYPE=DC3D4 (F-1135, ADR 0959)"
    lines[14] = "*ELEMENT, TYPE=DC3D4, ELSET=left"
    lines[21] = "*element, type=dc3d4, elset=right"
    put("dc3d4", tet4, lines, [0, 14, 21])


# ADR 0961 (F-1136): decks whose surfaces are 2D elements (S3, CPS3, S4, CPS4), each the deck of ADR 0954 with its
# *SURFACE blocks written as 2D elements whose nodes are the faces those blocks name (the ccx manual 2.22, section 7.49,
# Figures 66 and 68: the corner nodes in order around the element).

def surface_elements_hex8(out):
    """calculix_cantilever_hex8.inp with xmin and xmax as S4 and CPS4 elements, the 2D block first (ADR 0961 D9)."""
    points, blocks, _, _ = exo.cantilever()
    rows = blocks[0][3]
    twin = (out / "calculix_cantilever_hex8.inp").read_bytes().decode("ascii").split("\n")
    k3 = twin.index("*ELEMENT, TYPE=C3D8")
    ks = twin.index("*SURFACE, NAME=xmin")
    kx = twin.index("*SURFACE, NAME=xmax")
    km = twin.index("*MATERIAL, NAME=steel")
    xmin = [int(x.split(",")[0]) for x in twin[ks + 1:kx]]
    xmax = [int(x.split(",")[0]) for x in twin[kx + 1:km]]
    assert len(xmin) == 4 and len(xmax) == 4 and all(x.endswith("S6") for x in twin[ks + 1:kx])
    s4 = [tuple(rows[e - 1][n - 1] for n in FACES["C3D8"][5]) for e in xmin]
    cps4 = [tuple(reversed([rows[e - 1][n - 1] for n in FACES["C3D8"][3]])) for e in xmax]
    assert all(points[n - 1][0] == 0.0 for f in s4 for n in f) and all(points[n - 1][0] == 2.0 for f in cps4 for n in f)
    head = ["** the cantilever of calculix_cantilever_hex8.inp, xmin and xmax as S4 and CPS4 elements (F-1136, ADR 0961)"]
    block2d = ["*ELEMENT, TYPE=S4, ELSET=Face1"] + element_lines(s4, 81)
    block2d += ["*ELEMENT, TYPE=CPS4, ELSET=Face2"] + element_lines(cps4, 85)
    sets = ["*ELSET, ELSET=xmin", "81, 82, 83, 84", "*ELSET, ELSET=xmax, GENERATE", "85, 88"]
    lines = head + twin[:k3] + block2d + twin[k3:ks] + sets + twin[km:]
    assert lines[1:1 + k3] == twin[:k3] and lines[-len(twin[km:]):] == twin[km:]
    (out / "calculix_surface_elements_hex8.inp").write_bytes("\n".join(lines).encode("ascii"))


def surface_elements_tet4(out):
    """calculix_tet_two_blocks.inp with xmin and mid as S3 and CPS3 elements after the 3D blocks (ADR 0961 D9)."""
    points, blocks, _, _, _ = exo.tet_two_blocks()
    rows = blocks[0][3]
    twin = (out / "calculix_tet_two_blocks.inp").read_bytes().decode("ascii").split("\n")
    ks = twin.index("*SURFACE, NAME=xmin")
    km = twin.index("*SURFACE, NAME=mid")
    kn = twin.index("*NSET, NSET=corner")

    def faces(part):
        out_f = []
        for x in part:
            e, label = [v.strip() for v in x.split(",")]
            out_f.append(tuple(rows[int(e) - 1][n - 1] for n in FACES["C3D4"][int(label[1:]) - 1]))
        return out_f

    xmin, mid = faces(twin[ks + 1:km]), faces(twin[km + 1:kn])
    assert len(xmin) == 2 and len(mid) == 2
    assert all(points[n - 1][0] == 0.0 for f in xmin for n in f) and all(points[n - 1][0] == 1.0 for f in mid for n in f)
    head = ["** two cubes of six tetrahedra, xmin and mid as S3 and CPS3 elements (F-1136, ADR 0961)"]
    block2d = ["*ELEMENT, TYPE=S3, ELSET=xmin"] + element_lines(xmin, 13)
    block2d += ["*element, type=cps3, elset=mid"] + element_lines(mid, 15)
    lines = head + twin[1:ks] + block2d + twin[kn:]
    (out / "calculix_surface_elements_tet4.inp").write_bytes("\n".join(lines).encode("ascii"))


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
    cantilever(out)
    tet_two_blocks(out)
    sets_deck(out)
    c3d10(out)
    gmsh_decks(out)
    every_face_hex8(out)
    every_face_tet4(out)
    same_shape(out)
    surface_elements_hex8(out)
    surface_elements_tet4(out)


if __name__ == "__main__":
    main()
