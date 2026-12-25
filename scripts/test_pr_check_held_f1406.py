"""Self-test of scripts/pr_check.py: a build that cannot replace a program still running is run again (ADR 1518,
amendment 5). No cargo is started and nothing sleeps.

    python -m unittest scripts/test_pr_check_held_f1406.py
"""
import contextlib
import io
import os
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import pr_check as pc  # noqa: E402

# the output of run 51643680864, job 159632621747
HELD = ("   Compiling rcfd-cli v0.1.0 (D:\\a\\rcfd\\rcfd\\crates\\rcfd-cli)\r\n"
        "error: failed to remove file `D:\\a\\rcfd\\rcfd\\target/mutation\\release\\rcfd.exe`\r\n\r\n"
        "Caused by:\r\n  Access is denied. (os error 5)\r\n")
FAILED = "running 1 test\ntest a ... FAILED\n\nfailures:\n    a\n\ntest result: FAILED. 0 passed; 1 failed\n"
CMD = "cargo test -p rcfd-mcp --release --target-dir target/mutation --test t"


class Held(unittest.TestCase):
    def go(self, results, call=pc.unheld):
        """(result, commands, waits) with the shell answering `results` in turn, the last one for ever."""
        cmds, waits = [], []

        def sh(cmd, cwd, capture=False):
            cmds.append(cmd)
            return results[min(len(cmds), len(results)) - 1]
        with mock.patch.object(pc.pm, "sh", sh), contextlib.redirect_stdout(io.StringIO()):
            got = call(CMD, ".", sleep=waits.append) if call is pc.unheld else call(CMD, ".")
        return got, cmds, waits

    def test_a_held_program_is_waited_for(self):
        got, cmds, waits = self.go([(101, 0.0, HELD), (101, 0.0, HELD), (101, 0.0, FAILED)])
        self.assertEqual((got[2], cmds, waits), (FAILED, [CMD] * 3, list(pc.HELD_WAITS[:2])))

    def test_any_other_result_is_kept_at_once(self):
        other = "error: could not compile `rcfd-mcp`\n\nCaused by:\n  Access is denied. (os error 5)\n"
        for r in [(0, 0.0, ""), (101, 0.0, FAILED), (101, 0.0, other)]:
            got, cmds, waits = self.go([r])
            self.assertEqual((got, len(cmds), waits), (r, 1, []))

    def test_it_ends_and_stays_uncaught(self):
        got, cmds, waits = self.go([(101, 0.0, HELD)])
        self.assertEqual((len(cmds), waits), (len(pc.HELD_WAITS) + 1, list(pc.HELD_WAITS)))
        self.assertEqual(pc.caught_by(f"# expect-fail: {CMD}\n", CMD, got[2], lambda: 0), "no test ran")

    def test_both_builds_of_a_patch_wait(self):
        with mock.patch.object(pc.time, "sleep"):
            got, cmds, _ = self.go([(101, 0.0, HELD), (0, 0.0, ""), (101, 0.0, HELD), (101, 0.0, FAILED)], pc.run_command)
        self.assertEqual((got[2], [c.split()[1] for c in cmds]), (FAILED, ["build", "build", "test", "test"]))


if __name__ == "__main__":
    unittest.main()
