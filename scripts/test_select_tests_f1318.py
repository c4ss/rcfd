"""Self-test of one rule of scripts/select_tests.py (ADR 1442, F-1318): every changed `.rs` file of a crate selects the tests
that walk the Rust files of every crate, such as rcfd-gpu's scan for unsafe code. No cargo is started.

    python scripts/test_select_tests_f1318.py
"""
import os
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import select_tests as st  # noqa: E402
import select_tests_replay as rp  # noqa: E402
import test_select_tests as t1  # noqa: E402  (the fixture: b on a, c on b, m on a; z and a-x on nothing)

of, keys = t1.of, t1.keys
CRATE_A = of("a", "b", "c", "m")  # the crate rule of a file of crate a
AT1 = "crates/a/tests/at1.rs"
# as crates/rcfd-gpu/tests/policy.rs: no literal names a folder
WALK = 'for e in read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()) { if e.extension() == Some("rs") {} }\n'
SWEEP = {"crates/z/tests/zsweep.rs": WALK, "crates/z/tests/zt.rs": "// reads nothing\n"}
FOUND = {("z", "zsweep")}
# the eight sources of the repository that hold the literal, by crate and binary
READERS = {("rcfd-gpu", "policy"), ("rcfd-runner", "no_window_scan"), ("rcfd-runner", "native_start_w48i"), ("rcfd-runner", "start_f997"),
           ("rcfd-api", "errors_catalogue_adr0730"), ("rcfd-api", "rules_w19c"), ("rcfd-api", "w48v_adaptive_correctors"),
           ("rcfd-api", "case_schema_page")}


class Walks(unittest.TestCase):
    def test_t1_a_source_selects_the_walk_of_a_crate_it_has_no_part_in(self):
        for f in ("crates/a/src/lib.rs", "crates/a/src/deep/x.rs"):
            self.assertEqual(keys([f], dict(SWEEP, **{f: "// code\n"})), CRATE_A | FOUND, f)
        self.assertEqual(keys(["crates/a/src/lib.rs"], {"crates/z/tests/zsweep.rs": WALK.replace('"rs"', '"toml"')}), CRATE_A)
        for f in ("crates/a/src/schema.toml", "crates/a/tests/data/x.json"):
            self.assertEqual(keys([f], SWEEP), CRATE_A, f)
        self.assertEqual(keys(["scripts/x.py", "docs/x.md"], SWEEP), set())

    def test_t2_every_other_rust_file_of_a_crate_too(self):
        for f in ("crates/a/examples/x.rs", "crates/a/benches/x.rs", "crates/a/tests/common/mod.rs"):  # the last reaches no root
            self.assertEqual(keys([f], dict(SWEEP, **{f: "// code\n"})), CRATE_A | FOUND, f)
        for f in ("crates/a/src/gone.rs", AT1):  # deleted
            self.assertEqual(keys([f], SWEEP), CRATE_A | FOUND, f)

    def test_t3_the_readers_of_this_repository_for_a_source_of_every_crate(self):
        root = os.path.dirname(HERE)
        srcs = st.worktree_sources(root)
        mans = {}  # the manifests from the working tree: a copy without .git has this test as well
        for d in sorted({p.split("/")[1] for p in srcs if p.startswith("crates/")}):
            p = f"crates/{d}/Cargo.toml"
            with open(os.path.join(root, p), encoding="utf-8") as fh:
                mans[p] = rp.manifest(fh.read())
        model = rp.tree_model(root, {p: p for p in [*mans, *srcs]}, {}, mans)
        self.assertGreater(len(model["crates"]), 15)
        for info in model["crates"].values():
            f = info["dir"] + "/src/lib.rs"
            if f not in srcs:
                f = info["dir"] + "/src/main.rs"
            self.assertIn(f, srcs)
            sel = st.select([f], model, srcs)[0]
            self.assertNotEqual(sel, st.ALL)
            self.assertEqual(READERS - set(sel), set(), f)

    def test_t4_what_was_selected_keeps_its_reason(self):
        texts = {AT1: WALK, "crates/z/tests/zsweep.rs": WALK, "crates/z/tests/zt.rs": WALK + 'let p = "crates/a/src/lib.rs";\n'}
        sel = st.select(["crates/a/src/lib.rs"], t1.MODEL, t1.src(texts))[0]
        self.assertEqual(sel[("a", "at1")], "crate a is touched (crates/a/src/lib.rs)")
        self.assertEqual(sel[("z", "zt")], "crates/z/tests/zt.rs reads crates/a/src/lib.rs (direct)")
        self.assertEqual(sel[("z", "zsweep")], "crates/z/tests/zsweep.rs walks the Rust files (crates/a/src/lib.rs)")


if __name__ == "__main__":
    unittest.main()
