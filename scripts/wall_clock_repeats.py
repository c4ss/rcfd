"""Repeated runs of the wall-clock tests of F-854 under registered loads (ADR 1326, after ADR 0749).

    python scripts/wall_clock_repeats.py a4|i2

Needs crates/rcfd-fv/tests/a4_old.rs for a4 (the workflow writes it from the history). Prints one row per run, and a table to
GITHUB_STEP_SUMMARY. A failed test is a result; only a run without its printed line gives exit status 1.
"""
import json
import os
import re
import statistics
import subprocess
import sys
import threading
import time

P = os.cpu_count() or 1
SPIN = "while True: pass"
COPY = "b = bytearray(64 << 20)\nwhile True: c = bytes(b)"
A4 = "a4_dam_break_with_amg"
# name, crate, test file, test, extra arguments
TESTS = {
    "a4": [
        ("A4-old", "rcfd-fv", "a4_old", A4, []),
        ("A4-new", "rcfd-fv", "vof_dambreak_amg", A4, []),
    ],
    "i2": [
        ("I2-old", "rcfd-post", "monitors_filtered_f456",
         "f456_i2_storing_an_increment_of_100_samples_at_1e5", ["--ignored"]),
        ("I2-new", "rcfd-post", "monitors_store_increment_adr0750",
         "f854_i2_storing_an_increment_of_100_samples_at_1e5_within_the_capacity", []),
    ],
}
LOADS = {"a4": ["L0", "LS", "LL"], "i2": ["L0", "LS", "LM"]}
REPEATS = {"a4": 10, "i2": 30}
LINE = {"a4": re.compile(r"A4 AMG: .*"), "i2": re.compile(r"I2 .*push of 100 samples.*")}
WALL = re.compile(r"wall ([\d.]+) s \(CG ([\d.]+) s\)")
MEDIAN = re.compile(r"median ([\d.]+) ms")


def build(crate, test):
    cmd = ["cargo", "test", "--release", "--locked", "-p", crate, "--test", test, "--no-run", "--message-format=json"]
    out = subprocess.run(cmd, check=True, stdout=subprocess.PIPE, text=True, encoding="utf-8").stdout
    for line in out.splitlines():
        m = json.loads(line) if line.startswith("{") else {}
        if m.get("executable") and m.get("target", {}).get("name") == test:
            return m["executable"]
    sys.exit(f"no executable of {test}")


def start(code, n):
    return [subprocess.Popen([sys.executable, "-c", code]) for _ in range(n)]


def stop(procs):
    for p in procs:
        p.kill()
    for p in procs:
        p.wait()


def processor_load():
    if os.name != "nt":
        return "not sampled"
    out = subprocess.run(["typeperf", r"\Processor(_Total)\% Processor Time", "-sc", "3"],
                         stdout=subprocess.PIPE, text=True).stdout
    return " ".join(f"{float(v):.0f}" for v in re.findall(r'","([\d.]+)"', out)) or "not sampled"


def run(exe, crate, test, extra, load, late):
    """One run: exit status, seconds, output."""
    procs = start(SPIN, P) if load == "LS" else start(COPY, P) if load == "LM" else []
    if procs:
        time.sleep(5)
    timer = threading.Timer(late, lambda: procs.extend(start(SPIN, 2 * P))) if load == "LL" else None
    t = time.monotonic()
    if timer:
        timer.start()
    try:
        r = subprocess.run([exe, test, "--exact", "--test-threads=1", "--nocapture", *extra],
                           cwd=os.path.join("crates", crate), stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                           text=True, encoding="utf-8", errors="replace")
    finally:
        seconds = time.monotonic() - t
        if timer:
            timer.cancel()
            timer.join()
        stop(procs)
    return r.returncode, seconds, r.stdout


def main():
    kind = sys.argv[1]
    exes = {name: build(crate, file) for name, crate, file, _, _ in TESTS[kind]}
    print(f"P = {P} logical processors; {REPEATS[kind]} runs a series", flush=True)
    summary = ["| Series | Load | Runs | Failed | Values, smallest to largest |", "|---|---|---|---|---|"]
    late, missing, texts = None, 0, set()
    for name, crate, _, test, extra in TESTS[kind]:
        for load in LOADS[kind]:
            print(f"== {name} {load}: processor load before the series, percent: {processor_load()}"
                  + (f"; load from {late:.1f} s" if load == "LL" else ""), flush=True)
            failed, values, cg = 0, [], []
            for i in range(1, REPEATS[kind] + 1):
                code, seconds, out = run(exes[name], crate, test, extra, load, late)
                m = LINE[kind].search(out)
                line = m.group(0).strip() if m else "NO LINE"
                panic = " ".join(re.findall(r"panicked at .*\n.*", out)).replace("\n", " ")
                print(f"{name}\t{load}\t{i}\t{'ok' if code == 0 else 'FAILED'}\t{seconds:.1f} s\t{line}\t{panic}", flush=True)
                failed += code != 0
                missing += m is None
                if kind == "a4" and m:
                    amg, plain = map(float, WALL.search(line).groups())
                    cg.append(plain)
                    values.append(amg / plain)
                    texts.add(WALL.sub("wall", line))
                elif m:
                    values.append(float(MEDIAN.search(line).group(1)))
            if name == "A4-old" and load == "L0":
                late = statistics.median(cg)
            what = "AMG/CG {:.2f} to {:.2f}" if kind == "a4" else "median {:.4f} to {:.4f} ms"
            span = what.format(min(values), max(values)) if values else "none"
            summary.append(f"| {name} | {load} | {REPEATS[kind]} | {failed} | {span} |")
            print(summary[-1], flush=True)
    if kind == "a4":
        summary.append(f"\nE1: {len(texts)} text(s) of the printed line without its wall times")
        print("\n".join(sorted(texts)))
    summary.append(f"\nP = {P}; runs without their printed line: {missing}")
    print("\n".join(summary))
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as f:
            f.write("\n".join(summary) + "\n")
    sys.exit(1 if missing else 0)


if __name__ == "__main__":
    main()
