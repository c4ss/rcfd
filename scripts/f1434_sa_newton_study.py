"""ADR 1558 (F-1434): the committed steady Spalart-Allmaras cases with sa.destruction = "lagged" and "newton".

    python scripts/w49d_aoa_sweep_fixed.py mesh <rcfd> <work>             the mesh M1w-far500 into <work>/meshes
    python scripts/f1434_sa_newton_study.py run <rcfd> <work> <set> ...   both runs of every pair of the sets (one thread each)
    python scripts/f1434_sa_newton_study.py collect <work> <out.json>     the record of the runs in <work>, added to <out.json>
    python scripts/f1434_sa_newton_study.py table <results.json>          the tables of the ADR
    python scripts/f1434_sa_newton_study.py list | selftest

Sets: SA, RN, K, B, F, S (the ADR's table). A run is named <pair>.<lagged|newton>. Each text is the committed file with the
mesh path, the line sa.destruction and the lines of its set changed. An existing run folder is never overwritten.
"""
import json
import os
import re
import statistics
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import w48y_aoa_sweep as w48  # noqa: E402  (the reader of the status stream)

INV = os.path.join(w48.REPO, "docs", "investigations")
FAN = os.path.join(w48.REPO, "example-projects", "axial-fan", "cases", "fan01-passage-upwind.toml")
FORMS = ("lagged", "newton")
PARALLEL = 4
CAP = 8000
MODEL = 'model = "spalart_allmaras"\n'
SST = 'model = "k_omega_sst"\n'
WINDOW = 1000
STEADY = {"cl_eff": 0.005, "cd_eff": 0.0005}  # ADR 0167 D5


def pairs():
    """Pair name -> (set, committed file, lines added after the model line)."""
    out = {}
    sa = os.path.join(INV, "f868-naca0012-lift-curve", "cases")
    for a in (0, 2, 4, 6, 8, 10, 12, 13, 14, 15, 16, 17):
        out[f"SA-a{a:02d}"] = ("SA", os.path.join(sa, f"SA-a{a:02d}.toml"), "")
        out[f"RN-a{a:02d}"] = ("RN", os.path.join(INV, "f887-naca0012-lift-curve-relax-nut", "cases", f"RN-a{a:02d}.toml"), "")
    for k in ("KC", "KG", "KS", "KU"):
        for a in (15, 17):
            out[f"{k}-a{a}"] = ("K", os.path.join(INV, "f884-naca0012-17-steady", "cases", f"{k}-a{a}.toml"), "")
    out["B-a15"] = ("B", os.path.join(sa, "SA-a15.toml"), 'sa.wall_switch = "blend"\n')
    out["F-upwind"] = ("F", FAN, "")
    out["F-linear"] = ("F", FAN, "")
    for a in (4, 10, 13, 16):
        for r in (50, 60, 80, 90):
            out[f"S-a{a:02d}-r{r}"] = ("S", os.path.join(sa, f"SA-a{a:02d}.toml"), f"relax = {r / 100}\n")
    return out


def once(text, old, new):
    assert text.count(old) == 1, f"{old!r} stands {text.count(old)} times"
    return text.replace(old, new)


def case_text(pair, form, meshes, cap=CAP):
    kind, path, lines = pairs()[pair]
    with open(path, encoding="utf-8") as f:
        text = f.read().replace("\r\n", "\n")
    if kind == "F":
        text = once(text, SST, MODEL)
        text = once(text, 'turbulence_spec = "values"\n', "")
        text = re.sub(r"^(k|omega)_value = .*\n", "", text, flags=re.M)
        text = once(text, "tolerance_u = 1e-5\n", "tolerance_u = 1e-6\n")
        text = once(text, "tolerance_p = 1e-5\n", "tolerance_p = 1e-6\n")
        text = once(text, "max_iterations = 1500\n", "max_iterations = 8000\n")
        text = once(text, "store_interval = 150 ", "store_interval = 8000 ")
        # amendment 1: the SA wall treatment refuses a moving wall, so the casing turns with the blade
        text = once(text, 'velocity = "moving_wall"\nwall_rotation_rate = -155.61355610781442\n'
                    'wall_velocity_projection = "tangential"\n', 'velocity = "fixed"\n')
        if pair == "F-linear":
            text = once(text, 'convection = "upwind"   # first', 'convection = "linear_upwind"   # first')
    else:
        text = once(text, 'file = "../meshes/M1w-far500"', f'file = "{meshes}/M1w-far500"')
    text = once(text, "max_iterations = 8000\n", f"max_iterations = {cap}\n")
    text = re.sub(r"^min_iterations = \d+", f"min_iterations = {cap}", text, flags=re.M)
    return once(text, MODEL, f'{MODEL}sa.destruction = "{form}"\n{lines}')


def start(rcfd, work, folder, pair, form, cap):
    run = os.path.join(work, folder, f"{pair}.{form}")
    os.makedirs(os.path.join(run, "output"))  # fails if the run exists
    case = os.path.join(run, "case.toml")
    with open(case, "w", encoding="utf-8", newline="\n") as f:
        f.write(case_text(pair, form, os.path.join(work, "meshes").replace("\\", "/"), cap))
    cmd = [rcfd, "run", case, "--case-dir", run, "--out", os.path.join(run, "output"),
           "--status-file", os.path.join(run, "status.jsonl"), "--status-every", "1", "--quiet", "--threads", "1",
           "--store-dir", os.path.join(run, "fields"), "--status-monitors"]
    with open(os.path.join(run, "log.txt"), "wb") as log:
        return run, subprocess.Popen(cmd, cwd=run, stdin=subprocess.DEVNULL, stdout=log, stderr=log), time.time()


def run_all(rcfd, work, folder, names, cap):
    """Runs the pairs, PARALLEL runs at a time; the exit codes by run name."""
    queue = [(p, f) for p in names for f in FORMS]
    live, codes = [], {}
    while queue or live:
        while queue and len(live) < PARALLEL:
            pair, form = queue.pop(0)
            live.append((f"{pair}.{form}", *start(rcfd, work, folder, pair, form, cap)))
        time.sleep(0.5)
        for item in list(live):
            name, run, p, t0 = item
            if p.poll() is None:
                continue
            live.remove(item)
            codes[name] = p.returncode
            with open(os.path.join(run, "wall.json"), "w", encoding="utf-8") as f:
                json.dump({"exit": p.returncode, "wall_s": round(time.time() - t0, 1)}, f)
            print(f"{folder}: {name} exit {p.returncode} after {time.time() - t0:.0f} s", flush=True)
    return codes


def run_sets(rcfd, work, sets):
    names = [p for p, v in pairs().items() if v[0] in sets]
    codes = run_all(rcfd, work, "smoke", names, 3)
    bad = [n for n, c in codes.items() if c not in (0, 5)]
    for n in bad:
        with open(os.path.join(work, "smoke", n, "log.txt"), encoding="utf-8", errors="replace") as f:
            print(f"{n}: {f.read()[-2000:]}")
    if bad:
        raise SystemExit(f"three iterations fail: {bad}")
    run_all(rcfd, work, "runs", names, CAP)


def read_run(folder):
    its, fin, _ = w48.read_stream(os.path.join(folder, "status.jsonl"))
    with open(os.path.join(folder, "wall.json"), encoding="utf-8") as f:
        wall = json.load(f)
    last = its[-1]
    out = {"iterations": last["index"], "exit": wall["exit"], "wall_s": wall["wall_s"],
           "reason": (fin or {}).get("reason"), "reports": last.get("monitors", {}),
           "last": {k: v for k, v in last.items() if k not in ("monitors", "event")}}
    out["range"] = {}
    for k in STEADY:
        v = [e["monitors"][k] for e in its[-WINDOW:] if k in e.get("monitors", {})]
        if v:
            out["range"][k] = max(v) - min(v)
    return out


def collect(work, path):
    data = {"adr": "1558", "item": "F-1434", "runs": {}}
    if os.path.exists(path):
        with open(path, encoding="utf-8") as f:
            data = json.load(f)
    root = os.path.join(work, "runs")
    for name in sorted(os.listdir(root)):
        data["runs"][name] = read_run(os.path.join(root, name))
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(data, f, indent=1, sort_keys=True)
        f.write("\n")


def outcome(r):
    if r["exit"] == 0:
        return str(r["iterations"])
    steady = r["range"] and all(r["range"][k] <= STEADY[k] for k in STEADY)
    return "no, steady" if steady else "**no**"


def type_of(report):
    return "p" if report.startswith("p_") else "flow" if report in ("m_in", "m_out") else "moment"


def table(path):
    with open(path, encoding="utf-8") as f:
        runs = json.load(f)["runs"]
    print("| Pair | `lagged` | `newton` | factor | cl_eff, `lagged` | cl_eff, `newton` | largest change of a report |")
    print("|---|---|---|---|---|---|---|")
    factors = []
    for p, (kind, _, _) in pairs().items():
        if f"{p}.lagged" not in runs or f"{p}.newton" not in runs:
            print(f"| {p} | not run | | | | | |")
            continue
        a, b = (runs[f"{p}.{f}"] for f in FORMS)
        both = a["exit"] == 0 and b["exit"] == 0
        factor = b["iterations"] / a["iterations"] if both else None
        factors += [factor] if both else []
        d = {k: b["reports"][k] - v for k, v in a["reports"].items()}
        if kind == "F":
            size = {k: max(abs(a["reports"][k]), abs(b["reports"][k])) for k in d}
            # a value near zero is compared with 1e-6 of the largest of its type (m_in, m_out are mass flows)
            top = {k: max(v for j, v in size.items() if type_of(j) == type_of(k)) for k in d}
            d = {k: v / max(size[k], 1e-6 * top[k], 1e-300) for k, v in d.items()}
        k = max(d, key=lambda k: abs(d[k]))
        show = [f"{r['reports'].get('cl_eff', r['reports'].get('m_blade', 0.0)):.6f}" for r in (a, b)]
        print(f"| {p} | {outcome(a)} | {outcome(b)} | {'-' if factor is None else f'{factor:.2f}'} | {show[0]} | {show[1]} | "
              f"{d[k]:.1e} ({k}) |")
    if factors:
        print(f"\nfactor: median {statistics.median(factors):.3f}, largest {max(factors):.3f}, pairs {len(factors)}")


def selftest():
    names = pairs()
    assert len(names) == 51, len(names)
    for p, (kind, path, lines) in names.items():
        texts = [case_text(p, f, "M") for f in FORMS]
        assert texts[0].replace('"lagged"', '"newton"') == texts[1] and lines in texts[0], p
        with open(path, encoding="utf-8") as f:
            old = set(f.read().replace("\r\n", "\n").split("\n"))
        new = [x for x in texts[1].split("\n") if x not in old]
        assert len(new) == (7 if p == "F-linear" else 6 if kind == "F" else 2 + (1 if lines else 0)), (p, new)
    print(f"selftest: {len(names)} pairs ok")


def main():
    a = sys.argv[1:]
    if a[:1] == ["run"] and len(a) > 3:
        run_sets(os.path.abspath(a[1]), os.path.abspath(a[2]), a[3:])
    elif a[:1] == ["collect"] and len(a) == 3:
        collect(a[1], a[2])
    elif a[:1] == ["table"] and len(a) == 2:
        table(a[1])
    elif a == ["list"]:
        print("\n".join(f"{v[0]} {p}" for p, v in pairs().items()))
    elif a == ["selftest"]:
        selftest()
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
