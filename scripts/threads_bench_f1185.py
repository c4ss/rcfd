"""F-1185, rows V16 and A16 of ADR 1473: the large-mesh set of ADR 1096, and small meshes, at 16 threads against 1 thread.

    python scripts/threads_bench_f1185.py

on a machine that does nothing else, for about 12 minutes and the build. It builds the example `large_mesh_bench` (or takes
--exe), runs L1, L2 and L3 five times at 1 and at 16 threads in turns, compares every digest with that of ADR 1096, and
prints for each case the median run times and their ratio, which is to be at most 0.5. Then the same for the example
`small_mesh_ladder`: solves on 2000 to 100 000 cells and two shipped cases, each to take at most 1.05 of its time at 1 thread,
with equal digests. The numbers also go to --out as JSON.
It starts nothing else and changes no file of the repository.
"""

import argparse
import json
import os
import statistics
import subprocess
import sys
import tempfile
import time

DIGESTS = {"l1": "55395195cb5a7303", "l2": "007cc333ed9869d3", "l3": "7d5336325385940c"}
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def load():
    """The processors' load in percent, or None where it is not known."""
    time.sleep(3)  # it is a mean over the last seconds
    if os.name != "nt":
        return 100.0 * os.getloadavg()[0] / os.cpu_count()
    ask = "(Get-CimInstance Win32_Processor | Measure-Object LoadPercentage -Average).Average"
    r = subprocess.run(["powershell", "-NoProfile", "-Command", ask], capture_output=True, text=True)
    try:
        return float(r.stdout)
    except ValueError:
        return None


def build(name):
    cmd = ["cargo", "build", "-p", "rcfd-api", "--release", "--example", name, "--message-format=json"]
    r = subprocess.run(cmd, cwd=ROOT, stdout=subprocess.PIPE, text=True, check=True)
    made = [json.loads(line) for line in r.stdout.splitlines() if line.startswith("{")]
    return next(m["executable"] for m in made if m.get("executable") and m["target"]["name"] == name)


def small(exe, threads, repeat, limit):
    """The ladder in turns: its runs, and whether every case is within the limit."""
    runs, met = {}, True
    for k in range(repeat):
        for t in (1, threads) if k % 2 == 0 else (threads, 1):
            env = dict(os.environ, RAYON_NUM_THREADS=str(t))
            out = subprocess.run([exe], env=env, capture_output=True, text=True, check=True, cwd=ROOT).stdout
            for run in map(json.loads, out.splitlines()):
                case = runs.setdefault(run["id"], {"digest": run["digest"], 1: [], threads: []})
                case[t].append(run["s"])
                if run["digest"] != case["digest"]:
                    sys.exit(f"{run['id']} at {t} threads: digest {run['digest']}, not {case['digest']}")
    for name, case in runs.items():
        one, many = statistics.median(case[1]), statistics.median(case[threads])
        met &= many / one <= limit
        print(f"RESULT {name}: 1 thread {1e3 * one:.3f} ms, {threads} threads {1e3 * many:.3f} ms, ratio {many / one:.3f}")
    print(f"small meshes, limit {limit}: {'met' if met else 'MISSED'}", flush=True)
    return runs, met


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--exe", help="the example large_mesh_bench, built before")
    ap.add_argument("--small-exe", help="the example small_mesh_ladder, built before")
    ap.add_argument("--threads", type=int, default=16)
    ap.add_argument("--repeat", type=int, default=5)
    ap.add_argument("--limit", type=float, default=0.5)
    ap.add_argument("--small-limit", type=float, default=1.05)
    ap.add_argument("--busy", action="store_true", help="run although other programs use the processors")
    ap.add_argument("--out", default=os.path.join(tempfile.gettempdir(), "f1185-v16.json"))
    a = ap.parse_args()
    exe = a.exe or build("large_mesh_bench")
    small_exe = a.small_exe or build("small_mesh_ladder")
    before = load()
    print(f"processors: {os.cpu_count()}, load before the runs: {before} %", flush=True)
    if before is not None and before > 10 and not a.busy:
        sys.exit("other programs use the processors: the run would show nothing (--busy runs it all the same)")
    runs = []
    for k in range(a.repeat):
        for case, digest in DIGESTS.items():
            for t in (1, a.threads) if k % 2 == 0 else (a.threads, 1):
                env = dict(os.environ, RAYON_NUM_THREADS=str(t))
                r = subprocess.run([exe, case], env=env, capture_output=True, text=True, check=True, cwd=ROOT)
                run = json.loads(next(line for line in r.stdout.splitlines() if line.startswith("{")))
                run["threads"] = t
                runs.append(run)
                print(f"round {k + 1} {case} {t:2d} threads {run['run_s']:.3f} s digest {run['digest']}", flush=True)
                if run["digest"] != digest:
                    sys.exit(f"{case} at {t} threads: digest {run['digest']}, not {digest}")
    met = True
    for case in DIGESTS:
        one, many = (statistics.median(r["run_s"] for r in runs if r["id"] == case and r["threads"] == t) for t in (1, a.threads))
        met &= many / one <= a.limit
        print(f"RESULT {case}: 1 thread {one:.3f} s, {a.threads} threads {many:.3f} s, ratio {many / one:.3f}")
    print(f"large meshes, limit {a.limit}: {'met' if met else 'MISSED'}; digests as in ADR 1096", flush=True)
    ladder, ladder_met = small(small_exe, a.threads, a.repeat, a.small_limit)
    print(f"load after the runs: {load()} %")
    with open(a.out, "w", encoding="utf-8") as f:
        json.dump({"load_before": before, "threads": a.threads, "runs": runs, "small": ladder}, f, indent=1)
    print(f"written: {a.out}")
    return 0 if met and ladder_met else 1


if __name__ == "__main__":
    sys.exit(main())
