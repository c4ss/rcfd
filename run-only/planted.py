"""Run-only: the planted faults, then the committed mutations of the batch, by scripts/pr_check.py; each output is kept."""
import re, sys
sys.path.insert(0, "scripts")
import pr_check as pc
n = 0
def run(cmd, cwd):
    global n
    n += 1
    r = pc.run_command(cmd, cwd)
    open(f"out/{sys.argv[1]}_{n}.txt", "w", encoding="utf-8").write(cmd + "\n" + r[2])
    print("\n".join(l[:300] for l in r[2].splitlines() if re.search(r"panicked at|^test .*(FAILED|ok)$|^test result|MISSED|^error|left:|right:", l)), flush=True)
    return r
sys.exit(pc.mutations(".", sys.argv[2:], run=run))
