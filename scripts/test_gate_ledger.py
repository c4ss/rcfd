"""Tests of scripts/gate_ledger.py (ADR 1136, F-1187). Run: python scripts/test_gate_ledger.py
A small git history with merges in a temp folder, a ledger written by push_main's own functions, fake gate artifacts and a
fake `gh`; no cargo and no network."""
import contextlib
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gate_ledger as gl  # noqa: E402
import push_main as pm  # noqa: E402
import run_root  # noqa: E402

ENV = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@example.invalid", GIT_COMMITTER_NAME="t",
           GIT_COMMITTER_EMAIL="t@example.invalid", GIT_CONFIG_NOSYSTEM="1")


def T(crate, binary, name):
    return {"crate": crate, "binary": binary, "target": binary, "kind": "test", "file": f"crates/{crate}/tests/{binary}.rs",
            "name": name, "ignored": False, "adrs": ["0100"], "items": ["F-010"], "evidence": []}


IDX = {
    "binaries": {b: [{"crate": c, "target": b, "kind": "test", "file": f"crates/{c}/tests/{b}.rs"}]
                 for c, b in (("a", "ta"), ("a", "tb"), ("b", "tc"), ("c", "td"))},
    "crates": {"a": {"dir": "crates/a", "deps": ["b"]}, "b": {"dir": "crates/b", "deps": []}, "c": {"dir": "crates/c", "deps": []}},
    "tests": [T("a", "ta", "t1"), T("a", "tb", "t2"), T("b", "tc", "t3"), T("c", "td", "t4"), T("c", "td", "t9")],
    "items": {},
}


def git(repo, *args):
    return subprocess.run(["git", *args], cwd=repo, env=ENV, check=True, stdout=subprocess.PIPE,
                          stderr=subprocess.DEVNULL).stdout.decode().strip()


def write(repo, path, text):
    p = os.path.join(repo, path)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(text)


class Base(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp(prefix="gate-ledger-")
        self.repo = os.path.join(self.tmp, "repo")
        self.work = os.path.join(self.tmp, "work")
        self.src = os.path.join(self.tmp, "src")
        os.makedirs(self.repo)
        git(self.repo, "init", "-q", "-b", "main")
        for c in "abc":
            write(self.repo, f"crates/{c}/src/lib.rs", "//\n")
        git(self.repo, "add", "-A")
        git(self.repo, "commit", "-q", "-m", "c0")
        self.c0 = git(self.repo, "rev-parse", "HEAD")
        self.m = {}
        for name, path in (("M1", "crates/a/src/x.rs"), ("M3", "crates/a/src/y.rs"), ("M5", "crates/b/src/z.rs"),
                           ("M4", "docs/n.md"), ("M6", "crates/c/src/p.rs"), ("M7", "crates/c/src/q.rs")):
            git(self.repo, "checkout", "-q", "-b", name.lower())
            write(self.repo, path, name + "\n")
            git(self.repo, "add", "-A")
            git(self.repo, "commit", "-q", "-m", name)
            git(self.repo, "checkout", "-q", "main")
            git(self.repo, "merge", "-q", "--no-ff", name.lower(), "-m", f"Merge {name}")
            self.m[name] = git(self.repo, "rev-parse", "HEAD")
        self.head = self.m["M7"]
        self.ledger = os.path.join(self.repo, pm.LEDGER)
        self.gh_runs, self.gh_art = {}, {}

    def tearDown(self):
        run_root.remove_tree(self.tmp)

    # ---- the ledger
    def merge_line(self, name, left_out, cmds, extra=""):
        return pm.ledger_line(date="2026-12-01", kind="merge", commit=self.m[name][:10], result="pass", minutes="1",
                              left_out=str(left_out), left_out_minutes="1.0", detail=f"exit=0;{extra}cmds={cmds}")

    def gate_line(self, sha, result, fails=None, run=None):
        d = f"passed=1;failed={0 if result == 'green' else 1};ignored=0" + (f";fails={fails}" if fails else "")
        return pm.ledger_line(date="2026-12-01", kind="gate", commit=sha[:10], result=result,
                              detail=d + (f";GitHub run {run}" if run else ""))

    def standard_merges(self, m1_extra=""):
        return [self.merge_line("M1", 3, "cargo test -p a --release --test tb", m1_extra),
                self.merge_line("M3", 0, "cargo test -p a --release --test ta"),
                self.merge_line("M4", 2, "cargo test -p b --release --lib", f"joint={self.m['M5'][:10]};"),
                self.merge_line("M6", 0, "cargo test -p c --release --test td"),
                self.merge_line("M7", 0, "cargo test -p c --release --test td")]

    def set_ledger(self, lines):
        if os.path.exists(self.ledger):
            os.remove(self.ledger)
        for ln in lines:
            pm.append_ledger(self.ledger, ln)

    # ---- the artifacts and gh
    def run_info(self, rid, sha, conclusion="failure", branch="main", status="completed", created="2026-12-01T10:00:00Z"):
        info = {"databaseId": rid, "headSha": sha, "headBranch": branch, "status": status, "conclusion": conclusion,
                "createdAt": created, "startedAt": created, "updatedAt": created[:11] + "11:30:00Z"}
        self.gh_runs[rid] = info
        return info

    def artifacts(self, rid, sha, fails=(), times_only=(), docs=(), passed=5, shards=1, extra_logs=None):
        """fails: (binary, test, flaky, bisect); times_only: (binary, test) only in times.tsv."""
        root = os.path.join(self.src, str(rid))
        n_failed = len(fails) + len(times_only)
        for k in range(1, shards + 1):
            d = os.path.join(root, f"gate-windows-latest-{sha}-shard-{k}")
            os.makedirs(d)
            rows = ["binary\ttest\toutcome\tseconds\tpeak_mb"] + [f"{b}\t{t}\tok\t0.1\t1" for b, t in (("ta", "ok1"),)]
            if k == 1:
                rows += [f"{b}\t{t}\tFAILED\t1.0\t1" for b, t, _, _ in fails] + [f"{b}\t{t}\tTIMEOUT\t9.0\t1" for b, t in times_only]
            write(d, "times.tsv", "\n".join(rows) + "\n")
            write(d, "test.log", f"test result: ok. {passed} passed; {n_failed if k == 1 else 0} failed; {2 if k == 1 else 0} "
                  "ignored; 0 measured\n")
            for name, text in (extra_logs or {}).get(k, {}).items():
                write(d, name, text)
        if fails or docs:
            d = os.path.join(root, f"gate-attribution-windows-latest-{sha}-shard-1")
            os.makedirs(d)
            att = {"failures": [{"binary": b, "test": t, "outcome": "FAILED", "adrs": ["0100"], "items": ["F-010"],
                                 "primary_adr": "0100", "flaky": fl, "rerun": {"outcome": "ok" if fl else "FAILED"},
                                 "bisect": {"first_failing": bis} if bis else None} for b, t, fl, bis in fails],
                   "doc_failures": [{"name": x, "crate": "a", "candidates": []} for x in docs], "build_failed": None}
            write(d, "attribution.json", json.dumps(att))
            write(d, "adr_test_index.json", json.dumps(IDX))
        self.gh_art[rid] = root

    def gh(self, args, cwd):
        if args[:2] == ["run", "view"]:
            return json.dumps(self.gh_runs[int(args[2])])
        if args[:2] == ["run", "list"]:
            return json.dumps(list(self.gh_runs.values()))
        if args[:2] == ["run", "download"]:
            src = self.gh_art.get(int(args[2]))
            if not src:
                raise subprocess.CalledProcessError(1, "gh")
            shutil.copytree(src, args[4], dirs_exist_ok=True)
            return ""
        raise AssertionError(args)

    def main(self, *args):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = gl.main(["--root", self.repo, "--work", self.work, *args], gh=self.gh)
        return code, out.getvalue()

    def ledger_text(self):
        return open(self.ledger, encoding="utf-8").read()

    def last(self):
        row = dict(zip(pm.COLUMNS, self.ledger_text().splitlines()[-1].split("\t")))
        return row, gl.entry(row["detail"], "escaped"), gl.entry(row["detail"], "unattributed")


class Line(Base):
    def test_l1_the_line_is_the_one_push_main_writes(self):
        before = [self.gate_line(self.c0, "green")] + self.standard_merges()
        self.set_ledger(before)
        self.run_info(11, self.head)
        self.artifacts(11, self.head, fails=[("ta", "t1", False, None)], times_only=[("td", "t9")],
                       docs=["crates/a/src/lib.rs - f (line 1)"])
        self.run_info(12, self.head, conclusion="success", created="2026-12-02T10:00:00Z")
        self.artifacts(12, self.head, passed=7)
        for rid in (11, 12):
            self.set_ledger(before)
            self.assertEqual(self.main("--run", str(rid), "--write")[0], 0)
            mine = self.ledger_text().splitlines()[-1]
            rows = pm.read_ledger(self.ledger)[:-1]
            art = gl.read_artifacts(os.path.join(self.work, str(rid)))
            vals = gl.build(self.repo, rows, self.gh_runs[rid], art)
            self.set_ledger(before)
            attp = os.path.join(self.tmp, f"att{rid}.json")
            with open(attp, "w", encoding="utf-8") as fh:
                json.dump(vals["attribution"], fh)
            argv = ["--root", self.repo, "--gate-line", "--commit", self.head, "--passed", str(vals["passed"]),
                    "--failed", str(vals["failed"]), "--ignored", str(vals["ignored"]), "--attribution", attp,
                    "--date", vals["date"], "--minutes", vals["minutes"], "--note", vals["note"]]
            for v in vals["escaped"] or []:
                argv += ["--escaped", v]
            with contextlib.redirect_stdout(io.StringIO()):
                pm.main(argv)
            self.assertEqual(mine, self.ledger_text().splitlines()[-1])
            if rid == 11:
                self.assertIn("td::t9=none/none", gl.entry(mine.split("\t")[-1], "fails"))
                self.assertIn("ta::t1=0100/F-010", mine)
                self.assertIn("\tred\t90\t", mine)
            else:
                self.assertIn("\tgreen\t90\t", mine)
                self.assertTrue(mine.split("\t")[-1].endswith("passed=7;failed=0;ignored=2;GitHub run 12"))

    def test_l2_counts_and_result(self):
        self.set_ledger([self.gate_line(self.c0, "green")])
        self.run_info(21, self.head)  # conclusion failure, no failed test
        hooks = {1: {"test_hooks.log": "test result: ok. 4 passed; 0 failed; 0 ignored\n"
                                        "gate_test: 4 test processes, wall 1s, 3 passed tests reported a skip\n"}}
        self.artifacts(21, self.head, passed=10, shards=2, extra_logs=hooks)
        self.assertEqual(self.main("--run", "21", "--write")[0], 0)
        row, esc, _ = self.last()
        self.assertEqual(row["result"], "red")
        self.assertTrue(row["detail"].startswith("passed=24;failed=0;ignored=2;skipped=3"), row["detail"])
        self.assertEqual(esc, "none")
        text = self.ledger_text()
        self.run_info(22, self.head, branch="f1")
        self.artifacts(22, self.head)
        self.assertEqual(self.main("--run", "22", "--write")[0], 2)
        self.run_info(23, self.head, status="in_progress")
        self.assertEqual(self.main("--run", "23", "--write")[0], 2)
        self.assertEqual(text, self.ledger_text())


class Escape(Base):
    def red(self, rid, sha, fails=(), **kw):
        self.run_info(rid, sha)
        self.artifacts(rid, sha, fails=fails, **kw)
        self.assertEqual(self.main("--run", str(rid), "--write")[0], 0)
        return self.last()

    @unittest.skip("ADR 1136 amendment 2: record; it used the provisional key left_out=, replaced by test_e1b")
    def test_e1_a_merge_that_left_it_out(self):
        m1, m4 = self.m["M1"][:10], self.m["M4"][:10]
        for k, (extra, want) in enumerate((("", m1), ("left_out=a/ta;", m1), ("left_out=a/tb;", m4))):
            self.set_ledger([self.gate_line(self.c0, "green")] + self.standard_merges(extra))
            rid = 30 + k
            _, esc, un = self.red(rid, self.head, fails=[("ta", "t1", False, None)])
            self.assertEqual(esc, f"{want}=ta::t1", extra)
            self.assertIsNone(un)
            if extra == "left_out=a/tb;":
                self.assertNotIn(m1, esc)

    def test_e1b_a_merge_that_left_it_out(self):
        m1, m4 = self.m["M1"][:10], self.m["M4"][:10]
        for k, (extra, want) in enumerate((("", m1), ("left=a/ta;", m1), ("left=a/tb;", m4))):
            self.set_ledger([self.gate_line(self.c0, "green")] + self.standard_merges(extra))
            _, esc, un = self.red(90 + k, self.head, fails=[("ta", "t1", False, None)])
            self.assertEqual(esc, f"{want}=ta::t1", extra)
            self.assertIsNone(un)

    def test_e5_the_left_entry_of_adr_1135(self):
        m1, m4 = self.m["M1"][:10], self.m["M4"][:10]
        copied = pm.ledger_line(date="2026-12-01", kind="merge", commit=m1, result="pass", minutes="1", left_out="2",
                                detail="exit=0;mutations=0;left=a/slow,b/bt;cmds=cargo test -p a --release --test tb")
        self.set_ledger([self.gate_line(self.c0, "green"), copied] + self.standard_merges()[1:])
        _, esc, _ = self.red(95, self.head, fails=[("ta", "t1", False, None)])
        self.assertEqual(esc, f"{m4}=ta::t1")
        named = copied.replace("left=a/slow,b/bt", "left=a/ta,b/bt")
        self.set_ledger([self.gate_line(self.c0, "green"), named] + self.standard_merges()[1:])
        _, esc, _ = self.red(96, self.head, fails=[("ta", "t1", False, None)])
        self.assertEqual(esc, f"{m1}=ta::t1")

    def test_e6_a_merge_that_ran_it_did_not_leave_it_out(self):
        merges = self.standard_merges()
        merges[1] = self.merge_line("M3", 4, "cargo test -p a --release --test ta")
        self.set_ledger([self.gate_line(self.m["M1"], "green")] + merges)
        _, esc, _ = self.red(97, self.head, fails=[("ta", "t1", False, None)])
        self.assertEqual(esc, f"{self.m['M4'][:10]}=ta::t1")

    def test_e2_joint_and_attribution(self):
        self.set_ledger([self.gate_line(self.c0, "green")] + self.standard_merges())
        _, esc, _ = self.red(41, self.head, fails=[("tc", "t3", False, None)])
        self.assertEqual(esc, f"{self.m['M4'][:10]}=tc::t3")
        self.set_ledger([self.gate_line(self.c0, "green")] + self.standard_merges())
        _, esc, _ = self.red(42, self.head, fails=[("td", "t4", False, self.m["M7"])])
        self.assertEqual(esc, f"{self.m['M7'][:10]}=td::t4")
        self.set_ledger([self.gate_line(self.m["M6"], "green")] + self.standard_merges())
        _, esc, _ = self.red(43, self.head, fails=[("td", "t4", False, None)])
        self.assertEqual(esc, f"{self.m['M7'][:10]}=td::t4")

    def test_e3_not_attributable_and_not_new(self):
        merges = self.standard_merges()
        self.set_ledger([self.gate_line(self.c0, "red", fails="ta::t1=0100/F-010")] + merges)
        _, esc, un = self.red(51, self.head, fails=[("ta", "t1", False, None)])
        self.assertEqual((esc, un), ("none", None))
        self.set_ledger([self.gate_line(self.c0, "green")] + merges)
        _, esc, un = self.red(52, self.head, fails=[("ta", "t1", True, None), ("td", "t4", False, None)],
                              docs=["crates/a/src/lib.rs - f (line 1)"])
        self.assertEqual(esc, "none")
        self.assertEqual(un, "ta::t1 (passed on re-run),td::t4 (2 commits touch its crate and none left it out),"
                             "doc::crates/a/src/lib.rs - f (line 1) (a doc-test)")
        self.set_ledger([self.gate_line(self.c0, "red")] + merges)
        _, esc, un = self.red(53, self.head, fails=[("ta", "t1", False, None)])
        self.assertEqual((esc, un), ("none", "ta::t1 (the previous gate line names no failed tests)"))
        self.set_ledger([self.gate_line(self.head, "green", run=9)] + merges)
        _, esc, un = self.red(54, self.head, fails=[("ta", "t1", False, None)])
        self.assertEqual((esc, un), ("none", "ta::t1 (no commit between the two gates)"))
        self.set_ledger([self.gate_line(self.c0, "green")] + merges)
        self.run_info(55, self.head, conclusion="success")
        self.artifacts(55, self.head)
        self.main("--run", "55", "--write")
        row, esc, un = self.last()
        self.assertEqual((row["result"], esc, un), ("green", None, None))

    def test_e4_the_previous_gate_is_the_nearest_ancestor(self):
        self.set_ledger([self.gate_line(self.m["M4"], "green", run=1), self.gate_line(self.m["M1"], "green", run=2)]
                        + self.standard_merges())
        _, esc, un = self.red(61, self.head, fails=[("ta", "t1", False, None)])
        self.assertEqual((esc, un), ("none", "ta::t1 (no commit between the two gates touches its crate or a dependency)"))


class Idem(Base):
    def test_i1_twice_adds_nothing(self):
        self.set_ledger([self.gate_line(self.c0, "green")] + self.standard_merges())
        self.run_info(71, self.head)
        self.artifacts(71, self.head, fails=[("ta", "t1", False, None)])
        self.main("--run", "71", "--write")
        text = self.ledger_text()
        code, out = self.main("--run", "71", "--write")
        self.assertEqual((code, self.ledger_text()), (0, text))
        self.assertIn("run 71: in the ledger", out)
        self.run_info(72, self.head)  # a second run of the same commit: its first line names a run
        self.artifacts(72, self.head, fails=[("ta", "t1", False, None)])
        self.main("--run", "72", "--write")
        self.assertEqual(len(self.ledger_text().splitlines()), len(text.splitlines()) + 1)
        self.set_ledger([self.gate_line(self.head, "green")])  # a line of the commit without a run number
        text = self.ledger_text()
        code, out = self.main("--run", "71", "--write")
        self.assertEqual(text, self.ledger_text())
        self.assertIn("run 71: in the ledger", out)


class Backfill(Base):
    def test_b1_order_lost_and_cancelled(self):
        self.set_ledger([self.gate_line(self.c0, "green")] + self.standard_merges())
        self.run_info(81, self.m["M3"], conclusion="success", created="2026-11-21T10:00:00Z")
        self.artifacts(81, self.m["M3"])
        self.run_info(84, self.head, conclusion="success", created="2026-11-25T10:00:00Z")
        self.artifacts(84, self.head)
        self.run_info(82, self.m["M3"], conclusion="success", created="2026-11-23T10:00:00Z")
        self.artifacts(82, self.m["M3"])
        self.run_info(83, self.m["M4"], conclusion="cancelled", created="2026-11-24T10:00:00Z")
        self.run_info(85, self.head, created="2026-11-26T10:00:00Z")  # no artifacts
        self.run_info(86, self.head, status="in_progress", created="2026-11-27T10:00:00Z")
        text = self.ledger_text()
        code, out = self.main("--backfill", "--since", "2026-11-22")
        self.assertEqual((code, self.ledger_text()), (0, text))
        self.assertIn("gate_ledger: 2 lines; lost: 85", out)
        self.assertIn("run 83: cancelled", out)
        self.main("--backfill", "--since", "2026-11-22", "--write")
        new = self.ledger_text().splitlines()[len(text.splitlines()):]
        self.assertEqual([x.split("\t")[-1].rsplit(" ", 1)[-1] for x in new], ["82", "84"])


if __name__ == "__main__":
    unittest.main()
