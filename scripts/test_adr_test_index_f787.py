"""Tests of ADR 1453 (F-787): the primary ADR of a file that no ADR registered is the ADR that decided its checks, else none.
Run: python -m unittest scripts/test_adr_test_index_f787.py -v   (a fake workspace in a temp folder; no git needed)"""
import os
import shutil
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import adr_test_index as ati  # noqa: E402
from test_adr_test_index_primary import meta  # noqa: E402
import test_adr_test_index_git as tg  # noqa: E402
import run_root  # noqa: E402

T = "#[test]\nfn {}() {{}}\n"
COPIED = "// ADR {}: the record of this file, the primary ADR of its tests by scripts/adr_test_index.py (evidence {}).\n"
D = "crates/rcfd-w/tests/"
NOTE = "\n## Test files (added 2026-11-17, ADR 0685)\n\n"
FILES = {
    "crates/rcfd-w/src/lib.rs": "",
    D + "u1_alone.rs": T.format("u1_alone"),
    D + "u1_later.rs": T.format("u1_later"),
    D + "u2_item.rs": T.format("u2_item"),
    D + "u2_earlier.rs": T.format("u2_earlier"),
    D + "u2_names.rs": T.format("u2_names"),
    D + "u2_host.rs": T.format("u2_host"),
    D + "u3_confirmed.rs": COPIED.format("0110", "E2") + T.format("u3_confirmed"),
    D + "u3_refused.rs": COPIED.format("0685, F-760", "E2") + T.format("u3_refused"),
    D + "u3_e0.rs": COPIED.format("0150", "E0") + T.format("u3_e0"),
    D + "u3_hand.rs": "// ADR 0150: the record of this file, the primary ADR of its tests.\n" + T.format("u3_hand"),
    "docs/adr/0110-host.md": "# ADR 0110\n" + NOTE + "u2_host.rs was committed without an ADR; it checks the join above.\n\n"
                             "u3_confirmed.rs checks the join above.\n",
    "docs/adr/0111-item.md": "# ADR 0111\n" + NOTE + "u2_item.rs checks a thing. This ADR only names the item.\n",
    "docs/adr/0112-earlier.md": "# ADR 0112\n" + NOTE + "u2_earlier.rs checks a thing. No earlier ADR describes it.\n",
    "docs/adr/0113-names.md": "# ADR 0113\n" + NOTE + "This ADR names F-120. Committed without an ADR: u2_names.rs.\n",
    "docs/adr/0150-plain.md": "# ADR 0150\nNothing cited.\n",
    "docs/adr/0685-index.md": "# ADR 0685\nu1_alone.rs, u1_later.rs and u3_refused.rs were committed without an ADR.\n",
    "docs/adr/0900-later.md": "# ADR 0900\nu1_later.rs was committed without an ADR; its limits are decided here.\n",
}


class F787(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.root = tempfile.mkdtemp(prefix="adr_f787_")
        for p, text in FILES.items():
            tg.put(cls.root, p, text)
        cls.meta = meta(cls.root)
        cls.t = cls.primaries(primary_rule="git")

    @classmethod
    def tearDownClass(cls):
        run_root.remove_tree(cls.root)

    @classmethod
    def primaries(cls, **kw):
        return {t["name"]: t for t in ati.build(cls.root, cls.meta, **kw)["tests"]}

    def prim(self, name, t=None):
        t = (t or self.t)[name]
        return t["primary_adr"], t["primary_evidence"]

    def test_u1_an_adr_that_decided_no_check_is_no_source(self):
        self.assertEqual(self.t["u1_alone"]["adrs"], ["0685"])
        self.assertEqual(self.prim("u1_alone"), (None, None))
        self.assertEqual(self.prim("u1_later"), ("0900", "E2"))

    def test_u2_a_note_that_says_its_adr_does_not_describe_the_file(self):
        for name, adr in (("u2_item", "0111"), ("u2_earlier", "0112"), ("u2_names", "0113")):
            self.assertEqual(self.t[name]["adrs"], [adr])
            self.assertEqual(self.prim(name), (None, None), name)
        self.assertEqual(self.prim("u2_host"), ("0110", "E2"))

    def test_u3_a_copied_result_counts_only_where_rule_h_confirms_it(self):
        self.assertEqual(self.prim("u3_confirmed"), ("0110", "E0"))
        self.assertEqual(self.prim("u3_refused"), (None, None))
        self.assertEqual(self.prim("u3_e0"), ("0150", "E0"))
        self.assertEqual(self.prim("u3_hand"), ("0150", "E0"))
        self.assertIn({"kind": "E0", "adr": "0685"}, self.t["u3_refused"]["evidence"])

    def test_u4_other_rules_are_unchanged(self):
        cites = {"u1_alone": "0685", "u1_later": "0685", "u2_item": "0111", "u2_earlier": "0112", "u2_names": "0113", "u2_host": "0110"}
        heads = {"u3_confirmed": ("0110", "E0"), "u3_refused": ("0685", "E0"), "u3_e0": ("0150", "E0"), "u3_hand": ("0150", "E0")}
        for kw in ({"primary_rule": "registered"}, {"primary_rule": "p0679"}, {"primary_rule": "git", "retro": False}):
            t = self.primaries(**kw)
            for n, want in heads.items():
                self.assertEqual(self.prim(n, t), want, (kw, n))
            for n, adr in cites.items():
                self.assertEqual(self.prim(n, t), (None, None) if kw["primary_rule"] == "git" else (adr, "E2"), (kw, n))


@unittest.skipUnless(tg.HAVE_GIT, "git is not installed")
class F787OnGit(unittest.TestCase):
    def test_u5_a_confirmed_line_stays_when_the_adding_commit_names_another_adr(self):
        tmp = tempfile.mkdtemp(prefix="adr_f787_git_")
        try:
            root = os.path.join(tmp, "w")
            os.makedirs(root)
            tg.run(root, "init", "-q")
            for p, text in FILES.items():
                tg.put(root, p, text)
            tg.put(root, "docs/adr/0950-later-part.md", "# ADR 0950\nReads u3_confirmed.rs.\n")
            tg.run(root, "add", "-A")
            tg.run(root, "commit", "-q", "-m", "Tests (ADR 0950)", date="2026-01-01T00:00:00")
            t = {x["name"]: x for x in ati.build(root, meta(root), "git", e8=True)["tests"]}
            self.assertIn(("E8", "0950"), {(e["kind"], e.get("adr")) for e in t["u3_confirmed"]["evidence"]})
            self.assertEqual(self.prim_of(t["u3_confirmed"]), ("0110", "E0"))
        finally:
            run_root.remove_tree(tmp)

    @staticmethod
    def prim_of(t):
        return t["primary_adr"], t["primary_evidence"]


if __name__ == "__main__":
    unittest.main()
