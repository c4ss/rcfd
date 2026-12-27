"""Self-test of scripts/pr_check.py and .github/workflows/pr-check.yml (ADR 1168, F-1195): the selection with
baseline_hashes, a selector fault, the mutation patches selected and verified, the verdict and the workflow's text.
No cargo is started.

    python -m unittest scripts/test_pr_check.py
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pr_check as pc  # noqa: E402
import run_root  # noqa: E402

WORKFLOW = os.path.join(HERE, "..", ".github", "workflows", "pr-check.yml")
PY = sys.executable.replace("\\", "/")


def git(root, *args):
    return subprocess.run(["git", *args], cwd=root, check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout


def write(root, path, text):
    full = os.path.join(root, path)
    os.makedirs(os.path.dirname(full), exist_ok=True)
    with open(full, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


def patch_text(target, cmd, old="x = 1", new="x = 2"):
    return (f"# expect-fail: {cmd}\n"
            f"diff --git a/{target} b/{target}\n--- a/{target}\n+++ b/{target}\n@@ -1 +1 @@\n-{old}\n+{new}\n")


class Repo(unittest.TestCase):
    """A temporary repository: crates a and b (b depends on a), a script, and four patches."""

    def setUp(self):
        self.root = tempfile.mkdtemp(prefix="pr_check_")
        self.addCleanup(run_root.remove_tree, self.root)
        git(self.root, "init", "-q")
        git(self.root, "config", "user.email", "t@example.invalid")
        git(self.root, "config", "user.name", "t")
        git(self.root, "config", "core.autocrlf", "false")
        for c in ("a", "b"):
            write(self.root, f"crates/{c}/src/lib.rs", "x = 1\n")
        write(self.root, "scripts/tool.py", "x = 1\n")
        ok = f'{PY} -c "import sys; sys.exit(1)"'
        write(self.root, "crates/a/tests/t.mutation.patch", patch_text("crates/a/src/lib.rs", ok))
        write(self.root, "crates/b/tests/u.mutation.patch", patch_text("crates/a/src/lib.rs", ok))
        write(self.root, "crates/b/tests/v.mutation.patch", patch_text("crates/b/src/lib.rs", ok))
        write(self.root, "scripts/test_tool.mutation.patch", patch_text("scripts/tool.py", ok))
        meta = {"workspace_root": self.root, "packages": [
            {"name": c, "manifest_path": os.path.join(self.root, "crates", c, "Cargo.toml"), "targets": [],
             "dependencies": [{"name": "a", "path": "x"}] if c == "b" else []} for c in ("a", "b")]}
        self.meta = os.path.join(self.root, "meta.json")
        with open(self.meta, "w", encoding="utf-8") as f:
            json.dump(meta, f)
        git(self.root, "add", "-A")
        git(self.root, "commit", "-q", "-m", "base")
        self.base = git(self.root, "rev-parse", "HEAD").decode().strip()

    def change(self, path, text="x = 1\n# changed\n"):
        write(self.root, path, text)
        git(self.root, "commit", "-q", "-am", "change")
        return git(self.root, "rev-parse", "HEAD").decode().strip()

    def selector(self, body):
        path = os.path.join(self.root, "sel.py")
        with open(path, "w", encoding="utf-8") as f:
            f.write(body)
        return path

    def plan(self, selector, head, meta=None):
        return dict(pc.plan(self.root, self.base, head, selector, meta or self.meta))


class Selection(Repo):
    def test_selector_fault_selects_all(self):
        head = self.change("crates/b/src/lib.rs")
        for body in ("import sys; sys.exit(1)\n", "print('ALL'); print('a/t')\n"):
            p = self.plan(self.selector(body), head)
            self.assertEqual((p["mode"], p["shards"], p["only"]), ("all", "[1, 2, 3, 4]", ""), body)
            self.assertEqual(p["hooks"], "true")
        p = self.plan(os.path.join(self.root, "missing.py"), head)
        self.assertEqual(p["mode"], "all")

    def test_baseline_hashes_joins_every_selection(self):
        head = self.change("crates/b/src/lib.rs")
        p = self.plan(self.selector("print('b/b')\n"), head)
        self.assertEqual((p["mode"], p["only"], p["shards"], p["hooks"]), ("list", "b/b " + pc.BASELINE, "[1]", "false"))
        p = self.plan(self.selector(f"print('{pc.BASELINE}'); print('{pc.HOOKS}')\n"), head)
        self.assertEqual((p["only"], p["hooks"]), (f"{pc.BASELINE} {pc.HOOKS}", "true"))
        self.assertEqual(self.plan(self.selector("print('ALL')\n"), head)["mode"], "all")

    def test_empty_selection_builds_nothing(self):
        head = self.change("scripts/tool.py")
        p = self.plan(self.selector("pass\n"), head)
        self.assertEqual((p["mode"], p["only"]), ("none", ""))
        self.assertEqual(p["patches"], "scripts/test_tool.mutation.patch")


class Patches(Repo):
    def test_patch_selection(self):
        crates = {"a": {"dir": "crates/a", "deps": []}, "b": {"dir": "crates/b", "deps": ["a"]}}
        patches = pc.tracked_patches(self.root)
        # (b) under the touched crate a, (c) b's patch u patching a's file; (e) b's v patches b's unchanged file
        self.assertEqual(pc.select_patches(["crates/a/src/lib.rs"], crates, patches),
                         ["crates/a/tests/t.mutation.patch", "crates/b/tests/u.mutation.patch"])
        # (a) a patch in the diff
        self.assertEqual(pc.select_patches(["crates/b/tests/v.mutation.patch"], crates, patches),
                         ["crates/b/tests/u.mutation.patch", "crates/b/tests/v.mutation.patch"])
        # (d) a script patch patching a changed script; nothing else
        self.assertEqual(pc.select_patches(["scripts/tool.py", "docs/x.md"], crates, patches), ["scripts/test_tool.mutation.patch"])
        self.assertEqual(pc.select_patches(["docs/x.md"], crates, patches), [])

    def test_patch_fault_selects_every_patch(self):
        head = self.change("scripts/tool.py")
        p = self.plan(self.selector("pass\n"), head, meta=os.path.join(self.root, "no-such-metadata.json"))
        self.assertEqual(p["patches"].split(), sorted(pc.tracked_patches(self.root)))


class Mutations(Repo):
    def run_one(self, cmd, target="scripts/tool.py", old="x = 1"):
        write(self.root, "m.mutation.patch", patch_text(target, cmd, old=old))
        code = pc.mutations(self.root, ["m.mutation.patch"])
        os.remove(os.path.join(self.root, "m.mutation.patch"))
        self.assertEqual(git(self.root, "status", "--porcelain").decode().strip(), "")
        return code

    def test_mutations_red_when_uncaught(self):
        self.assertEqual(self.run_one(f'{PY} -c "pass"'), 1)

    def test_mutations_green_when_caught(self):
        # the command reads the mutated file, so it fails only with the patch applied
        cmd = f"{PY} -c \"import sys; sys.exit('x = 2' in open('scripts/tool.py').read())\""
        self.assertEqual(self.run_one(cmd), 0)

    def test_mutations_red_when_patch_does_not_apply(self):
        self.assertEqual(self.run_one(f'{PY} -c "import sys; sys.exit(1)"', old="y = 7"), 1)


class Verdict(unittest.TestCase):
    def needs(self, plan="success", tests="success", mutations="success"):
        return {"plan": {"result": plan}, "tests": {"result": tests}, "mutations": {"result": mutations}}

    def test_verdict(self):
        green = [("list", "p", self.needs()), ("all", "", self.needs(mutations="skipped")),
                 ("none", "", self.needs(tests="skipped", mutations="skipped")), ("none", "p", self.needs(tests="skipped"))]
        red = [("list", "p", self.needs(tests="failure")), ("list", "p", self.needs(mutations="failure")),
               ("all", "p", self.needs(tests="cancelled")), ("list", "", self.needs(plan="failure", tests="skipped")),
               ("list", "", self.needs(tests="skipped")), ("all", "", self.needs(tests="skipped")),
               ("list", "p", self.needs(mutations="skipped")), ("none", "", {})]
        for mode, patches, needs in green:
            self.assertTrue(pc.verdict(mode, patches, needs)[0], (mode, patches, needs))
        for mode, patches, needs in red:
            self.assertFalse(pc.verdict(mode, patches, needs)[0], (mode, patches, needs))


class Workflow(unittest.TestCase):
    def test_workflow_text(self):
        with open(WORKFLOW, encoding="utf-8") as f:
            text = f.read()
        on = text.split("\non:\n", 1)[1].split("\npermissions:", 1)[0]
        self.assertIn("pull_request:", on)
        for word in ("schedule", "push:", "workflow_dispatch", "pull_request_target"):
            self.assertNotIn(word, on)
        self.assertIn("\npermissions:\n  contents: read\n", text)
        jobs = text.split("\njobs:\n", 1)[1]
        req = jobs.split("\n  required:\n", 1)[1]
        self.assertIn("name: required check", req)
        self.assertIn("needs: [plan, tests, mutations]", req)
        self.assertIn("if: always()", req)
        for job, system in (("tests", "windows-latest"), ("mutations", "${{ matrix.os }}")):
            body = jobs.split(f"\n  {job}:\n", 1)[1].split("\n  required:\n", 1)[0].split("\n  mutations:\n", 1)[0]
            self.assertIn(f"runs-on: {system}", body, job)
        self.assertIn("--base HEAD^1 --head HEAD", jobs)
        self.assertIn("fetch-depth: 2", jobs.split("\n  plan:\n", 1)[1].split("\n  tests:\n", 1)[0])

    def test_summary_step_cannot_fail_the_job(self):
        """Run 49915694901: the summary step failed shards 2 to 4, whose tests all passed, because `cat` of the missing
        test_hooks.log fails under the runner's `bash -eo pipefail` (ADR 1168 addendum 2)."""
        bash = shutil.which("bash")
        if not bash:
            self.skipTest("no bash")
        with open(WORKFLOW, encoding="utf-8") as f:
            text = f.read()
        step = text.split("      - name: summary\n", 1)[1].split("        run: |\n", 1)[1].split("\n      - ", 1)[0]
        script = "\n".join(ln[10:] for ln in step.splitlines()) + "\n"
        with tempfile.TemporaryDirectory() as d:
            os.makedirs(os.path.join(d, "pr-out"))
            write(d, "pr-out/test.log", "test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured\n")
            write(d, "run.sh", script)
            env = dict(os.environ, GITHUB_STEP_SUMMARY=os.path.join(d, "summary.md"), MODE="all", SHARD="2", GITHUB_SHA="x")
            r = subprocess.run([bash, "--noprofile", "--norc", "-eo", "pipefail", "run.sh"], cwd=d, env=env,
                               stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            self.assertEqual(r.returncode, 0, r.stdout)
            with open(os.path.join(d, "summary.md"), encoding="utf-8") as f:
                self.assertIn("3 passed, 0 failed, 1 ignored", f.read())


if __name__ == "__main__":
    unittest.main()
