"""Driver of the benchmark set of ADR 0943.

Runs the example `speed_bench` (built beforehand with `cargo build -p rcfd-api --release --example speed_bench`) as a
separate process per run and records, per run, the wall time of the simulation printed by the example, the process CPU
time (user plus kernel, read from the operating system when the process has ended) and the digest D. Prints one JSON
line per run and a summary (median, minimum, maximum per benchmark) at the end, and writes all of it to --out.

    python scripts/speed_bench.py --exe <path to speed_bench.exe> --threads 1 --repeat 5 --out runs.json [ids...]

On Windows the CPU time is read with GetProcessTimes through ctypes; elsewhere with os.wait4.
"""

import argparse
import json
import os
import statistics
import subprocess
import sys
import time


def cpu_seconds_windows(handle):
    import ctypes
    from ctypes import wintypes

    ft = [wintypes.FILETIME() for _ in range(4)]
    ok = ctypes.windll.kernel32.GetProcessTimes(int(handle), *[ctypes.byref(f) for f in ft])
    if not ok:
        raise OSError("GetProcessTimes failed")

    def secs(f):
        return ((f.dwHighDateTime << 32) | f.dwLowDateTime) * 1e-7

    return secs(ft[2]) + secs(ft[3])


def run_once(exe, bench, out_dir, options, env):
    t0 = time.perf_counter()
    if os.name == "nt":
        p = subprocess.Popen([exe, bench, out_dir] + options, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
        out, err = p.communicate()
        cpu = cpu_seconds_windows(p._handle)
        code = p.returncode
    else:
        p = subprocess.Popen([exe, bench, out_dir] + options, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
        out = p.stdout.read()
        err = p.stderr.read()
        _, status, ru = os.wait4(p.pid, 0)
        cpu = ru.ru_utime + ru.ru_stime
        code = os.waitstatus_to_exitcode(status)
    wall_process = time.perf_counter() - t0
    if code != 0:
        return {"id": bench, "error": err.decode(errors="replace")[-2000:], "code": code}
    line = [ln for ln in out.decode().splitlines() if ln.startswith("{")][-1]
    rec = json.loads(line)
    rec["cpu_s"] = cpu
    rec["process_wall_s"] = wall_process
    return rec


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--exe", required=True)
    ap.add_argument("--threads", default="1", help="RAYON_NUM_THREADS, or 'default' to leave it unset")
    ap.add_argument("--repeat", type=int, default=5)
    ap.add_argument("--out", required=True)
    ap.add_argument("--work", default=None, help="folder for the solid cases' files")
    ap.add_argument("--option", action="append", default=[], help="an option passed to the example after out_dir")
    ap.add_argument("ids", nargs="*")
    a = ap.parse_args()
    ids = a.ids or subprocess.run([a.exe, "list"], capture_output=True, text=True, check=True).stdout.split()
    env = dict(os.environ)
    if a.threads != "default":
        env["RAYON_NUM_THREADS"] = a.threads
    else:
        env.pop("RAYON_NUM_THREADS", None)
    work = a.work or os.path.join(os.path.dirname(os.path.abspath(a.out)), "work")
    runs = []
    for r in range(a.repeat):
        for b in ids:
            rec = run_once(a.exe, b, work, a.option, env)
            rec["repeat"] = r
            rec["threads"] = a.threads
            print(json.dumps(rec), flush=True)
            runs.append(rec)
    summary = {}
    for b in ids:
        rs = [x for x in runs if x["id"] == b and "error" not in x]
        if not rs:
            summary[b] = {"error": True}
            continue
        digests = sorted({x["digest"] for x in rs})
        summary[b] = {
            "digests": digests,
            "steps": rs[0]["steps"],
            "n": len(rs),
        }
        for key in ("run_s", "cpu_s", "process_wall_s"):
            v = [x[key] for x in rs]
            summary[b][key] = {"median": statistics.median(v), "min": min(v), "max": max(v)}
    with open(a.out, "w") as f:
        json.dump({"threads": a.threads, "options": a.option, "runs": runs, "summary": summary}, f, indent=1)
    for b, s in summary.items():
        if s.get("error"):
            print(f"{b:4s} ERROR")
            continue
        print(f"{b:4s} steps {s['steps']:5d} digest {','.join(s['digests'])} "
              f"run {s['run_s']['median']:8.3f} [{s['run_s']['min']:.3f}, {s['run_s']['max']:.3f}] "
              f"cpu {s['cpu_s']['median']:8.3f} [{s['cpu_s']['min']:.3f}, {s['cpu_s']['max']:.3f}]")


if __name__ == "__main__":
    sys.exit(main())
