"""ADR 1248 (F-1243): the rendered plan of test_gate_selection_f1186.py records a pipeline of two stand-ins in pipeline
order, whichever of the two the scheduler runs first.
Run from the workspace root: python -m unittest scripts/test_gate_render_order_f1243.py -v"""
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_gate_selection_f1186 as t  # noqa: E402
import run_root  # noqa: E402

# the upstream stand-in late by more than a process start: without the fix its line is recorded second
LATE = 'cargo() { sleep 0.3; echo "cargo $*" >> "$PLAN"; }\n'


class Order(unittest.TestCase):
    def test_a_pipeline_is_recorded_upstream_first(self):
        tmp = tempfile.mkdtemp(prefix="f1243_").replace("\\", "/")
        self.addCleanup(run_root.remove_tree, tmp)
        os.makedirs(tmp + "/ws")
        for stubs in (t.GATE_STUBS, t.GATE_STUBS + LATE):
            plan, code = t.bash_step("x=$(cargo a | python b)\npython c\n", {}, stubs, tmp, tmp + "/ws")[:2]
            self.assertEqual((plan, code), (["cargo a", "python b", "python c"], 0), stubs)

    def test_the_committed_base_is_gate_yml_of_the_base_commit(self):
        show = subprocess.run(["git", "show", f"{t.BASE}:.github/workflows/gate.yml"], cwd=t.ROOT, stdout=subprocess.PIPE,
                              stderr=subprocess.DEVNULL)
        if show.returncode:  # a checkout without the base commit has nothing to compare with; ci.yml's has it
            return
        with open(t.BASE_YML, "rb") as h:
            self.assertEqual(h.read().replace(b"\r\n", b"\n"), show.stdout.replace(b"\r\n", b"\n"))


if __name__ == "__main__":
    unittest.main()
