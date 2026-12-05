"""Sample files of F-1042 (ADR 1000 D7): Gmsh files of prisms for rcfd_io::gmsh_solid::read_file_with_prisms.

Usage: python gen_wedge_samples_f1042.py [output folder]   (default: the folder of this script)

Writes ASCII .msh files (format 4.1) by hand, in the layout crates/rcfd-io/src/gmsh.rs reads, with coordinates written by
repr, the shortest text that reads back to the same binary64:

- the box [0, 2] x [0, 1] x [0, 1] in 4 x 2 x 2 cells of side 0.5, each square of the (x, y) grid split into 2 triangles by
  its diagonal from its lowest corner and swept through z (32 prisms): as 6-node prisms (type 6), as straight 15-node
  prisms (type 18, mid-edge nodes at 0.5 * (a + b)) and as curved 15-node prisms (mid-edge nodes at m + d(m),
  d(m) = a (sin(pi m_y), sin(pi m_z), sin(pi m_x / 2)), a = 0.01, the function of ADR 0991 D7), the mid-edge nodes of each
  element written in an order shuffled by random.Random(1042); a .nodes file beside the curved one lists every node and, for
  every edge, its two corner tags and its mid-edge tag;
- one prism with two pyramids on two of its quadrilateral faces, their apexes outside.

Physical volume "solid", physical surface "xmin" (the faces on x = 0).
"""

import math
import random
import sys
from pathlib import Path

A = 0.01
NX, NY, NZ, H = 4, 2, 2, 0.5
# ADR 1000 D1: edge k carries the mid-edge node 6 + k.
WEDGE_EDGES = [(0, 1), (1, 2), (2, 0), (3, 4), (4, 5), (5, 3), (0, 3), (1, 4), (2, 5)]
DIM = {3: 2, 16: 2, 6: 3, 18: 3, 7: 3}


def f(x):
    return repr(float(x))


def write(path, text):
    with open(path, "w", newline="\n") as fh:
        fh.write(text)


def msh41(path, nodes, elems, names):
    """nodes: [(tag, (x, y, z))]; elems: [(type, phys, entity, [tags])]; names: [(dim, tag, name)]. Each (dim, entity) of
    the elements is an entity whose physical tags are those its elements carry."""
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
    host = vol[0]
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


def prisms():
    """Corner connectivities of the box's prisms (bottom triangle counter-clockwise from +z, then the top), in file order,
    and the corner nodes."""
    tag, nodes = grid()
    cells = []
    for k in range(NZ):
        for j in range(NY):
            for i in range(NX):
                for tri in (((i, j), (i + 1, j), (i + 1, j + 1)), ((i, j), (i + 1, j + 1), (i, j + 1))):
                    cells.append([tag(a, b, k) for a, b in tri] + [tag(a, b, k + 1) for a, b in tri])
    return cells, nodes


def xmin_faces(cells, pos):
    """The quadrilateral faces of the prisms on x = 0, as (a, b, b', a') loops of the side faces (0,1,4,3), (1,2,5,4),
    (2,0,3,5)."""
    out = []
    for c in cells:
        for a, b in ((0, 1), (1, 2), (2, 0)):
            face = [c[a], c[b], c[b + 3], c[a + 3]]
            if all(pos[t][0] == 0.0 for t in face):
                out.append(face)
    return out


def quadratic(curved):
    """The quadratic box: nodes, volume elements (corners then mid-edge tags, shuffled), xmin faces (corners then mids),
    and the edge list (ta, tb, mid)."""
    cells, nodes = prisms()
    pos = dict(nodes)
    rng = random.Random(1042)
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
        mids = [mid_of(c[a], c[b]) for a, b in WEDGE_EDGES]
        rng.shuffle(mids)
        vols.append(c + mids)
    faces = []
    for face in xmin_faces(cells, pos):
        faces.append(face + [mid_of(face[i], face[(i + 1) % 4]) for i in range(4)])
    return nodes + mid_nodes, vols, faces, [(a, b, m) for (a, b), m in sorted(mid.items())]


NAMES = [(3, 1, "solid"), (2, 2, "xmin")]


def solid_elems(vtype, vols, stype, faces):
    return [(vtype, 1, 1, v) for v in vols] + [(stype, 2, 1, s) for s in faces]


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent
    out.mkdir(parents=True, exist_ok=True)
    nodes, vols, faces, edges = quadratic(True)
    msh41(out / "gmsh_f1042_wedge15_curved_v4.1.msh", nodes, solid_elems(18, vols, 16, faces), NAMES)
    lines = ["# ADR 1000 D7: the nodes and edges of gmsh_f1042_wedge15_curved_v4.1.msh"]
    lines += [f"n {t} {f(p[0])} {f(p[1])} {f(p[2])}" for t, p in nodes]
    lines += [f"e {a} {b} {m}" for a, b, m in edges]
    write(out / "gmsh_f1042_wedge15_curved.nodes", "\n".join(lines) + "\n")
    nodes, vols, faces, _ = quadratic(False)
    msh41(out / "gmsh_f1042_wedge15_straight_v4.1.msh", nodes, solid_elems(18, vols, 16, faces), NAMES)
    corners = [nd for nd in nodes if nd[0] <= (NX + 1) * (NY + 1) * (NZ + 1)]
    linear = solid_elems(6, [v[:6] for v in vols], 3, [s[:4] for s in faces])
    msh41(out / "gmsh_f1042_wedge6_v4.1.msh", corners, linear, NAMES)
    # One prism, a pyramid on its face y = 0 and one on its face x + y = 1, apexes outside; xmin its face x = 0.
    pts = [(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0), (1.0, 0.0, 1.0), (0.0, 1.0, 1.0),
           (0.5, -0.5, 0.5), (1.0, 1.0, 0.5)]
    pnodes = [(i + 1, p) for i, p in enumerate(pts)]
    # Pyramid bases ordered so that (p1 - p0) x (p3 - p0) points to the apex.
    elems = [(6, 1, 1, [1, 2, 3, 4, 5, 6]), (7, 1, 1, [1, 2, 5, 4, 7]), (7, 1, 1, [2, 5, 6, 3, 8]),
             (3, 2, 1, [3, 1, 4, 6])]
    msh41(out / "gmsh_f1042_prism_pyramid_v4.1.msh", pnodes, elems, NAMES)


if __name__ == "__main__":
    main()
