"""ADR 1072 (F-1156): push_main runs every test that reads a file under docs/ that the merge changes.

    python scripts/test_push_main_docs.py

Everything runs in temporary repositories or on the script's functions. No cargo, rustfmt or npm is started and nothing
is pushed: `do_run` is given a recorder in place of the function that runs a command (test_push_main.Runner).
"""
import contextlib
import io
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import push_main as pm  # noqa: E402
import test_push_main as base  # noqa: E402  (its test classes are not run from here: unittest reads this module's names)

PAGE = "docs/p.md"
CHECK = base.CHECK
DOCS_SITE = "cargo test -p rcfd-cli --release --test docs_site"
CRATES = {"a": {"dir": "crates/a", "deps": []}, "b": {"dir": "crates/b", "deps": []}}


def entry(crate, target, kind, file, name="t"):
    return {"crate": crate, "target": target, "binary": target, "name": name, "ignored": False, "kind": kind, "adrs": [],
            "file": file}


IDX = {"crates": CRATES, "tests": [
    entry("a", "direct", "test", "crates/a/tests/direct.rs"),
    entry("a", "uses", "test", "crates/a/tests/uses.rs"),
    entry("a", "other", "test", "crates/a/tests/other.rs"),
    entry("a", "folder", "test", "crates/a/tests/folder.rs"),
    entry("a", "elsewhere", "test", "crates/a/tests/elsewhere.rs"),
    entry("a", "comment", "test", "crates/a/tests/comment.rs"),
    entry("a", "a", "lib", "crates/a/src/lib.rs"),
    entry("b", "tool", "bin", "crates/b/src/bin/tool.rs"),
]}

# one source of each kind (ADR 1072 D1); each reads PAGE, except the last five
SOURCES = {
    "crates/a/tests/direct.rs": 'const D: &str = include_str!("../../../docs/p.md");\n#[test]\nfn t() {}\n',
    "crates/a/tests/common/mod.rs": 'pub fn read() -> String {\n    std::fs::read_to_string(root().join("docs").join("p.md")).unwrap()\n}\n',
    "crates/a/tests/uses.rs": "mod common;\n#[test]\nfn t() {}\n",
    "crates/a/tests/other.rs": "mod helpers;\n#[test]\nfn t() {}\n",
    "crates/a/tests/folder.rs": 'fn walk() { md(&repo().join("docs"), &mut v); }\n#[test]\nfn t() {}\n',
    "crates/a/src/lib.rs": 'pub const P: &str = include_str!("../../../docs/p.md");\n',
    "crates/b/src/bin/tool.rs": 'fn main() { let _ = std::fs::read("docs/p.md"); }\n',
    "scripts/test_s.py": 'import os\nP = os.path.join(HERE, "..", "docs", "p.md")\n',
    "apps/studio-web/tests/unit/x.spec.ts": "const t = read(repo, 'docs', 'p.md');\n",
    # sources that do not read PAGE
    "crates/a/tests/elsewhere.rs": 'const Q: &str = include_str!("../../../docs/q.md");\n#[test]\nfn t() {}\n',
    "crates/a/tests/comment.rs": "// the page docs/p.md, named in a comment only\n#[test]\nfn t() {}\n",
    "scripts/helper.py": 'P = "docs/p.md"  # not a test\n',
    "scripts/test_other.py": 'P = os.path.join(HERE, "..", "docs", "other", "x.md")\n',
    "crates/a/tests/helpers/mod.rs": "pub fn nothing() {}\n",
}

READERS = ["cargo test -p a --release --lib", "cargo test -p a --release --test direct", "cargo test -p a --release --test uses",
           "cargo test -p b --release --bin tool", "python scripts/test_s.py", "cargo test -p a --release --test folder"]


def reads(text, page=PAGE):
    return pm.page_read(pm.literal_paths(text), page)


class Rule(unittest.TestCase):
    """ADR 1072 D1, row T1: which chains of literals read a changed file."""

    def test_r1_a_literal_naming_the_page_reads_it(self):
        for text in ('include_str!("../../../docs/p.md")', '"docs/p.md"', "'docs/p.md'", "`docs/p.md`",
                     'concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/p.md")', '"docs\\\\p.md"', '"docs/p.md#a-heading"',
                     'format!("{}/docs/p.md", root)'):
            self.assertEqual(reads(text), "direct", text)
        self.assertEqual(reads('"../docs/sub/x.md"', "docs/sub/x.md"), "direct")

    def test_r2_a_chain_of_literals_reads_it(self):
        for text in ('root.join("docs").join("p.md")', 'root.join("docs")\n        .join("p.md")',
                     'os.path.join(HERE, "..", "docs", "p.md")', "read(repo, 'docs', 'p.md')", 'ROOT / "docs" / "p.md"',
                     'Path(x).joinpath("docs").joinpath("p.md")', 'root.join("docs/").join("p.md")'):
            self.assertEqual(reads(text), "direct", text)
        self.assertEqual(reads('os.path.join(HERE, "..", "docs", "process", "lead-process.md")', "docs/process/lead-process.md"),
                         "direct")

    def test_r3_a_folder_of_the_page_reads_it(self):
        for text, page in (('md(&repo().join("docs"), &mut files)', PAGE), ('walk("../../docs/")', PAGE),
                           ('repo().join("docs").join("tutorials")', "docs/tutorials/x.md"),
                           ('os.path.join(HERE, "..", "docs", "adr")', "docs/adr/0900-f001-registration-x.md"),
                           ('root.join("docs")', "docs/adr/0900-f001-registration-x.md"), ('"docs/sub"', "docs/sub/deeper/x.md")):
            self.assertEqual(reads(text, page), "folder", text)
        self.assertEqual(reads('"docs"\n"docs/p.md"'), "direct")  # a direct read wins over a folder read

    def test_r4_a_near_name_or_another_folder_does_not(self):
        for text in ('"docs/p.mdx"', '"mydocs/p.md"', '"docs/pp.md"', '"docs/p.md.bak"', '"docs/p-x.md"', '"docs/other"',
                     'os.path.join(HERE, "..", "docs", "other", "x.md")', 'root.join("docs").join("q.md")',
                     "// reads docs/p.md", "the page docs/p.md in prose", '"documents"', '"docs_site"', '"p.md"'):
            self.assertIsNone(reads(text), text)
        # a chain that goes past the folder is not a read of the folder
        self.assertIsNone(reads('os.path.join(HERE, "docs", "process", "x.md")', "docs/adr/0900-x.md"))


class Mapping(base.TempRepo):
    """ADR 1072 D1, row T2: each kind of source gives its command, in the registered order."""

    def test_m1_each_kind_of_source_gives_its_command(self):
        for path, text in SOURCES.items():
            self.put(path, text)
        self.commit(PAGE, "the sources and the page")
        sha = self.g("rev-parse", "HEAD")
        cmds, studio = pm.docs_readers(self.d, sha, [PAGE], IDX)
        self.assertEqual((cmds, studio), (READERS, True))
        self.assertEqual(pm.docs_readers(self.d, sha, ["docs/q.md"], IDX), (["cargo test -p a --release --test elsewhere", "cargo test -p a --release --test folder"], False))
        self.assertEqual(pm.docs_readers(self.d, sha, ["docs/none.md"], IDX)[0], ["cargo test -p a --release --test folder"])
        # the tree of the commit is read, not the working tree
        self.put("crates/a/tests/other.rs", 'const D: &str = include_str!("../../../docs/p.md");\n')
        self.assertEqual(pm.docs_readers(self.d, sha, [PAGE], IDX), (READERS, True))


class DocsPlan(base.TempRepo):
    """ADR 1072 D2, row T3: the plan of a merge that changes a page holds its readers after docs_site."""

    def merged(self):
        for path, text in SOURCES.items():
            self.put(path, text)
        self.commit(PAGE, "the sources and the page")
        self.merge("f001-work", [PAGE])
        return pm.merge_info(self.d, "HEAD")

    def test_p1_a_docs_edit_adds_its_readers_after_docs_site(self):
        info = self.merged()
        plan = pm.make_plan(self.d, info, IDX, {}, [], 0.0, 60)
        always = plan["always"]
        self.assertEqual(always[always.index(DOCS_SITE) + 1:], READERS + [CHECK])
        self.assertEqual((plan["docs_pages"], plan["docs_readers"], plan["studio"]), ([PAGE], READERS, True))
        self.assertEqual((plan["selected"], plan["left"]), ([], []))  # a budget of zero cuts none of them

    def test_p2_the_dry_run_names_them(self):
        info = self.merged()
        out = base.printed(info, pm.make_plan(self.d, info, IDX, {}, [], 30.0, 60))
        self.assertIn("docs readers: 6 commands that read the 1 changed files under docs/ (ADR 1072)", out)
        for c in READERS:
            self.assertIn("  " + c + "\n", out)


class NoDocs(unittest.TestCase):
    """ADR 1072 D2, row T4: a merge that changes no file under docs/ reads no source and plans as before."""

    def test_n1_a_merge_with_no_docs_file_reads_no_source(self):
        def boom(*a, **k):
            raise AssertionError("the rule was called for a merge with no file under docs/")
        real = pm.docs_readers
        pm.docs_readers = boom
        try:
            with tempfile.TemporaryDirectory() as d:
                for files in (["crates/a/src/lib.rs"], ["crates/a/tests/fast.rs", "crates/a/tests/fast.mutation.patch"],
                              ["apps/studio-web/src/x.ts"], ["scripts/push_main.py"], ["README.md", "wiki/docs/x.md"]):
                    info = {"sha": "0" * 40, "first": "1" * 40, "branch": "f001-work", "items": [], "adrs": [], "files": files}
                    plan = pm.make_plan(d, info, base.IDX, base.TIMES, [], 30.0, 60)
                    self.assertNotIn("docs_pages", plan, files)
                    self.assertNotIn("docs_readers", plan, files)
                    self.assertEqual(plan["studio"], files == ["apps/studio-web/src/x.ts"], files)
                info = {"sha": "0" * 40, "first": "1" * 40, "branch": "f001-work", "items": [], "adrs": [],
                        "files": ["crates/a/src/lib.rs"]}
                plan = pm.make_plan(d, info, base.IDX, base.TIMES, [], 30.0, 60)
        finally:
            pm.docs_readers = real
        self.assertEqual(plan["always"], ["python scripts/fmt_check.py a", "cargo clippy -p a --all-targets -- -D warnings",
                                          "cargo test -p a --release --lib", "cargo test -p rcfd-api --release --test baseline_hashes",
                                          CHECK])
        self.assertEqual([u["target"] for u in plan["selected"]], ["fast", "norec", "slow", "ct", "bt"])


class Refusal(base.TempRepo):
    """ADR 1072 D2, row T5: a reader that fails in each of its runs refuses the push."""

    READER = "cargo test -p a --release --test direct"

    def merged(self):
        self.put("crates/a/tests/direct.rs", SOURCES["crates/a/tests/direct.rs"])
        self.commit(PAGE, "a test that reads the page, and the page")
        self.merge("f001-work", [PAGE])
        info = pm.merge_info(self.d, "HEAD")
        return pm.make_plan(self.d, info, IDX, {}, [], 30.0, 60)

    def test_f1_a_reader_that_fails_refuses_the_push(self):
        plan = self.merged()
        head = self.g("rev-parse", "HEAD")
        self.assertIn(self.READER, plan["always"])
        r = base.Runner({self.READER: [(101, "test t ... FAILED\n")] * 3})
        code, out = self.run_plan(plan, r)
        self.assertEqual(code, 1, out)
        self.assertEqual(r.checks().count(self.READER), 3)
        self.assertEqual(r.checks()[-1], self.READER)  # the run stops at the reader
        self.assertIn(f"push_main: FAILED (exit 101): {self.READER}", out)
        self.assertIn("nothing written to the ledger; the merge is not pushed", out)
        self.assertEqual((self.rows(), self.g("rev-parse", "HEAD")), ([], head))

    def test_f2_a_reader_that_passes_is_in_the_ledger_line(self):
        plan = self.merged()
        code, out = self.run_plan(plan, base.Runner())
        self.assertEqual(code, 0, out)
        detail = self.rows()[-1]["detail"]
        self.assertIn(f"{DOCS_SITE} | {self.READER} | {CHECK}", detail)


class Fallback(unittest.TestCase):
    """ADR 1072 D1, row T6: where git cannot answer, the working tree is read."""

    def test_w1_without_git_the_working_tree_is_read(self):
        with tempfile.TemporaryDirectory() as d:
            for path, text in SOURCES.items():
                p = os.path.join(d, path)
                os.makedirs(os.path.dirname(p), exist_ok=True)
                with open(p, "w", encoding="utf-8", newline="\n") as fh:
                    fh.write(text)
            with contextlib.redirect_stderr(io.StringIO()):
                self.assertEqual(pm.docs_readers(d, "0" * 40, [PAGE], IDX), (READERS, True))


if __name__ == "__main__":
    unittest.main()
