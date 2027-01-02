"""The time counted for the largest shard of a pull request's committed mutations, scripts/pr_check.py (ADR 1925, F-1869).
No cargo is started.

    python -m unittest scripts/test_pr_check_shard_time_f1869.py
"""
import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pr_check as pc  # noqa: E402
import test_pr_check as base  # noqa: E402

LIMIT = 3.5 * 3600  # the lead's aim for one shard; the job's own limit is 340 minutes
# The patches of the largest pull request so far, by crate, and the mean seconds of one on the hosted Windows runner (ADR 1925).
# They stand here as measured, not read from pr_check.py: a table there that counts too little must not pass.
MIX = {"rcfd-api": (446, 173.9), "rcfd-cli": (13, 200.7), "rcfd-fem": (131, 81.9), "rcfd-fv": (1, 75.1), "rcfd-io": (23, 44.5),
       "rcfd-linalg": (15, 21.0), "rcfd-mcp": (116, 163.1), "rcfd-mesh": (22, 47.2), "rcfd-particles": (1, 49.0),
       "rcfd-runner": (11, 300.9), "rcfd-workspace": (27, 192.6)}


class ShardTime(unittest.TestCase):
    def test_the_largest_shard_stays_under_the_aim(self):
        with tempfile.TemporaryDirectory(prefix="pr_check_") as root:
            seconds = {}
            for crate, (count, mean) in MIX.items():
                for i in range(count):
                    path = f"crates/{crate}/tests/n{i:04d}.mutation.patch"
                    # five patches for four test binaries, as in that pull request
                    base.write(root, path, base.patch_text("x.rs", f"cargo test -p {crate} --test n{i * 4 // 5:04d}"))
                    seconds[path] = mean
            parts = pc.split(root, sorted(seconds))
        self.assertEqual(sorted(p for part in parts for p in part), sorted(seconds))
        hours = [round(sum(seconds[p] for p in part) / 3600, 2) for part in parts]
        self.assertGreater(sum(hours), 8 * 3.5, "the list is too short to fill eight shards, and shows nothing")
        self.assertLessEqual(max(hours), LIMIT / 3600, hours)


if __name__ == "__main__":
    unittest.main()
