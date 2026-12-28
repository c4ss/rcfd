"""ADR 1645 (F-1540): section s of the process report does not take the number of a record for the year of a source.

    python scripts/test_process_report_f1540.py
"""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import process_report as pr  # noqa: E402


class Records(unittest.TestCase):
    def test_a1_a_record_is_no_source(self):
        for text in ("the plan (ADR 1626, F-1522) says so", "as decided (ADR 1626; F-1522)", "the plan (ADR 1626)", "both (ADRs 1613, 1617)",
                     "both (ADRs 1613 and 1617)", "ADR (1626) says so", "a later one (ADR 2001, F-1999)"):
            with self.subTest(text):
                self.assertEqual(pr.sources(text), [])

    def test_a2_a_source_beside_a_record_is_still_one(self):
        text = "Status: **REGISTERED 2026-12-27.**\n\nThe hold (ADR 1613, D1) follows (Patankar, 1980) and Rhie and Chow (1983).\n"
        fail = pr.sec_s([{"file": "1645-x.md", "n": "1645", "date": "2026-12-27", "text": text}])[1]
        self.assertEqual([f.rsplit(": ", 1)[1] for f in fail], ["Patankar 1980", "Rhie 1983"])


if __name__ == "__main__":
    unittest.main()
