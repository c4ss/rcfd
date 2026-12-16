#!/usr/bin/env python3
"""ADR 1142 (F-1191): compares the logs of crates/rcfd-api/tests/f1191_linux_flow_results.rs from two platforms.

    python compare.py WINDOWS.log LINUX.log [--instrumented WINDOWS-I.log LINUX-I.log] [--points DIR]

Prints H1 (first difference and growth), P1 (the perturbed arms), G1 (the classes), O1 (the function table), O2 (the
reading of the instrumented logs) and O3 (the stage of SR). DIR holds points_<name>_<os>.hex of both platforms.
"""
import math
import os
import re
import struct
import sys

CASES = ["KG-a17", "KT-a17"]


def val(h):
    return struct.unpack("<d", struct.pack("<Q", int(h, 16)))[0]


def ulps(a, b):
    return abs(int(a, 16) - int(b, 16))


def parse(path):
    """arms[(case, arm)] = {k: fields}, stages[(case, arm)] = line, others by prefix."""
    arms, stages, probe, text = {}, {}, {}, []
    for raw in open(path, encoding="utf-8", errors="replace"):
        line = raw.strip()
        i = line.find("F1191")
        if i < 0:
            continue
        line = line[i:]
        text.append(line)
        w = line.split()
        if w[0] != "F1191":
            continue
        if w[1] == "P" and len(w) == 6 and w[3].isdigit():
            probe.setdefault(w[2], {})[int(w[3])] = (w[4], w[5])
        elif len(w) > 3 and w[3] == "STAGE":
            stages[(w[1], w[2])] = dict(zip(w[4::2], w[5::2]))
        elif len(w) > 4 and w[3].isdigit():
            k = int(w[3])
            if w[1] == "SR":
                rest = w[5:]
                arms.setdefault((w[1], w[2]), {})[k] = {"v": rest[:19], **dict(zip(rest[19::2], rest[20::2]))}
            else:
                d = {"c": w[5], "d": w[7]}
                if "U" in w:
                    j = w.index("U")
                    d.update(zip(w[j::2], w[j + 1 :: 2]))
                arms.setdefault((w[1], w[2]), {})[k] = d
    return arms, stages, probe, text


def growth(diffs):
    """diffs: [(k, d)] from the first difference on; the slope of ln d up to the first d above a tenth of the largest."""
    pts = [(k, d) for k, d in diffs if d > 0 and math.isfinite(d)]
    if len(pts) < 2:
        return float("nan"), 0
    top = max(d for _, d in pts)
    use = []
    for k, d in pts:
        use.append((k, math.log(d)))
        if d > 0.1 * top:
            break
    n = len(use)
    if n < 2:
        return float("nan"), n
    mx = sum(k for k, _ in use) / n
    my = sum(y for _, y in use) / n
    sxx = sum((k - mx) ** 2 for k, _ in use)
    return math.exp(sum((k - mx) * (y - my) for k, y in use) / sxx), n


def history(name, a, b, keys, show):
    """First k at which any of `keys` differs between the arms a and b, and the difference of cl_eff from there."""
    ks = sorted(set(a) & set(b))
    k1 = next((k for k in ks if any(a[k].get(x) != b[k].get(x) for x in keys)), None)
    print(f"  {name}: iterations compared {len(ks)}; first difference at k1 = {k1}")
    if k1 is None:
        return
    which = [x for x in keys if a[k1].get(x) != b[k1].get(x)]
    d = [(k, abs(val(a[k]["c"]) - val(b[k]["c"]))) for k in ks if k >= k1]
    g, n = growth(d)
    print(f"    differing at k1: {which}; cl_eff there {val(a[k1]['c'])!r} against {val(b[k1]['c'])!r} ({ulps(a[k1]['c'], b[k1]['c'])} units in the last place)")
    print(f"    growth factor per iteration {g:.4f} (line through {n} points from k1)")
    for k, x in d:
        if k in show or k == k1:
            print(f"    k {k}: cl_eff {val(a[k]['c']):+.10f} against {val(b[k]['c']):+.10f}, difference {x:.3e}")


def sr_rel(x, y):
    worst = 0.0
    for p, q in zip(x, y):
        p, q = val(p), val(q)
        if p != q:
            worst = max(worst, abs(p - q) / max(abs(p), abs(q)))
    return worst


def segments(text):
    """The instrumented log split per case: the lines from a case's first library line to its iteration 600."""
    out, cur, seen = {}, [], None
    for line in text:
        w = line.split()
        if w[0] == "F1191-I":
            cur.append(line)
        elif len(w) > 3 and w[2] == "i600":
            cur.append(line)
            if w[3] == "600":
                out[w[1]] = cur
                cur = []
    return out


def main():
    args = sys.argv[1:]
    win, lin = parse(args[0]), parse(args[1])
    show = set(range(0, 2401, 50)) | {1, 2, 3, 5, 10, 20, 600, 2400}
    print("== stages before the first iteration (Windows against Linux)")
    for key in sorted(set(win[1]) & set(lin[1])):
        a, b = win[1][key], lin[1][key]
        diff = [x for x in ("points", "volumes", "wall_distance", "fields") if a[x] != b[x]]
        print(f"  {key[0]} {key[1]}: differing {diff or 'none'}; cells {a['cells']}; threads {a['threads']} against {b['threads']}")
    print("== H1: Windows base against Linux base")
    for c in CASES:
        history(c, win[0][(c, "base")], lin[0][(c, "base")], ["c", "d", "U", "P", "N"], show)
    print("== V2: the 600-iteration record against the base arm of the 2400-iteration run (same platform)")
    for nm, p in (("Windows", win), ("Linux", lin)):
        for c in CASES:
            a, b = p[0].get((c, "i600"), {}), p[0][(c, "base")]
            same = len(a) == 600 and all(a[k] == b[k] for k in range(1, 601))
            print(f"  {nm} {c}: {len(a)} iterations, equal {same}")
    print("== P1: the perturbed arms against the base arm of the same platform")
    for nm, p in (("Windows", win), ("Linux", lin)):
        for c in CASES:
            for arm in ("plus", "minus"):
                history(f"{nm} {c} {arm}", p[0][(c, arm)], p[0][(c, "base")], ["c", "d"], show)
    print("== result and class lines")
    for nm, p in (("Windows", win), ("Linux", lin)):
        for line in p[3]:
            if " RESULT " in line or " CLASS " in line or " STOP " in line:
                print(f"  {nm}: {line}")
    print("== SR: Windows base against Linux base, the largest relative difference of the 19 values per step")
    a, b = win[0][("SR", "base")], lin[0][("SR", "base")]
    d = [(k, sr_rel(a[k]["v"], b[k]["v"])) for k in sorted(a)]
    k1 = next((k for k in sorted(a) if a[k] != b[k]), None)
    g, n = growth([x for x in d if k1 and x[0] >= k1])
    print(f"  first step with a differing value or digest: {k1}; growth factor per step {g:.3f} ({n} points); over 20 steps {max(x for _, x in d):.3e}")
    for k, x in d:
        print(f"    step {k}: {x:.3e}; digests differing {[q for q in 'UPK' if a[k][q] != b[k][q]]}")
    print("== O1: the function table")
    for name in win[2]:
        wa, la = win[2][name], lin[2].get(name, {})
        same_arg = [i for i in wa if i in la and wa[i][0] == la[i][0]]
        dv = [ulps(wa[i][1], la[i][1]) for i in same_arg]
        print(f"  {name}: arguments {len(wa)}, equal on both {len(same_arg)}; values differing {sum(1 for x in dv if x)}; largest difference {max(dv, default=0)} units in the last place")
    for nm, p in (("Windows", win), ("Linux", lin)):
        for line in p[3]:
            if line.startswith("F1191 P rotation") or line.startswith("F1191 P constants"):
                print(f"  {nm}: {line}")
    if "--instrumented" in args:
        i = args.index("--instrumented")
        wi, li = parse(args[i + 1]), parse(args[i + 2])
        print("== V4: the digests with the patch I against those without it (same platform)")
        for nm, p, q in (("Windows", wi, win), ("Linux", li, lin)):
            for c in CASES:
                a, b = p[0].get((c, "i600"), {}), q[0].get((c, "i600"), {})
                print(f"  {nm} {c}: {len(a)} iterations, equal {len(a) == 600 and a == b}")
        print("== O2: the first line of the instrumented record that differs between the platforms")
        sw, sl = segments(wi[3]), segments(li[3])
        for c in CASES:
            a, b = sw.get(c, []), sl.get(c, [])
            # the STAGE line also prints the processors of the machine, which is not a digest: left out of the reading
            a = [x.split(" threads ")[0] for x in a]
            b = [x.split(" threads ")[0] for x in b]
            j = next((n for n, (x, y) in enumerate(zip(a, b)) if x != y), None)
            print(f"  {c}: lines {len(a)} against {len(b)}; first differing line index {j}")
            if j is not None:
                for n in range(max(0, j - 4), min(len(a), j + 3)):
                    mark = "!=" if a[n] != b[n] else "=="
                    print(f"    [{n}] {mark} W: {a[n][:150]}")
                    if a[n] != b[n]:
                        print(f"    [{n}]    L: {b[n][:150]}")
    if "--points" in args:
        d = args[args.index("--points") + 1]
        print("== mesh points (Windows against Linux)")
        for name in ("KG-a17", "KT-a17", "SR"):
            fa, fb = (os.path.join(d, f"points_{name}_{o}.hex") for o in ("windows", "linux"))
            if not (os.path.exists(fa) and os.path.exists(fb)):
                print(f"  {name}: files missing")
                continue
            a = open(fa).read().split()
            b = open(fb).read().split()
            dv = [ulps(x, y) for x, y in zip(a, b)]
            first = next((n for n, x in enumerate(dv) if x), None)
            print(f"  {name}: coordinates {len(a)} against {len(b)}; differing {sum(1 for x in dv if x)}; largest difference {max(dv, default=0)} units in the last place; first differing coordinate index {first}")


def self_check():
    assert val("3ff0000000000000") == 1.0 and ulps("3ff0000000000001", "3ff0000000000000") == 1
    g, n = growth([(k, 1e-16 * 2.0**k) for k in range(12)])
    assert abs(g - 2.0) < 1e-9, g


if __name__ == "__main__":
    self_check()
    main()
