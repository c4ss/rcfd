"""Self-test of the shards of a pull request's committed mutations, scripts/pr_check.py and pr-check.yml (ADR 1511, F-1401).
No cargo is started.

    python -m unittest scripts/test_pr_check_shards_f1401.py
"""
import collections
import contextlib
import fnmatch
import io
import json
import math
import os
import re
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pr_check as pc  # noqa: E402
import push_main as pm  # noqa: E402
import test_pr_check as base  # noqa: E402

ROOT = os.path.dirname(HERE)
# The 44 of the 633 tracked patches that the diff of batch 20 (f25b912a7..9f405c31f) did not select; it selected the other 589.
NOT_IN_BATCH_20 = """
apps/studio-web/tests/e2e/canvas-f*  apps/studio-web/tests/e2e/commands*  apps/studio-web/tests/e2e/packaged-solid-run-f1003*
apps/studio-web/tests/e2e/provenance-f828*  apps/studio-web/tests/e2e/reason-f273*  apps/studio-web/tests/e2e/run-bar-keyboard*
apps/studio-web/tests/e2e/workspace.spec*  apps/studio-web/tests/unit/f891*  apps/studio-web/tests/unit/installers-solid-run-f1003*
apps/studio-web/tests/unit/quiet-f*  apps/studio-web/tests/unit/run-leftovers*  apps/studio-web/tests/unit/service-quit*
crates/rcfd-particles/tests/breakup_momentum_f323*  crates/rcfd-reactor/tests/f054_one_step_methane*
crates/rcfd-reactor/tests/f129_flamelet_table_file*  scripts/test_apply_proposals.*  scripts/test_check_studio_artifacts.*
scripts/test_f1191_linux_classes.*  scripts/test_finer_selection.*  scripts/test_gate_attribute.f736.*  scripts/test_gate_keep_f858.*
scripts/test_gate_ledger.*  scripts/test_gate_render_order_f1243.*  scripts/test_limit_audit_inline.*  scripts/test_pr_check.mutation.patch
scripts/test_process_report.*  scripts/test_process_report_f1198.*  scripts/test_process_report_f1244.*
scripts/test_roadmap_milestones.*.mutation.patch  scripts/test_roadmap_proposals.*  scripts/test_wheel_lock_f1277.*
scripts/test_pr_check_shards_f1401*
""".split()


def binary(path):
    """(crate, test binary) a patch's command runs; the command itself where it names no binary."""
    with open(os.path.join(ROOT, path), encoding="utf-8") as f:
        cmd = pm.expect_fail(f.read())
    crate, test = re.search(r" -p (\S+)", cmd), re.search(r" --test (\S+)", cmd)
    return crate and crate[1], test[1] if test else cmd


class Split(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        every = sorted(pc.tracked_patches(ROOT))
        batch = [p for p in every if not any(fnmatch.fnmatchcase(p, n) for n in NOT_IN_BATCH_20)]
        cls.lists = {"every tracked patch": every, "batch 20": batch}
        cls.parts = {k: pc.split(ROOT, v) for k, v in cls.lists.items()}

    def test_each_patch_in_exactly_one_shard(self):
        for name, patches in self.lists.items():
            self.assertGreater(len(patches), 500, name)
            parts = self.parts[name]
            self.assertGreater(len(parts), 1, name)
            self.assertTrue(all(parts), name)
            self.assertEqual(sorted(p for part in parts for p in part), patches, name)

    def test_one_binary_stays_together(self):
        for name, parts in self.parts.items():
            where = collections.defaultdict(set)
            for k, part in enumerate(parts):
                for p in part:
                    where[binary(p)].add(k)
            self.assertEqual({b: s for b, s in where.items() if len(s) > 1}, {}, name)

    def test_the_command_tests_one_crate(self):
        """The groups are read from ` -p <crate>`; a command that names two would be counted as one."""
        for p in self.lists["every tracked patch"]:
            with open(os.path.join(ROOT, p), encoding="utf-8") as f:
                self.assertLessEqual(len(re.findall(r"\s-p\s", pm.expect_fail(f.read()))), 1, p)


class Plan(base.Repo):
    def studio_and_crates(self, n, crate="rcfd-api"):
        """n patches of `crate`, each with a test binary of its own, and one Studio patch."""
        out = [pc.STUDIO + "s.mutation.patch"]
        base.write(self.root, out[0], base.patch_text("scripts/tool.py", "cd apps/studio-web && npx x"))
        for i in range(n):
            out.append(f"crates/a/tests/n{i:04d}.mutation.patch")
            base.write(self.root, out[-1], base.patch_text("crates/a/src/lib.rs", f"cargo test -p {crate} --test n{i:04d}"))
        return out

    def test_count_follows_from_the_time(self):
        self.assertEqual(pc.split(self.root, []), [])
        patches = self.studio_and_crates(1000)
        self.assertEqual(len(pc.split(self.root, patches[:1])), 1)
        for n in (10, 72, 74, 200, 300):
            seconds = pc.STUDIO_SECONDS + n * pc.PATCH_SECONDS["rcfd-api"]
            parts = pc.split(self.root, patches[:n + 1])
            self.assertEqual(len(parts), math.ceil(seconds / pc.SHARD_SECONDS), n)
            self.assertLessEqual(max(map(len, parts)) * pc.PATCH_SECONDS["rcfd-api"], pc.SHARD_SECONDS + 100, n)
        self.assertEqual(len(pc.split(self.root, patches)), pc.MUTATION_SHARDS_MAX)

    def test_studio_only_where_a_studio_patch_runs(self):
        self.studio_and_crates(200)
        base.git(self.root, "add", "-A", "apps", "crates")
        base.git(self.root, "commit", "-q", "-m", "patches")
        head = base.git(self.root, "rev-parse", "HEAD").decode().strip()
        p = self.plan(self.selector("pass\n"), head)
        parts = pc.split(self.root, p["patches"].split())
        matrix = json.loads(p["mutation_shards"])
        self.assertEqual([(m["shard"], m["of"]) for m in matrix], [(k, len(parts)) for k in range(1, len(parts) + 1)])
        self.assertEqual([m["studio"] for m in matrix], [any(q.startswith("apps/studio-web/") for q in part) for part in parts])
        self.assertEqual({m["studio"] for m in matrix}, {True, False})

    def test_no_patch_gives_no_shard(self):
        p = self.plan(self.selector("pass\n"), self.base)
        self.assertEqual((p["patches"], p["patch_digest"], p["mutation_shards"]), ("", "", "[]"))

    def shard(self, head, shard, digest):
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = pc.main(["mutations", "--base", self.base, "--head", head, "--shard", shard, "--digest", digest, "--root", self.root,
                            "--selector", self.selector("pass\n"), "--metadata", self.meta])
        return code, out.getvalue(), err.getvalue()

    def test_a_shard_that_differs_from_the_plan_stops(self):
        # the changed file is a patch, so that it is selected and still applies
        head = self.change("scripts/test_tool.mutation.patch",
                           base.patch_text("scripts/tool.py", f"{base.PY} -c \"import sys; sys.exit('x = 2' in open('scripts/tool.py').read())\""))
        p = self.plan(self.selector("pass\n"), head)
        code, out, err = self.shard(head, "1/1", p["patch_digest"])
        self.assertEqual(code, 0, out + err)
        self.assertIn("pr_check: 1 of 1 mutations caught", out)
        for shard, digest in (("1/1", "0" * 16), ("1/1", ""), ("1/2", p["patch_digest"]), ("2/1", p["patch_digest"]),
                              ("0/1", p["patch_digest"])):
            code, out, err = self.shard(head, shard, digest)
            self.assertEqual((code, out), (2, ""), (shard, digest))
            self.assertIn("pr_check: ", err)


    def names(self, head, body, digest):
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = pc.main(["names", "--base", self.base, "--head", head, "--digest", digest, "--root", self.root,
                            "--selector", self.selector(body), "--metadata", self.meta])
        return code, out.getvalue(), err.getvalue()

    def test_names_are_the_plans(self):
        head = self.change("crates/b/src/lib.rs")
        body = "print('b/b'); print('b/c')\n"
        p = self.plan(self.selector(body), head)
        code, out, err = self.names(head, body, p["only_digest"])
        self.assertEqual((code, out.split()), (0, ["b/b", "b/c", pc.BASELINE]), err)
        code, out, err = self.names(head, "print('b/b')\n", p["only_digest"])
        self.assertEqual((code, out), (2, ""))
        self.assertIn("not the plan's", err)

    def test_shards_of_a_list(self):
        for n, want in ((1, 1), (500, 1), (501, 2), (1742, 4), (5000, 4)):
            self.assertEqual(pc.test_shards("list", ["x"] * n), list(range(1, want + 1)), n)
        self.assertEqual(pc.test_shards("all", []), [1, 2, 3, 4])


class Workflow(unittest.TestCase):
    def test_workflow_text(self):
        with open(base.WORKFLOW, encoding="utf-8") as f:
            text = f.read()
        plan = text.split("\n  plan:\n", 1)[1].split("\n  tests:\n", 1)[0]
        body = text.split("\n  mutations:\n", 1)[1].split("\n  required:\n", 1)[0]
        self.assertIn('grep -vE "^(only|patches)=" "$RUNNER_TEMP/plan.txt" >> "$GITHUB_OUTPUT"', plan)
        for line in ("if: needs.plan.outputs.patch_digest != ''", "fail-fast: false", "fetch-depth: 2",
                     "include: ${{ fromJSON(needs.plan.outputs.mutation_shards) }}",
                     'mutations --base HEAD^1 --head HEAD --shard "$SHARD" --digest "$DIGEST"'):
            self.assertIn(line, body)
        self.assertEqual(body.count("- if: matrix.studio\n"), 2)
        self.assertIn("PLAN_PATCHES: ${{ needs.plan.outputs.patch_digest }}", text)

    def test_no_list_in_a_variable(self):
        """Pull request 60: the list of 589 patches in PATCHES ended the step with exit 126 as it began."""
        with open(base.WORKFLOW, encoding="utf-8") as f:
            text = f.read()
        for name in ("only", "patches"):
            self.assertIsNone(re.search(rf"outputs\.{name}\b(?!_)", text), name)
        tests = text.split("\n  tests:\n", 1)[1].split("\n  mutations:\n", 1)[0]
        for part in ("fetch-depth: 2", 'names --base HEAD^1 --head HEAD --digest "$ONLY_DIGEST"', '--shard "$SHARD/$SHARDS"',
                     "SHARDS: ${{ strategy.job-total }}"):
            self.assertIn(part, tests)


if __name__ == "__main__":
    unittest.main()
