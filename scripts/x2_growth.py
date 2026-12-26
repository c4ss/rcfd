"""X2 of ADR 1589: whole against cut, the disc's moment as Cm at every step."""
import json, sys


def rows(f):
    r = {}
    for line in open(f, encoding="utf8"):
        e = json.loads(line)
        if e.get("event") == "iteration":
            r[e["index"]] = e["monitors"]
    return r


whole, head, rest = (rows(f) for f in sys.argv[1:4])
bad = [i for i in range(1, 8001) if head[i] != whole[i]]
print("steps 1 to 8000: differing", len(bad), bad[:3])
key = "moment_disc_face"
d = {i: abs(3600 * (abs(whole[i][key]) - abs(rest[i][key]))) for i in range(8001, 16001)}
for n in range(8, 16):
    part = {i: d[i] for i in range(1000 * n + 1, 1000 * n + 1001)}
    top = max(part, key=part.get)
    print(f"turn {n + 1}: largest {part[top]:.3e} at step {top}, at the end {d[1000 * n + 1000]:.3e}")
top = max(d, key=d.get)
print(f"X2: largest {d[top]:.3e} at step {top}, limit 3.7e-9:", "met" if d[top] <= 3.7e-9 else "MISSED")
for k in sorted(whole[8001]):
    print(k, "relative at the end %.1e" % (abs(whole[16000][k] - rest[16000][k]) / abs(whole[16000][k])))
