"""Self-test of what counts as a caught mutation in scripts/pr_check.py (ADR 1518, F-1406): the patch's own test ran and failed.
No cargo and no Playwright is started: their outputs are texts in the form the tools print.

    python -m unittest scripts/test_caught_by_f1406.py
"""
import contextlib
import glob
import io
import os
import re
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pr_check as pc  # noqa: E402
import push_main as pm  # noqa: E402

PY = sys.executable.replace("\\", "/")
CARGO = "cargo test -p a --release --target-dir target/mutation --test t"


def cargo(*failed, ran=3):
    """The output of a test binary whose tests `failed`."""
    return (f"   Compiling a v0.1.0\n    Finished `release` profile\n     Running tests/t.rs (t.exe)\n\nrunning {ran} tests\n"
            + "".join(f"test {n} ... FAILED\n" for n in failed) + "test sound ... ok\n\nfailures:\n\n"
            + "".join(f"---- {n} stdout ----\nassertion failed\n" for n in failed) + "\n\nfailures:\n"
            + "".join(f"    {n}\n" for n in failed) + "\ntest result: FAILED. 1 passed; 1 failed; 0 ignored\n\nerror: test failed\n")


NOT_BUILT = "error[E0425]: cannot find value `x`\nerror: could not compile `a` (lib) due to 1 previous error\n"
NO_TARGET = "error: no test target named `t` in `a` package\n"
NONE_RAN = "running 0 tests\n\ntest result: ok. 0 passed\n\nerror: test failed\n"
ENDED = "running 1 test\nerror: test failed, to rerun pass `-p a --test t`\n\nCaused by:\n  process didn't exit successfully\n"
PLAYWRIGHT = ("Running 2 tests using 1 worker\n  ok 1 [unit] › tests\\unit\\a.spec.ts:3:1 › sound (3ms)\n\n  1 failed\n"
              "    [unit] › tests\\unit\\a.spec.ts:9:1 › the fault ────\n  1 passed (2.1s)\n")


def never():
    raise AssertionError("the command was run again")


class Judge(unittest.TestCase):
    def judge(self, cmd, out, text="", again=never):
        return pc.caught_by(text, cmd, out, again)

    def test_j1_the_named_cargo_test_failed(self):
        for tail, failed in (("", ["b1_x"]), (" -- b1_x", ["b1_x"]), (" b1", ["m::b1_x"]), (" -- --exact m::b1_x", ["m::b1_x", "c2_y"]),
                             (" -- --test-threads 1 --nocapture b1_x", ["b1_x"]), (" -- b1 c2", ["c2_y"]),
                             (" -- b1_x", ["b1_x - should panic"])):
            self.assertIsNone(self.judge(CARGO + tail, cargo(*failed)), tail)
        self.assertIsNone(self.judge(CARGO + " b1_x", cargo("b1_x").replace("\n", "\r\n")))
        self.assertIsNone(self.judge(CARGO + " b1_x", cargo("b1_x").replace("FAILED", "\x1b[31mFAILED\x1b[0m")))

    def test_j2_the_named_cargo_test_did_not_fail(self):
        for tail, out, reason in ((" -- b1_x", NOT_BUILT, "the build failed"), ("", NOT_BUILT, "the build failed"),
                                  ("", NO_TARGET, "no such target"), (" -- b1_x", NONE_RAN, "no test ran"), ("", "", "no test ran"),
                                  (" -- b1_x", ENDED, "without naming a failed test"),
                                  (" -- b1_x", cargo("c2_y"), "another test than its own failed: c2_y"),
                                  (" -- --exact b1", cargo("b1_x"), "another test than its own failed: b1_x")):
            self.assertIn(reason, self.judge(CARGO + tail, out) or "caught", (tail, out))

    def test_j3_a_patch_that_stops_the_build(self):
        text = "# expect-fail: " + CARGO + "\n# stops-the-build: cannot find value `x`\ndiff --git a/x b/x\n"
        self.assertIsNone(self.judge(CARGO, NOT_BUILT, text))
        self.assertIn("stops-the-build", self.judge(CARGO, NO_TARGET, text))
        self.assertIn("the build failed", self.judge(CARGO, NOT_BUILT, text.replace("# stops-the-build: ", "# ")))

    def test_j5_the_studio(self):
        cmd = "cd apps/studio-web && npm run build && npx playwright test tests/unit/a.spec.ts --project=unit"
        self.assertIsNone(self.judge(cmd, PLAYWRIGHT))
        for out in ("npm error code 1\n", "Error: No tests found\n"):
            self.assertIn("fails without the patch too", self.judge(cmd, out, again=lambda: 1))
            self.assertIsNone(self.judge(cmd, out, again=lambda: 0))


TEST = "import unittest\nimport {module}\n\n\nclass T(unittest.TestCase):\n    def test_x(self):\n        self.assertEqual(tool.X, 1)\n"


class Weekly(unittest.TestCase):
    def test_j7_the_weekly_run_names_a_red_main(self):
        with open(os.path.join(HERE, "..", ".github", "workflows", "mutations-weekly.yml"), encoding="utf-8") as fh:
            plan = fh.read().split("\n  plan:\n", 1)[1].split("\n  mutations:\n", 1)[0]
        for part in ("actions: read", "for w in ci.yml gate.yml; do", '[ "$c" = success ] && continue', "without the patch too counts as caught"):
            self.assertIn(part, plan)


class Siblings(unittest.TestCase):
    def test_j8_the_programs_beside_the_tested_one_are_built_first(self):
        build = "cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp"
        for cmd, want in (("cargo test --release -p rcfd-mcp --test t", build),
                          ("cargo test -p rcfd-runner --release --target-dir target/mutation --test t b1_", build + " --target-dir target/mutation"),
                          (CARGO, None), ("python -m unittest scripts/test_x.py", None)):
            for code in (0, 101):
                calls = []

                def sh(c, cwd, capture=False):
                    calls.append(c)
                    return (code if c.startswith(build) else 7), 0.0, c
                with mock.patch.object(pc.pm, "sh", sh):
                    got = pc.run_command(cmd, ".")
                stopped = want and code
                self.assertEqual(calls, ([want] if want else []) + ([] if stopped else [cmd]))
                self.assertEqual(got[::2], (code, want) if stopped else (7, cmd))
        for name in glob.glob(os.path.join(HERE, "..", "crates", "rcfd-*", "tests", "*.mutation.patch")):
            with open(name, encoding="utf-8") as fh:
                cmd = pm.expect_fail(fh.read()) or ""
            if re.search(r"-p rcfd-(mcp|runner)\b", cmd):
                self.assertIn("--release", cmd, name)


class Runs(unittest.TestCase):
    """Real unittest runs in a scratch repository."""

    def run_one(self, module, new):
        """(ok, output) of pr_check's mutation check: tool.py's line `X = 1` becomes `new`."""
        with tempfile.TemporaryDirectory() as d:
            subprocess.run(["git", "init", "-q", d], check=True)
            subprocess.run(["git", "-C", d, "config", "core.autocrlf", "false"], check=True)
            for name, text in (("tool.py", "X = 1\n"), ("test_tool.py", TEST.format(module=module)),
                               ("m.mutation.patch", f"# expect-fail: {PY} -B -m unittest test_tool.py\ndiff --git a/tool.py b/tool.py\n"
                                                    f"--- a/tool.py\n+++ b/tool.py\n@@ -1 +1 @@\n-X = 1\n+{new}\n")):
                with open(os.path.join(d, name), "w", encoding="utf-8", newline="\n") as fh:
                    fh.write(text)
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                code = pc.mutations(d, ["m.mutation.patch"])
            with open(os.path.join(d, "tool.py"), encoding="utf-8") as fh:
                self.assertEqual(fh.read(), "X = 1\n")
            return code == 0, out.getvalue()

    def test_j4_a_script_test(self):
        for module, new, ok in (("tool", "X = 2", True), ("tool", "X = = 2", True), ("tool", "Y = 2", True),
                                ("tool, no_such_module_f1406", "X = 2", False)):
            got, out = self.run_one(module, new)
            self.assertEqual(got, ok, out)
        self.assertIn("fails without the patch too", out)

    def test_j6_verify_patch(self):
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, "m.mutation.patch"), "w", encoding="utf-8") as fh:
                fh.write("# expect-fail: the-test\n")
            calls = []

            def run(cmd, cwd):
                calls.append("run")
                return 1, 0.0, "text"

            def verify(judge):
                calls.clear()
                return pm.verify_patch(d, "m.mutation.patch", run=run, apply=lambda *a: calls.append(a) or 0, judge=judge)
            self.assertEqual((verify(None)[0], calls), (True, [(), "run", ("-R",)]))
            ok, msg = verify(lambda text, cmd, out, again: f"{text!r} {cmd} {out} {again()}")
            self.assertEqual((ok, calls), (False, [(), "run", ("-R",), "run"]))
            self.assertEqual(msg, "m.mutation.patch: `the-test` failed, but '# expect-fail: the-test\\n' the-test text 1")


if __name__ == "__main__":
    unittest.main()
