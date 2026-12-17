#!/usr/bin/env python3
"""Tests of scripts/finer_selection.py (ADR 1157, F-1188), on synthetic inputs: a SCIP index encoded here, an llvm-cov
export text, a small model. No cargo and no tool is started.

    python scripts/test_finer_selection.py
"""
import json
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import finer_selection as fs  # noqa: E402
import select_tests as st  # noqa: E402

P = "rust-analyzer cargo a 0.1.0 "


def vi(n):
    out = b""
    while True:
        b, n = n & 0x7F, n >> 7
        out += bytes([b | (0x80 if n else 0)])
        if not n:
            return out


def fld(f, v):
    if isinstance(v, int):
        return vi(f << 3) + vi(v)
    v = v.encode() if isinstance(v, str) else v
    return vi(f << 3 | 2) + vi(len(v)) + v


def occ(sym, roles=0):
    return fld(2, fld(2, sym) + (fld(3, roles) if roles else b""))


def doc(path, *parts):
    return fld(2, fld(1, path) + b"".join(parts))


A = "crates/a/src/"
DOCS = [
    doc(A + "lib.rs", occ(P + "lib/", 1), occ(P + "lib/shape/"), occ(P + "lib/f().", 1), occ(P + "lib/shape/Shape#area().")),
    doc(A + "shape.rs", occ(P + "lib/shape/", 1), occ(P + "lib/shape/Shape#", 1), occ(P + "lib/shape/Shape#area().", 1),
        fld(3, fld(1, P + "lib/shape/Shape#area().") + fld(5, 70))),
    doc(A + "circle.rs", occ(P + "lib/circle/Circle#", 1), occ(P + "lib/util/K.")),
    doc(A + "imp.rs", occ(P + "lib/imp/impl#[Circle][Shape]area().", 1)),
    doc(A + "util.rs", occ(P + "lib/util/K.", 1), occ("local 0", 1), occ("local 0")),
    doc(A + "lone.rs", occ(P + "lib/lone/g().", 1)),
    doc("crates/a/tests/t.rs", occ(P + "test/t/d().", 1), occ(P + "lib/circle/Circle#"), occ(P + "lib/"),
        occ("rust-analyzer cargo std 1.0 vec/Vec#")),
    doc("crates/a/tests/m/helper.rs", occ(P + "test/t/m/h().", 1)),
]
SCIP = fld(1, fld(3, "file:///r")) + b"".join(DOCS)

TEXTS = {"crates/a/tests/t.rs": "mod m;\n#[test] fn d() {}", "crates/a/tests/u.rs": "#[test] fn z() {}",
         "crates/a/tests/m/helper.rs": "", "crates/a/tests/n/other.rs": "",
         "crates/b/tests/w.rs": 'let p = "data/x.json";', "crates/b/tests/v.rs": 'let s = "crates/a/src/util.rs";'}
for _f in ("lib", "shape", "circle", "imp", "util", "lone"):
    TEXTS[A + _f + ".rs"] = ""
SRCS = {p: st.digest(t) for p, t in TEXTS.items()}
MODEL = {"crates": {"a": {"dir": "crates/a", "deps": []}, "b": {"dir": "crates/b", "deps": ["a"]}},
         "targets": [{"crate": "a", "kind": "lib", "target": "a", "binary": "a", "root": A + "lib.rs"},
                     {"crate": "a", "kind": "test", "target": "t", "binary": "t", "root": "crates/a/tests/t.rs"},
                     {"crate": "a", "kind": "test", "target": "u", "binary": "u", "root": "crates/a/tests/u.rs"},
                     {"crate": "b", "kind": "test", "target": "w", "binary": "w", "root": "crates/b/tests/w.rs"},
                     {"crate": "b", "kind": "test", "target": "v", "binary": "v", "root": "crates/b/tests/v.rs"}]}


def the_graph():
    return fs.graph(fs.read_scip(SCIP))


def reach_of():
    files, edges, _ = the_graph()
    paths = set(SRCS) | files
    return {(t["crate"], t["binary"]): fs.reach(fs.seeds(t, MODEL["crates"], paths, SRCS), edges) | {t["root"]}
            for t in MODEL["targets"]}


class Graph(unittest.TestCase):
    def test_g1_reference_and_impl_edges(self):
        files, edges, _ = the_graph()
        self.assertEqual(len(files), 8)
        self.assertEqual({p: sorted(q) for p, q in edges.items() if q}, {
            A + "lib.rs": [A + "shape.rs"],                       # a trait method's reference; the namespace lib/shape/ none
            A + "shape.rs": [A + "imp.rs"],                       # impl edge from the trait's file
            A + "circle.rs": [A + "imp.rs", A + "util.rs"],      # a constant's reference; impl edge from the type's file
            "crates/a/tests/t.rs": [A + "circle.rs"],            # not lib.rs (the crate root lib/ is a namespace), not std
        })
        self.assertEqual(edges[A + "util.rs"], set())             # local symbols and definitions give no edge


    def test_g2_reach_from_the_seeds(self):
        r = reach_of()
        t = r[("a", "t")]
        self.assertIn(A + "util.rs", t)                           # two edges away
        self.assertIn(A + "imp.rs", t)
        self.assertIn("crates/a/tests/m/helper.rs", t)            # the folder of `mod m;`
        for p in ("crates/a/tests/n/other.rs", A + "lone.rs", A + "lib.rs", A + "shape.rs"):
            self.assertNotIn(p, t)
        self.assertEqual(r[("a", "u")], {"crates/a/tests/u.rs"})  # no module declared
        self.assertTrue({A + f + ".rs" for f in ("lib", "shape", "circle", "imp", "util", "lone")} <= r[("a", "a")])


class Coverage(unittest.TestCase):
    def test_v1_covered_and_mapped_files(self):
        text = json.dumps({"data": [{"files": [
            {"filename": "E:\\r\\crates\\a\\src\\x.rs", "summary": {"regions": {"count": 4, "covered": 2}}},
            {"filename": "E:\\r\\crates\\a\\src\\y.rs", "summary": {"regions": {"count": 3, "covered": 0}}},
            {"filename": "C:\\rust\\lib.rs", "summary": {"regions": {"count": 5, "covered": 5}}}]}]})
        cov, mapped = fs.covered_files(text, "E:/r")
        self.assertEqual(cov, {"crates/a/src/x.rs"})
        self.assertEqual(mapped, {"crates/a/src/x.rs", "crates/a/src/y.rs"})


class Select(unittest.TestCase):
    def test_x1_the_symbol_selection_and_its_fallback(self):
        r = reach_of()
        idx = set().union(*r.values()) | the_graph()[0]
        sel = fs.by_symbol([A + "util.rs"], MODEL, SRCS, r, idx)
        self.assertIn(("a", "t"), sel)
        self.assertIn(("b", "v"), sel)                            # it reads the file
        self.assertNotIn(("a", "u"), sel)                         # same crate, does not reach it
        self.assertNotIn(("b", "w"), sel)
        for f in ("data/x.json", A + "new.rs"):                   # no .rs, or a .rs file the index does not hold
            self.assertEqual(fs.by_symbol([f], MODEL, SRCS, r, idx), set(st.select([f], MODEL, SRCS)[0]))
        self.assertIn(("b", "w"), fs.by_symbol(["data/x.json"], MODEL, SRCS, r, idx))
        self.assertEqual(fs.by_symbol(["Cargo.lock", A + "util.rs"], MODEL, SRCS, r, idx), fs.ALL)

    def test_x2_the_coverage_selection_and_its_fallback(self):
        tests = [("t", "d"), ("t", "e"), ("u", "z"), ("w", "q")]
        cov = {("t", "d"): {A + "util.rs"}, ("t", "e"): {A + "circle.rs"}, ("w", "q"): {"crates/b/tests/w.rs"}}
        mapped = {A + "util.rs", A + "circle.rs", "crates/b/tests/w.rs"}
        self.assertEqual(fs.by_coverage([A + "util.rs"], MODEL, SRCS, tests, cov, mapped), {("t", "d"), ("u", "z")})
        self.assertEqual(fs.by_coverage([A + "consts.rs"], MODEL, SRCS, tests, cov, mapped), set(tests))
        self.assertEqual(fs.by_coverage(["data/x.json"], MODEL, SRCS, tests, cov, mapped), {("w", "q")})
        self.assertEqual(fs.by_coverage(["Cargo.lock"], MODEL, SRCS, tests, cov, mapped), fs.ALL)


class Decide(unittest.TestCase):
    def test_d1_the_registered_rule(self):
        self.assertEqual(fs.decide(0, [0.05, 0.05, 0.5], [0.5, 0.5, 0.01], True)[0], "build")
        self.assertEqual(fs.decide(1, [0.05, 0.05, 0.5], [0.5, 0.5, 0.01], True)[0], "do not build")
        self.assertEqual(fs.decide(0, [0.5, 0.05, 0.5], [0.5, 0.5, 0.01], True)[0], "do not build")
        self.assertEqual(fs.decide(0, [0.05, 0.05, 0.5], [0.5, 0.5, 0.01], False)[0], "do not build")
        self.assertEqual(fs.decide(0, [0.0, 0.0], [0.05, 0.1], True)[0], "do not build")


class Run(unittest.TestCase):
    def test_w1_one_profile_folder_per_test(self):
        calls = []

        def run(cmd, cwd, env, limit=None):
            calls.append((cmd, cwd, env, limit))
            return 0, "out", 1.0, 2.0, False

        with tempfile.TemporaryDirectory() as prof:
            w = fs.wrap_run(run, prof)
            exe = os.path.join("x", "deps", "overset_f1-0a1b.exe")
            self.assertEqual(w([exe, "a::b", "--exact"], "cwd", {"K": "v"}, 5), (0, "out", 1.0, 2.0, False))
            w([exe, "a::c", "--exact"], "cwd", {"K": "v"})
            w([exe, "--list"], "cwd", {"K": "v"})
            f1, f2, f3 = (os.path.dirname(c[2]["LLVM_PROFILE_FILE"]) for c in calls)
            self.assertEqual(f1, os.path.join(prof, "overset_f1", "a__b"))
            self.assertNotEqual(f1, f2)
            self.assertEqual(f3, os.path.join(prof, "_listing"))
            self.assertTrue(calls[0][2]["LLVM_PROFILE_FILE"].endswith("%p-%m.profraw"))
            self.assertEqual((calls[0][1], calls[0][2]["K"], calls[0][3]), ("cwd", "v", 5))
            with open(os.path.join(f1, "exe.txt"), encoding="utf-8") as fh:
                self.assertEqual(fh.read().splitlines(), [exe, "a::b"])


if __name__ == "__main__":
    unittest.main()
