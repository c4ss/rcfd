"""Sample files of F-1039 (ADR 0991 D7): Gmsh files of solids and shells for rcfd_io::gmsh_solid.

Usage: python gen_gmsh_shell_solid_samples.py [output folder]   (default: the folder of this script)

The first part writes ASCII .msh files by hand (formats 2.2 and 4.1, in the layout crates/rcfd-io/src/gmsh.rs reads), with
coordinates written by repr, the shortest text that reads back to the same binary64:

- the box [0, 2] x [0, 1] x [0, 1] in 4 x 2 x 2 cubes of side 0.5, as 10-node tetrahedra (six Kuhn tetrahedra per cube) and
  as 20-node hexahedra, their mid-edge nodes displaced by d(m) = a (sin(pi m_y), sin(pi m_z), sin(pi m_x / 2)), a = 0.01,
  and written per element in an order shuffled by random.Random(1039); a .nodes file beside them lists every node and, for
  every edge, its two corner tags and its mid-edge tag;
- the same meshes straight (mid-edge nodes at 0.5 * (a + b)) and their linear twins;
- a square plate of Shell4 and of Shell3 elements;
- the Hex8 box with a skin on z = 1 and a fin outside it whose nodes at x = 2 have tags of their own.

The second part runs Gmsh (its Python module, 4.15.2 when written) for second-order meshes of the box and for a box with a
fin fragmented so that the two meshes conform. Gmsh writes its own line ends; the repository holds the files with LF.
"""

import math
import random
import sys
from pathlib import Path

A = 0.01
NX, NY, NZ, H = 4, 2, 2, 0.5
TET_EDGES = [(0, 1), (1, 2), (0, 2), (0, 3), (1, 3), (2, 3)]
HEX_EDGES = [(0, 1), (1, 2), (2, 3), (3, 0), (4, 5), (5, 6), (6, 7), (7, 4), (0, 4), (1, 5), (2, 6), (3, 7)]


def f(x):
    return repr(float(x))


def write(path, text):
    with open(path, "w", newline="\n") as fh:
        fh.write(text)


def msh22(path, nodes, elems, names):
    """nodes: [(tag, (x, y, z))]; elems: [(type, phys, entity, [tags])]; names: [(dim, tag, name)]."""
    out = ["$MeshFormat", "2.2 0 8", "$EndMeshFormat", "$PhysicalNames", str(len(names))]
    out += [f'{d} {t} "{n}"' for d, t, n in names]
    out += ["$EndPhysicalNames", "$Nodes", str(len(nodes))]
    out += [f"{t} {f(p[0])} {f(p[1])} {f(p[2])}" for t, p in nodes]
    out += ["$EndNodes", "$Elements", str(len(elems))]
    for i, (ty, phys, ent, tags) in enumerate(elems):
        out.append(f"{i + 1} {ty} 2 {phys} {ent} " + " ".join(str(t) for t in tags))
    out += ["$EndElements"]
    write(path, "\n".join(out) + "\n")


DIM = {2: 2, 3: 2, 9: 2, 10: 2, 16: 2, 4: 3, 5: 3, 11: 3, 17: 3, 12: 3}


def msh41(path, nodes, elems, names):
    """As msh22; each (dim, entity) of the elements is an entity whose physical tags are those its elements carry."""
    ents = {}
    for ty, phys, ent, _ in elems:
        ents.setdefault((DIM[ty], ent), set())
        if phys:
            ents[(DIM[ty], ent)].add(phys)
    xs = [p for _, p in nodes]
    lo = [min(p[i] for p in xs) for i in range(3)]
    hi = [max(p[i] for p in xs) for i in range(3)]
    box = " ".join(f(v) for v in lo + hi)
    surf = sorted(k for k in ents if k[0] == 2)
    vol = sorted(k for k in ents if k[0] == 3)
    out = ["$MeshFormat", "4.1 0 8", "$EndMeshFormat", "$PhysicalNames", str(len(names))]
    out += [f'{d} {t} "{n}"' for d, t, n in names]
    out += ["$EndPhysicalNames", "$Entities", f"0 0 {len(surf)} {len(vol)}"]
    for k in surf + vol:
        ph = sorted(ents[k])
        out.append(f"{k[1]} {box} {len(ph)} " + " ".join(str(p) for p in ph) + (" 0" if ph else "0"))
    host = vol[0] if vol else surf[0]
    tags = [t for t, _ in nodes]
    out += ["$EndEntities", "$Nodes", f"1 {len(nodes)} {min(tags)} {max(tags)}", f"{host[0]} {host[1]} 0 {len(nodes)}"]
    out += [str(t) for t in tags]
    out += [f"{f(p[0])} {f(p[1])} {f(p[2])}" for _, p in nodes]
    out += ["$EndNodes"]
    blocks = []
    for ty, _, ent, tg in elems:
        k = (DIM[ty], ent, ty)
        if not blocks or blocks[-1][0] != k:
            blocks.append((k, []))
        blocks[-1][1].append(tg)
    out += ["$Elements", f"{len(blocks)} {len(elems)} 1 {len(elems)}"]
    n = 0
    for (d, ent, ty), es in blocks:
        out.append(f"{d} {ent} {ty} {len(es)}")
        for tg in es:
            n += 1
            out.append(f"{n} " + " ".join(str(t) for t in tg))
    out += ["$EndElements"]
    write(path, "\n".join(out) + "\n")


def grid():
    tag = lambda i, j, k: 1 + i + (NX + 1) * (j + (NY + 1) * k)
    nodes = []
    for k in range(NZ + 1):
        for j in range(NY + 1):
            for i in range(NX + 1):
                nodes.append((tag(i, j, k), (H * i, H * j, H * k)))
    return tag, nodes


def det(a, b, c):
    return (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
            + a[2] * (b[0] * c[1] - b[1] * c[0]))


def solids(shape):
    """Corner connectivities of the box, in file order, and the corner nodes."""
    tag, nodes = grid()
    pos = dict(nodes)
    cells = []
    for k in range(NZ):
        for j in range(NY):
            for i in range(NX):
                c = [(i, j, k), (i + 1, j, k), (i + 1, j + 1, k), (i, j + 1, k),
                     (i, j, k + 1), (i + 1, j, k + 1), (i + 1, j + 1, k + 1), (i, j + 1, k + 1)]
                if shape == "hex":
                    cells.append([tag(*v) for v in c])
                    continue
                for p in [(0, 1, 2), (0, 2, 1), (1, 0, 2), (1, 2, 0), (2, 0, 1), (2, 1, 0)]:
                    v0 = (i, j, k)
                    v1 = list(v0)
                    v1[p[0]] += 1
                    v2 = list(v1)
                    v2[p[1]] += 1
                    t = [tag(*v0), tag(*v1), tag(*v2), tag(i + 1, j + 1, k + 1)]
                    x = [pos[q] for q in t]
                    sub = lambda a, b: [a[m] - b[m] for m in range(3)]
                    if det(sub(x[1], x[0]), sub(x[2], x[0]), sub(x[3], x[0])) < 0:
                        t[1], t[2] = t[2], t[1]
                    cells.append(t)
    return cells, nodes


def xmin_faces(shape, cells, pos):
    out = []
    if shape == "hex":
        for c in cells:
            face = [c[0], c[3], c[7], c[4]]
            if all(pos[t][0] == 0.0 for t in face):
                out.append(face)
        return out
    for c in cells:
        for face in ([c[0], c[1], c[2]], [c[0], c[1], c[3]], [c[0], c[2], c[3]], [c[1], c[2], c[3]]):
            if all(pos[t][0] == 0.0 for t in face):
                out.append(face)
    return out


def quadratic(shape, curved):
    """The quadratic box: nodes, volume elements (corners then mid-edge tags, shuffled), xmin faces (corners then mids),
    and the edge list (ta, tb, mid)."""
    cells, nodes = solids(shape)
    pos = dict(nodes)
    rng = random.Random(1039)
    edges = TET_EDGES if shape == "tet" else HEX_EDGES
    mid = {}
    next_tag = max(t for t, _ in nodes) + 1
    mid_nodes = []

    def mid_of(a, b):
        nonlocal next_tag
        key = (min(a, b), max(a, b))
        if key not in mid:
            pa, pb = pos[key[0]], pos[key[1]]
            m = [0.5 * (pa[i] + pb[i]) for i in range(3)]
            if curved:
                d = [A * math.sin(math.pi * m[1]), A * math.sin(math.pi * m[2]), A * math.sin(math.pi * m[0] / 2)]
                m = [m[i] + d[i] for i in range(3)]
            mid[key] = next_tag
            mid_nodes.append((next_tag, tuple(m)))
            next_tag += 1
        return mid[key]

    vols = []
    for c in cells:
        mids = [mid_of(c[a], c[b]) for a, b in edges]
        rng.shuffle(mids)
        vols.append(c + mids)
    faces = []
    for face in xmin_faces(shape, cells, pos):
        n = len(face)
        faces.append(face + [mid_of(face[i], face[(i + 1) % n]) for i in range(n)])
    return nodes + mid_nodes, vols, faces, [(a, b, m) for (a, b), m in sorted(mid.items())]


NAMES = [(3, 1, "solid"), (2, 2, "xmin")]


def solid_elems(vtype, vols, stype, faces):
    return [(vtype, 1, 1, v) for v in vols] + [(stype, 2, 1, s) for s in faces]


def hand_written(out):
    for shape, vtype, stype in (("tet", 11, 9), ("hex", 17, 16)):
        kind = "tet10" if shape == "tet" else "hex20"
        nodes, vols, faces, edges = quadratic(shape, True)
        elems = solid_elems(vtype, vols, stype, faces)
        msh22(out / f"gmsh_f1039_{kind}_curved_v2.2.msh", nodes, elems, NAMES)
        msh41(out / f"gmsh_f1039_{kind}_curved_v4.1.msh", nodes, elems, NAMES)
        lines = [f"# ADR 0991 D7: the nodes and edges of gmsh_f1039_{kind}_curved_v*.msh"]
        lines += [f"n {t} {f(p[0])} {f(p[1])} {f(p[2])}" for t, p in nodes]
        lines += [f"e {a} {b} {m}" for a, b, m in edges]
        write(out / f"gmsh_f1039_{kind}_curved.nodes", "\n".join(lines) + "\n")
        nodes, vols, faces, _ = quadratic(shape, False)
        msh41(out / f"gmsh_f1039_{kind}_straight_v4.1.msh", nodes, solid_elems(vtype, vols, stype, faces), NAMES)
        nc = 4 if shape == "tet" else 8
        corners = [nd for nd in nodes if nd[0] <= (NX + 1) * (NY + 1) * (NZ + 1)]
        linear = solid_elems(4 if shape == "tet" else 5, [v[:nc] for v in vols], 2 if shape == "tet" else 3,
                             [s[:len(s) // 2] for s in faces])
        msh41(out / f"gmsh_f1039_{'tet4' if shape == 'tet' else 'hex8'}_v4.1.msh", corners, linear, NAMES)
    # the plates
    ptag = lambda i, j: 1 + i + 5 * j
    pnodes = [(ptag(i, j), (i / 4, j / 4, 0.0)) for j in range(5) for i in range(5)]
    quads = [[ptag(i, j), ptag(i + 1, j), ptag(i + 1, j + 1), ptag(i, j + 1)] for j in range(4) for i in range(4)]
    tris = []
    for q in quads:
        tris += [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]
    msh41(out / "gmsh_f1039_plate_shell4_v4.1.msh", pnodes, [(3, 1, 1, q) for q in quads], [(2, 1, "plate")])
    msh22(out / "gmsh_f1039_plate_shell3_v2.2.msh", pnodes, [(2, 1, 1, t) for t in tris], [(2, 1, "plate")])
    # the mixed box: the Hex8 box, a skin on its own nodes, xmin, a fin with tags of its own at x = 2
    cells, nodes = solids("hex")
    tag, _ = grid()
    pos = dict(nodes)
    xmin = xmin_faces("hex", cells, pos)
    skin = [[tag(i, j, NZ), tag(i + 1, j, NZ), tag(i + 1, j + 1, NZ), tag(i, j + 1, NZ)]
            for j in range(NY) for i in range(NX)]
    first = max(t for t, _ in nodes) + 1
    ftag = lambda i, j: first + i + 3 * j
    fnodes = [(ftag(i, j), (2.0 + 0.5 * i, 0.5 * j, 0.5)) for j in range(3) for i in range(3)]
    fin = []
    for j in range(2):
        for i in range(2):
            q = [ftag(i, j), ftag(i + 1, j), ftag(i + 1, j + 1), ftag(i, j + 1)]
            fin += [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]
    names = [(3, 1, "solid"), (2, 2, "xmin"), (2, 3, "skin"), (2, 4, "fin")]
    elems = ([(5, 1, 1, c) for c in cells] + [(3, 2, 1, s) for s in xmin] + [(3, 3, 2, s) for s in skin]
             + [(2, 4, 3, t) for t in fin])
    msh22(out / "gmsh_f1039_mixed_v2.2.msh", nodes + fnodes, elems, names)
    msh41(out / "gmsh_f1039_mixed_v4.1.msh", nodes + fnodes, elems, names)


def gmsh_written(out):
    import gmsh

    gmsh.initialize()
    gmsh.option.setNumber("General.Terminal", 0)
    eps = 1e-6

    def xmin_surface():
        return [t for _, t in gmsh.model.getEntitiesInBoundingBox(-eps, -eps, -eps, eps, 1 + eps, 1 + eps, 2)]

    def groups(fin=None):
        gmsh.model.addPhysicalGroup(3, [1], 1)
        gmsh.model.setPhysicalName(3, 1, "solid")
        gmsh.model.addPhysicalGroup(2, xmin_surface(), 2)
        gmsh.model.setPhysicalName(2, 2, "xmin")
        if fin:
            gmsh.model.addPhysicalGroup(2, fin, 3)
            gmsh.model.setPhysicalName(2, 3, "fin")

    def save(name, version):
        gmsh.option.setNumber("Mesh.MshFileVersion", version)
        gmsh.write(str(out / name))

    gmsh.model.add("tet10")
    gmsh.model.occ.addBox(0, 0, 0, 2, 1, 1)
    gmsh.model.occ.synchronize()
    gmsh.option.setNumber("Mesh.MeshSizeMax", 0.5)
    groups()
    gmsh.model.mesh.generate(3)
    gmsh.model.mesh.setOrder(2)
    save("gmsh_f1039_gmsh_tet10_v2.2.msh", 2.2)
    save("gmsh_f1039_gmsh_tet10_v4.1.msh", 4.1)
    gmsh.clear()

    gmsh.model.add("hex20")
    gmsh.model.occ.addBox(0, 0, 0, 2, 1, 1)
    gmsh.model.occ.synchronize()
    for _, c in gmsh.model.getEntities(1):
        b = gmsh.model.getBoundingBox(1, c)
        gmsh.model.mesh.setTransfiniteCurve(c, 5 if b[3] - b[0] > 1.5 else 3)
    for _, s in gmsh.model.getEntities(2):
        gmsh.model.mesh.setTransfiniteSurface(s)
        gmsh.model.mesh.setRecombine(2, s)
    gmsh.model.mesh.setTransfiniteVolume(1)
    gmsh.option.setNumber("Mesh.SecondOrderIncomplete", 1)
    groups()
    gmsh.model.mesh.generate(3)
    gmsh.model.mesh.setOrder(2)
    save("gmsh_f1039_gmsh_hex20_v4.1.msh", 4.1)
    gmsh.option.setNumber("Mesh.SecondOrderIncomplete", 0)
    gmsh.clear()

    gmsh.model.add("mixed")
    gmsh.model.occ.addBox(0, 0, 0, 2, 1, 1)
    r = gmsh.model.occ.addRectangle(2, 0, 0.5, 1, 1)
    gmsh.model.occ.fragment([(3, 1)], [(2, r)])
    gmsh.model.occ.synchronize()
    fin = [t for _, t in gmsh.model.getEntitiesInBoundingBox(2 - eps, -eps, 0.5 - eps, 3 + eps, 1 + eps, 0.5 + eps, 2)]
    gmsh.option.setNumber("Mesh.MeshSizeMax", 0.25)
    groups(fin)
    gmsh.model.mesh.generate(3)
    save("gmsh_f1039_gmsh_mixed_v4.1.msh", 4.1)
    gmsh.finalize()


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent
    out.mkdir(parents=True, exist_ok=True)
    hand_written(out)
    gmsh_written(out)


if __name__ == "__main__":
    main()
