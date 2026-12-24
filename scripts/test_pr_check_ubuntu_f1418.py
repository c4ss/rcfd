"""Self-test: a committed mutation patch that a Windows runner cannot judge is verified on Ubuntu (ADR 1527, F-1418).
No cargo is started.

    python -m unittest scripts/test_pr_check_ubuntu_f1418.py
"""
import contextlib
import io
import json
import os
import sys
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pr_check as pc  # noqa: E402
import test_pr_check as base  # noqa: E402

ROOT = os.path.dirname(HERE)


class Split(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.every = sorted(pc.tracked_patches(ROOT))
        cls.listed = sorted(pc.UBUNTU_PATCHES)

    def test_u3_every_patch_once_and_the_listed_ones_on_ubuntu(self):
        parts, matrix = pc.split(ROOT, self.every), pc.shard_matrix(ROOT, self.every)
        self.assertEqual(sorted(p for part in parts for p in part), self.every)
        self.assertEqual(parts[-1], self.listed)
        self.assertEqual([m["os"] for m in matrix], ["windows-latest"] * (len(parts) - 1) + ["ubuntu-24.04"])
        self.assertEqual(pc.shard_part(ROOT, self.every, f"{len(parts)}/{len(parts)}", pc.digest(self.every)), self.listed)

    def test_u4_only_listed_patches_and_none_of_them(self):
        self.assertEqual(pc.split(ROOT, self.listed), [self.listed])
        self.assertEqual([(m["shard"], m["of"], m["os"]) for m in pc.shard_matrix(ROOT, self.listed)], [(1, 1, "ubuntu-24.04")])
        others = [p for p in self.every if p not in self.listed]
        self.assertEqual({m["os"] for m in pc.shard_matrix(ROOT, others)}, {"windows-latest"})

    def test_u5_every_names_them(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertEqual(pc.main(["every", "--root", ROOT]), 0)
        summary = [ln for ln in out.getvalue().splitlines() if ln.startswith("summary=")][0]
        self.assertTrue(summary.endswith("; on ubuntu-24.04: " + " ".join(self.listed)), summary)

    def test_u6_every_listed_path_is_tracked_and_has_a_reason(self):
        self.assertTrue(self.listed)
        self.assertEqual([p for p in self.listed if p not in self.every], [])
        self.assertTrue(all(r.strip() for r in pc.UBUNTU_PATCHES.values()))


class Plan(base.Repo):
    def test_u5_the_plan_names_them(self):
        path = "scripts/test_tool.mutation.patch"
        head = self.change(path, base.patch_text("scripts/tool.py", "x"))
        self.assertNotIn("ubuntu", self.plan(self.selector("pass\n"), head)["summary"])
        with mock.patch.dict(pc.UBUNTU_PATCHES, {path: "a test's"}):
            p = self.plan(self.selector("pass\n"), head)
        self.assertTrue(p["summary"].endswith("; on ubuntu-24.04: " + path), p["summary"])
        self.assertEqual([m["os"] for m in json.loads(p["mutation_shards"])], ["ubuntu-24.04"])


class Workflows(unittest.TestCase):
    def test_u7_workflow_text(self):
        text = {}
        for n in ("ci", "pr-check", "mutations-weekly"):
            with open(os.path.join(ROOT, ".github", "workflows", n + ".yml"), encoding="utf-8") as f:
                text[n] = f.read()
        switches = 'RCFD_TEST_ELECTRON_ARGS="--ignore-gpu-blocklist --enable-unsafe-webgpu"'
        sandbox = "sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0"
        for part in (switches, sandbox, "xvfb-run --auto-servernum"):
            self.assertIn(part, text["ci"])
        for n in ("pr-check", "mutations-weekly"):
            job = text[n].split("\n  mutations:\n", 1)[1].split("\n  required:\n", 1)[0]
            for part in ("runs-on: ${{ matrix.os }}", switches, sandbox, "display=(xvfb-run --auto-servernum)",
                         '"${display[@]}" python scripts/pr_check.py mutations '):
                self.assertIn(part, job, n)
            for path in pc.UBUNTU_PATCHES:
                self.assertNotIn(os.path.basename(path).split(".")[0], text[n], n)


if __name__ == "__main__":
    unittest.main()
