"""The enclosed rotating disc of F-1049 (ADR 1571): its Gmsh files, its case files, the points of the source and the results.

    python scripts/f1049_rotating_disc.py mesh L1 disc.msh [--conforming]   # MSH 2.2, two blocks or (control) one
    python scripts/f1049_rotating_disc.py case L1 disc.msh [--control | --step DEG --turns N [--correctors N]]
    python scripts/f1049_rotating_disc.py fig48                             # the digitised points against Cm = 0.0793 R^-0.2
    python scripts/f1049_rotating_disc.py read NAME KIND LEVEL monitors.csv  # one record of results.json, on stdout

Lengths in disc radii, speeds in rim speeds, density 1: the disc turns at 1 rad/s and nu = 1/R. Standard library only.
"""
import argparse
import csv
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
FIG48 = os.path.join(HERE, "..", "docs", "investigations", "f1049-rotating-disc", "fig48.csv")
A = 9.0625  # in, Table 3
REYNOLDS = 4.6e6
Z_DISC = 0.125 / A  # half the disc's thickness
Z_WALL = Z_DISC + 0.625 / A
R_HUB = 1.0 / A
R_HOUSING = 1.0 + 0.0625 / A
R_INTERFACE = 0.5 * (1.0 + R_HOUSING)
FIRST = 6.5e-4  # height of the wall cells on the disc's face and the end wall
PITCH = 0.4  # degrees
CORE = 0.43  # swirl of the start over that of the disc
# cavity radial, cavity axial, rim, half the tip gap, round (rotor, stator), radial cell at the disc's edge and its growth
LEVELS = {
    "L0": (28, 8, 2, 1, 2, 3, 0.00344, 1.3),  # the small file of the tests, no level of the study
    "LC": (35, 18, 4, 1, 2, 3, 0.00258, 1.18),
    "L1": (52, 28, 6, 2, 2, 3, 0.00172, 1.12),
    "L2": (78, 42, 9, 3, 3, 4, 0.00172 / 1.5, 1.08),
    "L3": (117, 62, 14, 5, 5, 6, 0.00172 / 2.25, 1.0533),  # with the control alone
}


def geometric(length, first, n):
    """n cells over `length`, the first `first` high, each `g` times the one before: the n+1 stations from 0."""
    lo, hi = 0.2, 5.0
    for _ in range(200):
        g = 0.5 * (lo + hi)
        if first * sum(g**i for i in range(n)) < length:
            lo = g
        else:
            hi = g
    x = [0.0]
    for i in range(n):
        x.append(x[-1] + first * g**i)
    return [length * v / x[-1] for v in x]


def capped(length, first, growth, n):
    """As `geometric` with the ratio given: the cells grow up to a size that fills the length."""
    size = lambda cap: [min(first * growth**i, cap) for i in range(n)]
    lo, hi = first, length
    for _ in range(200):
        cap = 0.5 * (lo + hi)
        lo, hi = (cap, hi) if sum(size(cap)) < length else (lo, cap)
    x = [0.0]
    for d in size(cap):
        x.append(x[-1] + d)
    return [length * v / x[-1] for v in x]


def stations(level):
    nr, nz, rim, tip, _, _, edge, growth = LEVELS[level]
    half = geometric(0.5 * (Z_WALL - Z_DISC), FIRST, nz // 2)
    z = [Z_DISC - d for d in reversed(geometric(Z_DISC, FIRST, rim))]
    z += [Z_DISC + d for d in half[1:]] + [Z_WALL - d for d in reversed(half[:-1])]
    z[0], z[rim], z[-1] = 0.0, Z_DISC, Z_WALL
    r = [1.0 - d for d in reversed(capped(1.0 - R_HUB, edge, growth, nr))]
    r[0], r[-1] = R_HUB, 1.0
    rotor = r + [1.0 + (R_INTERFACE - 1.0) * i / tip for i in range(1, tip + 1)]
    stator = [R_INTERFACE + (R_HOUSING - R_INTERFACE) * i / tip for i in range(tip + 1)]
    return rotor, stator, z, nr, rim


class Msh:
    def __init__(self):
        self.points, self.quads, self.hexes, self.names = [], [], [], {}

    def tag(self, dim, name):
        return self.names.setdefault((dim, name), len(self.names) + 1)

    def block(self, zone, r, z, n, solid, sides):
        """The cells (i, j, k), i along r, j round, k along z, but those with solid(i, k), and their named outer faces."""
        ids = {}

        def point(i, j, k):
            if (i, j, k) not in ids:
                t = math.radians(PITCH) * j / n
                self.points.append((r[i] * math.cos(t), r[i] * math.sin(t), z[k]))
                ids[i, j, k] = len(self.points)
            return ids[i, j, k]

        ni, nk = len(r) - 1, len(z) - 1
        inside = lambda i, k: 0 <= i < ni and 0 <= k < nk and not solid(i, k)
        volume = self.tag(3, zone)
        for i in range(ni):
            for k in range(nk):
                if not inside(i, k):
                    continue
                for j in range(n):
                    ring = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                    self.hexes.append((volume, [point(a, b, c) for c in (k, k + 1) for a, b in ring]))

                    def face(name, corners):
                        self.quads.append((self.tag(2, name), [point(*c) for c in corners]))

                    for di, e in ((-1, i), (1, i + 1)):
                        if not inside(i + di, k):
                            face(sides("r", e, k), [(e, j, k), (e, j + 1, k), (e, j + 1, k + 1), (e, j, k + 1)])
                    for dk, e in ((-1, k), (1, k + 1)):
                        if not inside(i, k + dk):
                            face(sides("z", i, e), [(i, j, e), (i + 1, j, e), (i + 1, j + 1, e), (i, j + 1, e)])
                    for e, name in ((0, "lo"), (n, "hi")):
                        if e in (j, j + 1):
                            face(f"{zone}_{name}", [(i, e, k), (i + 1, e, k), (i + 1, e, k + 1), (i, e, k + 1)])

    def write(self, path):
        with open(path, "w", encoding="ascii", newline="\n") as f:
            f.write("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n%d\n" % len(self.names))
            for (dim, name), t in self.names.items():
                f.write('%d %d "%s"\n' % (dim, t, name))
            f.write("$EndPhysicalNames\n$Nodes\n%d\n" % len(self.points))
            for i, p in enumerate(self.points):
                f.write("%d %.17g %.17g %.17g\n" % (i + 1, *p))
            f.write("$EndNodes\n$Elements\n%d\n" % (len(self.quads) + len(self.hexes)))
            n = 0
            for kind, elements in ((3, self.quads), (5, self.hexes)):
                for t, nodes in elements:
                    n += 1
                    f.write("%d %d 2 %d %d %s\n" % (n, kind, t, t, " ".join(map(str, nodes))))
            f.write("$EndElements\n")


def mesh(level, conforming):
    rotor, stator, z, nr, rim = stations(level)
    n_rotor, n_stator = LEVELS[level][4:6]
    m = Msh()

    def sides(outer):
        def name(kind, i, k):
            if kind == "z":
                return "midplane" if k == 0 else "disc_face" if k == rim else "end_wall"
            if i == 0:
                return "hub"
            return "disc_rim" if i == nr and k < rim else outer

        return name

    solid = lambda i, k: i < nr and k < rim
    if conforming:
        m.block("fluid", rotor + stator[1:], z, n_rotor, solid, sides("shroud"))
        return m
    m.block("rotor", rotor, z, n_rotor, solid, sides("rotor_side"))

    def stator_side(kind, i, k):
        if kind == "z":
            return "midplane" if k == 0 else "end_wall"
        return "stator_side" if i == 0 else "shroud"

    m.block("stator", stator, z, n_stator, lambda i, k: False, stator_side)
    return m


def volumes(level):
    """The volumes of the rotor and the stator block, their facets chords."""
    n_rotor, n_stator = LEVELS[level][4:6]
    ring = lambda n, a, b: 0.5 * n * math.sin(math.radians(PITCH) / n) * (b * b - a * a)
    rotor = ring(n_rotor, R_HUB, 1.0) * (Z_WALL - Z_DISC) + ring(n_rotor, 1.0, R_INTERFACE) * Z_WALL
    return rotor, ring(n_stator, R_INTERFACE, R_HOUSING) * Z_WALL


def case(args):
    pair = lambda z: f"""
[mesh.periodic_pairs.{z}]
a = "{z}_lo"
b = "{z}_hi"
type = "rotational"
axis = [0.0, 0.0, 1.0]
angle = {PITCH}
"""
    out = [f'title = "Enclosed rotating disc, s/a = 0.0690, R = 4.6e6, {args.level} (F-1049, ADR 1571)"', "", "[mesh]", 'source = "file"', f'file = "{args.file}"']
    if args.control:
        out.append(pair("fluid"))
    else:
        out.append(pair("rotor") + pair("stator"))
        out.append("""[mesh.interfaces.tip]
rotor_zone = "rotor"
rotor_patch = "rotor_side"
stator_patch = "stator_side"
axis = [0.0, 0.0, 1.0]

[mesh.sliding]
interface = "tip"
angular_velocity = 1.0
resting_walls = ["end_wall"]
""")
    out.append(f"""[physics]
rho = 1.0
nu = {1.0 / REYNOLDS!r}

[initial]
velocity_expression_x = "-{CORE} [1/s] * y"
velocity_expression_y = "{CORE} [1/s] * x"

[turbulence]
model = "k_omega_sst"
wall_omega = "automatic"
k_initial = 1e-3
omega_initial = 10.0
""")
    turning = 'velocity = "moving_wall"\nwall_rotation_rate = 1.0\nwall_rotation_axis = [0.0, 0.0, 1.0]\n' if args.control else 'velocity = "fixed"\n'
    for p in ("disc_face", "disc_rim", "hub"):
        out.append(f"[boundaries.{p}]\n{turning}")
    for p in ("end_wall", "shroud"):
        out.append(f'[boundaries.{p}]\nvelocity = "fixed"\n')
    out.append('[boundaries.midplane]\nvelocity = "symmetry"\n')
    for p in ("disc_face", "disc_rim", "hub", "end_wall", "shroud"):
        out.append(f'[reports.moment_{p}]\ntype = "moment"\npatch = "{p}"\ndirection = [0.0, 0.0, 1.0]\n')
    for p in ("disc_face", "end_wall"):
        for s in ("average", "min", "max"):
            out.append(f'[reports.yplus_{p}_{s}]\ntype = "y_plus"\npatch = "{p}"\nstatistic = "{s}"\n')
    out.append('[reports.speed_max]\ntype = "maximum"\nfield = "speed"\n')
    out.append('[solver]\nconvection = "linear_upwind"')
    if args.control:
        out.append(f'algorithm = "simplec"\nnon_orthogonal_correctors = 1\nmax_iterations = {args.iterations}\ntolerance_u = 1e-7\ntolerance_p = 1e-7')
    else:
        dt = math.radians(args.step)
        out.append(f'algorithm = "pimple"\ntime_scheme = "bdf2"\nn_outer = {args.outer}\nn_correctors = {args.correctors}\npressure_rel_tol = 1e-3\nmomentum_rel_tol = 1e-4\ndt = {dt!r}\nend_time = {args.turns * 2.0 * math.pi!r}')
    return "\n".join(out) + "\n"


def fig48():
    with open(FIG48, encoding="ascii") as f:
        rows = [r for r in csv.DictReader(line for line in f if not line.startswith("#")) if r["s_over_a"] == "0.0690"]
    d = [float(r["percent_above_relation"]) for r in rows]
    mean = sum(d) / len(d)
    sd = math.sqrt(sum((x - mean) ** 2 for x in d) / (len(d) - 1))
    cm = 0.0793 * REYNOLDS**-0.2 * (1.0 + mean / 100.0)
    return {"points": len(d), "mean_percent": mean, "sd_percent": sd, "min_percent": min(d), "max_percent": max(d), "cm": cm}


def read(args):
    with open(args.monitors, encoding="utf-8") as f:
        rows = list(csv.DictReader(f))
    sectors = 360.0 / PITCH
    walls = ("disc_face", "disc_rim", "hub", "end_wall", "shroud")
    col = lambda name: [float(r[name]) for r in rows if r.get(name) not in (None, "")]
    m = {p: col(f"moment_{p}") for p in walls}
    cm = [abs(4.0 * sectors * x) for x in m["disc_face"]]
    out = {"name": args.name, "kind": args.kind, "level": args.level, "rows": len(cm), "cm": cm[-1]}
    out["cm_rim"] = abs(4.0 * sectors * m["disc_rim"][-1])
    out["torque_sum_over_disc"] = abs(sum(m[p][-1] for p in walls) / m["disc_face"][-1])
    if args.step:
        turn = round(360.0 / args.step)
        out["step_degrees"], out["turns"] = args.step, len(cm) / turn
        out["cm_each_turn"] = cm[turn - 1 :: turn]
        out["drift_last_turn"] = abs(cm[-1] / cm[-1 - turn] - 1.0) if len(cm) > turn else None
    out["y_plus"] = {p: {s: col(f"yplus_{p}_{s}")[-1] for s in ("average", "min", "max")} for p in ("disc_face", "end_wall")}
    out["speed_max"] = max(col("speed_max"))
    return out


def main():
    p = argparse.ArgumentParser()
    sub = p.add_subparsers(dest="do", required=True)
    q = sub.add_parser("mesh")
    q.add_argument("level", choices=LEVELS)
    q.add_argument("file")
    q.add_argument("--conforming", action="store_true")
    q = sub.add_parser("case")
    q.add_argument("level", choices=LEVELS)
    q.add_argument("file")
    q.add_argument("--control", action="store_true")
    q.add_argument("--iterations", type=int, default=30000)
    q.add_argument("--step", type=float, default=0.36)
    q.add_argument("--turns", type=float, default=16.0)
    q.add_argument("--correctors", type=int, default=2)
    q.add_argument("--outer", type=int, default=3)
    sub.add_parser("fig48")
    q = sub.add_parser("read")
    q.add_argument("name")
    q.add_argument("kind", choices=("control", "sliding"))
    q.add_argument("level", choices=LEVELS)
    q.add_argument("monitors")
    q.add_argument("--step", type=float)
    args = p.parse_args()
    if args.do == "mesh":
        m = mesh(args.level, args.conforming)
        m.write(args.file)
        print(json.dumps({"cells": len(m.hexes), "points": len(m.points), "volumes": volumes(args.level)}))
    elif args.do == "case":
        sys.stdout.write(case(args))
    else:
        print(json.dumps(fig48() if args.do == "fig48" else read(args), indent=1))


if __name__ == "__main__":
    main()
