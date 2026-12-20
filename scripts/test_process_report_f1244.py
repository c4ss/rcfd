"""ADR 1249 (F-1244): the weekly list reads item ids of any length in the priority statement: F-1021 is not F-102, and
a range of four-digit or unpadded ids names every item in it.

    python scripts/test_process_report_f1244.py
"""
import os
import shutil
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import process_report as pr  # noqa: E402

STATEMENT = ("Current priority (set by the maintainer, 2026-12-20):\n"
             "1. Text naming F-102, F-1021, F-1021 to F-1025 and F-99 to F-101.\n")
IDS = ["F-010", "F-099", "F-100", "F-101", "F-102", "F-103", "F-1021", "F-1022", "F-1023", "F-1024", "F-1025", "F-1026"]


class PriorityIds(unittest.TestCase):
    def test_priority_ids_of_any_length(self):
        root = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, root)
        os.makedirs(os.path.join(root, "docs"))
        with open(os.path.join(root, "docs", "ROADMAP.md"), "w", encoding="utf-8") as fh:
            fh.write(STATEMENT)
        items = [{"id": i, "status": "todo", "title": f"item {i}", "acceptance": ""} for i in IDS]
        rep = pr.sec_j(root, items, [], [], [])
        got = {ln.split()[0] for ln in rep if ln.startswith("   F-") and " (todo)" in ln}
        self.assertEqual(got, {"F-099", "F-100", "F-101", "F-102", "F-1021", "F-1022", "F-1023", "F-1024", "F-1025"})


if __name__ == "__main__":
    unittest.main()
