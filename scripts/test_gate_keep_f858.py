"""Tests of ADR 1161 (F-858): the gate's hooks step runs edit_lock_f855 beside edit_lock_f755, and the project folders of a
failed edit-lock test are kept in a zip uploaded with the logs (scripts/gate_keep_edit_lock.py).
Run: python -m unittest scripts/test_gate_keep_f858.py -v"""
import contextlib
import io
import os
import re
import shutil
import sys
import tempfile
import unittest
import warnings
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gate_keep_edit_lock as gk  # noqa: E402
import gate_test as gt  # noqa: E402
import run_root  # noqa: E402

GATE_YML = os.path.join(HERE, "..", ".github", "workflows", "gate.yml")
HEAD = "binary\ttest\toutcome\tseconds\tpeak_mb\n"


def steps():
    with open(GATE_YML, encoding="utf-8") as h:
        text = h.read().replace("\r\n", "\n")
    gate = text.split("\n  gate:\n", 1)[1].split("\n  # One issue per", 1)[0]
    return re.split(r"\n(?=      - )", gate)[1:]


def step(prefix):
    hits = [s for s in steps() if re.search(r"name: " + re.escape(prefix), s)]
    assert len(hits) == 1, prefix
    return "\n".join(ln for ln in hits[0].split("\n") if not ln.lstrip().startswith("#"))


class Workflow(unittest.TestCase):
    def test_k1_hooks_step_runs_f855_with_the_feature(self):
        hooks = step("tests with the test-hooks")
        self.assertIn("-p rcfd-project --features test-hooks --test edit_lock_f755 --test edit_lock_f855", hooks)
        self.assertIn("--no-doc", hooks)

    def test_k2_attribution_names_f855_with_its_feature(self):
        attr = step("failure attribution")
        self.assertIn("--feature-binary edit_lock_f755=test-hooks", attr)
        self.assertIn("--feature-binary edit_lock_f855=test-hooks", attr)
        self.assertIn("--tsv gate-out/times.tsv gate-out/times_hooks.tsv", attr)
        self.assertIn("--log gate-out/test.log gate-out/test_hooks.log", attr)

    def test_k6_the_summary_step_keeps_before_the_upload(self):
        summary = step("summary")
        self.assertIn("python scripts/gate_keep_edit_lock.py --tsv gate-out/times.tsv gate-out/times_hooks.tsv"
                      " --out gate-out || true", summary)
        names = [(re.search(r"name: (.+)", s) or re.search(r"- (.+)", s)).group(1) for s in steps()]
        self.assertLess(names.index("summary"), names.index("upload logs"))
        self.assertEqual(len(names), 12)


class GateTest(unittest.TestCase):
    def test_k3_gate_test_passes_both_targets_to_cargo(self):
        calls = []

        class Done:
            returncode, stdout = 0, b""

        def fake(cmd, **kw):
            calls.append(list(cmd))
            return Done()

        old_run, old_argv, old_err = gt.subprocess.run, sys.argv, sys.stderr
        gt.subprocess.run = fake
        sys.argv = ["gate_test.py", "--no-doc", "--", "-p", "rcfd-project", "--features", "test-hooks",
                    "--test", "edit_lock_f755", "--test", "edit_lock_f855"]
        sys.stderr = open(os.devnull, "w")
        try:
            code = gt.main()
        finally:
            sys.stderr.close()
            gt.subprocess.run, sys.argv, sys.stderr = old_run, old_argv, old_err
        self.assertEqual(code, 0)
        self.assertEqual(len(calls), 1)
        self.assertEqual(calls[0][:10], ["cargo", "test", "-p", "rcfd-project", "--features", "test-hooks",
                                         "--test", "edit_lock_f755", "--test", "edit_lock_f855"])
        self.assertNotIn("--doc", calls[0])


class Keep(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp(prefix="f858_")
        self.scratch = os.path.join(self.d, "scratch")
        self.out = os.path.join(self.d, "out")
        for rel in ("rcfd-project-f855-cj-11/p/.rcfd/locks/a.lock", "rcfd-project-f855-cj-11/p/.rcfd/locks/a.claim",
                    "rcfd-project-f855-cj-11/p/.rcfd/edits.jsonl", "rcfd-project-f751-f2-12/p/.rcfd/edits.jsonl",
                    "rcfd-project-f8550-x-13/p/.rcfd/edits.jsonl"):
            f = os.path.join(self.scratch, rel)
            os.makedirs(os.path.dirname(f), exist_ok=True)
            with open(f, "w") as h:
                h.write("x\n")
        self.old = {k: os.environ.get(k) for k in ("RCFD_PROJECT_SCRATCH",)}
        os.environ["RCFD_PROJECT_SCRATCH"] = self.scratch
        # the real temporary folder may hold folders of this machine's own runs: look in the made-up folder only
        self.old_roots = gk.roots
        gk.roots = lambda: [self.scratch]

    def tearDown(self):
        gk.roots = self.old_roots
        for k, v in self.old.items():
            if v is None:
                os.environ.pop(k, None)
            else:
                os.environ[k] = v
        run_root.remove_tree(self.d)

    def tsv(self, rows):
        f = os.path.join(self.d, f"t{len(os.listdir(self.d))}.tsv")
        with open(f, "w", encoding="utf-8", newline="\n") as h:
            h.write(HEAD + "".join(f"{b}\t{t}\t{o}\t1.0\t1\n" for b, t, o in rows))
        return f

    def run_main(self, tsvs):
        out, err = io.StringIO(), io.StringIO()
        # unittest turns on ResourceWarning, which gate_attribute.read_failures's unclosed tsv raises; the gate's python does not
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err), warnings.catch_warnings():
            warnings.simplefilter("ignore", ResourceWarning)
            code = gk.main(["--tsv", *tsvs, "--out", self.out])
        return code, out.getvalue(), err.getvalue()

    def test_k4_a_failed_f855_test_keeps_its_folders_with_the_hidden_files(self):
        t1 = self.tsv([("alpha", "one", "ok")])
        t2 = self.tsv([("edit_lock_f755", "s1", "ok"), ("edit_lock_f855", "cj_x", "FAILED")])
        code, out, _ = self.run_main([t1, t2])
        self.assertEqual(code, 0)
        self.assertEqual(os.listdir(self.out), ["edit_lock_folders_edit_lock_f855.zip"])
        with zipfile.ZipFile(os.path.join(self.out, "edit_lock_folders_edit_lock_f855.zip")) as z:
            names = sorted(n.replace("\\", "/") for n in z.namelist())
        self.assertEqual(names, ["rcfd-project-f855-cj-11/p/.rcfd/edits.jsonl",
                                 "rcfd-project-f855-cj-11/p/.rcfd/locks/a.claim",
                                 "rcfd-project-f855-cj-11/p/.rcfd/locks/a.lock"])
        self.assertIn("edit_lock_f855 failed; 1 folders", out)

    def test_k5_nothing_failed_writes_nothing(self):
        cases = [[self.tsv([("edit_lock_f751", "f2", "ok"), ("edit_lock_f855", "cc", "ok")])],
                 [self.tsv([("alpha", "one", "FAILED"), ("edit_lock_f7510", "x", "TIMEOUT")])],
                 [os.path.join(self.d, "missing.tsv")]]
        for tsvs in cases:
            self.assertEqual(self.run_main(tsvs), (0, "", ""), tsvs)
            self.assertFalse(os.path.exists(self.out), tsvs)

    def test_k5b_roots_take_the_scratch_variable_once(self):
        gk.roots = self.old_roots
        r = gk.roots()
        self.assertEqual(r[0], self.scratch)
        self.assertEqual(len({os.path.normcase(os.path.realpath(x)) for x in r}), len(r))


if __name__ == "__main__":
    unittest.main()
