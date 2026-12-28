"""Runs of ADR 1612, amendment 10: the exact flows E1 to E4 on the uncut sector, wholly in the room's frame, with no source and with a
rotating frame of speed zero in the lower half. Usage: python still.py <rcfd program> <work folder> <run> [<run> ...]; `list` prints them."""
import array, json, math, pathlib, re, subprocess, sys

INNER, OUTER, LENGTH, OMEGA = 0.05, 0.1, 0.1, 20.0
TIP = OMEGA * OUTER
NU = TIP * (OUTER - INNER) / 20.0
SPAN = math.log(OUTER / INNER)
# viscosity and a, b, c, d of u_theta = a r + b / r, u_z = c ln r + d
FLOWS = {
    "E1": (0.02, 0.0, 0.0, 0.0, 0.0),
    "E2": (NU, 0.5 * OMEGA, 0.0, 0.0, TIP),
    "E2back": (NU, 0.5 * OMEGA, 0.0, 0.0, -TIP),
    "E3": (NU, 0.0, 0.5 * TIP * INNER, 0.0, TIP),
    "E3back": (NU, 0.0, 0.5 * TIP * INNER, 0.0, -TIP),
    "E4": (NU, 0.25 * OMEGA, 0.25 * TIP * INNER, -2 * TIP / SPAN, TIP + 2 * TIP * math.log(INNER) / SPAN),
}
STILL = '[sources.frame]\ntype = "rotating_frame"\nangular_velocity = 0.0\nzone = "box"\nbox_min = [-1.0, -1.0, -1.0]\nbox_max = [1.0, 1.0, 0.05]\n'


def case(name):
    flow, mesh, algorithm, source = name.split("-")
    nu, a, b, c, d = FLOWS[flow]
    m = int(mesh)
    w = f"({a!r} [1/s] + {b!r} [m^2/s] / (x^2 + y^2))"
    z = f"{c!r} [m/s] * 0.5 * ln((x^2 + y^2) / 1 [m^2]) + {d!r} [m/s]"
    walls = "".join(
        f'[boundaries.{p}]\nvelocity = "fixed"\nvelocity_expression_x = "-{w} * y"\nvelocity_expression_y = "{w} * x"\nvelocity_expression_z = "{z}"\n'
        for p in ("inner", "outer", "zmin", "zmax")
    )
    relax = "" if algorithm == "simplec" else "alpha_u = 0.7\nalpha_p = 0.3\n"
    return (
        f'[mesh]\ngenerator = "annulus_3d_sector"\nnx = {8 * m}\nny = {5 * m}\nnz = {10 * m}\nr_in = {INNER}\nr_out = {OUTER}\nlz = {LENGTH}\nsector_angle = 40.0\n'
        f"[physics]\nnu = {nu!r}\nrho = 1.0\n{walls}{STILL if source == 'still' else ''}"
        f'[solver]\nalgorithm = "{algorithm}"\n{relax}convection = "linear_upwind"\nmax_iterations = 1000\ntolerance_u = 1e-11\ntolerance_p = 1e-11\n'
    )


def error(work, name):
    """The largest error of the velocity over the cells above half the length, as the test counts it, in parts of Omega r."""
    _, a, b, c, d = FLOWS[name.split("-")[0]]
    text = (work / name / "out" / "solution.vtu").read_text()
    f = {}
    for key in ("Points", "connectivity", "offsets", "U"):
        body = re.search(r'<DataArray [^>]*Name="%s"[^>]*format="ascii">(.*?)</DataArray>' % key, text, re.S).group(1)
        f[key] = array.array("d", map(float, body.split()))
    worst, lo = 0.0, 0
    for i, hi in enumerate(map(int, f["offsets"])):
        q = [int(v) for v in f["connectivity"][lo:hi]]
        lo = hi
        x, y, z = (sum(f["Points"][3 * v + k] for v in q) / len(q) for k in range(3))
        if z > 0.05:
            r2 = x * x + y * y
            w = a + b / r2
            exact = (-w * y, w * x, 0.5 * c * math.log(r2) + d)
            worst = max(worst, math.dist(f["U"][3 * i : 3 * i + 3], exact) / TIP)
    steps = [json.loads(l) for l in open(work / name / "status.jsonl")]
    s = [e for e in steps if e.get("event") == "iteration"][-1]
    print(f"{name}: largest error {100 * worst:.3f} %, {s['index']} iterations, residuals {s['res_u']:.1e} {s['res_p']:.1e}", flush=True)


if __name__ == "__main__":
    runs = [f"{f}-{m}-{a}-{s}" for m, a in ((2, "simplec"), (2, "simple"), (4, "simplec")) for f in FLOWS for s in ("none", "still")]
    if sys.argv[3:] == ["list"]:
        print("\n".join(runs))
    else:
        program, work = pathlib.Path(sys.argv[1]).resolve(), pathlib.Path(sys.argv[2]).resolve()
        for name in sys.argv[3:]:
            w = work / name
            w.mkdir(parents=True, exist_ok=True)
            (w / "case.toml").write_text(case(name))
            command = [str(program), "run", "case.toml", "--out", "out", "--threads", "2", "--status-file", "status.jsonl", "--status-every", "50", "--quiet"]
            r = subprocess.run(command, cwd=w, capture_output=True, text=True)
            if r.returncode in (0, 5):
                error(work, name)
            else:
                print(f"{name}: exit {r.returncode} {(r.stdout + r.stderr)[-300:]}", flush=True)
