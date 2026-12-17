"""Tests of the schedule-only tier of scripts/gate_test.py and its weekly workflow (ADR 1138, F-1189).
Run: python -m unittest scripts/test_gate_schedule_only.py -v (pure: no cargo, no network)."""
import os
import random
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gate_test  # noqa: E402

ROOT = os.path.dirname(HERE)
HEADER = "crate\tbinary\ttest\treason\tadr\tapproved\n"
ROW_A = "rcfd-core\ttabular\tt3_extrapolation\tlong\t1138\tyes (2026-12-16)\n"
ROW_B = "rcfd-fv\tmms\tm1\tlong\t1138\tyes (2026-12-16)\n"


def write(text):
    fd, path = tempfile.mkstemp(suffix=".tsv")
    with os.fdopen(fd, "w", encoding="utf-8") as f:
        f.write(text)
    return path


class List(unittest.TestCase):
    def test_the_committed_list_has_its_header_and_no_row(self):  # L1
        # ADR 1139 amendment 1 (the maintainer, 2026-12-16): rows are allowed; the header and the form of each row are
        # checked by the reader, and each row names a test that exists and is not ignored.
        # shortcut: any attribute holding "ignore" counts as ignored, cfg_attr(debug_assertions, ignore) too; narrow it
        # when such a test gets a row.
        import re

        rows = gate_test.read_schedule_only(os.path.join(ROOT, gate_test.SCHEDULE_ONLY))
        for (binary, test), crate in rows.items():
            path = os.path.join(ROOT, "crates", crate, "tests", binary + ".rs")
            self.assertTrue(os.path.isfile(path), path)
            with open(path, encoding="utf-8") as f:
                m = re.search(r"((?:[ \t]*#\[[^\n]*\]\n)+)[ \t]*fn " + re.escape(test) + r"\(", f.read())
            self.assertTrue(m and "#[test]" in m.group(1) and "ignore" not in m.group(1), f"{binary}::{test}")

    def test_a_bad_list_ends_the_run_naming_the_line(self):  # L2
        cases = {
            "crate\tbinary\ttest\treason\tadr\n" + ROW_A: "line 1",  # wrong header
            "# note\n" + HEADER + "rcfd-core\ttabular\tt3\tlong\t1138\n": "line 3",  # short row
            HEADER + "rcfd-core\ttabular\tt3\tlong\t1138\t \n": "line 2",  # empty approved
            HEADER + ROW_A + ROW_A: "named twice",
        }
        for text, want in cases.items():
            with self.assertRaises(SystemExit) as e:
                gate_test.read_schedule_only(write(text))
            self.assertIn(want, str(e.exception), text)

    def test_a_good_list_reads_in_order(self):
        rows = gate_test.read_schedule_only(write("# c\n\n" + HEADER + ROW_B + ROW_A))
        self.assertEqual(list(rows), [("mms", "m1"), ("tabular", "t3_extrapolation")])
        self.assertEqual(rows[("mms", "m1")], "rcfd-fv")


KEYS = [("tabular", "t1"), ("tabular", "t3_extrapolation"), ("mms", "m1"), ("mms", "m2"), ("other", "x")]
ROWS = {("tabular", "t3_extrapolation"): "rcfd-core", ("mms", "m1"): "rcfd-fv"}


class Filter(unittest.TestCase):
    def test_a_gate_leaves_out_the_listed_tests_and_counts_them(self):  # A1
        keep, left = gate_test.schedule_filter(KEYS, set(), ROWS, scheduled=False)
        self.assertEqual([KEYS[j] for j in keep], [("tabular", "t1"), ("mms", "m2"), ("other", "x")])
        self.assertEqual(left, 2)

    def test_the_summary_line_says_how_many_and_where(self):  # A2
        line = gate_test.schedule_line("scripts/gate_schedule_only.tsv", ROWS, 2)
        self.assertTrue(line.startswith("gate_test: schedule-only scripts/gate_schedule_only.tsv: 2 rows, 2 tests left out"), line)
        self.assertIn(".github/workflows/gate-weekly.yml", line)
        self.assertTrue(os.path.isfile(os.path.join(ROOT, gate_test.WEEKLY)))

    def test_a_row_that_names_no_test_ends_the_run(self):  # A3
        for scheduled in (False, True):
            with self.assertRaises(SystemExit) as e:
                gate_test.schedule_filter(KEYS, set(), {**ROWS, ("mms", "gone"): "rcfd-fv"}, scheduled)
            self.assertIn("mms::gone names no test of this run", str(e.exception))
            with self.assertRaises(SystemExit) as e:
                gate_test.schedule_filter(KEYS, {("mms", "ig")}, {("mms", "ig"): "rcfd-fv"}, scheduled)
            self.assertIn("mms::ig names an ignored test", str(e.exception))

    def test_the_scheduled_run_keeps_exactly_the_listed_tests(self):  # A4
        keep, left = gate_test.schedule_filter(KEYS, set(), ROWS, scheduled=True)
        self.assertEqual([KEYS[j] for j in keep], [("tabular", "t3_extrapolation"), ("mms", "m1")])
        self.assertEqual(left, 3)

    def test_the_scheduled_build_selects_the_crates_of_the_list(self):  # A4
        rows = {("a", "1"): "rcfd-fv", ("b", "2"): "rcfd-core", ("c", "3"): "rcfd-fv"}
        self.assertEqual(gate_test.scheduled_select(rows), ["-p", "rcfd-fv", "-p", "rcfd-core"])
        self.assertEqual(gate_test.scheduled_select({}), [])

    def test_an_empty_list_keeps_every_test(self):  # A5
        keep, left = gate_test.schedule_filter(KEYS, {("mms", "ig")}, {}, scheduled=False)
        self.assertEqual(keep, list(range(len(KEYS))))
        self.assertEqual(left, 0)

    def test_the_default_list_only_for_a_workspace_run_from_the_root(self):  # A5
        yes, no = (lambda p: True), (lambda p: False)
        self.assertEqual(gate_test.schedule_default([], yes), gate_test.SCHEDULE_ONLY)
        self.assertIsNone(gate_test.schedule_default([], no))
        self.assertIsNone(gate_test.schedule_default(["--", "-p", "rcfd-project", "--features", "test-hooks"], yes))


class Workflow(unittest.TestCase):
    def test_the_weekly_workflow(self):  # W1
        with open(os.path.join(ROOT, gate_test.WEEKLY), encoding="utf-8") as f:
            text = f.read()
        cron = [ln.split('"')[1] for ln in text.splitlines() if ln.strip().startswith("- cron:")]
        self.assertEqual(len(cron), 1)
        self.assertNotEqual(cron[0].split()[4], "*", "the day-of-week field makes it weekly")
        self.assertIn("workflow_dispatch:", text)
        self.assertIn("python scripts/gate_test.py --scheduled", text)
        self.assertIn("actions/upload-artifact", text)
        self.assertNotIn("issues: write", text)
        self.assertNotIn("\n  push:", text)
        self.assertNotIn("|| true; } 2>&1", text)  # the test step's status is the run's


class Split(unittest.TestCase):
    def test_the_greedy_split_stays_within_its_bound(self):  # S1, the bound of ADR 1138 "The split"
        rnd = random.Random(1138)
        for _ in range(200):
            secs = sorted((rnd.choice([rnd.random(), rnd.random() * 100, rnd.random() * 3000]) for _ in range(rnd.randint(1, 300))),
                          reverse=True)
            for n in (2, 3, 4, 6, 8):
                part = gate_test.shard_of(secs, n)
                self.assertEqual(len(part), len(secs))
                load = [sum(s for s, k in zip(secs, part) if k == m) for m in range(n)]
                t_next = secs[n] if len(secs) > n else 0.0
                bound = max(secs[0], sum(secs) / n + (1 - 1 / n) * t_next)
                self.assertLessEqual(max(load), bound + 1e-9, (n, len(secs)))


if __name__ == "__main__":
    unittest.main()
