"""Tests of the gate's build once for every shard (F-1190, ADR 1140): gate_test.py --save-build and --binaries, and the lines
of .github/workflows/gate.yml that use them. Run: python -m unittest scripts/test_gate_build_f1190.py -v"""
import contextlib
import io
import json
import os
import re
import shutil
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gate_test  # noqa: E402

GATE_YML = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".github", "workflows", "gate.yml")


def message(exe, test=True, manifest="/w/crates/a/Cargo.toml"):
    return {"reason": "compiler-artifact", "profile": {"test": test}, "executable": exe, "manifest_path": manifest,
            "target": {"kind": ["test"], "src_path": "/w/crates/a/tests/t.rs"}}


class Fake:
    """Stands in for subprocess.run (the build) and gate_test.run (the listing of each binary, which lists no test)."""

    def __init__(self, stdout=b"", code=0):
        self.calls, self.stdout, self.code = [], stdout, code

    def __call__(self, cmd, *args, **kw):
        self.calls.append(list(cmd))
        return mock.Mock(returncode=self.code, stdout=self.stdout)


def main_with(argv, fake):
    err = io.StringIO()
    # the repository's schedule-only list is not read (ADR 1140 amendment 2)
    with mock.patch.object(gate_test.subprocess, "run", fake), mock.patch.object(gate_test, "schedule_default", lambda *a, **k: None), \
            mock.patch.object(gate_test, "run", lambda *a, **k: (0, "", 0.0, 0, False)), \
            mock.patch.object(sys, "argv", ["gate_test.py", *argv]), \
            contextlib.redirect_stderr(err), contextlib.redirect_stdout(io.StringIO()):
        code = gate_test.main()
    return code, err.getvalue()


class Load(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()
        self.exes = []
        for n in ("a-1.exe", "b-2.exe"):
            p = os.path.join(self.d, n)
            open(p, "w").close()
            self.exes.append(p)
        self.file = os.path.join(self.d, "gate-binaries.json")

    def write(self, lines):
        with open(self.file, "w", encoding="utf-8") as fh:
            fh.write("".join(x + "\n" for x in lines))

    def test_s1_a_complete_file_is_used_and_nothing_is_built(self):
        self.write([json.dumps(message(e)) for e in self.exes])
        bins, why = gate_test.load_binaries(self.file)
        self.assertIsNone(why)
        self.assertEqual([b["executable"] for b in bins], self.exes)
        fake = Fake()
        code, err = main_with(["--binaries", self.file, "--no-doc"], fake)
        self.assertEqual(code, 0)
        self.assertEqual(fake.calls, [])  # no cargo at all
        self.assertIn(f"gate_test: 2 test binaries from {self.file}, build skipped", err)
        self.assertNotIn("building test binaries", err)

    def assert_falls_back(self, needle):
        fake = Fake()
        code, err = main_with(["--binaries", self.file, "--no-doc"], fake)
        self.assertEqual(code, 0)
        self.assertEqual(fake.calls, [["cargo", "test", "--workspace", "--release", "--no-fail-fast", "--no-run",
                                       "--message-format=json-render-diagnostics"]])
        self.assertIn("gate_test: --binaries not used: ", err)
        self.assertIn(needle, err)
        self.assertIn("gate_test: build finished in", err)

    def test_s2_a_missing_file_falls_back_to_the_build(self):
        self.assert_falls_back(self.file)

    def test_s3_a_missing_executable_falls_back_to_the_build(self):
        gone = os.path.join(self.d, "c-3.exe")
        self.write([json.dumps(message(e)) for e in self.exes + [gone]])
        self.assertIsNone(gate_test.load_binaries(self.file)[0])
        self.assert_falls_back(gone)

    def test_s4_an_empty_or_broken_file_falls_back(self):
        self.write([])
        self.assertIsNone(gate_test.load_binaries(self.file)[0])
        self.assert_falls_back("names no binary")
        self.write([json.dumps(message(self.exes[0])), "{not json"])
        self.assertIsNone(gate_test.load_binaries(self.file)[0])
        self.assert_falls_back("cannot be read")
        self.write(["3"])
        self.assertIsNone(gate_test.load_binaries(self.file)[0])
        self.assert_falls_back("without an executable")


class Save(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()
        self.file = os.path.join(self.d, "out.json")
        kept = [message("/w/target/release/deps/a-1.exe"), message("/w/target/release/deps/b-2.exe")]
        other = [message("/w/target/release/rcfd.exe", test=False), {**message(None), "executable": None},
                 {"reason": "build-finished", "success": True}]
        self.kept = kept
        self.stdout = "\n".join(json.dumps(m) for m in [other[0], kept[0], other[1], kept[1], other[2]]).encode() + b"\nnot json\n"

    def test_s5_save_build_writes_what_a_run_would_run(self):
        code, _ = main_with(["--save-build", self.file], Fake(self.stdout))
        self.assertEqual(code, 0)
        with open(self.file, encoding="utf-8") as fh:
            self.assertEqual([json.loads(x) for x in fh.read().splitlines()], self.kept)
        with mock.patch.object(gate_test.subprocess, "run", Fake(self.stdout)):
            self.assertEqual(gate_test.cargo_build(["--workspace"]), (0, self.kept))
        os.remove(self.file)
        code, _ = main_with(["--save-build", self.file], Fake(self.stdout, code=101))
        self.assertEqual(code, 101)
        self.assertFalse(os.path.exists(self.file))

    def test_s7_one_command_for_both(self):
        saved, plain = Fake(self.stdout), Fake(b"")
        main_with(["--save-build", self.file], saved)
        main_with(["--no-doc"], plain)
        self.assertEqual(saved.calls[0], plain.calls[0])
        self.assertEqual(len(saved.calls), 1)


class Workflow(unittest.TestCase):
    def setUp(self):
        with open(GATE_YML, encoding="utf-8") as h:
            text = h.read().replace("\r\n", "\n")
        self.code = "\n".join(ln for ln in text.split("\n") if not ln.lstrip().startswith("#"))
        self.decide = self.code.split("\n  decide:\n", 1)[1].split("\n  gate:\n", 1)[0]
        self.gate = self.code.split("\n  gate:\n", 1)[1].split("\n  issues:\n", 1)[0]
        self.issues = self.code.split("\n  issues:\n", 1)[1].split("\n  complete:\n", 1)[0]

    def step(self, block, needle):
        hits = [s for s in re.split(r"\n(?=      - )", block) if needle in s]
        self.assertEqual(len(hits), 1, needle)
        return hits[0]

    def test_s6_decide_builds_only_a_sharded_windows_run_and_a_shard_falls_back(self):
        self.assertIn("runs-on: ${{ inputs.os || 'windows-latest' }}", self.decide)
        build = self.step(self.decide, "id: build")
        cond = re.search(r"\n\s+if: (.+)", build).group(1)
        for part in ("steps.d.outputs.run == 'true'", "steps.d.outputs.n != '1'", "== 'windows-latest'"):
            self.assertIn(part, cond)
        self.assertIn("continue-on-error: true", build)
        self.assertIn("python scripts/gate_test.py --save-build target/release/gate-binaries.json", build)
        up = self.step(self.decide, "id: up")
        self.assertIn("continue-on-error: true", up)
        self.assertIn("if: steps.build.outcome == 'success'", up)
        self.assertIn("name: gate-binaries-${{ inputs.os || 'windows-latest' }}-${{ github.sha }}", up)
        self.assertIn("built: ${{ steps.build.outcome == 'success' && steps.up.outcome == 'success' }}", self.decide)
        self.assertIn("branch=main&status=success", self.decide)  # the last green gate is main's only
        tests = self.step(self.gate, "name: tests (scripts")
        self.assertIn("BUILT: ${{ needs.decide.outputs.built }}", tests)
        get = re.search(r'\n\s+if \[ "\$BUILT" = "true" \] && gh run download (.+?)\n\s+fi\n', tests, re.S)
        self.assertIsNotNone(get)
        body = get.group(1)
        self.assertIn('-n "gate-binaries-$GATE_OS-$GITHUB_SHA" -D target/release', body)
        self.assertIn("mkdir -p target/tmp", body)
        self.assertIn("if [ -f target/release/gate-binaries.json ]; then bins=(--binaries target/release/gate-binaries.json); fi", body)
        self.assertEqual(tests.count("--binaries"), 1)  # set inside the test of the file only
        self.assertIn('"${bins[@]}" "${args[@]}" > gate-out/test.log', tests)
        self.assertIn("inputs.open_issues", re.search(r"\n    if: (.+)", self.issues).group(1))


class Interact(unittest.TestCase):
    """A shard on downloaded binaries beside the selection (ADR 1134), --order-dir (ADR 1156) and the schedule-only list
    (ADR 1138): ADR 1140 amendment 1, I1..I3."""
    TESTS = ("t1", "t2", "t3", "t4")

    def setUp(self):
        self.d = tempfile.mkdtemp()
        self.exe = os.path.join(self.d, "a-1.exe")
        open(self.exe, "w").close()
        self.file = os.path.join(self.d, "gate-binaries.json")
        with open(self.file, "w", encoding="utf-8") as fh:
            fh.write(json.dumps(dict(message(self.exe), package_id="a 0.1")) + "\n")

    def go(self, argv, build=None):
        """main with a binary a-1 of four tests; returns (exit, stderr+stdout, tests run, cargo commands)."""
        ran, cmds = [], []

        def fake_run(cmd, *a, **k):
            if "--list" in cmd:
                return 0, "" if "--ignored" in cmd else "".join(f"{t}: test\n" for t in self.TESTS), 0.0, 0, False
            ran.append(cmd[1])
            return 0, "test result: ok. 1 passed; 0 failed; 0 ignored", 0.0, 0, False

        def fake_sub(cmd, *a, **k):
            cmds.append(list(cmd))
            if cmd[:2] == ["cargo", "metadata"]:
                meta = {"workspace_members": ["a 0.1"], "packages": [{"name": "a", "id": "a 0.1", "targets": [
                    {"name": "a", "kind": ["test"], "test": True}]}]}
                return mock.Mock(returncode=0, stdout=json.dumps(meta).encode())
            return mock.Mock(returncode=0, stdout=(build or "").encode())

        err, out = io.StringIO(), io.StringIO()
        with mock.patch.object(gate_test.subprocess, "run", fake_sub), mock.patch.object(gate_test, "run", fake_run), \
                mock.patch.object(gate_test, "schedule_default", lambda *a, **k: None), \
                mock.patch.object(sys, "argv", ["gate_test.py", "--no-doc", "--jobs", "1", *argv]), \
                contextlib.redirect_stderr(err), contextlib.redirect_stdout(out):
            code = gate_test.main()
        return code, err.getvalue() + out.getvalue(), sorted(ran), cmds

    def test_i1_a_selected_run_builds_its_selection(self):
        only = os.path.join(self.d, "only.txt")
        with open(only, "w", encoding="utf-8") as h:
            h.write("a/a\n")
        built = json.dumps(dict(message(self.exe), package_id="a 0.1")) + "\n"
        code, text, ran, cmds = self.go(["--binaries", self.file, "--only-file", only], build=built)
        self.assertEqual(code, 0)
        self.assertIn("gate_test: --binaries not used: --only-file builds its selection; building", text)
        self.assertNotIn("build skipped", text)
        self.assertEqual(cmds[-1][-2:], ["--test", "a"])  # the selection's own build
        self.assertIn("gate_test: selected 1 of 1 test binaries", text)
        self.assertEqual(ran, list(self.TESTS))
        decide = Workflow("setUp")
        decide.setUp()  # the if: of checkout, toolchain and build in decide
        conds = re.findall(r"if: (steps\.d\.outputs\.run == 'true' && steps\.d\.outputs\.n != '1'.*)", decide.decide)
        self.assertEqual(len(conds), 3)
        for c in conds:
            self.assertIn("steps.sel.outputs.mode == ''", c)

    def order(self, line):
        root = os.path.join(self.d, "order")
        for k, tests in ((1, ("t1", "t2")), (2, ("t3", "t4"))):
            os.makedirs(os.path.join(root, f"gate-x-shard-{k}"))
            with open(os.path.join(root, f"gate-x-shard-{k}", "times.tsv"), "w", encoding="utf-8") as h:
                h.write("binary\ttest\toutcome\tseconds\tmb\n" + "".join(f"a\t{t}\tok\t{5 + i}\t1\n" for i, t in enumerate(tests)))
            with open(os.path.join(root, f"gate-x-shard-{k}", "progress.log"), "w", encoding="utf-8") as h:
                h.write(line(k))
        return root

    def split(self, root):
        runs, digests, text = [], set(), ""
        for k in (1, 2):
            code, t, ran, cmds = self.go(["--binaries", self.file, "--order-dir", root, "--shard", f"{k}/2"])
            self.assertEqual((code, [c for c in cmds if c[:2] == ["cargo", "test"]]), (0, []))
            runs.append(ran)
            digests.add(re.search(r"split (\S+)", t).group(1))
            text += t
        self.assertEqual(sorted(runs[0] + runs[1]), list(self.TESTS))  # every test in exactly one shard
        self.assertEqual(len(digests), 1)
        return text

    def test_i2_order_dir_splits_downloaded_binaries_without_scaling(self):
        skipped = self.order(lambda k: f"gate_test: 1 test binaries from target/release/gate-binaries.json, build skipped\n")
        self.assertIn("not scaled", self.split(skipped))
        shutil.rmtree(skipped)
        built = self.order(lambda k: f"gate_test: build finished in 0:{10 * k}:00, 1 test binaries (exit 0)\n")
        text = self.split(built)
        self.assertIn("scaled to the slowest build", text)
        self.assertNotIn("not scaled", text)

    def test_i3_schedule_only_leaves_out_a_listed_test_of_downloaded_binaries(self):
        lst = os.path.join(self.d, "sched.tsv")
        with open(lst, "w", encoding="utf-8") as h:
            h.write("crate\tbinary\ttest\treason\tadr\tapproved\na\ta\tt2\tslow\t1138\tyes 2026-12-16\n")
        code, text, ran, cmds = self.go(["--binaries", self.file, "--schedule-only", lst])
        self.assertEqual(code, 0)
        self.assertIn("build skipped", text)
        self.assertEqual([c for c in cmds if c[:2] == ["cargo", "test"]], [])
        self.assertEqual(ran, ["t1", "t3", "t4"])
        self.assertIn(f"gate_test: schedule-only {lst}: 1 rows, 1 tests left out", text)


if __name__ == "__main__":
    unittest.main()
