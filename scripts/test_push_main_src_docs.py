"""ADR 1101 (F-1163): push_main runs the integration tests of a crate whose src/ names a changed docs page, and of its
dependents.

    python scripts/test_push_main_src_docs.py

Everything runs in temporary repositories or folders and on the script's functions. No cargo is started and nothing is
pushed: `do_run` is given a recorder in place of the function that runs a command (test_push_main.Runner).
"""
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import push_main as pm  # noqa: E402
import test_push_main as base  # noqa: E402  (its test classes are not run from here: unittest reads this module's names)

PAGE = "docs/p.md"
CHECK = base.CHECK
# b depends on a, d on b; c on nothing
CRATES = {"a": {"dir": "crates/a", "deps": []}, "b": {"dir": "crates/b", "deps": ["a"]}, "c": {"dir": "crates/c", "deps": []},
          "d": {"dir": "crates/d", "deps": ["b"]}}


def entry(crate, target, kind, file, ignored=False):
    return {"crate": crate, "target": target, "binary": target, "name": "t", "ignored": ignored, "kind": kind, "adrs": [],
            "file": file}


IDX = {"crates": CRATES, "tests": [
    entry("a", "at1", "test", "crates/a/tests/at1.rs"), entry("a", "at2", "test", "crates/a/tests/at2.rs"),
    entry("a", "a", "lib", "crates/a/src/lib.rs"), entry("b", "bt", "test", "crates/b/tests/bt.rs"),
    entry("c", "ct", "test", "crates/c/tests/ct.rs"), entry("d", "dt", "test", "crates/d/tests/dt.rs"),
    entry("d", "dheavy", "test", "crates/d/tests/dheavy.rs", ignored=True),
]}
NAMING = {"crates/a/src/lib.rs": 'pub const P: &str = include_str!("../../../docs/p.md");\n'}
BUILT = ["cargo test -p a --release --test at1", "cargo test -p a --release --test at2", "cargo test -p b --release --test bt",
         "cargo test -p d --release --test dt"]


def without_rule(fn):
    """`fn()` with D1 giving no crate (the plan as it is without this record's rule)."""
    real = pm.src_naming_crates
    pm.src_naming_crates = lambda *a, **k: []
    try:
        return fn()
    finally:
        pm.src_naming_crates = real


class Merged(base.TempRepo):
    def merged(self, files=(PAGE,)):
        for path, text in NAMING.items():
            self.put(path, text)
        self.commit(PAGE, "the naming source and the page")
        self.merge("f001-work", list(files))
        return pm.merge_info(self.d, "HEAD")


class Naming(Merged):
    """ADR 1101 D1, rows T1 and T2: which crates name a changed page."""

    def test_s1_a_src_source_naming_the_page_gives_its_crate_and_dependents(self):
        info = self.merged()
        self.assertEqual(pm.src_naming_crates(self.d, info["sha"], [PAGE], IDX), ["a"])
        plan = pm.make_plan(self.d, info, IDX, {}, [], 30.0, 60)
        self.assertEqual((plan["built_crates"], plan["built"]), (["a"], BUILT))

    def test_s2_what_does_not_name_the_page_gives_no_crate(self):
        sources = {
            "crates/a/src/walk.rs": 'fn w() { md(&repo().join("docs"), &mut v); let k = "docs"; let f = "docs/"; }\n',
            "crates/b/src/q.rs": 'const Q: &str = "docs/q.md"; const X: &str = "docs/p.mdx";\n',
            "crates/c/src/c.rs": "// the page docs/p.md, named in a comment only\n",
            "crates/d/tests/dt.rs": 'const D: &str = include_str!("../../../docs/p.md");\n',
            "crates/d/benches/b.rs": 'const D: &str = include_str!("../../../docs/p.md");\n',
            "scripts/test_x.py": 'P = "docs/p.md"\n',
            "apps/studio-web/tests/x.spec.ts": "const t = read(repo, 'docs', 'p.md');\n",
        }
        self.assertEqual(pm.src_naming_crates(self.d, "0" * 40, [PAGE], IDX, sources), [])
        self.assertEqual(pm.src_naming_crates(self.d, "0" * 40, [PAGE], IDX, {**sources, **NAMING}), ["a"])


class Plan(Merged):
    """ADR 1101 D2, row T3: the group `built` is never cut and never run twice; the always group is not changed."""

    def test_p1_the_built_group_is_never_cut_and_never_twice(self):
        info = self.merged([PAGE, "crates/a/src/other.rs"])  # crate a touched: its binaries and its dependents' are selectable
        for budget in (0.0, 60.0):
            plan = pm.make_plan(self.d, info, IDX, {}, [], budget, 60)
            stub = without_rule(lambda: pm.make_plan(self.d, info, IDX, {}, [], budget, 60))
            self.assertEqual(plan["built"], BUILT, budget)
            self.assertEqual(plan["always"], stub["always"], budget)
            self.assertFalse(set(BUILT) & {u["cmd"] for u in plan["selected"] + plan["left"]}, budget)
        self.assertTrue(set(BUILT) <= {u["cmd"] for u in stub["selected"]})  # without the rule they would be selected

    def test_p2_the_dry_run_names_it(self):
        info = self.merged()
        out = base.printed(info, pm.make_plan(self.d, info, IDX, {}, [], 30.0, 60))
        self.assertIn("built-in pages: 4 integration-test binaries of a and of the crates that depend on them (b,d) (ADR 1101)",
                      out)
        for c in BUILT:
            self.assertIn("  " + c + "\n", out)


class AsBefore(unittest.TestCase):
    """ADR 1101 D2, row T4: a merge that changes no page a src/ source names plans as before."""

    def test_n1_a_merge_that_names_no_page_plans_as_before(self):
        def boom(*a, **k):
            raise AssertionError("D1 was called for a merge with no file under docs/")
        sources = {"crates/a/tests/at1.rs": 'const R: &str = include_str!("../../../docs/r.md");\n',
                   "crates/b/src/walk.rs": 'fn w() { md(&repo().join("docs").join("sub"), &mut v); }\n',
                   "crates/c/src/q.rs": 'const Q: &str = "docs/q.md";\n'}
        with tempfile.TemporaryDirectory() as d:  # no repository: the sources are read from the folder (ADR 1072 D1)
            for path, text in sources.items():
                p = os.path.join(d, path)
                os.makedirs(os.path.dirname(p), exist_ok=True)
                with open(p, "w", encoding="utf-8", newline="\n") as fh:
                    fh.write(text)
            real = pm.src_naming_crates
            pm.src_naming_crates = boom
            try:
                for files in (["crates/a/src/lib.rs"], ["scripts/push_main.py"], ["README.md", "wiki/docs/x.md"]):
                    info = {"sha": "0" * 40, "first": "1" * 40, "branch": "f001-work", "items": [], "adrs": [], "files": files}
                    plan = pm.make_plan(d, info, IDX, {}, [], 30.0, 60)
                    self.assertFalse({"built", "built_crates"} & set(plan), files)
            finally:
                pm.src_naming_crates = real
            for files in (["docs/r.md"], ["docs/none.md"], ["docs/sub/x.md"], ["docs/r.md", "crates/a/src/lib.rs"]):
                info = {"sha": "0" * 40, "first": "1" * 40, "branch": "f001-work", "items": [], "adrs": [], "files": files}
                plan = pm.make_plan(d, info, IDX, {}, [], 30.0, 60)
                self.assertFalse({"built", "built_crates"} & set(plan), files)
                self.assertEqual(plan, without_rule(lambda: pm.make_plan(d, info, IDX, {}, [], 30.0, 60)), files)


class Refusal(Merged):
    """ADR 1101 D2, row T5: a command of `built` that fails in each of its runs refuses the push."""

    READER = "cargo test -p b --release --test bt"

    def test_f1_a_built_in_test_that_fails_refuses_the_push(self):
        info = self.merged()
        plan = pm.make_plan(self.d, info, IDX, {}, [], 30.0, 60)
        head = self.g("rev-parse", "HEAD")
        r = base.Runner({self.READER: [(101, "test one ... FAILED\n")] * 3})
        code, out = self.run_plan(plan, r)
        self.assertEqual(code, 1, out)
        self.assertEqual(r.checks().count(self.READER), 3)
        self.assertEqual(r.checks()[-1], self.READER)
        self.assertIn(f"push_main: FAILED (exit 101): {self.READER}", out)
        self.assertIn("nothing written to the ledger; the merge is not pushed", out)
        self.assertEqual((self.rows(), self.g("rev-parse", "HEAD")), ([], head))

    def test_f2_a_built_in_test_that_passes_is_in_the_ledger_line(self):
        info = self.merged()
        plan = pm.make_plan(self.d, info, IDX, {}, [], 30.0, 60)
        code, out = self.run_plan(plan, base.Runner())
        self.assertEqual(code, 0, out)
        self.assertIn(f"{CHECK} | " + " | ".join(BUILT), self.rows()[-1]["detail"])


if __name__ == "__main__":
    unittest.main()
