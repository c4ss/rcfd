"""ADR 1156, F-1201: the shard split from recorded times scaled by each shard's build time (gate_test.py --order-dir and
the line of gate.yml that feeds it)."""
import io
import os
import re
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gate_test as gt  # noqa: E402

GATE_YML = os.path.join(HERE, "..", ".github", "workflows", "gate.yml")
HEAD = "binary\ttest\toutcome\tseconds\tmb\n"


def log(*hms):
    return "".join(f"gate_test: build finished in {t}, 7 test binaries (exit 0)\n" for t in hms)


def write(root, name, rows, progress=None):
    d = os.path.join(root, name)
    os.makedirs(d)
    with open(os.path.join(d, "times.tsv"), "w", encoding="utf-8") as h:
        h.write(HEAD + "".join(f"{b}\t{t}\tok\t{s}\t1\n" for b, t, s in rows))
    if progress is not None:
        with open(os.path.join(d, "progress.log"), "w", encoding="utf-8") as h:
            h.write("gate_test: building test binaries (--workspace, release)\n" + progress)


def old_reading(path):
    """The loop of main() before ADR 1156."""
    prev = {}
    for ln in open(path, encoding="utf-8").read().splitlines()[1:]:
        f = ln.split("\t")
        try:
            prev[(f[0], f[1])] = float(f[3])
        except (IndexError, ValueError):
            pass
    return prev


class OrderDir(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = self.tmp.name

    def tearDown(self):
        self.tmp.cleanup()

    def test_times_are_scaled_to_the_slowest_build(self):
        write(self.root, "gate-x-shard-1", [("b", "fast", 10)], log("0:10:00"))
        write(self.root, "gate-x-shard-2", [("b", "slow", 10)], log("0:20:00"))
        times, line = gt.read_order_dir(self.root)
        self.assertEqual(times, {("b", "fast"): 20.0, ("b", "slow"): 10.0})
        self.assertIn("scaled to the slowest build, 1200 s", line)

    def test_the_first_build_line_is_the_workspace_build(self):
        self.assertEqual(gt.build_seconds("x\n" + log("0:10:00", "0:00:11")), 600)
        self.assertEqual(gt.build_seconds(log("1:02:03")), 3723)
        self.assertIsNone(gt.build_seconds("gate_test: building test binaries\n"))

    def test_no_time_is_scaled_when_a_folder_lacks_a_build_time(self):
        write(self.root, "s1", [("b", "a", 10), ("b", "c", 3)], log("0:10:00"))
        write(self.root, "s2", [("b", "d", 7)], log("0:20:00"))
        write(self.root, "s3", [("b", "e", 5)], "no build line\n")
        write(self.root, "s4", [("b", "f", 6)])  # no progress.log at all
        times, line = gt.read_order_dir(self.root)
        self.assertEqual(times, {("b", "a"): 10.0, ("b", "c"): 3.0, ("b", "d"): 7.0, ("b", "e"): 5.0, ("b", "f"): 6.0})
        self.assertIn("not scaled", line)

    def test_the_split_of_scaled_times_is_the_split_of_true_times(self):
        true = {("b", f"t{i:02d}"): float((i * 37) % 23 + 1) for i in range(20)}  # T, on equal machines
        keys = sorted(true)
        # speed factors 1 and 2: shard 2's machine takes twice as long (build 1200 s against 600 s)
        write(self.root, "s1", [(b, t, true[(b, t)]) for b, t in keys[:10]], log("0:10:00"))
        write(self.root, "s2", [(b, t, 2 * true[(b, t)]) for b, t in keys[10:]], log("0:20:00"))
        times, _ = gt.read_order_dir(self.root)
        full = [(b, "", t) for b, t in keys]
        got = gt.shard_split(full, [times[(b, t)] for b, t in keys], 4)
        want = gt.shard_split(full, [2 * true[(b, t)] for b, t in keys], 4)
        self.assertEqual(got, want)

    def test_read_times_is_the_old_order_reading(self):
        path = os.path.join(self.root, "o.tsv")
        with open(path, "w", encoding="utf-8") as h:
            h.write(HEAD + "b\ta\tok\t1.5\t1\nb\tshort\tok\nb\tbad\tok\tx\t1\nc\ta\tok\t2\t1\nb\ta\tok\t4\t1\n")
        self.assertEqual(gt.read_times(path), old_reading(path))
        self.assertEqual(gt.read_times(path), {("b", "a"): 4.0, ("c", "a"): 2.0})

    def test_equal_builds_give_the_concatenated_record(self):
        write(self.root, "s1", [("b", "a", 1.25), ("b", "c", 3)], log("0:30:00"))
        write(self.root, "s2", [("b", "d", 7.5), ("b", "a", 2)], log("0:30:00", "0:00:13"))
        cat = os.path.join(self.root, "..", os.path.basename(self.root) + "-cat.tsv")
        try:
            with open(cat, "w", encoding="utf-8") as h:
                for d in ("s1", "s2"):
                    h.write(open(os.path.join(self.root, d, "times.tsv"), encoding="utf-8").read())
            times, _ = gt.read_order_dir(self.root)
            self.assertEqual(times, old_reading(cat))
        finally:
            os.remove(cat)


class MainWiring(unittest.TestCase):
    """C5 (ADR 1156 amendment 1): the parsed arguments of main() to the seconds its split deals."""

    def test_main_passes_the_order_folder_to_the_split(self):
        with tempfile.TemporaryDirectory() as root:
            scaled = os.path.join(root, "scaled")
            write(scaled, "s1", [("b", "fast", 10)], log("0:10:00"))
            write(scaled, "s2", [("b", "slow", 10)], log("0:20:00"))
            self.assertEqual(gt.order_of(gt.parse_args(["--order-dir", scaled, "--shard", "1/2"])),
                             {("b", "fast"): 20.0, ("b", "slow"): 10.0})
            raw = os.path.join(root, "raw")
            write(raw, "s1", [("b", "fast", 10)], log("0:10:00"))
            write(raw, "s2", [("b", "slow", 10)], "no build line\n")
            self.assertEqual(gt.order_of(gt.parse_args(["--order-dir", raw, "--shard", "1/2"])),
                             {("b", "fast"): 10.0, ("b", "slow"): 10.0})
            tsv = os.path.join(scaled, "s1", "times.tsv")
            self.assertEqual(gt.order_of(gt.parse_args(["--order", tsv])), gt.read_times(tsv))
            self.assertEqual(gt.order_of(gt.parse_args([])), {})


class Selection(unittest.TestCase):
    """C6, C7 (ADR 1156 amendment 2): beside F-1186's selected run (ADR 1134)."""

    def test_resolve_selection_returns_before_any_order_is_read(self):
        def boom(a):
            raise AssertionError("order_of called")

        old = gt.order_of, sys.argv, sys.stdout
        out = io.StringIO()
        gt.order_of, sys.argv, sys.stdout = boom, ["gate_test.py", "--resolve-selection", "--order-dir", HERE], out
        try:
            code = gt.main()
        finally:
            gt.order_of, sys.argv, sys.stdout = old
        self.assertEqual(code, 0)
        self.assertEqual(out.getvalue().splitlines(), ["mode=", "only=", "selection="])

    def test_the_split_of_a_selection_uses_only_its_own_scaled_times(self):
        rec1 = [("b", "a", 10), ("b", "x", 40), ("b", "c", 7)]
        rec2 = [("b", "d", 30), ("b", "y", 50), ("b", "e", 12)]
        sel = [("b", "", "a"), ("b", "", "c"), ("b", "", "d")]
        with tempfile.TemporaryDirectory() as root:
            full, part = os.path.join(root, "full"), os.path.join(root, "part")
            write(full, "s1", rec1, log("0:10:00"))
            write(full, "s2", rec2, log("0:20:00"))
            write(part, "s1", [r for r in rec1 if r[1] != "x"], log("0:10:00"))
            write(part, "s2", [r for r in rec2 if r[1] != "y"], log("0:20:00"))
            prev = gt.order_of(gt.parse_args(["--order-dir", full, "--shard", "1/2"]))
            only = gt.order_of(gt.parse_args(["--order-dir", part, "--shard", "1/2"]))
        got = gt.shard_split(sel, [prev.get((b, t)) for b, _, t in sel], 2)
        self.assertEqual(got, gt.shard_split(sel, [20.0, 14.0, 30.0], 2))
        self.assertEqual(got, gt.shard_split(sel, [only.get((b, t)) for b, _, t in sel], 2))


class Workflow(unittest.TestCase):
    def test_gate_yml_feeds_the_order_folder(self):
        with open(GATE_YML, encoding="utf-8") as h:
            text = h.read().replace("\r\n", "\n")
        gate = text.split("\n  gate:\n", 1)[1].split("\n  # One issue per", 1)[0]
        tests = [s for s in re.split(r"\n(?=      - )", gate) if "name: tests (scripts" in s][0]
        inside = tests.split('if [ "$SHARDS" != "1" ]; then', 1)[1].split("\n          fi\n", 1)[0]
        code = "\n".join(ln for ln in inside.split("\n") if not ln.lstrip().startswith("#"))
        self.assertEqual(code.count('--order-dir "$RUNNER_TEMP/order"'), 1)
        self.assertNotIn("times.tsv >", code)
        self.assertNotIn('--order "', code)


if __name__ == "__main__":
    unittest.main()
