"""Growth per iteration of row-to-row disturbances at a vent outlet with steady simplec (ADR 1609, F-1477).

    python scripts/f1477_vent_modes.py

A linear model, not a run of the solver: uniform flow U in a channel with symmetry walls, first-order upwind, one Fourier mode over
the height. It repeats the steps of `SimpleSolver::iterate` and of the vent law (`p_b += w (K U u_last - p_b)`) for small changes.
A growth above 1 means that the rows drift apart.
"""
import math
import random


def tridiagonal(low, diag, up, rhs):
    """Solution of the tridiagonal system (Thomas algorithm)."""
    n = len(diag)
    diag, rhs = diag[:], rhs[:]
    for i in range(1, n):
        f = low[i] / diag[i - 1]
        diag[i] -= f * up[i - 1]
        rhs[i] -= f * rhs[i - 1]
    x = [0.0] * n
    x[-1] = rhs[-1] / diag[-1]
    for i in range(n - 2, -1, -1):
        x[i] = (rhs[i] - up[i] * x[i + 1]) / diag[i]
    return x


def growth(K, mode, w=0.5, key=True, old_pb=False, nx=60, ny=12, hx=0.1, ly=1.0, nu=1e-3, alpha=0.9, U=1.0, steps=500, old_h=False):
    """Mean growth factor per iteration over the second half of `steps` for the mode cos(mode pi y / ly).

    w: weight of the new vent pressure; key: solver.simplec_boundary_compensation; old_pb: the control of ADR 1587;
    old_h: solver.h_operator = "previous_iterate".
    """
    cells = range(nx)
    hy = ly / ny
    vol = hx * hy
    theta = math.pi * mode / ny
    dx, dy = nu * hy / hx, nu * hx / hy
    # momentum matrix: no diffusion through the vent, half a cell to the inlet
    east = [dx] * nx
    east[-1] = 0.0
    west = [U * hy + dx] * nx
    west[0] = 0.0
    diag = [U * hy + 2 * dx + 2 * dy] * nx
    diag[-1] -= dx
    diag[0] += dx
    a_p = [d / alpha for d in diag]
    r_au = [vol / a for a in a_p]
    r_atu = [vol / max(a_p[i] - east[i] - west[i] - 2 * dy, 1e-3 * a_p[i]) for i in cells]
    dr = [r_atu[i] - r_au[i] for i in cells]
    rows = 2 * dy * math.cos(theta)
    face_dy = 2 * math.sin(theta / 2) / hy
    cell_dy = math.sin(theta) / hy

    def mean(q):
        return [(q[i] + q[i + 1]) / 2 for i in range(nx - 1)]

    def gradient(p, pb):
        f = [p[0]] + mean(p) + [pb]
        return [(f[i + 1] - f[i]) / hx for i in cells], [-cell_dy * q for q in p]

    def h_by_a(q, grad):
        b = [(1 - alpha) * a_p[i] * q[i] for i in cells]
        if old_h:
            return [
                (b[i] + (west[i] * q[i - 1] if i else 0.0) + (east[i] * q[i + 1] if i < nx - 1 else 0.0) + rows * q[i]) / a_p[i]
                for i in cells
            ]
        rhs = [b[i] - vol * grad[i] for i in cells]
        x = tridiagonal([-a for a in west], [a - rows for a in a_p], [-a for a in east], rhs)
        return [x[i] + r_au[i] * grad[i] for i in cells]

    r_face, dr_face = mean(r_atu), mean(dr)
    rng = random.Random(1 + mode)
    u = [rng.uniform(-1, 1) for _ in cells]
    v = u[::-1] if mode else [0.0] * nx
    p = [0.0] * nx
    pb = K * U * u[-1]
    log, history = 0.0, []
    for _ in range(steps):
        before = pb
        pb = (1 - w) * pb + w * K * U * u[-1]
        gx, gy = gradient(p, pb)
        hu, hv = h_by_a(u, gx), h_by_a(v, gy)
        pc = before if old_pb else pb
        ox, oy = gradient(p, pc)
        # fluxes without the new pressure, with the compensation of simplec
        fx = [0.0] + [(hu[i] + hu[i + 1]) / 2 + dr_face[i] * (p[i + 1] - p[i]) / hx for i in range(nx - 1)]
        fx.append(hu[-1] + (dr[-1] * (pc - p[-1]) * 2 / hx if key else 0.0))
        fy = [math.cos(theta / 2) * hv[i] - dr[i] * face_dy * p[i] for i in cells]
        # pressure equation
        vent = 2 * r_atu[-1] / hx**2
        rhs = [-((fx[i + 1] - fx[i]) / hx + face_dy * fy[i]) for i in cells]
        rhs[-1] += vent * pb
        low = [0.0] + [-r / hx**2 for r in r_face]
        up = [-r / hx**2 for r in r_face] + [0.0]
        d = [-low[i] - up[i] + r_atu[i] * face_dy**2 for i in cells]
        d[-1] += vent
        p = tridiagonal(low, d, up, rhs)
        gx, gy = gradient(p, pb)
        u = [hu[i] + dr[i] * ox[i] - r_atu[i] * gx[i] for i in cells]
        v = [hv[i] + dr[i] * oy[i] - r_atu[i] * gy[i] for i in cells]
        size = max(max(map(abs, q)) for q in (u, v, p, [pb, 1e-300]))
        u, v, p, pb = [q / size for q in u], [q / size for q in v], [q / size for q in p], pb / size
        log += math.log(size)
        history.append(log)
    half = steps // 2
    return math.exp((history[-1] - history[half - 1]) / (steps - half))


def main():
    """Print the worst growth over all modes for the rows of the table in ADR 1609."""
    c3 = dict(nx=100, ny=20, old_h=True)
    x7 = dict(nx=100, ny=4, hx=0.02, ly=0.2, nu=1.5e-5)
    rows = [("key", dict(K=k)) for k in (1, 2.5, 4, 5, 10)]
    rows += [("no key", dict(K=k, key=False)) for k in (1, 2.5, 10)]
    rows += [("key, old boundary pressure", dict(K=k, old_pb=True)) for k in (1, 2.5, 10)]
    rows += [("key, other weight", dict(K=k, w=w)) for k, w in ((1, 1.0), (2.5, 1.0), (5, 1 / 5.5), (10, 0.1), (40, 1 / 37))]
    rows += [("no key, other weight", dict(K=10, w=0.1, key=False))]
    rows += [("C3 mesh, H of the old iterate", dict(K=10, w=w, **c3)) for w in (0.5, 0.1)]
    rows += [("X7 duct, periodic", dict(K=10, w=w, **x7)) for w in (0.5, 0.1)]
    for label, k in rows:
        ny = k.get("ny", 12)
        modes = range(ny + 1 if ny == 4 else ny)  # periodic rows have the alternating mode too
        g = [growth(mode=m, **k) for m in modes]
        worst = max(modes, key=lambda i: g[i])
        print(f"{label:30s} K = {k['K']:<4} w = {k.get('w', 0.5):.4f} growth {g[worst]:.4f} mode {worst}", flush=True)


if __name__ == "__main__":
    main()
