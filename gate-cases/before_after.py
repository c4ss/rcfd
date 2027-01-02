# python before_after.py OLD NEW: check K of ADR 1883, R and S of ADR 1882
import os, re, shutil, struct, subprocess, sys, json
here = os.path.dirname(os.path.abspath(__file__))
old, new = map(os.path.abspath, sys.argv[1:3])
missed = []
def check(name, ok, said):
    print(name, said, "met" if ok else "MISSED", flush=True)
    if not ok: missed.append(name)
def run(tag, case, prog, passes, start=None):
    d = os.path.join("before-after", f"{case}-{tag}"); shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
    t = open(f"{here}/{case}.toml").read()
    assert len(re.findall(r"max_passes = \d+", t)) == 1
    t = re.sub(r"max_passes = \d+", f"max_passes = {passes}", t); t = re.sub(r"repeat_tolerance = \S+", "repeat_tolerance = 1.0e-300", t)
    t = re.sub(r'vtu = "[^"]*"', 'vtu = "r.vtu"', t); t = re.sub(r'report = "[^"]*"', 'report = "r.json"', t)
    open(d + "/c.toml", "w").write(t); shutil.copy(here + "/g2w.msh", d)
    a = [prog, "solid", "c.toml", "--out", "out"] + (["--continue-from", os.path.abspath(start)] if start else [])
    r = subprocess.run(a, cwd=d, capture_output=True, text=True)
    if r.returncode != 5: print(tag, case, "exit", r.returncode, r.stdout[-1500:], r.stderr[-1500:])
    return d + "/out"
def stress(f, ns):
    b = open(f, "rb").read(); found = []; i = b.find(struct.pack("<Q", ns))
    while i >= 0:
        try:
            n, = struct.unpack_from("<Q", b, i + 8)
            if 20 < n < 5000:
                o = i + 8; S = []
                for _ in range(ns):
                    m, = struct.unpack_from("<Q", b, o); assert m == n
                    o += 8; v = struct.unpack_from(f"<{6*n}d", b, o); o += 48 * n; S.append([v[6*k:6*k+6] for k in range(n)])
                assert all(x == x and abs(x) < 1e12 for s in S for q in s for x in q); found.append(S)
        except (AssertionError, struct.error): pass
        i = b.find(struct.pack("<Q", ns), i + 1)
    assert len(found) == 1, len(found)
    return found[0]
def mises(p): x, y, z, a, b, c = p; return (.5*((x-y)**2+(y-z)**2+(z-x)**2)+3*(a*a+b*b+c*c))**.5
sub = lambda p, q: [u - w for u, w in zip(p, q)]
for case, states, last, change, left in [("bar", 2, 300, 6.56e-5, 1.23e-4), ("ring", 3, 500, 7.73e-4, 4.53e-3)]:
    a, b = run("old", case, old, 4), run("new", case, new, 4)
    same = open(a + "/r.vtu", "rb").read() == open(b + "/r.vtu", "rb").read()
    check(f"K {case}", same, f"{os.path.getsize(b + '/r.vtu')} bytes of the .vtu, the same: {same}")
    three = run("three", case, new, 3)
    got = json.load(open(three + "/r.json"))["passes"]["swing_of_states"]["change"]
    check(f"R {case}", abs(got / change - 1) <= .01, f"{got:.4e} against {change:.2e} (limit 1 %)")
    end = run("end", case, new, last, three + "/restart.rcfd")
    A, E = stress(three + "/restart.rcfd", states), stress(end + "/restart.rcfd", states)
    pairs = [(i, j) for i in range(states) for j in range(i)]; N = range(len(E[0]))
    largest = max(mises(sub(E[i][n], E[j][n])) for i, j in pairs for n in N)
    got = max(mises(sub(sub(A[i][n], A[j][n]), sub(E[i][n], E[j][n]))) for i, j in pairs for n in N) / largest
    check(f"S {case}", abs(got / left - 1) <= .01, f"{got:.4e} against {left:.2e} (limit 1 %)")
sys.exit(bool(missed))
