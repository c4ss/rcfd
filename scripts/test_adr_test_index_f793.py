"""Tests of ADR 1454 (F-793): a record written after the tests is not their primary ADR, though it lists their limits.
Run: python -m unittest scripts/test_adr_test_index_f793.py -v   (a fake workspace in a temp folder; no git needed)"""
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
D = "crates/rcfd-w/tests/"
FILES = {
    "crates/rcfd-w/src/lib.rs": "",
    D + "v1_alone.rs": T.format("v1_alone"),
    D + "v1_decided.rs": T.format("v1_decided"),
    "docs/adr/0110-host.md": "# ADR 0110\nThe join.\n\n## Test files (added 2026-11-17, ADR 0685)\n\nv1_decided.rs checks the join above.\n",
    "docs/adr/0707-record.md": f"# ADR 0707\n**These tests predate this ADR.** `{D}v1_alone.rs` and `{D}v1_decided.rs` were committed before;\n"
                               "no ADR registered their limits.\n\n## Limits carried by the files\n\n| id | test | limit |\n|---|---|---|\n"
                               "| W1 | `v1_alone` in v1_alone.rs | 2 % |\n| W2 | `v1_decided` in v1_decided.rs | 3 % |\n",
}


class F793(unittest.TestCase):
    def test_v1_a_record_written_after_the_tests_is_not_their_primary(self):
        root = tempfile.mkdtemp(prefix="adr_f793_")
        try:
            for p, text in FILES.items():
                tg.put(root, p, text)
            t = {x["name"]: x for x in ati.build(root, meta(root), "git")["tests"]}
        finally:
            run_root.remove_tree(root)
        self.assertEqual(t["v1_alone"]["adrs"], ["0707"])
        self.assertIn({"kind": "E2", "adr": "0707"}, t["v1_alone"]["evidence"])
        self.assertIsNone(t["v1_alone"]["primary_adr"])
        self.assertEqual(t["v1_decided"]["adrs"], ["0110", "0707"])
        self.assertEqual(t["v1_decided"]["primary_adr"], "0110")


if __name__ == "__main__":
    unittest.main()
