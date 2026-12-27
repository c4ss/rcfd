"""Tests of the full gate on Linux (ADR 1418, F-1343): gate_test.py --linux-skip, its list, and the workflows gate.yml,
gate-linux.yml and release.yml. Run from the workspace root: python -m unittest scripts/test_gate_linux_f1343.py -v
Pure: cargo and the tests are faked; Workflows runs the `run:` blocks with bash as test_gate_selection_f1186.py does."""
import contextlib
import io
import json
import os
import re
import shutil
import sys
import tempfile
import unittest

import yaml

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)
import adr_test_index as ati  # noqa: E402
import gate_shards_check as gsc  # noqa: E402
import gate_test as gt  # noqa: E402
import test_gate_selection_f1186 as sel  # noqa: E402
import run_root  # noqa: E402

LIST = "docs/investigations/f1311-linux-gate/skip-list.tsv"
HEADER = "crate\tbinary\ttest\treason\tadr\tapproved\n"
HASH = ("alpha", "ta", "t1", "A: hash recorded on Windows", "1380", "yes")


class Done:
    def __init__(self, code=0, out=b""):
        self.returncode, self.stdout = code, out


def artifact(pkg, stem):
    return json.dumps({"reason": "compiler-artifact", "package_id": pkg, "profile": {"test": True},
                       "executable": f"/t/{stem}-1", "target": {"kind": ["test"], "name": stem, "src_path": f"/w/crates/{pkg}/tests/{stem}.rs"},
                       "manifest_path": f"/w/crates/{pkg}/Cargo.toml"})


BUILD = "\n".join([artifact("alpha", "ta"), artifact("beta", "tb")]).encode()


class Option(unittest.TestCase):
    """Two binaries, ta of crate alpha and tb of crate beta, each with the tests t1, t2 and the ignored t3."""

    def setUp(self):
        self.d = tempfile.mkdtemp(prefix="f1343_")
        self.addCleanup(run_root.remove_tree, self.d)
        self.tsv = os.path.join(self.d, "times.tsv")

    def skip(self, *rows):
        p = os.path.join(self.d, "skip.tsv")
        with open(p, "w", encoding="utf-8") as h:
            h.write("# note\n" + HEADER + "".join("\t".join(r) + "\n" for r in rows))
        return p

    def main(self, *argv, platform="linux", failing=()):
        """gate_test.main(); returns (exit code or SystemExit, stdout, the tests started as "binary::test")."""
        ran = []

        def fake_test(cmd, cwd, env, limit=None):
            if "--list" in cmd:
                return 0, "t3: test\n" if "--ignored" in cmd else "t1: test\nt2: test\nt3: test\n", 0.0, 0, False
            name = os.path.basename(cmd[0]).rsplit("-", 1)[0] + "::" + cmd[1]
            ran.append(name)
            if name in failing:
                return 101, "test result: FAILED. 0 passed; 1 failed; 0 ignored", 0.01, 0, False
            return 0, "test result: ok. 1 passed; 0 failed; 0 ignored", 0.01, 0, False

        old = gt.subprocess.run, gt.run, gt.PLATFORM, sys.argv
        gt.subprocess.run = lambda cmd, **kw: Done(0, BUILD if "--no-run" in cmd else b"")
        gt.run, gt.PLATFORM, sys.argv = fake_test, platform, ["gate_test.py", "--heartbeat", "0", "--tsv", self.tsv, *argv]
        out = io.StringIO()
        cwd = os.getcwd()
        os.chdir(self.d)  # no schedule-only list here
        try:
            with contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
                try:
                    code = gt.main()
                except SystemExit as e:
                    code = e
        finally:
            os.chdir(cwd)
            gt.subprocess.run, gt.run, gt.PLATFORM, sys.argv = old
        return code, out.getvalue(), sorted(ran)

    def rows(self):
        with open(self.tsv, encoding="utf-8") as h:
            return [tuple(ln.split("\t")[:3]) for ln in h.read().splitlines()[1:]]

    def test_c2_a_listed_test_is_skipped_with_its_reason_and_never_passed(self):
        path = self.skip(HASH)
        code, out, ran = self.main("--linux-skip", path)
        self.assertEqual(code, 0)
        self.assertEqual(ran, ["ta::t2", "tb::t1", "tb::t2"])
        self.assertIn("test t1 ... skipped on Linux: A: hash recorded on Windows\n", out)
        self.assertIn(f"gate_test: linux-skip {path}: 1 rows, 1 tests skipped\n", out)
        self.assertEqual([r for r in self.rows() if r[:2] == ("ta", "t1")], [("ta", "t1", "skipped")])
        self.assertEqual(re.findall(r"test result: ok\. (\d) passed; (\d) failed; (\d) ignored", out), [("1", "0", "1"), ("2", "0", "1")])

    def test_c2_without_the_option_every_test_runs_and_no_line_is_added(self):
        code, out, ran = self.main()
        self.assertEqual((code, ran), (0, ["ta::t1", "ta::t2", "tb::t1", "tb::t2"]))
        self.assertNotIn("skip", out)

    def test_c3_planted_a_row_that_names_no_test_ends_the_run_before_any_test(self):
        for row, why in ((("alpha", "ta", "gone"), "no test of this run"), (("alpha", "gone", "t1"), "no test of this run"),
                         (("beta", "ta", "t1"), "no test of this run"), (("alpha", "ta", "t3"), "an ignored test")):
            code, _, ran = self.main("--linux-skip", self.skip(HASH[:2] + ("t2",) + HASH[3:], row + HASH[3:]))
            self.assertIsInstance(code, SystemExit, row)
            self.assertIn(f"1 rows to take off the list: {row[0]}/{row[1]}::{row[2]} names {why}", str(code))
            self.assertEqual(ran, [], row)

    def test_c3_a_row_without_a_reason_or_an_approval_ends_the_run(self):
        for k in (3, 5):
            row = list(HASH)
            row[k] = " "
            for platform in ("linux", "win32"):
                code, _, ran = self.main("--linux-skip", self.skip(row), platform=platform)
                self.assertIsInstance(code, SystemExit, (k, platform))
                self.assertEqual(ran, [])

    def test_c4_planted_a_listed_test_on_windows_runs_and_its_failure_counts(self):
        path = self.skip(HASH)
        for platform in ("win32", "darwin"):
            code, out, ran = self.main("--linux-skip", path, platform=platform, failing=("ta::t1",))
            self.assertEqual(code, 101)
            self.assertIn("ta::t1", ran)
            self.assertIn("test t1 ... FAILED", out)
            self.assertIn(f"gate_test: linux-skip {path}: acts on Linux only, not applied on {platform}; every test runs\n", out)

    def test_c5_planted_an_unlisted_failing_test_fails_the_run(self):
        code, out, _ = self.main("--linux-skip", self.skip(HASH), failing=("tb::t2",))
        self.assertEqual(code, 101)
        self.assertIn("test t2 ... FAILED", out)
        self.assertIn(("tb", "t2", "FAILED"), self.rows())

    def test_a_selection_of_names_is_refused_beside_the_list(self):
        for extra in (["--scheduled"], ["--only-file", self.skip(HASH)]):
            code, _, ran = self.main("--linux-skip", self.skip(HASH), *extra)
            self.assertIsInstance(code, SystemExit)
            self.assertIn("--linux-skip is for a full run", str(code))
            self.assertEqual(ran, [])

    def test_c7_the_shards_of_a_run_with_the_list_are_complete(self):
        path, shards, started, reported = self.skip(HASH), [], [], 0
        for k in (1, 2):
            code, out, ran = self.main("--linux-skip", path, "--shard", f"{k}/2")
            self.assertEqual(code, 0)
            d = os.path.join(self.d, f"s{k}")
            os.makedirs(d)
            shutil.copy(self.tsv, os.path.join(d, "times.tsv"))
            with open(os.path.join(d, "test.log"), "w", encoding="utf-8") as h:
                h.write(out)
            shards.append(gsc.read_shard(d))
            started += ran
            reported += out.count("skipped on Linux")
        self.assertEqual(gsc.check(shards), [])
        self.assertEqual(sorted(started), ["ta::t2", "tb::t1", "tb::t2"])
        self.assertEqual(reported, 1)


class List(unittest.TestCase):
    def test_c6_every_row_of_the_committed_list_names_a_test_of_the_source(self):
        rows = gt.read_linux_skip(os.path.join(ROOT, LIST))
        self.assertLessEqual(len(rows), 129)  # approved on 2026-12-23; a new row needs the maintainer's word
        faults = []
        for crate, binary in sorted({k[:2] for k in rows}):
            src = os.path.join(ROOT, "crates", crate, "tests", binary + ".rs")
            tests = {t[0]: t for t in ati.target_tests(src, "test")} if os.path.isfile(src) else {}
            for k in rows:
                if k[:2] == (crate, binary) and (k[2] not in tests or tests[k[2]][1]):
                    faults.append(k)
        self.assertEqual(faults, [])


class Workflows(unittest.TestCase):
    def setUp(self):
        self.text = {}
        for n in ("gate", "gate-linux", "release", "gate-weekly"):
            with open(os.path.join(ROOT, ".github", "workflows", n + ".yml"), encoding="utf-8") as h:
                self.text[n] = h.read().replace("\r\n", "\n")
        self.doc = {n: yaml.safe_load(t) for n, t in self.text.items()}
        self.tmp = tempfile.mkdtemp(prefix="f1343_").replace("\\", "/")
        self.addCleanup(run_root.remove_tree, self.tmp)

    def command(self, system, mode="", only=""):
        """The gate_test.py command of the tests step as bash builds it."""
        ctx = sel.ctx_for("workflow_dispatch", 4, 2, mode, only, "x")
        ctx["inputs.os || 'windows-latest'"] = system
        plan = sel.render_gate(self.text["gate"], ctx, tempfile.mkdtemp(dir=self.tmp).replace("\\", "/"))
        step = next(p for p in plan if p[0].startswith("tests (scripts"))
        cmd = [c for c in step[4] if c.startswith("python scripts/gate_test.py")]
        self.assertEqual(len(cmd), 1)
        return cmd[0]

    def test_c8_only_a_full_linux_run_passes_the_list(self):
        option = f"--linux-skip {LIST}"
        self.assertIn(option, self.command("ubuntu-24.04"))
        self.assertIn(option, self.command("ubuntu-24.04", "all"))
        self.assertNotIn("--linux-skip", self.command("ubuntu-24.04", "list", "rcfd-core/tabular"))
        self.assertNotIn("--linux-skip", self.command("windows-latest"))
        self.assertTrue(os.path.isfile(os.path.join(ROOT, LIST)))

    def test_c8_decide_reads_the_runs_of_its_own_system(self):
        run = next(s for s in self.doc["gate"]["jobs"]["decide"]["steps"] if s.get("id") == "d")["run"]
        env = {"REPO": "o/r", "EVENT": "schedule", "REF": "refs/heads/main", "SHA": "headsha", "SHARDS": "4"}
        for system, wf in (("windows-latest", "gate.yml"), ("ubuntu-24.04", "gate-linux.yml")):
            d = tempfile.mkdtemp(dir=self.tmp).replace("\\", "/")
            plan, code, _, outs = sel.bash_step(run, dict(env, OS=system), sel.DECIDE_STUBS, d, d)
            lists = [c for c in plan if "/actions/workflows/" in c]
            self.assertEqual((code, len(lists)), (0, 2), plan)
            self.assertTrue(all(f"/actions/workflows/{wf}/runs?" in c for c in lists), lists)
            self.assertTrue(any(f'contains("full gate, {system}")' in c for c in plan), plan)
            self.assertEqual((outs["run"], outs["last_green"]), ("true", "sha202"))

    def call(self, job):
        self.assertEqual(job["uses"], "./.github/workflows/gate.yml")
        self.assertEqual(job["with"], {"os": "ubuntu-24.04", "shards": "4"})
        self.assertEqual(set(self.doc["gate"][True]["workflow_call"]["inputs"]), set(job["with"]))
        need = {}  # a call whose grants are below what a job of gate.yml asks for does not start
        for j in self.doc["gate"]["jobs"].values():
            for k, v in j["permissions"].items():
                need[k] = "write" if "write" in (v, need.get(k)) else v
        self.assertEqual(job["permissions"], need)

    def test_c8_the_weekly_run(self):
        self.call(self.doc["gate-linux"]["jobs"]["linux"])
        on = self.doc["gate-linux"][True]
        self.assertEqual(set(on), {"schedule", "workflow_dispatch"})
        minute, hour, dom, month, dow = on["schedule"][0]["cron"].split()
        self.assertEqual((len(on["schedule"]), dom, month), (1, "*", "*"))
        self.assertRegex(dow, r"^[0-6]$")
        self.assertGreater(60 * int(hour) + int(minute), 9 * 60 + 20)  # the daily gate's end at its time limits
        self.assertNotEqual(dow, self.doc["gate-weekly"][True]["schedule"][0]["cron"].split()[4])

    def test_c8_a_release_waits_for_the_gate(self):
        jobs = self.doc["release"]["jobs"]
        self.assertEqual(set(jobs), {"linux", "draft"})
        self.call(jobs["linux"])
        self.assertEqual(jobs["draft"]["needs"], "linux")
        self.assertNotIn("if", jobs["draft"])  # an `always()` would draft without the gate


if __name__ == "__main__":
    unittest.main()
