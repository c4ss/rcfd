"""Self-test of push_main.stale_patches and of its use by `pr_check.py plan` and `push_main.py --run` (ADR 1247,
F-1242): every tracked *.mutation.patch must pass `git apply --check`, whatever the diff, with no exception. No cargo
is started.

    python -m unittest scripts/test_pr_check_f1242.py
"""
import contextlib
import io
import json
import os
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pr_check as pc  # noqa: E402
import push_main as pm  # noqa: E402
import test_pr_check as base  # noqa: E402
import test_push_main as tpm  # noqa: E402

STALE = "crates/b/tests/w.mutation.patch"


class Stale(base.Repo):
    def plan_exit(self, head):
        """(exit code, stdout, stderr) of `pr_check.py plan` over base..head."""
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = pc.main(["plan", "--base", self.base, "--head", head, "--root", self.root,
                            "--selector", self.selector("pass\n"), "--metadata", self.meta])
        return code, out.getvalue(), err.getvalue()

    def add_stale(self):
        # its context ("y = 7") is in no version of crates/b/src/lib.rs
        base.write(self.root, STALE, base.patch_text("crates/b/src/lib.rs", "false", old="y = 7"))
        base.git(self.root, "add", STALE)
        base.git(self.root, "commit", "-q", "-m", "a stale patch")

    def test_every_patch_applies(self):
        self.assertEqual(pm.stale_patches(self.root), [])
        code, out, err = self.plan_exit(self.base)
        self.assertEqual((code, err), (0, ""))
        self.assertIn("summary=", out)

    def test_one_stale_patch_is_named_alone(self):
        self.add_stale()
        self.assertEqual(pm.stale_patches(self.root), [STALE])

    def test_plan_is_red_for_a_stale_patch_the_diff_does_not_select(self):
        self.add_stale()
        self.base = base.git(self.root, "rev-parse", "HEAD").decode().strip()
        code, out, err = self.plan_exit(self.base)
        # the diff base..head is empty, so no patch is selected for verification; the stale one is named all the same
        self.assertEqual(dict(line.split("=", 1) for line in out.splitlines())["patches"], "")
        self.assertEqual(code, 1)
        self.assertEqual(err.strip().split(": ")[-1], STALE)

    def test_a_patch_changed_out_of_date_by_the_diff_is_stale(self):
        # the four patches of the fixture expect "x = 1" on line 1 of their file; this change moves a's file under two
        head = self.change("crates/a/src/lib.rs", "x = 3\n")
        self.assertEqual(pm.stale_patches(self.root), ["crates/a/tests/t.mutation.patch", "crates/b/tests/u.mutation.patch"])
        self.assertEqual(self.plan_exit(head)[0], 1)


class PushMain(tpm.TempRepo):
    """`push_main.py --run` stops for a stale patch before do_run, and reaches do_run without one."""

    def run_main(self, stale):
        self.put("scripts/tool.py", "x = 1\n")
        self.put("scripts/t.mutation.patch", base.patch_text("scripts/tool.py", "false", old="y = 7" if stale else "x = 1"))
        # a green full run at the first commit, so that the plan's count of merges since it has a commit of this repository
        pm.append_ledger(os.path.join(self.d, pm.LEDGER), pm.ledger_line(kind="gate", commit=self.base, result="green"))
        self.commit("README", "a script, its patch and the ledger")
        self.merge("f001-work", ["docs/one.md"])
        meta = os.path.join(self.d, "target", "meta.json")
        os.makedirs(os.path.dirname(meta))
        with open(meta, "w", encoding="utf-8") as f:
            json.dump({"workspace_root": self.d, "packages": []}, f)
        reached, real, out = [], pm.do_run, io.StringIO()
        pm.do_run = lambda *a, **kw: reached.append(1) or 7
        try:
            with contextlib.redirect_stdout(out):
                code = pm.main(["--root", self.d, "--run", "--metadata", meta])
        finally:
            pm.do_run = real
        return code, reached, out.getvalue()

    def test_run_stops_for_a_stale_patch_before_any_check(self):
        code, reached, out = self.run_main(stale=True)
        self.assertEqual((code, reached), (1, []), out)
        self.assertIn("mutation patches that do not apply (git apply --check): scripts/t.mutation.patch\n", out)

    def test_run_goes_on_without_a_stale_patch(self):
        code, reached, out = self.run_main(stale=False)
        self.assertEqual((code, reached), (7, [1]), out)
        self.assertNotIn("do not apply", out)


if __name__ == "__main__":
    unittest.main()
