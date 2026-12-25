"""Self-test of scripts/ci_scope.py and of ci.yml's use of it, and of the reading of Cargo.lock in scripts/select_tests.py
(ADR 1519, F-1407). No cargo is started.

    python -m unittest scripts/test_ci_scope_f1407.py
"""
import contextlib
import io
import os
import re
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ci_scope as cs  # noqa: E402
import select_tests as st  # noqa: E402

ROOT = os.path.dirname(HERE)
CI = os.path.join(ROOT, ".github", "workflows", "ci.yml")


def package(name, version, deps=(), source=True):
    return (f'[[package]]\nname = "{name}"\nversion = "{version}"\n'
            + ('source = "registry+https://example.invalid/index"\nchecksum = "' + f"{name}{version}".encode().hex() + '"\n' if source else "")
            + ("dependencies = [\n" + "".join(f' "{d}",\n' for d in deps) + "]\n" if deps else ""))


def lock(*packages, head="# made by a test\nversion = 3\n\n"):
    return head + "\n".join(packages)


A = package("a", "0.1.0", ["x"], False)
B = package("b", "0.1.0", ["a", "y 1.0.0"], False)
C = package("c", "0.1.0", ["y 2.0.0"], False)
X, Y1, Y2, Z = package("x", "1.0.0", ["z"]), package("y", "1.0.0"), package("y", "2.0.0"), package("z", "1.0.0")
BASE = lock(A, B, C, X, Y1, Y2, Z)
MEMBERS = {"a", "b", "c"}


class Lock(unittest.TestCase):
    def test_l1_the_crates_that_reach_a_changed_package(self):
        def touched(*p):
            return st.lock_touched(BASE, lock(*p), MEMBERS)
        self.assertEqual(touched(A, B, C, X, Y1, Y2, Z), set())
        self.assertEqual(touched(A, B, C, X, Y1, Y2, package("z", "1.0.1")), {"a", "b"})  # through x and a
        self.assertEqual(touched(A, B, C, X, package("y", "1.0.0", ["z"]), Y2, Z), {"b"})
        self.assertEqual(touched(A, B, package("c", "0.1.0", ["y 2.1.0"], False), X, Y1, package("y", "2.1.0"), Z), {"c"})
        self.assertEqual(touched(A, B, package("c", "0.1.0", ["w", "y 2.0.0"], False), package("w", "3.0.0"), X, Y1, Y2, Z), {"c"})
        self.assertEqual(touched(A, B, C, package("x", "1.0.0"), Y1, Y2), {"a", "b"})  # z is gone
        self.assertEqual(st.lock_touched(BASE.replace("\n", "\r\n"), BASE, MEMBERS), set())

    def test_l2_what_cannot_be_decided(self):
        for text in ("", "version = 3\n", BASE.replace("version = 3", "version = 4"), BASE + '\n[metadata]\nk = "v"\n',
                     BASE.replace(' "y 2.0.0",\n', ' "no-such",\n'), BASE.replace("checksum", "digest")):
            with self.assertRaises(ValueError, msg=text[-60:]):
                st.lock_touched(BASE, text, MEMBERS)
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertIsNone(st.lock_crates(ROOT, "no-such-revision", "HEAD", ["Cargo.lock"], MEMBERS))
        self.assertIsNone(st.lock_crates(ROOT, "HEAD", "HEAD", ["docs/x.md"], MEMBERS))
        self.assertEqual(st.lock_crates(ROOT, "HEAD", "HEAD", ["Cargo.lock"], MEMBERS), set())

    def test_the_selection(self):
        model = {"crates": {"a": {"dir": "crates/a", "deps": []}, "b": {"dir": "crates/b", "deps": ["a"]}, "c": {"dir": "crates/c", "deps": []}},
                 "targets": [{"crate": c, "kind": "lib", "target": c, "binary": c, "root": f"crates/{c}/src/lib.rs"} for c in "abc"]}
        self.assertEqual(st.select(["Cargo.lock"], model, {})[0], st.ALL)
        self.assertEqual(set(st.select(["Cargo.lock"], model, {}, lock={"a"})[0]), {("a", "a"), ("b", "b")})
        self.assertEqual(st.select(["Cargo.lock"], model, {}, lock=set())[0], {})
        self.assertEqual(st.select(["Cargo.lock", "crates/a/Cargo.toml"], model, {}, lock={"a"})[0], st.ALL)


WORKFLOW = """name: CI
on:
  pull_request:
env:
  T: "1"
jobs:
  clippy:
    steps:
      - run: clippy
  unit-tests:
    steps:
      - run: unit
  min-toolchain:
    steps:
      - run: check
  studio-web:
    steps:
      - run: studio
"""
TREE = {
    "crates/rcfd-cli/Cargo.toml": '[package]\nname = "rcfd-cli"\n[dependencies]\nrcfd-low.workspace = true\n',
    "crates/rcfd-cli/src/lib.rs": 'pub const PAGE: &str = include_str!("../../../docs/page.md");\nconst W: &str = "docs";\n',
    "crates/rcfd-cli/tests/t.rs": 'let a = "data/used.txt";\n',
    "crates/rcfd-low/Cargo.toml": '[package]\nname = "rcfd-low"\n',
    "crates/rcfd-low/src/lib.rs": "// low\n",
    "crates/apart/Cargo.toml": '[package]\nname = "apart"\n',
    "crates/apart/src/lib.rs": "// apart\n",
    "crates/apart/tests/t.rs": 'let d = "tests/data/d.txt";\n',
    "crates/apart/tests/data/d.txt": "1\n",
    "apps/studio-web/src/x.ts": "// x\n",
    "apps/studio-web/tests/unit/x.spec.ts": "read(repo, 'docs', 'coverage.md'); read(repo, 'docs')\n",
    "cases/a.toml": "x = 1\n", "docs/page.md": "p\n", "docs/coverage.md": "c\n", "docs/other.md": "o\n", "data/used.txt": "u\n",
    "scripts/x.py": "# x\n", ".cargo/config.toml": "# c\n", cs.CI: WORKFLOW, cs.OWN: "# own\n",
}


class Scope(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.tmp.cleanup)
        cls.root = cls.tmp.name
        cls.git("init", "-q")
        for p, t in TREE.items():
            cls.put(p, t)
        cls.git("add", "-A")
        cls.git("commit", "-qm", "base")
        cls.base = cls.git("rev-parse", "HEAD")

    @classmethod
    def git(cls, *a):
        return subprocess.run(["git", "-C", cls.root, "-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "core.autocrlf=false",
                               *a], check=True, capture_output=True, text=True).stdout.strip()

    @classmethod
    def put(cls, path, text):
        full = os.path.join(cls.root, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)

    def jobs(self, **changes):
        """The jobs that a commit with `changes` ({path: text, or None to delete}) on the base starts."""
        self.git("reset", "-q", "--hard", self.base)
        for p, t in changes.items():
            if t is None:
                os.remove(os.path.join(self.root, p))
            else:
                self.put(p, t)
        self.git("add", "-A")
        self.git("commit", "-qm", "change")
        with contextlib.redirect_stderr(io.StringIO()):
            return {j for j, why in cs.scope(self.root, self.base, "HEAD", cs.JOBS, ({}, {})).items() if why}

    def test_s1_what_each_kind_of_file_starts(self):
        rust, studio, every = set(cs.RUST), {cs.STUDIO}, set(cs.JOBS)
        for f, want in (
                ("crates/rcfd-low/src/lib.rs", every),  # the engine depends on it
                ("crates/apart/src/lib.rs", rust),
                ("crates/apart/tests/t.rs", rust),
                ("crates/apart/tests/data/d.txt", set()),
                ("apps/studio-web/src/x.ts", studio),
                ("docs/page.md", {"unit-tests", cs.STUDIO}),  # compiled into the engine
                ("docs/coverage.md", studio),
                ("docs/other.md", set()),
                ("scripts/x.py", set()),
                (".cargo/config.toml", every), ("crates/apart/Cargo.toml", every),
                (cs.OWN, every)):
            self.assertEqual(self.jobs(**{f: TREE[f] + "\n"}), want, f)
        self.assertIn(cs.STUDIO, self.jobs(**{"cases/a.toml": "x = 2\n"}))
        self.assertEqual(self.jobs(**{"data/used.txt": None}), rust)  # deleted, and a Rust test names it
        self.assertEqual(self.jobs(**{"docs/other.md": None}), set())

    def test_s1_the_text_of_the_workflow(self):
        for old, new, want in (("run: clippy", "run: clippy -v", {"clippy"}), ("run: studio", "run: s", {cs.STUDIO}),
                               ('T: "1"', 'T: "2"', set(cs.JOBS)), ("jobs:\n", "# a comment\njobs:\n", set()),
                               ("      - run: unit\n", "      # why\n      - run: unit\n", set())):
            self.assertIn(old, WORKFLOW)
            text = WORKFLOW.replace(old, new)
            self.assertEqual({j for j in cs.JOBS if cs.workflow_changed(WORKFLOW, text, j)}, want, new)

    def test_s2_another_event_and_a_fault_run_the_job(self):
        def answer(*a):
            out = io.StringIO()
            with contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
                self.assertEqual(cs.main(["--root", self.root, *a]), 0)
            return out.getvalue()
        self.jobs(**{"docs/other.md": "changed\n"})
        for job in cs.JOBS:
            self.assertEqual(answer("--job", job, "--event", "pull_request", "--base", self.base), "run=false\n")
            self.assertEqual(answer("--job", job, "--event", "pull_request", "--base", "no-such-revision"), "run=true\n")
            for event in ("push", "workflow_dispatch", "schedule", ""):
                self.assertEqual(answer("--job", job, "--event", event, "--base", self.base), "run=true\n")


class Workflow(unittest.TestCase):
    def test_s3_every_step_after_the_scope_step_carries_the_condition(self):
        with open(CI, encoding="utf-8") as fh:
            jobs = cs.job_texts(fh.read())
        for job in cs.JOBS:
            steps = re.split(r"(?m)^(?=      - )", jobs[job].split("\n    steps:\n", 1)[1])[1:]
            self.assertIn("actions/checkout@", steps[0])
            self.assertIn("fetch-depth: 2", steps[0])
            self.assertIn("id: scope", steps[1])
            self.assertIn(f'python scripts/ci_scope.py --job {job} >> "$GITHUB_OUTPUT" || echo "run=true" >> "$GITHUB_OUTPUT"', steps[1])
            self.assertGreater(len(steps), 4)
            for s in steps[2:]:
                self.assertRegex(s, r"(?m)^(      - |        )if: .*steps\.scope\.outputs\.run != 'false'", (job, s))
        for job, text in jobs.items():
            self.assertNotRegex(text, r"(?m)^    if:", job)  # a skipped job would report success (ADR 1519, design)
        for name in ("fmt", "clippy (all targets, warnings are errors)", "unit tests, ${{ matrix.os }} (integration tests run only in the full gate)",
                     "type-checks with Rust 1.90 (README minimum; the Studio needs 1.95)", "dependency licences and sources (cargo deny)",
                     "gate and release script self-tests"):
            self.assertEqual(sum(f"\n    name: {name}\n" in t for t in jobs.values()), 1, name)


if __name__ == "__main__":
    unittest.main()
