"""Run the two heated cavities of quick-start again and keep their run ids, which tests and pages name."""
import os, shutil, subprocess, sys

sys.path.insert(0, "scripts")
import make_example_projects as m

tree = m.this_platform()
tree = tree if isinstance(tree, str) else tree[0]
root = m.TREES[tree]
pdir = os.path.join(root, "quick-start")
runs = os.path.join(pdir, "runs")
cases = ["cases/heated-cavity-ra1e3.toml", "cases/heated-cavity-ra1e4.toml"]
old = {c: m.run_of_case(pdir, c) for c in cases}
for rid in old.values():
    shutil.rmtree(os.path.join(runs, rid))
bins = m.binaries(os.path.join(m.REPO, "target", "release"))
m.build_missing("quick-start", bins, 1, root)
for c, want in old.items():
    got = m.run_of_case(pdir, c)
    assert len(got) == len(want) and got != want, (got, want)
    os.rename(os.path.join(runs, got), os.path.join(runs, want))
    for d, _, files in os.walk(os.path.join(runs, want)):
        for f in files:
            p = os.path.join(d, f)
            with open(p, "rb") as h:
                a = h.read()
            b = a.replace(got.encode(), want.encode())
            if a != b:
                assert not f.endswith(".rts"), p
                with open(p, "wb") as h:
                    h.write(b)
                print("id", p)
m.summarise_existing("quick-start", root)
