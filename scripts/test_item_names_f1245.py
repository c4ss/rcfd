"""Self-test of the lowercase `f<digits>` names of the process scripts (ADR 1321, F-1245): item numbers of any length in
a test file's stem, a branch and an ADR file name.

    python scripts/test_item_names_f1245.py
"""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import adr_test_index as ai  # noqa: E402
import push_main as pm  # noqa: E402


class Names(unittest.TestCase):
    def test_a_stem(self):
        self.assertEqual({ai.item_id(n) for n in ai.ITEM_IN_STEM.findall("mesh_f10021_f102")}, {"F-10021", "F-102"})

    def test_a_branch(self):
        self.assertEqual(set(pm.branch_items("f10021-f99-x-f2-y")), {"F-10021", "F-099"})

    def test_an_adr_file(self):
        self.assertEqual(pm.adrs_in_files(["docs/adr/9001-f10021-f1021-registration-x.md"]), (["9001"], ["F-10021", "F-1021"]))


if __name__ == "__main__":
    unittest.main()
