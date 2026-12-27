"""ADR 1459, F-1212: the shard split from recorded times scaled by each shard's clippy step, where the shards ran downloaded test
binaries and so have no build time (gate_test.py --order-dir, and the step of gate.yml that records the seconds).
Run: python -m unittest scripts/test_gate_clippy_scale_f1212.py -v"""
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gate_test as gt  # noqa: E402
from test_gate_order_dir_f1201 import GATE_YML, log, write  # noqa: E402
import run_root  # noqa: E402

SKIPPED = "gate_test: 7 test binaries from target/release/gate-binaries.json, build skipped\n"


class Scale(unittest.TestCase):
    def setUp(self):
        self.root = tempfile.mkdtemp(prefix="f1212_")
        self.addCleanup(run_root.remove_tree, self.root)

    def shard(self, name, rows, clippy, progress=SKIPPED):
        write(self.root, name, rows, progress)
        if clippy is not None:
            with open(os.path.join(self.root, name, "clippy_seconds.txt"), "w", encoding="utf-8") as h:
                h.write(clippy)

    def test_u1_times_are_scaled_to_the_slowest_clippy_step(self):
        self.shard("s1", [("b", "fast", 10)], "100\n")
        self.shard("s2", [("b", "slow", 10)], "200\n")
        times, line = gt.read_order_dir(self.root)
        self.assertEqual(times, {("b", "fast"): 20.0, ("b", "slow"): 10.0})
        self.assertIn("scaled to the slowest clippy step, 200 s (clippy steps [100, 200])", line)

    def test_u2_the_split_of_scaled_times_is_the_split_of_true_times(self):
        true = {f"t{i:02d}": 3.0 + 7.0 * ((i * 11) % 20) for i in range(20)}
        names = sorted(true)
        # shard 1 ran on a machine twice as fast as the reference, shard 2 on the reference
        self.shard("s1", [("b", n, true[n] / 2) for n in names[:10]], "90")
        self.shard("s2", [("b", n, true[n]) for n in names[10:]], "180")
        times, _ = gt.read_order_dir(self.root)
        keys = [("b", "", n) for n in names]
        for n in (2, 4):
            want = gt.shard_split(keys, [true[k] for k in names], n)
            self.assertEqual(gt.shard_split(keys, [times[("b", k)] for k in names], n), want)
            raw = [true[k] / 2 if i < 10 else true[k] for i, k in enumerate(names)]
            self.assertNotEqual(gt.shard_split(keys, raw, n)[:2], want[:2])  # unscaled, the split is another

    def test_u3_no_time_is_scaled_when_a_folder_lacks_the_seconds(self):
        for bad in (None, "", "0\n", "12 s", "-3", "1.5"):
            shutil.rmtree(self.root)
            self.shard("s1", [("b", "fast", 10)], "100")
            self.shard("s2", [("b", "slow", 10)], bad)
            times, line = gt.read_order_dir(self.root)
            self.assertEqual(times, {("b", "fast"): 10.0, ("b", "slow"): 10.0}, repr(bad))
            self.assertIn("not scaled", line)

    def test_u4_build_times_come_first(self):
        self.shard("s1", [("b", "fast", 10)], "100", log("0:10:00"))
        self.shard("s2", [("b", "slow", 10)], "110", log("0:20:00"))
        times, line = gt.read_order_dir(self.root)
        self.assertEqual(times, {("b", "fast"): 20.0, ("b", "slow"): 10.0})
        self.assertIn("scaled to the slowest build, 1200 s", line)

    def test_u5_the_test_hooks_build_of_a_downloading_shard_is_no_build_time(self):
        self.shard("s1", [("b", "fast", 10)], "100", SKIPPED + log("0:00:15"))
        self.shard("s2", [("b", "slow", 10)], "200", log("0:20:00"))
        times, line = gt.read_order_dir(self.root)
        self.assertEqual(times, {("b", "fast"): 20.0, ("b", "slow"): 10.0})
        self.assertIn("clippy step", line)


class Workflow(unittest.TestCase):
    @unittest.skipUnless(shutil.which("bash"), "bash is not installed")
    def test_u6_the_clippy_step_records_its_seconds(self):
        with open(GATE_YML, encoding="utf-8") as h:
            text = h.read().replace("\r\n", "\n")
        gate = text.split("\n  gate:\n", 1)[1].split("\n  # One issue per", 1)[0]
        step = [s for s in re.split(r"\n(?=      - )", gate) if s.startswith("      - name: clippy\n")]
        self.assertEqual(len(step), 1)
        run = "\n".join(ln[10:] for ln in step[0].split("        run: |\n", 1)[1].split("\n"))
        self.assertIn("cargo clippy --workspace --all-targets --locked -- -D warnings\n", run)
        for code in (0, 101):
            with tempfile.TemporaryDirectory() as d:
                # the stand-in moves the clock on by 7 s
                stubs = f'echo 1000 > clock\ndate() {{ cat clock; }}\ncargo() {{ echo 1007 > clock; return {code}; }}\n'
                r = subprocess.run([shutil.which("bash"), "--noprofile", "--norc", "-eo", "pipefail", "-c", stubs + run], cwd=d)
                self.assertEqual(r.returncode, code)
                self.assertEqual(gt.clippy_seconds(os.path.join(d, "gate-out")), 7 if code == 0 else None)


if __name__ == "__main__":
    unittest.main()
