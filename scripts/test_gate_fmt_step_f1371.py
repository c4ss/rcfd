"""ADR 1461, F-1371: the fmt step of .github/workflows/gate.yml, run in bash with a package list that is not empty, so that its
loop runs (test_gate_selection_f1186.py's stand-in for python prints no package, so that test never sees the loop).
Run: python -m unittest scripts/test_gate_fmt_step_f1371.py -v"""
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

GATE_YML = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".github", "workflows", "gate.yml")
# cargo lists the packages of metadata.json; python runs the step's own `-c` line and records any other call, which fails for $BAD
STANDINS = """
cargo() { echo "cargo $*" >> calls; if [ "$1" = metadata ]; then cat metadata.json; fi; }
python() {
  if [ "$1" = -c ]; then "$PY" "$@"; return; fi
  echo "python $*" >> calls
  [ "$2" != "$BAD" ]
}
"""


def fmt_step():
    with open(GATE_YML, encoding="utf-8") as h:
        text = h.read().replace("\r\n", "\n")
    gate = text.split("\n  gate:\n", 1)[1].split("\n  # One issue per", 1)[0]
    step = [s for s in re.split(r"\n(?=      - )", gate) if s.startswith("      - name: fmt\n")]
    assert len(step) == 1, len(step)
    return "\n".join(ln[10:] for ln in step[0].split("        run: |\n", 1)[1].split("\n"))


@unittest.skipUnless(shutil.which("bash"), "bash is not installed")
class FmtStep(unittest.TestCase):
    NAMES = ["rcfd-a", "rcfd-b", "rcfd-c"]

    def step(self, names, bad=""):
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, "metadata.json"), "w", encoding="utf-8") as h:
                json.dump({"packages": [{"name": n} for n in names]}, h)
            env = dict(os.environ, PY=sys.executable.replace("\\", "/"), BAD=bad, RUNNER_TEMP=".")
            r = subprocess.run([shutil.which("bash"), "--noprofile", "--norc", "-eo", "pipefail", "-c", STANDINS + fmt_step()], cwd=d,
                               env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            with open(os.path.join(d, "calls"), encoding="utf-8") as h:
                return r.returncode, h.read().splitlines()

    def test_w1_every_package_is_checked_in_batches(self):
        code, calls = self.step(self.NAMES)
        self.assertEqual(calls, ["cargo metadata --no-deps --format-version 1 --locked"]
                         + [f"python scripts/fmt_check.py {n}" for n in self.NAMES])
        self.assertEqual(code, 0)

    def test_w2_one_bad_package_or_an_empty_list_is_red(self):
        for bad in self.NAMES:
            code, calls = self.step(self.NAMES, bad)
            self.assertEqual((code, len(calls)), (1, 4), bad)
        self.assertEqual(self.step([]), (1, ["cargo metadata --no-deps --format-version 1 --locked"]))


if __name__ == "__main__":
    unittest.main()
