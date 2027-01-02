"""Self-test of scripts/run_root.py and of its use in scripts/gate_test.py (ADR 1602, F-1471). The ids in the names and
docstrings are the rows of the table of checks of ADR 1602.

    python -m unittest scripts/test_run_root.py

Every run here has a Temp folder of its own (RCFD_RUN_TEMP) inside the real one. With RCFD_TEST_REAL_TEMP=1 the four scenarios R1
to R4 use the user's real Temp folder and print its entries before and after (R5).
"""
import json
import os
import re
import stat
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import run_root as rr  # noqa: E402

TOOL = os.path.join(HERE, "run_root.py")
REPO = os.path.dirname(HERE)
LEAVE = "import os, tempfile; d = tempfile.mkdtemp(prefix='rcfd_t_'); open(os.path.join(d, 'f'), 'w').close()"
# starts a grandchild that holds a file of the root open, tells its process id in argv[1], and waits
HOLD = """import subprocess, sys, time, tempfile, os
c = subprocess.Popen([sys.executable, '-c', 'import tempfile, time; f = tempfile.NamedTemporaryFile(prefix="rcfd_h_"); time.sleep(120)'])
open(sys.argv[1] + '.new', 'w').write(str(c.pid)); os.replace(sys.argv[1] + '.new', sys.argv[1])
time.sleep(120)"""


def git(root, *args):
    subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "protocol.file.allow=always", *args],
                   cwd=root, check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)


def until(ok, seconds=30):
    end = time.monotonic() + seconds
    while not ok() and time.monotonic() < end:
        time.sleep(0.05)
    return ok()


class Base(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp(prefix="f1471_")
        self.addCleanup(rr.remove_tree, self.d)
        self.temp, self.kept = os.path.join(self.d, "T"), os.path.join(self.d, "A")
        os.mkdir(self.temp)
        env = {k: v for k, v in os.environ.items() if not k.startswith("RCFD_RUN_")}
        self.env = dict(env, RCFD_RUN_TEMP=self.temp, RCFD_RUN_ARTIFACTS=self.kept)

    def tool(self, *args):
        """(exit status, standard output, standard error) of run_root.py"""
        r = subprocess.run([sys.executable, TOOL, *args], env=self.env, capture_output=True, text=True, timeout=120)
        return r.returncode, r.stdout, r.stderr

    def run_py(self, code, *argv, options=("--min-free-gb", "0")):
        return self.tool("run", *options, "--", sys.executable, "-c", code, *argv)

    def root(self, name, owner):
        path = os.path.join(self.temp, rr.ROOTS, name)
        os.makedirs(path)
        if owner is not None:
            with open(os.path.join(path, rr.OWNER), "w") as fh:
                fh.write(owner if isinstance(owner, str) else json.dumps(owner))
        return path


class Scenarios(Base):
    """R1 to R4, and R5 with RCFD_TEST_REAL_TEMP=1"""

    def setUp(self):
        super().setUp()
        if os.environ.get("RCFD_TEST_REAL_TEMP"):
            del self.env["RCFD_RUN_TEMP"]
            with mock.patch.dict(os.environ, self.env, clear=True):
                self.temp = rr.temp_folder()
        self.before = os.listdir(self.temp)

    def nothing_new(self, what):
        after = os.listdir(self.temp)
        new = sorted(n for n in set(after) - set(self.before) if rr.OWN.match(n) and n != rr.ROOTS)
        if os.environ.get("RCFD_TEST_REAL_TEMP"):
            print(f"\n{what}: {self.temp}: {len(self.before)} entries before, {len(after)} after, new with a name of the project: "
                  f"{new or 'none'}, all new: {sorted(set(after) - set(self.before)) or 'none'}")
        else:
            self.assertEqual(after, [])
        self.assertEqual(new, [])

    def test_r1_pass(self):
        code, out, err = self.run_py(LEAVE + "; print('hello')")
        self.assertEqual((code, out.strip()), (0, "hello"), err)
        self.nothing_new("a passing run")

    def test_r2_fail(self):
        code, _, err = self.run_py(LEAVE + "; raise SystemExit(3)")
        self.assertEqual(code, 3, err)
        self.nothing_new("a failing run")

    def test_r3_timeout(self):
        pid = os.path.join(self.d, "pid")
        code, _, err = self.run_py(HOLD, pid, options=("--min-free-gb", "0", "--timeout", "3"))
        self.assertEqual(code, rr.TIMEOUT, err)
        with open(pid) as fh:
            self.assertIsNone(rr.process_start(int(fh.read())))
        self.nothing_new("a run out of time")

    def test_r4_killed_then_swept(self):
        pid = os.path.join(self.d, "pid")
        p = subprocess.Popen([sys.executable, TOOL, "run", "--min-free-gb", "0", "--", sys.executable, "-c", HOLD, pid], env=self.env,
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        self.addCleanup(p.wait)
        self.assertTrue(until(lambda: os.path.exists(pid)))
        with open(pid) as fh:
            child = int(fh.read())
        self.assertEqual(rr.OWN.match(rr.ROOTS) and os.path.isdir(os.path.join(self.temp, rr.ROOTS)), True)
        p.kill()
        p.wait()
        if not rr.WIN:  # no job object there: the root stays active while a process of the run lives
            self.assertEqual(self.tool("sweep")[0], 0)
            self.assertTrue(os.path.isdir(os.path.join(self.temp, rr.ROOTS)))
            for root in os.listdir(os.path.join(self.temp, rr.ROOTS)):
                for u in rr.users(os.path.join(self.temp, rr.ROOTS, root)):
                    os.kill(u, 9)
        self.assertTrue(until(lambda: rr.process_start(child) is None))
        code, _, err = self.run_py("pass")  # the next iteration's sweep
        self.assertEqual(code, 0, err)
        self.assertIn("had no owner any more, deleted", err)
        self.nothing_new("a run killed by force, then the next run's sweep")


class Sweep(Base):
    def test_s1_only_roots_without_an_owner_go(self):
        me = {"pid": os.getpid(), "start": rr.process_start(os.getpid())}
        self.root("active", me)
        self.root("reused", dict(me, start="1"))  # the same process id, another process
        self.root("unread", "{")
        self.root("young", None)
        old = self.root("old", None)
        os.utime(old, (time.time() - 2 * rr.NO_OWNER_S,) * 2)
        code, _, err = self.tool("sweep")
        self.assertEqual(code, 0, err)
        self.assertEqual(sorted(os.listdir(os.path.join(self.temp, rr.ROOTS))), ["active", "unread", "young"], err)

    def test_the_start_of_a_process_that_has_ended(self):
        p = subprocess.Popen([sys.executable, "-c", "pass"])
        p.wait()  # its handle is still open here, as that of a killed wrapper is in its parent
        self.assertIsNone(rr.process_start(p.pid))


class Deletion(Base):
    def test_t1_read_only_git_objects(self):
        repo = os.path.join(self.d, "repo")
        os.mkdir(repo)
        git(repo, "init", "-q")
        git(repo, "config", "maintenance.auto", "false")  # its lock file is writable and lies among the objects
        with open(os.path.join(repo, "a"), "w") as fh:
            fh.write("a")
        git(repo, "add", ".")
        git(repo, "commit", "-q", "-m", "a")
        files = [os.path.join(b, f) for b, _, fs in os.walk(os.path.join(repo, ".git", "objects")) for f in fs]
        self.assertTrue(files and not any(os.stat(f).st_mode & stat.S_IWRITE for f in files))
        rr.remove_tree(repo)
        self.assertFalse(os.path.exists(repo))
        rr.remove_tree(repo)  # what has gone is no fault

    def test_t1_what_cannot_be_deleted_is_an_error(self):
        path = os.path.join(self.d, "held")
        os.mkdir(path)
        with open(os.path.join(path, "f"), "w"), open(os.path.join(path, "g"), "w"):
            if rr.WIN:
                with self.assertRaisesRegex(OSError, "not deleted"):
                    rr.remove_tree(path, patience=0.2)
                self.assertTrue(os.path.exists(os.path.join(path, "f")))
        if not rr.WIN:  # an open file can be deleted there
            with mock.patch.object(rr.shutil, "rmtree", lambda p, **kw: list(kw.values())[0](
                    os.unlink, os.path.join(path, "f"), PermissionError(13, "no")) if kw else None), \
                    mock.patch.object(rr.os, "unlink", side_effect=PermissionError(13, "no")), \
                    self.assertRaisesRegex(OSError, "not deleted"):
                rr.remove_tree(path, patience=0.2)

    def test_t1_a_link_is_not_followed(self):
        target, path = os.path.join(self.d, "target"), os.path.join(self.d, "tree")
        os.mkdir(target)
        os.mkdir(path)
        open(os.path.join(target, "f"), "w").close()
        if rr.WIN:
            subprocess.run(["cmd", "/c", "mklink", "/J", os.path.join(path, "link"), target], check=True, stdout=subprocess.DEVNULL)
        else:
            os.symlink(target, os.path.join(path, "link"))
        rr.remove_tree(path)
        self.assertEqual((os.path.exists(path), os.listdir(target)), (False, ["f"]))


class Clones(Base):
    def test_p1_work_that_is_nowhere_else_stays(self):
        origin, root = os.path.join(self.d, "origin"), os.path.join(self.d, "root")
        os.mkdir(origin)
        os.mkdir(root)
        git(origin, "init", "-q")
        git(origin, "commit", "-q", "--allow-empty", "-m", "a")

        def clone(name, *more):
            path = os.path.join(root, name)
            git(self.d, "clone", "-q", origin, path)
            for args in more:
                if isinstance(args, str):
                    open(os.path.join(path, args), "w").close()
                else:
                    git(path, *args)
            return path

        commit = ("commit", "-q", "--allow-empty", "-m", "b")
        want = {clone("changed", "f"): "uncommitted changes", clone("ahead", commit): "commits on no remote branch",
                clone("stashed", "f", ("add", "f"), ("stash", "-q")): "a stash"}
        clone("same")
        os.mkdir(os.path.join(root, "test"))
        open(os.path.join(root, "test", rr.THROWAWAY), "w").close()
        clone(os.path.join("test", "marked"), "f", commit)
        own = os.path.join(root, "own")  # a test's own repository, and a clone of it
        os.mkdir(own)
        git(own, "init", "-q")
        git(own, *commit)
        git(root, "clone", "-q", own, "of_own")
        git(os.path.join(root, "of_own"), *commit)
        self.assertEqual(sorted(rr.unsaved(root)), sorted(f"{p} is kept: {why}" for p, why in want.items()))

    def test_p1_the_run_fails_and_names_the_clone(self):
        origin = os.path.join(self.d, "origin")
        os.mkdir(origin)
        git(origin, "init", "-q")
        git(origin, "commit", "-q", "--allow-empty", "-m", "a")
        code, _, err = self.run_py("import os, subprocess, sys; os.chdir(os.environ['TEMP']); "
                                   "subprocess.run(['git', 'clone', '-q', sys.argv[1], 'c'], check=True); open('c/f', 'w')", origin)
        self.assertEqual(code, rr.KEPT, err)
        self.assertRegex(err, r"NOT DELETED: .*c is kept: uncommitted changes")
        self.assertEqual(len(os.listdir(os.path.join(self.temp, rr.ROOTS))), 1)


class Gate(Base):
    PLANT = "import os; open(os.path.join(os.environ['RCFD_RUN_TEMP'], 'rcfd_planted'), 'w').close()"

    def test_g1_a_planted_entry_fails_the_run_and_the_output_names_it(self):
        test = ("import os, time, unittest\nclass Leaky(unittest.TestCase):\n def test_a(self): time.sleep(.3)\n"
                " def test_b(self):\n  time.sleep(.3); %s; time.sleep(.3)\n def test_c(self): time.sleep(.3)\n"
                "unittest.main(argv=['x', '-v'])" % self.PLANT.split("; ", 1)[1])
        code, _, err = self.run_py(test)
        self.assertEqual(code, rr.LEFT, err)
        self.assertRegex(err, r"LEFT IN TEMP: .*rcfd_planted: .*the output then: 'test_b ")
        self.assertEqual(os.listdir(self.temp), ["rcfd_planted"])

    def test_g1_an_entry_of_another_program_does_not(self):
        code, _, err = self.run_py(self.PLANT.replace("rcfd_planted", "vendor.tmp"))
        self.assertEqual(code, 0, err)
        self.assertIn("of other programs 1", err)

    def test_g1_blame(self):
        path = os.path.join(self.d, "rcfd_x_4711_a")
        open(path, "w").close()
        now = rr.created(path)
        a, b = ("g0/1", "bin::a", "4711", now - 5, now + 5), ("g0/2", "bin::b", "12", now - 1, now + 1)
        self.assertEqual(rr.blame(path, [a, b], ""), "made by bin::a (its process id is in the name)")
        self.assertEqual(rr.blame(path, [b], ""), "made by bin::b (the only test that ran then)")
        c = ("g0/3", "bin::c", "471", now - 1, float("inf"))
        self.assertEqual(rr.blame(path, [b, c], ""), "candidates, they ran then: bin::b, bin::c")

    def test_g1_tests_too_short_to_tell_apart_are_all_named(self):
        path, log = os.path.join(self.d, "rcfd_x"), os.path.join(self.d, "log")
        open(path, "w").close()
        now = rr.created(path)
        with open(log, "w") as fh:
            fh.write("".join(f"{now + dt:.3f} test_{n} ... ok\n" for n, dt in (("a", -3), ("b", -1), ("c", -.01), ("d", .02), ("e", 1))))
        self.assertIn("(candidates): 'test_b ... ok'; 'test_c ... ok'; 'test_d ... ok'; after it: 'test_e", rr.blame(path, [], log))

    def test_g2_the_table_has_every_name_of_the_sources(self):
        """A new name of a temporary folder or file must be added to run_root.OWN."""
        finds = {".rs": r'temp_dir\(\)\s*\.join\(\s*(?:format!\(\s*)?"([^"]+)"',
                 ".py": r'(?:mkdtemp|mkstemp|TemporaryDirectory|NamedTemporaryFile)\((?![^)]*dir=)[^)]*?prefix="([^"]+)"',
                 ".ts": r"mkdtemp(?:Sync)?\(path\.join\((?:os\.)?tmpdir\(\), ['`]([^'`]+)"}
        finds[".mjs"] = finds[".ts"]
        files = subprocess.run(["git", "-C", REPO, "ls-files", "crates", "scripts", "apps", "python"], capture_output=True, text=True,
                               check=True).stdout.splitlines()
        seen, missing = 0, []
        for f in files:
            find = finds.get(os.path.splitext(f)[1])
            if find and os.path.basename(f) != "test_run_root.py":
                with open(os.path.join(REPO, f), encoding="utf-8") as fh:
                    names = re.findall(find, fh.read())
                seen += len(names)
                missing += [f"{f}: {n}" for n in names if not rr.OWN.match(n)]
        self.assertGreater(seen, 300)
        self.assertEqual(missing, [], "names that run_root.OWN lacks")

    def test_g3_too_little_space(self):
        code, out, err = self.run_py("print('started')", options=("--min-free-gb", "1e9"))
        self.assertEqual((code, out), (rr.NO_SPACE, ""), err)
        self.assertEqual(self.tool("begin", "--min-free-gb", "1e9")[0], rr.NO_SPACE)

    def test_a_run_inside_a_run_makes_no_second_root(self):
        inner = "import os, subprocess, sys; print(os.environ['TEMP']); sys.stdout.flush(); " \
                "sys.exit(subprocess.run([sys.executable, sys.argv[1], 'run', '--min-free-gb', '1e9', '--', sys.executable, '-c', " \
                "'import os; print(os.environ[\"TEMP\"]); raise SystemExit(5)']).returncode)"
        code, out, err = self.run_py(inner, TOOL)
        self.assertEqual((code, len(set(out.split()))), (5, 1), err)

    def test_the_two_streams_stay_apart(self):
        code, out, err = self.run_py("import sys; print('to out'); print('to err', file=sys.stderr)")
        self.assertEqual((code, out.strip()), (0, "to out"))
        self.assertIn("to err", err)


    def test_g1_playwright_prints_a_test_at_its_end(self):
        path, log = os.path.join(self.d, "rcfd_x"), os.path.join(self.d, "log")
        open(path, "w").close()
        now = rr.created(path)
        lines = (-3, "ok  1 [unit] a.spec.ts:1:1 before"), (-2, "said by the maker"), (1, "said later"), (2, "-  2 [unit] skipped"), \
            (3, "ok  3 [unit] a.spec.ts:9:1 maker"), (4, "ok  4 [unit] a.spec.ts:12:1 next")
        with open(log, "w") as fh:
            fh.write("".join(f"{now + dt:.3f}   {text}\n" for dt, text in lines))
        self.assertEqual(rr.blame(path, [], log), "made by 'ok  3 [unit] a.spec.ts:9:1 maker' (the next test that ended)")


class Evidence(Base):
    def test_e1_after_a_failure_only_and_cut(self):
        big = "import os, sys; f = open(os.path.join(os.environ['TEMP'], 'big.log'), 'wb'); f.write(b'a' * 21_000_000 + b'end'); " \
              "f.close(); print('why'); sys.exit(int(sys.argv[1]))"
        options = ("--min-free-gb", "0", "--keep", "*.log")
        self.assertEqual(self.run_py(big, "0", options=options)[0], 0)
        self.assertEqual(os.listdir(self.kept), ["runs.tsv"])
        self.assertEqual(self.run_py(big, "1", options=options)[0], 1)
        folder = os.path.join(self.kept, sorted(os.listdir(self.kept))[0])
        with open(os.path.join(folder, "big.log"), "rb") as fh:
            text = fh.read()
        self.assertEqual((len(text), text[-3:]), (rr.KEEP_FILE, b"end"))
        with open(os.path.join(folder, rr.LOG)) as fh:
            self.assertIn("why", fh.read())

    def test_e1_pruned_by_age_and_size(self):
        def folder(days, size):
            name = time.strftime("%Y%m%d-%H%M%S", time.localtime(time.time() - days * 86400)) + "-0123abcd"
            os.makedirs(os.path.join(self.kept, name))
            with open(os.path.join(self.kept, name, "f"), "w") as fh:
                fh.write("a" * size)
            return name
        _, _, c, d = folder(8, 1), folder(3, 60), folder(2, 60), folder(1, 30)
        os.mkdir(os.path.join(self.kept, "not-ours"))
        with mock.patch.object(rr, "KEEP_BYTES", 100):
            rr.prune(self.kept)
        self.assertEqual(sorted(os.listdir(self.kept)), sorted([c, d, "not-ours"]))


class Iteration(Base):
    def test_b1_begin_and_end(self):
        self.assertEqual(self.tool("end")[0], 2)
        self.assertEqual(self.tool("begin", "--lane", "a", "--min-free-gb", "0")[0], 0)
        self.assertEqual(self.tool("end", "--lane", "a")[0], 0)
        self.assertEqual(self.tool("begin", "--lane", "a", "--min-free-gb", "0")[0], 0)
        self.assertEqual(self.run_py(Gate.PLANT)[0], rr.LEFT)
        code, _, err = self.tool("end", "--lane", "a")
        self.assertEqual(code, rr.LEFT, err)
        self.assertRegex(err, r"rcfd_planted: made by run [0-9a-f]{8} \(")


class Docker(Base):
    """K1: a `docker` that records its calls; none of it reaches the real one"""

    def setUp(self):
        super().setUp()
        self.calls, self.said = [], {}

        def fake(*args):
            self.calls.append(" ".join(args))
            return next((v for k, v in self.said.items() if " ".join(args).startswith(k)), "")
        patch = mock.patch.object(rr, "docker", fake)
        patch.start()
        self.addCleanup(patch.stop)

    def test_k1_only_what_carries_the_label(self):
        root = self.root("ab12cd34", None)
        self.assertEqual((rr.docker_clean(root), self.calls), ([], []))  # a run without Docker asks nothing of it
        open(os.path.join(root, rr.DOCKER_NOTE), "w").close()
        self.said = {"ps": "c1\nc2\n", "volume ls": "v1\n"}
        self.assertEqual(rr.docker_clean(root), [])
        self.assertEqual(self.calls, ["ps -aq --filter label=rcfd.run=ab12cd34", "rm -f -v c1 c2",
                                      "volume ls -q --filter label=rcfd.run=ab12cd34", "volume rm v1"])

    def test_k1_the_caches(self):
        root = self.root("ab12cd34", None)
        self.said = {"system df": json.dumps([
            {"Name": "rcfd-studio-linux-target", "Size": "41.2GB", "Links": "0"},
            {"Name": "rcfd-studio-linux-registry", "Size": "6GB", "Links": "1"},
            {"Name": "rcfd-studio-linux-dl", "Size": "193.7MB", "Links": "0"}, {"Name": "other", "Size": "2TB", "Links": "0"}])}
        rr.docker_begin(root)
        self.assertEqual(self.calls[1:], ["volume rm rcfd-studio-linux-target"])

    def test_k1_no_prune_and_the_starters_label_their_containers(self):
        with open(TOOL, encoding="utf-8") as fh:
            self.assertNotRegex(fh.read(), r'docker\([^)]*prune')
        import make_example_projects as mx
        with mock.patch.dict(os.environ, {"RCFD_RUN_ID": "ab12cd34"}):
            cmd = mx.docker_command("io", "image", ["x"], False, "0", "1g")
        self.assertIn("--label rcfd.run=ab12cd34", " ".join(cmd[:cmd.index("image")]))
        with open(os.path.join(REPO, "apps", "studio-web", "docker", "linux-test", "run.mjs"), encoding="utf-8") as fh:
            self.assertIn("'--label', `rcfd.run=${process.env.RCFD_RUN_ID}`", fh.read())


FAKE_TEST = """import os, sys, tempfile, time
if '--list' in sys.argv:
    print('' if '--ignored' in sys.argv else 'clean: test\\nleaky: test')
    sys.exit()
tempfile.mkdtemp(prefix='rcfd_in_')
if sys.argv[1] == 'leaky':
    time.sleep(.3)
    open(os.path.join(os.environ['RCFD_RUN_TEMP'], 'rcfd_leak_%d' % os.getpid()), 'w').close()
print('test result: ok. 1 passed; 0 failed; 0 ignored')
"""


class GateTest(Base):
    def test_u1_gate_test_names_the_test_that_leaks(self):
        """gate_test.py with a test program in Python; --binaries takes the place of the build"""
        script, exe = os.path.join(self.d, "prog.py"), os.path.join(self.d, "prog-0" + (".cmd" if rr.WIN else ""))
        with open(script, "w") as fh:
            fh.write(FAKE_TEST)
        with open(exe, "w") as fh:
            fh.write(f'@"{sys.executable}" "{script}" %*\n' if rr.WIN else f'#!/bin/sh\nexec "{sys.executable}" "{script}" "$@"\n')
        os.chmod(exe, 0o755)
        built = os.path.join(self.d, "built.json")
        with open(built, "w") as fh:
            fh.write(json.dumps({"executable": exe, "manifest_path": os.path.join(self.d, "Cargo.toml"),
                                 "target": {"src_path": script, "kind": ["test"]}, "package_id": "p"}))
        self.env["GITHUB_ACTIONS"] = "true"  # 0 GB asked for
        r = subprocess.run([sys.executable, os.path.join(HERE, "gate_test.py"), "--jobs", "1", "--no-doc", "--binaries", built],
                           cwd=self.d, env=self.env, capture_output=True, text=True, timeout=120)
        self.assertEqual(r.returncode, rr.LEFT, r.stdout + r.stderr)
        self.assertIn("2 passed; 0 failed", r.stdout)
        self.assertRegex(r.stderr, r"LEFT IN TEMP: .*rcfd_leak_\d+: made by prog::leaky \(")
        self.assertIn("1 x prog::clean: rcfd_in_", r.stderr)
        self.assertEqual([n[:10] for n in os.listdir(self.temp)], ["rcfd_leak_"])

    def test_the_folders_of_a_failed_edit_lock_test_are_still_found(self):
        """gate_keep_edit_lock.py (ADR 1161) finds them after the root has gone"""
        make = "import os; d = os.path.join(os.environ['TEMP'], 'g0', '7', 'rcfd-project-f751-a', '.rcfd'); os.makedirs(d); " \
               "open(os.path.join(d, 'lock'), 'w').close(); raise SystemExit(1)"
        self.assertEqual(self.run_py(make, options=("--min-free-gb", "0", "--keep", "g*/*/rcfd-project-f*"))[0], 1)
        import gate_keep_edit_lock as gk
        with mock.patch.dict(os.environ, self.env, clear=True):
            found = [r for r in gk.roots() if os.path.isfile(os.path.join(r, "rcfd-project-f751-a", ".rcfd", "lock"))]
        self.assertEqual(len(found), 1)


if __name__ == "__main__":
    unittest.main()
