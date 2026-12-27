"""The timing of ADR 1679 (B6, T1 to T3), ADR 1685 (T4) and ADR 1686 (L2 to L5).

python times.py run <directory of the arms> <out.json>    one job
python times.py judge <out.json>...                       the median of the jobs against the registered limits
"""
import json, os, statistics, subprocess, sys

ROUNDS = 5
# per size the arms (build, threads), run in this order and in the reverse order by turns
ARMS = {
    "small": [("tip", 4), ("tip", 1), ("base", 1), ("tip", 2), ("base", 4), ("trial", 1), ("trial", 4), ("trial", 2)],
    "medium": [("tip", 1), ("trial", 1), ("trial", 4), ("trial", 2), ("tip", 4)],
    "large": [("tip", 4), ("tip", 1), ("base", 1), ("tip", 2), ("base", 4), ("trial", 4), ("trial", 1), ("trial", 2),
              ("off", 1), ("once", 1), ("once", 4)],
}
# (id, size, value, over, what is timed, limit)
ROWS = [
    ("T1", "large", ("tip", 4), ("tip", 1), "run", 0.75),
    ("T2", "small", ("tip", 1), ("base", 1), "run", 0.95),
    ("T3", "large", ("tip", 1), ("base", 1), "run", 1.05),
    ("T4", "large", ("once", 1), ("off", 1), "run", 0.50),
    ("L3 small, 4 threads", "small", ("trial", 4), ("trial", 1), "step_ale", 0.80),
    ("L3 small, 2 threads", "small", ("trial", 2), ("trial", 1), "step_ale", 1.00),
    ("L3 medium, 4 threads", "medium", ("trial", 4), ("trial", 1), "step_ale", 0.80),
    ("L3 medium, 2 threads", "medium", ("trial", 2), ("trial", 1), "step_ale", 1.00),
    ("L4 small", "small", ("trial", 1), ("tip", 1), "run", 1.05),
    ("L4 medium", "medium", ("trial", 1), ("tip", 1), "run", 1.05),
    ("L5", "large", ("trial", 4), ("tip", 4), "run", 1.05),
]


def one_job(arms, out):
    runs = []
    for size, order in ARMS.items():
        for k in range(ROUNDS):
            for who, threads in order if k % 2 == 0 else order[::-1]:
                env = dict(os.environ, RAYON_NUM_THREADS=str(threads))
                r = subprocess.run([os.path.join(arms, who), size], env=env, capture_output=True, text=True, check=True)
                runs.append(dict(json.loads(r.stdout), who=who, threads=threads, round=k))
                x = runs[-1]
                print(size, k, who, threads, x["run_s"], x["digest"], x["parts_ms"], flush=True)

    def median(size, arm, part):
        of = [r for r in runs if (r["id"], r["who"], r["threads"]) == (size, *arm)]
        assert len(of) == ROUNDS
        return statistics.median(r["run_s"] if part == "run" else r["parts_ms"][part] for r in of)

    ratios = {i: median(size, a, part) / median(size, b, part) for i, size, a, b, part, _ in ROWS}
    # equal bits: every arm but the one whose points differ by design; that one with itself
    bits = {}
    for size in ARMS:
        for kind in (False, True):
            found = sorted({r["digest"] for r in runs if r["id"] == size and (r["who"] == "once") == kind})
            if found:
                bits[size + (" once" if kind else "")] = found
    json.dump({"cpu": cpu(), "ratios": ratios, "bits": bits, "runs": runs}, open(out, "w"), indent=1)
    print("RESULT", json.dumps({"ratios": ratios, "bits": bits}))


def cpu():
    try:
        return next(x.split(":")[1].strip() for x in open("/proc/cpuinfo") if x.startswith("model name"))
    except (OSError, StopIteration):
        return "unknown"


def judge(files):
    jobs = [json.load(open(f)) for f in files]
    print(f"{len(jobs)} jobs of 6:", ", ".join(j["cpu"] for j in jobs))
    met = {}
    for i, *_, limit in ROWS:
        each = [j["ratios"][i] for j in jobs]
        met[i] = statistics.median(each) <= limit
        print(f"{i}: {statistics.median(each):.3f} (limit {limit}) {'met' if met[i] else 'MISSED'}; jobs {[round(x, 3) for x in each]}")
    bits = {size: sorted({d for j in jobs for d in j["bits"][size]}) for size in jobs[0]["bits"]}
    same = all(len(j["bits"][size]) == 1 for j in jobs for size in j["bits"])
    print("B6, L2: equal bits in every job:", "met" if same else "MISSED", bits)
    first = next((n for size, n in (("small", 4096), ("medium", 16384))
                  if met[f"L3 {size}, 4 threads"] and met[f"L3 {size}, 2 threads"]), None)
    allowed = same and met["L4 small"] and met["L4 medium"] and met["L5"]
    print("FLUX_SERIAL by ADR 1686:", first if first and allowed else "no change")


if __name__ == "__main__":
    if sys.argv[1] == "run":
        one_job(*sys.argv[2:])
    else:
        judge(sys.argv[2:])
