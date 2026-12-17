"""F-1191 (ADR 1143): tests of scripts/f1191_linux_classes.py on a small synthetic run (two shards, one source per class).

    python -m unittest scripts/test_f1191_linux_classes.py
"""

import io
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import f1191_linux_classes as fc  # noqa: E402

# (binary, test, source, panic line, stdout lines, message lines)
CASES = [
    ("regen", "eval_set_files_regenerate", "fn eval_set_files_regenerate() {\n    assert!(ok);\n}\n", 2, [],
     ["assertion failed: ok"]),
    # matches rule 2 (name) and rule 5 (hex): class 2 by the order
    ("bytes", "b1_no_beam_bytes_unchanged", "fn b1_no_beam_bytes_unchanged() {\n    assert!(m.is_empty());\n}\n", 2,
     ["B1: Tet4 hash 0x1234567890abcdef"], ['B1 missed: ["Tet4 reactions"]']),
    ("tol", "ft_g_keeps_its_lift", "fn ft_g_keeps_its_lift() {\n    assert!((a - b).abs() <= t, \"x\");\n}\n", 2, [],
     ["KG: cl_eff -7.2 differs from the recorded 0.057 by more than 0.018"]),
    ("sr", "short_run", "fn short_run() {\n    assert!(worst <= REC_TOL, \"SR: {worst}\");\n}\n", 2, [],
     ["SR: 0.00025092525708328233"]),
    ("disc", "nc1_refuses", "fn nc1_refuses() {\n    assert_eq!(e, \"x\");\n}\n", 2, [],
     ["assertion `left == right` failed", 'left: "folded around line 3"', 'right: "folded around line 1"']),
    ("eas", "setups::blocks", "mod setups {\nfn blocks() {\n    ch.finish();\n}\n}\n", 3, [],
     ["missed: [", '"RB0 BT failed (1 = yes) = 0 != 1",', "]"]),
    ("pair", "b_m_the_record", "fn record() {}\nfn b_m_the_record() {\n    let r = RECORD_LINUX;\n    assert_eq!(a, r);\n}\n",
     4, [], ["B-M", "left: [9207124102363055530]", "right: [15587823141719810021]"]),
    ("win", "b2_hash", "fn b2_hash() {\n    if cfg!(windows) { }\n    assert_eq!(h, 1);\n}\n", 3, [],
     ["left: 0x00000000deadbeef"]),
    ("none", "z2_equal_main", "fn z2_equal_main() {\n    assert!(ok, \"Z2\");\n}\n", 2, ["Z2 hash 12345678901234 (main 1)"],
     ["Z2"]),
    ("else", "x_weird", "fn x_weird() {\n    panic!(\"boom\");\n}\n", 2, [], ["boom"]),
]


def block(binary, test, file, line, stdout, msg):
    out = [f"     Running tests/{binary}.rs (/home/runner/work/r/target/release/deps/{binary}-0123abcd)", "",
           "running 1 tests", f"test {test} ... FAILED", f"---- {test} output ----", "    ", "    running 1 test",
           f"    ---- {test} stdout ----"]
    out += ["    " + s for s in stdout]
    out.append(f"    thread '{test}' (4242) panicked at {file}:{line}:5:")
    out += ["    " + s for s in msg]
    out += ["    note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace", "",
            "test result: FAILED. 0 passed; 1 failed; 0 ignored", ""]
    return out


def make_run(root, cases, drop_log_of=None):
    run, src = os.path.join(root, "run"), os.path.join(root, "src")
    for k, part in enumerate((cases[: len(cases) // 2], cases[len(cases) // 2 :])):
        d = os.path.join(run, f"s{k + 1}")
        os.makedirs(d)
        times, log = ["binary\ttest\toutcome\tseconds\tpeak_mb", "other\tfine\tok\t0.1\t0"], []
        for binary, test, source, line, stdout, msg in part:
            file = f"crates/rcfd-x/tests/{binary}.rs"
            os.makedirs(os.path.join(src, "crates/rcfd-x/tests"), exist_ok=True)
            with open(os.path.join(src, file), "w", encoding="utf-8") as f:
                f.write(source)
            times.append(f"{binary}\t{test}\tFAILED\t1.0\t0")
            if test != drop_log_of:
                log += block(binary, test, file, line, stdout, msg)
        with open(os.path.join(d, "times.tsv"), "w", encoding="utf-8") as f:
            f.write("\n".join(times) + "\n")
        with open(os.path.join(d, "test.log"), "w", encoding="utf-8") as f:
            f.write("\n".join(log) + "\n")
    return run, src


class Classify(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        run, src = make_run(self.tmp.name, CASES)
        self.out = io.StringIO()
        self.records, self.errors, self.failed = fc.run_classify(run, src, rows=True, out=self.out)
        self.by = {r[3]: r for r in self.records}

    def tearDown(self):
        self.tmp.cleanup()

    def cls(self, test):
        r = self.by[test]
        return (r[4], r[5], r[6])

    def test_every_failed_row_listed_once_and_the_sum(self):
        self.assertEqual(self.failed, len(CASES))
        self.assertEqual(len(self.records), len(CASES))
        self.assertEqual(self.errors, [])
        self.assertIn(f"# sum of the classes: {len(CASES)}", self.out.getvalue())

    def test_rules(self):
        self.assertEqual(self.cls("eval_set_files_regenerate"), ("regenerated file", "", 1))
        self.assertEqual(self.cls("b1_no_beam_bytes_unchanged"), ("output bytes", "", 2))
        self.assertEqual(self.cls("ft_g_keeps_its_lift"), ("result beyond its tolerance", "number", 3))
        self.assertEqual(self.cls("short_run"), ("result beyond its tolerance", "number", 3))
        self.assertEqual(self.cls("nc1_refuses"), ("result beyond its tolerance", "discrete", 4))
        self.assertEqual(self.cls("setups::blocks"), ("result beyond its tolerance", "discrete", 4))
        self.assertEqual(self.cls("b_m_the_record"), ("recorded hash differs", "", 5))
        self.assertEqual(self.cls("z2_equal_main"), ("recorded hash differs", "", 5))
        self.assertEqual(self.cls("x_weird"), ("other", "", 6))

    def test_platform_pattern_and_stale(self):
        self.assertEqual(self.by["b_m_the_record"][7:10], ("pair", "in the test", "yes"))
        self.assertEqual(self.by["b2_hash"][7:10], ("windows-only", "in the test", "n.a."))
        self.assertEqual(self.by["z2_equal_main"][7:10], ("none", "", "n.a."))

    def test_rows_hold_hash_bytes_and_regenerated_only(self):
        rows = self.out.getvalue().split("| binary | test | class |")[1]
        self.assertIn("`b_m_the_record`", rows)
        self.assertIn("`b1_no_beam_bytes_unchanged`", rows)
        self.assertIn("`eval_set_files_regenerate`", rows)
        self.assertNotIn("`nc1_refuses`", rows)
        self.assertNotIn("`x_weird`", rows)

    def test_a_failed_row_without_its_block_is_an_error(self):
        with tempfile.TemporaryDirectory() as t:
            run, src = make_run(t, CASES, drop_log_of="short_run")
            _, errors, _ = fc.run_classify(run, src, out=io.StringIO())
            self.assertEqual(len(errors), 1)
            self.assertIn("short_run", errors[0])


class TextDiff(unittest.TestCase):
    def test_verdicts(self):
        self.assertEqual(fc.textdiff("a 1\n", "a 1\n")[0], "equal")
        self.assertEqual(fc.textdiff("a 1\r\nb\r\n", "a 1\nb\n")[0], "line endings")
        self.assertEqual(fc.textdiff('{"p": "<root>\\\\out\\\\x.vtu"}', '{"p": "<root>/out/x.vtu"}')[0], "path separators")
        self.assertEqual(fc.textdiff("x 1.25 y\n", "x 1.2500000001 y\n")[0], "numbers")
        self.assertEqual(fc.textdiff("x 1.25 y\n", "x 1.25 z\n")[0], "other")


if __name__ == "__main__":
    unittest.main()
