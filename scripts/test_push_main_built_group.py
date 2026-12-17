"""ADR 1149 (F-1184): push_main's built group (ADR 1101) only for a docs page built in by include_str! or include_bytes!.

    python scripts/test_push_main_built_group.py

Everything runs in temporary repositories and on the script's functions. No cargo is started and nothing is pushed.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import push_main as pm  # noqa: E402
import test_push_main as base  # noqa: E402  (imported as modules: unittest runs only this module's classes)
import test_push_main_src_docs as srcdocs  # noqa: E402

PAGE, IDX, BUILT = srcdocs.PAGE, srcdocs.IDX, srcdocs.BUILT


def merged(t, sources):
    """A merge of a change of PAGE in the temporary repository `t`, with `sources` committed before it."""
    for path, text in sources.items():
        t.put(path, text)
    t.commit(PAGE, "the sources and the page")
    t.merge("f001-work", [PAGE])
    return pm.merge_info(t.d, "HEAD")


class BuiltIn(base.TempRepo):
    """ADR 1149 D1, rows T1 and T2."""

    def test_b1_a_page_built_in_gives_its_crate(self):
        for sources, want in (
                ({"crates/a/src/lib.rs": 'pub const P: &str = include_str!("../../../docs/p.md");\n'}, ["a"]),
                ({"crates/b/src/x.rs": 'const P: &[u8] = include_bytes!( "../../../docs/p.md" );\n'}, ["b"]),
                ({"crates/c/src/m/n.rs": 'const P: &str = include_str!(r#"../../../../docs/p.md"#);\n'}, ["c"])):
            self.assertEqual(pm.src_naming_crates(self.d, "0" * 40, [PAGE], IDX, sources), want, sources)
        info = merged(self, {"crates/a/src/lib.rs": 'pub const P: &str = include_str!("../../../docs/p.md");\n'})
        plan = pm.make_plan(self.d, info, IDX, {}, [], 30.0, 60)
        self.assertEqual((plan["built_crates"], plan["built"]), (["a"], BUILT))

    def test_b2_a_page_only_quoted_adds_no_command(self):
        sources = {
            "crates/a/src/q.rs": 'const Q: &str = "docs/p.md";\nfn w() { read(root.join("docs").join("p.md")); }\n',
            "crates/a/src/other.rs": 'const O: &str = include_str!("../../../docs/q.md");\n',
            "crates/b/src/c.rs": '// include_str!("../../../docs/p.md")\n    /// include_str!("../../../docs/p.md")\n',
            "crates/a/src/lib.rs": 'const L: &str = include_str!("../docs/p.md");\n',  # builds in crates/docs/p.md
            "crates/d/tests/dt.rs": 'const D: &str = include_str!("../../../docs/p.md");\n',
            "crates/d/benches/b.rs": 'const D: &str = include_str!("../../../docs/p.md");\n',
        }
        self.assertEqual(pm.src_naming_crates(self.d, "0" * 40, [PAGE], IDX, sources), [])
        info = merged(self, {"crates/a/src/lib.rs": 'pub const P: &str = "../../../docs/p.md";\n'})
        plan = pm.make_plan(self.d, info, IDX, {}, [], 30.0, 60)
        self.assertFalse({"built", "built_crates"} & set(plan))
        self.assertEqual(plan, srcdocs.without_rule(lambda: pm.make_plan(self.d, info, IDX, {}, [], 30.0, 60)))


if __name__ == "__main__":
    import unittest
    unittest.main()
