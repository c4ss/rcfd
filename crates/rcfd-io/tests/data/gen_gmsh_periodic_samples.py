"""Write the periodic Gmsh samples of F-1025 (ADR 0936, D8) with the Gmsh Python wheel (4.15.2).

    python gen_gmsh_periodic_samples.py <output folder>

channel: the box [0,2]x[0,1]x[0,1], transfinite hexahedra 4x2x2; `right` (x = 2) is the periodic copy of `left` (x = 0)
by the translation (2, 0, 0).
sector: the annular sector 1 <= r <= 2, 0 <= z <= 1, 30 degrees, about the axis through (0.3, -0.2, 0) along +z,
tetrahedra; `side_b` (the end face) is the periodic copy of `side_a` (the start face) by the rotation of +30 degrees.
channel_tet (ADR 0936 amendment 1): the channel's box, groups and translation, meshed with unstructured tetrahedra; Gmsh
writes the hex channel's surface link without node pairs (transfinite surfaces), the tet channel's with them.
The transform is passed as the 16 entries of a 4x4 matrix by row, which maps a master point to its slave point (Gmsh
reference manual, `gmsh/model/mesh/setPeriodic`; tutorial t18). Each mesh is written as MSH 2.2 and 4.1, ASCII and binary.
"""
import math
import os
import sys

import gmsh

out = sys.argv[1]
os.makedirs(out, exist_ok=True)
print("gmsh", gmsh.__version__)


def write_all(name):
    for ver in ("2.2", "4.1"):
        for binary in (0, 1):
            gmsh.option.setNumber("Mesh.MshFileVersion", float(ver))
            gmsh.option.setNumber("Mesh.Binary", binary)
            gmsh.write(os.path.join(out, f"periodic_{name}_v{ver}_{'bin' if binary else 'ascii'}.msh"))


def channel():
    gmsh.initialize()
    gmsh.option.setNumber("General.Terminal", 0)
    gmsh.model.add("channel")
    gmsh.model.occ.addBox(0, 0, 0, 2, 1, 1)
    gmsh.model.occ.synchronize()
    for _, c in gmsh.model.getEntities(1):
        lo, hi = gmsh.model.getBoundingBox(1, c)[0:3], gmsh.model.getBoundingBox(1, c)[3:6]
        length = max(abs(hi[i] - lo[i]) for i in range(3))
        gmsh.model.mesh.setTransfiniteCurve(c, 5 if length > 1.5 else 3)
    for _, s in gmsh.model.getEntities(2):
        gmsh.model.mesh.setTransfiniteSurface(s)
        gmsh.model.mesh.setRecombine(2, s)
    gmsh.model.mesh.setTransfiniteVolume(1)
    com = {t: gmsh.model.occ.getCenterOfMass(2, t) for _, t in gmsh.model.getEntities(2)}
    left = [t for t, c in com.items() if abs(c[0]) < 1e-9][0]
    right = [t for t, c in com.items() if abs(c[0] - 2) < 1e-9][0]
    gmsh.model.mesh.setPeriodic(2, [right], [left], [1, 0, 0, 2, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1])
    gmsh.model.addPhysicalGroup(2, [left], 1, "left")
    gmsh.model.addPhysicalGroup(2, [right], 2, "right")
    gmsh.model.addPhysicalGroup(2, [t for t in com if t not in (left, right)], 3, "walls")
    gmsh.model.addPhysicalGroup(3, [1], 4, "fluid")
    gmsh.model.mesh.generate(3)
    write_all("channel")
    gmsh.finalize()


def channel_tet():
    gmsh.initialize()
    gmsh.option.setNumber("General.Terminal", 0)
    gmsh.model.add("channel_tet")
    gmsh.model.occ.addBox(0, 0, 0, 2, 1, 1)
    gmsh.model.occ.synchronize()
    com = {t: gmsh.model.occ.getCenterOfMass(2, t) for _, t in gmsh.model.getEntities(2)}
    left = [t for t, c in com.items() if abs(c[0]) < 1e-9][0]
    right = [t for t, c in com.items() if abs(c[0] - 2) < 1e-9][0]
    gmsh.model.mesh.setPeriodic(2, [right], [left], [1, 0, 0, 2, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1])
    gmsh.option.setNumber("Mesh.MeshSizeMax", 0.5)
    gmsh.model.addPhysicalGroup(2, [left], 1, "left")
    gmsh.model.addPhysicalGroup(2, [right], 2, "right")
    gmsh.model.addPhysicalGroup(2, [t for t in com if t not in (left, right)], 3, "walls")
    gmsh.model.addPhysicalGroup(3, [1], 4, "fluid")
    gmsh.model.mesh.generate(3)
    write_all("channel_tet")
    gmsh.finalize()


def sector():
    th = math.radians(30.0)
    ox, oy = 0.3, -0.2
    gmsh.initialize()
    gmsh.option.setNumber("General.Terminal", 0)
    gmsh.model.add("sector")
    r = gmsh.model.occ.addRectangle(0, 0, 0, 1, 1)
    gmsh.model.occ.rotate([(2, r)], 0, 0, 0, 1, 0, 0, math.pi / 2)  # into the xz plane: x 0..1, z 0..1
    gmsh.model.occ.translate([(2, r)], ox + 1, oy, 0)  # radius 1..2 about the axis through (ox, oy)
    gmsh.model.occ.revolve([(2, r)], ox, oy, 0, 0, 0, 1, th)
    gmsh.model.occ.synchronize()
    com = {t: gmsh.model.occ.getCenterOfMass(2, t) for _, t in gmsh.model.getEntities(2)}
    start = [t for t, c in com.items() if abs(c[1] - oy) < 1e-9][0]
    end = [t for t, c in com.items() if t != start and abs((c[1] - oy) - (c[0] - ox) * math.tan(th)) < 1e-9][0]
    c, s = math.cos(th), math.sin(th)
    # x -> o + R (x - o): translation part t = o - R o
    tx = ox - (c * ox - s * oy)
    ty = oy - (s * ox + c * oy)
    gmsh.model.mesh.setPeriodic(2, [end], [start], [c, -s, 0, tx, s, c, 0, ty, 0, 0, 1, 0, 0, 0, 0, 1])
    gmsh.option.setNumber("Mesh.MeshSizeMax", 0.4)
    gmsh.model.addPhysicalGroup(2, [start], 1, "side_a")
    gmsh.model.addPhysicalGroup(2, [end], 2, "side_b")
    gmsh.model.addPhysicalGroup(2, [t for t in com if t not in (start, end)], 3, "walls")
    gmsh.model.addPhysicalGroup(3, [1], 4, "fluid")
    gmsh.model.mesh.generate(3)
    write_all("sector")
    gmsh.finalize()


channel()
sector()
channel_tet()
