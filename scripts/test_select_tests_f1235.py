"""Self-test of two rules of scripts/select_tests.py (ADR 1322): a committed mutation patch selects no Rust binary
(F-1235), and a changed file under a crate's tests/ the binaries it is compiled into (F-1236). No cargo is started.

    python scripts/test_select_tests_f1235.py
"""
import contextlib
import io
import json
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import select_tests as st  # noqa: E402
import test_push_main as base  # noqa: E402  (its test classes are not run from here)
import test_select_tests as t1  # noqa: E402  (the fixture: b on a, c on b, m on a; z and a-x on nothing)

of, keys = t1.of, t1.keys
CRATE_A = of("a", "b", "c", "m")  # the crate rule of a file of crate a
AT1, AT2, AXT = "crates/a/tests/at1.rs", "crates/a/tests/at2.rs", "crates/a/x/tests/axt.rs"
ZT, SWEEP = "crates/z/tests/zt.rs", "crates/z/tests/zsweep.rs"


class Patches(unittest.TestCase):
    def test_t1_a_patch_selects_its_readers_only(self):
        p = "crates/a/tests/at1.mutation.patch"
        sel, notes = st.select([p], t1.MODEL, t1.src({AT1: "// a test\n"}))
        self.assertEqual((sel, notes), ({}, [f"no Rust binary: {p} is a mutation patch"]))
        self.assertEqual(keys([p, "crates/z/src/lib.rs"]), of("z"))
        self.assertEqual(keys([p, "crates/a/src/lib.rs"]), CRATE_A)
        self.assertEqual(keys([p], {AT2: 'walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests"));\n'}), {("a", "at2")})
        self.assertEqual(keys([p], {ZT: 'let p = "crates/a/tests/at1.mutation.patch";\n'}), {("z", "zt")})
        self.assertEqual(keys(["crates/a/tests/at1.patch"]), CRATE_A)  # another kind of patch keeps the crate rule


class TestFiles(unittest.TestCase):
    def test_t2_the_binaries_a_file_is_compiled_into(self):
        self.assertEqual(keys([AT1], {AT1: "// a\n", AT2: "// b\n"}), {("a", "at1")})
        com = "crates/a/tests/common/mod.rs"
        self.assertEqual(keys([com], {com: "", AT1: "mod common;\n", AT2: "// none\n"}), {("a", "at1")})
        self.assertEqual(keys([AT2], {AT1: "mod at2;\n", AT2: ""}), {("a", "at1"), ("a", "at2")})  # a root that another declares
        # by a path: in the crate, below cfg_attr, from another crate, an include
        sup = "crates/a/tests/sup/chunk.rs"
        self.assertEqual(keys([sup], {sup: "", AT1: '#[path = "sup/chunk.rs"]\nmod chunk;\n', AT2: ""}), {("a", "at1")})
        self.assertEqual(keys([sup], {sup: "", AT1: '#[cfg_attr(windows, path = "sup/chunk.rs")]\nmod w;\n'}), {("a", "at1")})
        self.assertEqual(keys([sup], {sup: "", AT1: '#[path = "sup/chunk.rs"]\nmod chunk;\n', ZT: '#[path = "../../a/tests/sup/chunk.rs"]\nmod c;\n'}),
                         {("a", "at1"), ("z", "zt")})
        self.assertEqual(keys([sup], {sup: "", AT2: 'include!("sup/chunk.rs");\n'}), {("a", "at2")})
        # a module of a module, two steps from the root; a module below one written inline
        deep = "crates/a/tests/common/helper/deep.rs"
        chain = {deep: "", "crates/a/tests/common/helper.rs": "mod deep;\n", com: "pub mod helper;\n", ZT: '#[path = "../../a/tests/common/mod.rs"]\nmod common;\n'}
        self.assertEqual(keys([deep], chain), {("z", "zt")})
        self.assertEqual(keys([deep], dict(chain, **{AT1: "mod common;\n"})), {("z", "zt"), ("a", "at1")})
        inline = "crates/a/tests/outer/inner.rs"
        self.assertEqual(keys([inline], {inline: "", AT1: "mod outer {\n    mod inner;\n}\n", AT2: ""}), {("a", "at1")})
        # each file keeps its own rule
        self.assertEqual(keys([AT1, "crates/z/src/lib.rs"], {AT1: ""}), {("a", "at1")} | of("z"))

    def test_t3_where_the_crate_rule_stays(self):
        com = "crates/a/tests/common/mod.rs"
        self.assertEqual(keys([AT1], {AT2: ""}), CRATE_A)  # deleted
        self.assertEqual(keys([AT1], {AT1: "", "crates/a/build.rs": "fn main() {}\n"}), CRATE_A)
        self.assertEqual(keys([com], {com: "", AT1: "// declares nothing\n"}), CRATE_A)  # nothing reaches it
        self.assertEqual(keys(["crates/a/tests/new.rs"], {"crates/a/tests/new.rs": ""}), CRATE_A)  # a root that is no target
        in_src = {com: "", AT1: "mod common;\n", "crates/z/src/lib.rs": '#[path = "../../a/tests/common/mod.rs"]\nmod c;\n'}
        self.assertEqual(keys([com], in_src), CRATE_A | of("z"))
        # a [[test]] path, by the target's name and by its folder
        for name, root in (("other", AT1), ("at1", "crates/a/tests/at1/main.rs"), ("at1", "crates/a/tests/sub/at1.rs")):
            model = {"crates": t1.CRATES, "targets": [t for t in t1.MODEL["targets"] if t["root"] != AT1]
                     + [{"crate": "a", "kind": "test", "target": name, "binary": name, "root": root}]}
            sel = set(st.select([root], model, t1.src({root: ""}))[0])
            self.assertEqual(sel, {(t["crate"], t["binary"]) for t in model["targets"] if t["crate"] in "abcm"}, root)
        for f in ("crates/a/src/x.rs", "crates/a/benches/x.rs", "crates/a/examples/x.rs"):
            self.assertEqual(keys([f], {f: "", AT1: '#[path = "../examples/x.rs"]\nmod x;\n'}), CRATE_A, f)

    def test_t4_the_readers_of_a_test_file(self):
        walk = 'for e in read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()) { if e.extension() == Some("rs") {} }\n'
        self.assertEqual(keys([AT1], {AT1: "", SWEEP: walk}), {("a", "at1"), ("z", "zsweep")})
        self.assertEqual(keys([AT1], {AT1: "", SWEEP: walk.replace('"rs"', '"toml"')}), {("a", "at1")})
        helper = {AT1: "", "crates/m/tests/util/mod.rs": 'pub const E: &str = ".rs";\n', "crates/m/tests/mt1.rs": "mod util;\n"}
        self.assertEqual(keys([AT1], helper), {("a", "at1"), ("m", "mt1")})
        self.assertEqual(keys([AT1], {AT1: "", AT2: 'list(&here().join("tests"));\n'}), {("a", "at1"), ("a", "at2")})
        self.assertEqual(keys([AT1], {AT1: "", AT2: 'let s = include_str!("at1.rs");\n'}), {("a", "at1"), ("a", "at2")})
        self.assertEqual(keys([AT1], {AT1: "", ZT: 'let s = read("crates/a/tests/at1.rs");\n'}), {("a", "at1"), ("z", "zt")})
        self.assertEqual(keys([AT1], {AT1: "", AT2: 'let s = read("tests/at1.rs");\n'}), {("a", "at1"), ("a", "at2")})


class Faults(base.TempRepo):
    def test_t5_a_fault_selects_everything(self):
        meta = os.path.join(self.d, "target", "meta.json")
        self.commit(AT1, "the base")
        first = self.g("rev-parse", "HEAD")
        self.commit(AT1, "the test changes")
        self.put("target/meta.json", json.dumps(t1.metadata(self.d)))
        units = [{"cmd": f"cargo test -p {c} --release --test {b}", "crate": c, "binary": b} for c, b in (("a", "at1"), ("a", "at2"), ("z", "zt"))]
        idx = {"crates": t1.CRATES, "tests": [{"crate": u["crate"], "kind": "test", "target": u["binary"], "binary": u["binary"]} for u in units]}

        def answers():
            out = io.StringIO()
            with contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
                code = st.main(["--root", self.d, "--metadata", meta, "--base", first])
                group = st.plan_group(self.d, {"sha": "HEAD", "first": first, "files": [AT1]}, idx, [], set(), lambda crates: units)
            return code, out.getvalue(), group
        self.assertEqual(answers(), (0, "a/at1\n", units[:1]))
        real = st.compiled_into

        def boom(*a):
            raise RuntimeError("planted")
        st.compiled_into = boom
        try:
            self.assertEqual(answers(), (0, "ALL\n", units))
        finally:
            st.compiled_into = real


if __name__ == "__main__":
    unittest.main()
