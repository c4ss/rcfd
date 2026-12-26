"""ADR 1550: the ADR index may be behind the records (a NOTE), never wrong about them (a failure), so that two pull
requests that each add a record leave the index alone, merge one after the other and leave main green.

    python scripts/test_process_report_adr1550.py
"""
import os
import re
import subprocess
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import process_report as pr  # noqa: E402
import test_process_report as base  # noqa: E402  (its small repository; its own tests are not collected here)

INDEX = pr.INDEX


def record(n, item, title):
    return (f"docs/adr/{n}-f{item:03d}-registration-{title}.md",
            f"# ADR {n}: F-{item:03d} registration: {title}\n\nStatus: **REGISTERED 2026-12-25, before any code.**\n")


class IndexRepo(base.Repo):
    def setUp(self):
        super().setUp()
        self.run_main("--write")
        self.git_init()
        self.git("branch", "-M", "main")

    def git(self, *args, ok=True):
        r = subprocess.run(["git", "-C", self.root, "-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false",
                            "-c", "core.autocrlf=false", *args], capture_output=True, text=True, encoding="utf-8")
        if ok:
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        return r

    def commit(self, text):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", text)

    def check(self):
        """(exit status, NOTE lines, FAIL lines) of --check."""
        code, out = self.run_main("--check")
        return code, [ln for ln in out.splitlines() if ln.startswith("NOTE")], [ln for ln in out.splitlines() if ln.startswith("FAIL")]

    def index(self):
        return pr.read(self.root, INDEX)

    def branches(self, write):
        """Two branches off main, each with a record of its own in the same group."""
        for name, n in (("one", "0004"), ("two", "0005")):
            self.git("checkout", "-q", "-b", name, "main")
            self.put(*record(n, 3, name))
            if write:
                self.run_main("--write")
            self.commit(name)
            code, notes, fails = self.check()
            self.assertEqual((code, fails), (0, []))
            self.assertEqual([re.search(r"without a row: (.*)", x).group(1) for x in notes], [] if write else [f"1: {n}"])
        self.git("checkout", "-q", "main")


class Merges(IndexRepo):
    def test_m1_two_pull_requests_with_a_record_merge_one_after_the_other(self):
        self.branches(write=False)
        for name, missing in (("one", "1: 0004"), ("two", "2: 0004, 0005")):
            self.git("merge", "-q", "--no-ff", "--no-edit", name)
            code, notes, fails = self.check()
            self.assertEqual((code, fails, len(notes)), (0, [], 1))
            self.assertTrue(notes[0].endswith("without a row: " + missing), notes)

    def test_m2_two_that_write_the_index_conflict(self):
        self.branches(write=True)
        self.git("merge", "-q", "--no-ff", "--no-edit", "one")
        self.assertEqual(self.git("merge", "--no-ff", "--no-edit", "two", ok=False).returncode, 1)
        self.assertEqual(self.git("diff", "--name-only", "--diff-filter=U").stdout.split(), [INDEX])

    def test_m3_the_roadmap_step_beside_them(self):
        self.branches(write=False)
        self.git("merge", "-q", "--no-ff", "--no-edit", "one")
        self.git("checkout", "-q", "-b", "roadmap")
        self.items[3]["status"] = "done"
        self.save()
        self.put("docs/ROADMAP.md", base.ROADMAP.replace("- [ ] **F-004**", "- [x] **F-004**"))
        self.run_main("--write")
        self.commit("roadmap")
        self.assertEqual(self.check(), (0, [], []))
        self.git("checkout", "-q", "main")
        for name in ("two", "roadmap"):
            self.git("merge", "-q", "--no-ff", "--no-edit", name)
        code, notes, fails = self.check()
        self.assertEqual((code, fails, len(notes)), (0, [], 1))
        self.assertTrue(notes[0].endswith("without a row: 1: 0005"), notes)
        self.run_main("--write")
        self.assertEqual(self.check(), (0, [], []))


class Lines(IndexRepo):
    ROW = "| [0002](0002-f003-registration-plates.md) | F-003 registration: plates | REGISTERED | 2026-11-17 | 1 | F-003 | done |"

    def edited(self, old, new):
        """The outcome of --check with one text of the current index replaced."""
        text = self.index()
        self.assertEqual(text.count(old), 1, old)
        self.put(INDEX, text.replace(old, new))
        out = self.check()
        self.put(INDEX, text)
        return out

    def test_b1_behind(self):
        none = self.ROW.replace(" F-003 | done |", "  |")
        for what, old, new in (("a record without a row", self.ROW + "\n", ""),
                               ("a count", "## Structural solver (2)", "## Structural solver (1)"),
                               ("an item status", self.ROW, self.ROW.replace("| done |", "| todo |")),
                               ("a group", self.ROW, none),  # as in 7beecebc9: the item came by another pull request
                               ("addenda", self.ROW, self.ROW.replace("| 1 |", "| 0 |"))):
            with self.subTest(what):
                code, notes, fails = self.edited(old, new)
                self.assertEqual((code, fails, len(notes)), (0, [], 1))
        self.items[0]["note"] = "ADR 0001, 2026-12-25, done: a citation."
        self.save()
        code, notes, fails = self.check()
        self.assertEqual((code, fails, len(notes)), (0, [], 1), "the items that cite a record")

    def test_w1_wrong(self):
        row = self.ROW
        for what, new in (("no such record", row.replace("0002", "0009")), ("title", row.replace("plates |", "shells |")),
                          ("status word", row.replace("REGISTERED", "ACCEPTED")), ("date", row.replace("2026-11-17", "2026-11-18")),
                          ("addenda", row.replace("| 1 |", "| 2 |")), ("item", row.replace("| F-003 |", "| F-001 |")),
                          ("item status", row.replace("| done |", "| finished |")), ("twice", row + "\n" + row),
                          ("a line of its own", row + "\nA remark."), ("a conflict marker", "<<<<<<< one\n" + row)):
            with self.subTest(what):
                code, _, fails = self.edited(row, new)
                self.assertEqual(code, 1)
                self.assertTrue(any(INDEX in f for f in fails), fails)
        with self.subTest("the head"):
            self.assertEqual(self.edited("One row per record", "Two rows per record")[0], 1)
        with self.subTest("a group that does not exist"):
            self.assertEqual(self.edited("## Structural solver (2)", "## Structures (2)")[0], 1)
        with self.subTest("no index"):
            os.remove(os.path.join(self.root, INDEX))
            code, _, fails = self.check()
            self.assertEqual((code, len(fails)), (1, 1))
            self.assertIn(INDEX, fails[0])

    def test_p1_another_generated_page_is_compared_whole(self):
        self.put("docs/structural-solver.md", "# S\n\n" + pr.BEGIN.format("built") + "\n" + pr.END.format("built") + "\n")
        code, notes, fails = self.check()
        self.assertEqual((code, notes), (1, []))
        self.assertEqual(fails, ["FAIL generated file is not current: docs/structural-solver.md (run python scripts/process_report.py --write)"])


if __name__ == "__main__":
    unittest.main()
