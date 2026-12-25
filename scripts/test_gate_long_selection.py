"""A long selection is built by several commands: pull request 77 selected so many test files that Windows refused the one
command line (WinError 206), and none of its tests ran."""
import json
import os
import subprocess
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gate_test


def artifact(name):
    return {"reason": "compiler-artifact", "profile": {"test": True}, "executable": f"/w/target/release/deps/{name}-1.exe"}


class LongSelection(unittest.TestCase):
    def build(self, filters, fail_at=None):
        calls = []

        def run(cmd, stdout=None):
            calls.append(cmd)
            names = ["lib"] + [cmd[i + 1] for i, x in enumerate(cmd) if x == "--test"]  # the library in every answer
            out = "\n".join(json.dumps(artifact(n)) for n in names).encode()
            return subprocess.CompletedProcess(cmd, 101 if len(calls) == fail_at else 0, out)
        with mock.patch.object(gate_test.subprocess, "run", run):
            code, bins = gate_test.cargo_build(["--workspace"], filters)
        return calls, code, [os.path.basename(b["executable"])[:-6] for b in bins]

    def test_every_target_is_built_once_and_no_command_is_too_long(self):
        names = [f"a_long_name_of_a_test_file_{i:04d}" for i in range(2000)]
        filters = ["--lib"] + [x for n in names for x in ("--test", n)]
        calls, code, bins = self.build(filters)
        self.assertGreater(len(calls), 1)
        for cmd in calls:
            self.assertLess(len(subprocess.list2cmdline(cmd)), 32767)
            self.assertEqual(cmd[:3], ["cargo", "test", "--workspace"])
        self.assertEqual([x for cmd in calls for x in cmd[cmd.index("--message-format=json-render-diagnostics") + 1:]], filters)
        self.assertEqual((code, bins), (0, ["lib"] + names))

    def test_a_failed_part_fails_the_build(self):
        filters = [x for i in range(3000) for x in ("--test", f"a_long_name_of_a_test_file_{i:04d}")]
        calls, code, _ = self.build(filters, fail_at=2)
        self.assertEqual((len(calls), code), (2, 101))

    def test_a_short_selection_and_the_whole_workspace_are_one_command(self):
        for filters in ([], ["--lib", "--test", "a"]):
            self.assertEqual(len(self.build(filters)[0]), 1)


if __name__ == "__main__":
    unittest.main()
