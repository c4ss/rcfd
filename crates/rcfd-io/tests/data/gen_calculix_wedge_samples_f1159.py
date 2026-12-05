"""Sample decks of F-1159 (ADR 1087 D5): CalculiX decks of the prisms of the F-1042 Gmsh files, for
rcfd_io::calculix::read_file_with_prisms.

Usage: python gen_calculix_wedge_samples_f1159.py [output folder]   (default: the folder of this script)

The prisms, nodes and xmin faces are those of gen_wedge_samples_f1042.py (ADR 1000 D7), imported from this folder, so each
deck holds the prisms of its Gmsh file by construction: the same node numbers and coordinates (written by repr) in the same
order, the same elements in the same order with the same corner order, the element set "solid" of every element and the
surface "xmin" of the same faces in the same order. The node order of C3D6 and C3D15 and the wedge face labels are those of
the CalculiX ccx user manual 2.22, Figures 64 and 65 (pages 102, 103) and Figure 157 (page 391):

- calculix_f1159_wedge6.inp: C3D6, the twin of gmsh_f1042_wedge6_v4.1.msh;
- calculix_f1159_wedge15_straight.inp and calculix_f1159_wedge15_curved.inp: C3D15 with the mid-edge nodes 7 to 15 on the
  edges 1-2, 2-3, 3-1, 4-5, 5-6, 6-4, 1-4, 2-5, 3-6, the twins of the two quadratic Gmsh files;
- calculix_f1159_wedge15_curved_shuffled.inp: the curved deck with the mid-edge nodes of each element in an order shuffled by
  random.Random(1159).
"""

import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_wedge_samples_f1042 as g  # noqa: E402

# Figure 65: the mid-edge node 7 + k on the edge FIG65[k] (corners 0-based).
FIG65 = [(0, 1), (1, 2), (2, 0), (3, 4), (4, 5), (5, 3), (0, 3), (1, 4), (2, 5)]
# Figure 157: the label of the side face through the corners (a, b) of the bottom triangle.
SIDE_LABEL = {(0, 1): "S3", (1, 2): "S4", (2, 0): "S5"}


def xmin_lines(cells, pos):
    """One *SURFACE line per face of g.xmin_faces, in its order (cells in order, then the sides (0,1), (1,2), (2,0))."""
    out = []
    for e, c in enumerate(cells):
        for a, b in ((0, 1), (1, 2), (2, 0)):
            face = [c[a], c[b], c[b + 3], c[a + 3]]
            if all(pos[t][0] == 0.0 for t in face):
                out.append(f"{e + 1}, {SIDE_LABEL[(a, b)]}")
    return out


def deck(path, nodes, ty, elems, cells, pos):
    out = [f"*HEADING", f"ADR 1087 D5, written by gen_calculix_wedge_samples_f1159.py", "*NODE"]
    out += [f"{t}, {g.f(p[0])}, {g.f(p[1])}, {g.f(p[2])}" for t, p in nodes]
    out += [f"*ELEMENT, TYPE={ty}, ELSET=solid"]
    for e, tags in enumerate(elems):
        entries = [str(e + 1)] + [str(t) for t in tags]
        # at most 16 entries per line (the ccx manual, section 7.49)
        out.append(", ".join(entries[:16]) + ("," if len(entries) > 16 else ""))
        if len(entries) > 16:
            out.append(", ".join(entries[16:]))
    out += ["*SURFACE, NAME=xmin"] + xmin_lines(cells, pos)
    g.write(path, "\n".join(out) + "\n")


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent
    out.mkdir(parents=True, exist_ok=True)
    cells, corners = g.prisms()
    pos = dict(corners)
    deck(out / "calculix_f1159_wedge6.inp", corners, "C3D6", cells, cells, pos)
    rng = random.Random(1159)
    for curved, name in ((False, "straight"), (True, "curved")):
        nodes, _, _, edges = g.quadratic(curved)
        mid = {(a, b): m for a, b, m in edges}
        elems = [c + [mid[(min(c[a], c[b]), max(c[a], c[b]))] for a, b in FIG65] for c in cells]
        deck(out / f"calculix_f1159_wedge15_{name}.inp", nodes, "C3D15", elems, cells, pos)
        if curved:
            shuffled = []
            for el in elems:
                m = el[6:]
                rng.shuffle(m)
                shuffled.append(el[:6] + m)
            deck(out / "calculix_f1159_wedge15_curved_shuffled.inp", nodes, "C3D15", shuffled, cells, pos)


if __name__ == "__main__":
    main()
