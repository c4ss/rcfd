"""ADR 1638 (F-1533): section v of the process report, new uses of the mesh builders against the merge base with main.

    python scripts/test_process_report_f1533.py
"""
import os
import subprocess
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import process_report as pr  # noqa: E402
import test_process_report as base  # noqa: E402  (its small repository; its own tests are not collected here)

FAN = 'const CASE: &str = "[mesh]\\ngenerator = \\"axial_fan_sector\\"\\n";\n'
OLD = "crates/a/tests/fan.rs"
LIST = f"{pr.EXC_DIR}/{pr.BUILDER_LIST}.txt"


class Uses(base.Repo):
    def setUp(self):
        super().setUp()
        self.put(OLD, "// ADR 0002: a fan.\n" + FAN + "fn a() {}\nfn b() {}\nfn c() {}\n")
        self.put("cases/old.toml", '[mesh]\ngenerator = "box_2d"\nnx = 4\n')
        self.git_init()
        self.git("branch", "-M", "main")
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")
        self.git("checkout", "-q", "-b", "work")

    def git(self, *args):
        r = subprocess.run(["git", "-C", self.root, "-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false",
                            "-c", "core.autocrlf=false", *args], capture_output=True, text=True, encoding="utf-8")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)

    def commit(self, text):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", text)

    def found(self):
        """{"<file>: <builder>"} of the new uses that fail."""
        return {f.split("builder, ")[1].split(" (")[0] for f in pr.sec_v(self.root)[1]}

    def test_b1_new_uses_in_tests_are_named(self):
        self.put("crates/a/tests/new.rs", "// ADR 0002\n" + FAN)
        self.put(OLD, pr.read(self.root, OLD) + FAN)
        self.put("crates/a/src/x.rs", "fn valve_axisym() {}\n#[cfg(test)]\nmod tests {\n    use b::sweep::pipe_mesh;\n}\n")
        self.put("python/tests/t.py", 'c = {"mesh.fan.n_up": 3}\n')
        want = {"crates/a/tests/new.rs: axial_fan_sector", f"{OLD}: axial_fan_sector", "crates/a/src/x.rs: pipe_mesh", "python/tests/t.py: mesh.fan"}
        self.assertEqual(self.found(), want)  # before the commit
        self.commit("uses")
        self.assertEqual(self.found(), want)
        code, out = self.run_main("--check")
        self.assertEqual(code, 1)
        self.assertIn(f"{OLD}: axial_fan_sector (1 at the merge base, 2 now)", out)

    def test_b2_no_rise(self):
        text = pr.read(self.root, OLD)
        for what, rel, new in (("a changed line", OLD, text.replace("[mesh]", "[mesh] ")), ("removed", OLD, text.replace(FAN, "")),
                               ("renamed", "crates/a/tests/other.rs", text)):
            with self.subTest(what):
                os.remove(os.path.join(self.root, OLD))
                self.put(rel, new)
                self.commit(what)
                self.assertEqual(self.found(), set())
                self.git("reset", "-q", "--hard", "origin/main")

    def test_b3_what_is_not_counted(self):
        self.put("crates/a/tests/box.rs", '// ADR 0002: not the axial_fan_sector\nconst C: &str = "generator = \\"box_2d\\"";\nfn f() { cylinder_ogrid(); annulus_3d(); }\n')
        self.put("crates/a/tests/golden/list.json", '["axial_fan_sector"]\n')
        self.put("crates/a/tests/fan.mutation.patch", FAN)
        self.put("crates/a/src/build.rs", "pub fn build_cgrid_mesh() { fan_mesh::node(); }\n")
        self.put("docs/x.toml", 'generator = "axial_fan_sector"\n')
        self.put("cases/runs/r-1/case.toml", 'generator = "axial_fan_sector"\n')
        self.commit("allowed")
        self.assertEqual(self.found(), set())

    def test_b4_shipped_cases(self):
        self.put("cases/new.toml", '[mesh]\ngenerator = "box_2d"\n')
        self.put("example-projects/p/cases/default.toml", "[mesh]\nnx = 8\n")
        self.put("cases/c/case.json", '{"mesh": {"generator": "channel"}}\n')
        self.put("crates/rcfd-workspace/src/templates.rs", 'pub const T: &str = r#"[mesh]\ngenerator = "cavity_2d"\n"#;\n')
        self.put("cases/file.toml", '[mesh]\nsource = "file"\nfile = "a.msh"\n# generator = "box_2d"\n')
        self.put("cases/old.toml", '[mesh]\ngenerator = "box_3d"\nnx = 5\n')
        self.commit("cases")
        self.assertEqual(self.found(), {f"{p}: mesh.generator" for p in ("cases/new.toml", "example-projects/p/cases/default.toml",
                                                                        "cases/c/case.json", "crates/rcfd-workspace/src/templates.rs")})

    def test_b5_the_list(self):
        self.put("crates/a/tests/new.rs", "// ADR 0002\n" + FAN)
        key = "crates/a/tests/new.rs: axial_fan_sector"
        self.put(LIST, f"# why\n{key} | F-003 | the last comparison before the fan goes\n{OLD}: axial_fan_sector | F-003 | old\n")
        rep, fail = pr.sec_v(self.root)
        self.assertEqual(fail, [])
        self.assertTrue(any("(F-003): " + key in r for r in rep), rep)
        self.assertEqual([r for r in rep if "no longer needed" in r and OLD in r], rep[-1:])
        for bad in (key, f"{key} | F-003 |", f"{key} | | a reason"):
            with self.subTest(bad):
                self.put(LIST, bad + "\n")
                fail = pr.sec_v(self.root)[1]
                self.assertEqual(len(fail), 2, fail)  # the line, and the use that it does not allow
                self.assertIn(LIST.rsplit("/", 1)[1], fail[0])

    def test_b6_a_use_that_main_added_is_not_charged(self):
        self.put("crates/a/tests/box.rs", "// ADR 0002\n")
        self.commit("work")
        self.git("checkout", "-q", "main")
        self.put("crates/a/tests/new.rs", "// ADR 0002\n" + FAN)
        self.commit("a use on main")
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")
        self.assertEqual(self.found(), set())
        self.git("checkout", "-q", "work")
        self.assertEqual(self.found(), set())  # the branch, behind main
        self.git("checkout", "-q", "--detach", "main")
        self.git("merge", "-q", "--no-ff", "--no-edit", "work")
        self.assertEqual(self.found(), set())  # the merge commit of a pull request

    def test_b7_without_a_base(self):
        self.put("crates/a/tests/new.rs", FAN)
        self.git("update-ref", "-d", "refs/remotes/origin/main")
        rep, fail = pr.sec_v(self.root)
        self.assertEqual((len(rep), fail), (1, []))
        self.assertIn("not compared", rep[0])

    @unittest.skipUnless(os.environ.get("GITHUB_EVENT_NAME") == "pull_request", "in a pull request on GitHub")
    def test_b7_a_pull_request_is_compared(self):
        self.assertIsNotNone(pr.builder_base(pr.ROOT), "the checkout has no origin/main: section v compares nothing")


if __name__ == "__main__":
    unittest.main()
