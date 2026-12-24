"""Self-test of two rules of scripts/pr_check.py (ADR 1517, F-1405): a mutation patch chosen only by its crate runs only
if its test binary is selected, and the weekly workflow runs every tracked patch. No cargo is started.

    python -m unittest scripts/test_pr_check_binary_f1405.py
"""
import contextlib
import glob
import io
import json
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

ROOT = os.path.dirname(HERE)
CRATES = {"a": {"dir": "crates/a", "deps": []}, "b-c": {"dir": "crates/b-c", "deps": ["a"]}}


def patch(cmd, target):
    return f"# expect-fail: {cmd}\ndiff --git a/{target} b/{target}\n--- a/{target}\n+++ b/{target}\n@@ -1 +1 @@\n-x\n+y\n"


TEST = "crates/a/tests/t-one.mutation.patch"
LIB = "crates/b-c/tests/unit.mutation.patch"
SCRIPT = "crates/a/tests/script.mutation.patch"
PATCHES = {TEST: patch("cargo test -p a --test t-one", "crates/a/src/lib.rs"),
           LIB: patch("cargo test --release -p b-c --lib some::name", "crates/b-c/src/lib.rs"),
           SCRIPT: patch("python scripts/test_x.py", "scripts/x.py")}


def chosen(files, names):
    return set(pc.select_patches(files, CRATES, PATCHES, names))


def metadata(crates):
    """`cargo metadata`, as far as select_tests reads it, for `crates`."""
    return {"workspace_root": "/w", "workspace_members": list(crates), "packages": [
        {"id": c, "name": c, "manifest_path": f"/w/{i['dir']}/Cargo.toml", "dependencies": [], "targets": [
            {"name": c, "kind": ["lib"], "src_path": f"/w/{i['dir']}/src/lib.rs"}]} for c, i in crates.items()]}


class Selection(unittest.TestCase):
    def test_by_the_crate_only_with_its_binary(self):
        self.assertEqual(chosen(["crates/a/tests/other.rs"], ["a/t_one"]), {TEST, SCRIPT})
        self.assertEqual(chosen(["crates/a/tests/other.rs"], ["a/other"]), {SCRIPT})
        self.assertEqual(chosen(["crates/b-c/tests/other.rs"], ["b-c/b_c"]), {LIB})
        self.assertEqual(chosen(["crates/b-c/tests/other.rs"], ["b-c/other"]), set())
        self.assertEqual(chosen(["docs/x.md"], ["a/t_one", "b-c/b_c"]), set())  # its binary alone chooses no patch

    def test_in_the_diff_or_patching_a_changed_file_always(self):
        self.assertEqual(chosen([TEST], []), {TEST, SCRIPT})
        self.assertEqual(chosen(["crates/a/src/lib.rs"], []), {TEST, SCRIPT})
        self.assertEqual(chosen(["scripts/x.py"], []), {SCRIPT})

    def test_no_binary_in_the_command_runs_as_before(self):
        self.assertIsNone(pc.test_binary(PATCHES[SCRIPT]))
        self.assertIsNone(pc.test_binary(patch("cargo test -p a", "x")))
        self.assertIsNone(pc.test_binary("no command\n"))
        self.assertEqual([pc.test_binary(PATCHES[p]) for p in (TEST, LIB)], ["a/t_one", "b-c/b_c"])
        self.assertIn(SCRIPT, chosen(["crates/a/tests/other.rs"], []))

    def test_never_more_than_before(self):
        patches = pc.tracked_patches(ROOT)
        crates = {d: {"dir": f"crates/{d}", "deps": []} for d in {p.split("/")[1] for p in patches if p.startswith("crates/")}}
        every = {b for b in map(pc.test_binary, patches.values()) if b}
        self.assertGreater(len(every), 100)
        fewer = 0
        for c in crates:
            files = [f"crates/{c}/tests/a_new_test_f1405.rs"]
            old = pc.select_patches(files, crates, patches)
            self.assertTrue(old, c)
            self.assertEqual(pc.select_patches(files, crates, patches, every), old, c)
            for names in (set(), {sorted(every)[0]}):
                new = pc.select_patches(files, crates, patches, names)
                self.assertLessEqual(set(new), set(old), c)
                fewer += len(old) - len(new)
        self.assertGreater(fewer, 100)


class Plan(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = tmp.name

        def git(*a):
            return subprocess.run(["git", "-C", self.root, "-c", "user.name=t", "-c", "user.email=t@example.invalid", *a],
                                  check=True, capture_output=True, text=True).stdout.strip()
        self.write("crates/a/tests/other.rs", "// 1\n")
        for p, text in PATCHES.items():
            self.write(p, text)
        git("init", "-q")
        git("add", "-A")
        git("commit", "-qm", "base")
        self.base = git("rev-parse", "HEAD")
        self.write("crates/a/tests/other.rs", "// 2\n")
        git("commit", "-qam", "change")
        self.head = git("rev-parse", "HEAD")
        self.meta = os.path.join(self.root, "meta.json")
        self.write("meta.json", json.dumps(metadata(CRATES)))

    def write(self, path, text):
        full = os.path.join(self.root, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)

    def plan(self, code):
        self.write("selector.py", code)
        out = dict(pc.plan(self.root, self.base, self.head, os.path.join(self.root, "selector.py"), self.meta))
        return out["mode"], set(out["patches"].split())

    def test_mode_all_and_a_fault_run_all(self):
        old = {TEST, SCRIPT}
        self.assertEqual(self.plan("print('ALL')"), ("all", old))
        self.assertEqual(self.plan("raise SystemExit('fault')"), ("all", old))
        self.assertEqual(self.plan("print('a/t_one')"), ("list", old))
        self.assertEqual(self.plan("print('a/other')"), ("list", {SCRIPT}))


class Weekly(unittest.TestCase):
    def test_weekly_workflow(self):
        text = {}
        for p in glob.glob(os.path.join(ROOT, ".github", "workflows", "*.yml")):
            with open(p, encoding="utf-8") as fh:
                text[os.path.basename(p)] = fh.read()
        own = text.pop("mutations-weekly.yml")

        def crons(t):
            return [c.split() for c in re.findall(r'^\s*- cron: "([^"]+)"', t, re.M)]
        (minute, hour, *_, day), = crons(own)
        self.assertEqual((minute, day), ("0", "6"))
        others = [c for t in text.values() for c in crons(t)]
        self.assertGreaterEqual(len(others), 4)
        for c in others:
            if c[4] in ("*", day):  # the same day: over six hours apart, a job's longest time
                self.assertGreater(abs(int(c[1]) - int(hour)), 6, c)
        self.assertIn("pr_check.py every", own)
        self.assertIn('pr_check.py mutations --every --shard "$SHARD" --digest "$DIGEST"', own)
        self.assertIn("${{ fromJSON(needs.plan.outputs.mutation_shards) }}", own)
        self.assertIn("fail-fast: false", own)
        self.assertIn("::error::mutation patches not caught: ", own)
        self.assertIn("permissions:\n  contents: read\n", own)
        self.assertNotIn("outputs.patches", own)
        self.assertNotIn("pull_request", own)

    def test_the_mutation_jobs_have_pyyaml(self):
        text = {}
        for n in ("ci", "pr-check", "mutations-weekly"):
            with open(os.path.join(ROOT, ".github", "workflows", n + ".yml"), encoding="utf-8") as fh:
                text[n] = fh.read()
        step = re.search(r"python -m pip install pyyaml==[0-9.]+", text["ci"])[0]
        for n in ("pr-check", "mutations-weekly"):
            job = text[n].split("\n  mutations:\n", 1)[1]
            self.assertIn(step + "\n", job.split("pr_check.py mutations", 1)[0], n)

    def test_every_patch_weekly(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertEqual(pc.main(["every", "--root", ROOT]), 0)
        got = dict(ln.split("=", 1) for ln in out.getvalue().splitlines())
        tracked = sorted(pc.tracked_patches(ROOT))
        self.assertGreater(len(tracked), 500)
        parts = [pc.shard_part(ROOT, tracked, f"{m['shard']}/{m['of']}", got["patch_digest"]) for m in json.loads(got["mutation_shards"])]
        self.assertEqual(sorted(p for part in parts for p in part), tracked)

        # one part, with a patch that is not caught
        bad = parts[0][0]
        out = io.StringIO()
        with mock.patch.object(pc.pm, "verify_patch", lambda root, p, *a, **k: (p != bad, "")), contextlib.redirect_stdout(out):
            code = pc.main(["mutations", "--root", ROOT, "--every", "--shard", f"1/{len(parts)}", "--digest", got["patch_digest"]])
        self.assertEqual(code, 1)
        last = [ln for ln in out.getvalue().splitlines() if ln.startswith("pr_check: ") and "mutations caught; not: " in ln]
        self.assertEqual(len(last), 1)
        self.assertIn(bad, last[0])


if __name__ == "__main__":
    unittest.main()
