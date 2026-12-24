"""Self-test of rules 1, 1b and 5 of scripts/select_tests.py (ADR 1519 D1, F-1407): a workflow file or a gate script selects
its readers and, when it drives the test run, the smoke list; what decides how everything is built still selects everything.

    python -m unittest scripts/test_select_tests_f1407.py
"""
import os
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pr_check as pc  # noqa: E402
import push_main as pm  # noqa: E402
import select_tests as st  # noqa: E402

ROOT = os.path.dirname(HERE)
DIRS = {c: {"dir": f"crates/{c}", "deps": []} for c in [*(c for c, _ in st.SMOKE), "z"]}
MODEL = {"crates": DIRS, "targets": [
    {"crate": c, "kind": "lib" if b == c.replace("-", "_") else "test", "target": b, "binary": b,
     "root": f"crates/{c}/src/lib.rs" if b == c.replace("-", "_") else f"crates/{c}/tests/{b}.rs"}
    for c, b in [*st.SMOKE, ("rcfd-core", "slow"), ("z", "z"), ("z", "zt")]]}
READER = {"crates/z/tests/zt.rs": st.digest('let w = "../../.github/workflows/gate.yml"; let d = ".github/dependabot.yml";\n', True)}
DRIVERS = ("scripts/gate_test.py", "scripts/gate_attribute.py", "scripts/gate_limits.tsv", "scripts/gate_limit_check.py",
           "scripts/gate_shards_check.py", "scripts/select_tests.py", "scripts/push_main.py", "scripts/adr_test_index.py", "scripts/pr_check.py",
           ".github/workflows/gate.yml", ".github/workflows/gate-weekly.yml", ".github/workflows/gate-linux.yml",
           ".github/workflows/pr-check.yml", ".github/workflows/mutations-weekly.yml")
OTHERS = (".github/workflows/ci.yml", ".github/workflows/release.yml", ".github/workflows/a-new-one.yml", ".github/dependabot.yml",
          ".github/PULL_REQUEST_TEMPLATE.md", "scripts/test_gate_test.py", "scripts/a_new_one.py")


def keys(files, srcs=None):
    sel = st.select(files, MODEL, srcs or {})[0]
    return sel if sel == st.ALL else set(sel)


class Rules(unittest.TestCase):
    def test_a1_a_driver_selects_the_smoke_list(self):
        self.assertGreaterEqual(len(st.SMOKE), 3)
        for f in DRIVERS:
            self.assertEqual(keys([f]), set(st.SMOKE), f)
            self.assertEqual(keys([f, "crates/z/src/lib.rs"]), set(st.SMOKE) | {("z", "z"), ("z", "zt")}, f)
        self.assertEqual(keys([".github/workflows/gate.yml"], READER), set(st.SMOKE) | {("z", "zt")})
        self.assertEqual(st.select(["scripts/pr_check.py"], MODEL, {})[0][st.SMOKE[0]], "scripts/pr_check.py drives the test run")

    def test_a1_another_file_selects_its_readers_only(self):
        for f in OTHERS:
            self.assertEqual(keys([f]), set(), f)
        self.assertEqual(keys([".github/dependabot.yml"], READER), {("z", "zt")})

    def test_a1_what_still_selects_everything(self):
        for f in ("rust-toolchain", "rust-toolchain.toml", ".cargo/config.toml", "Cargo.toml", "crates/z/Cargo.toml", "Cargo.lock",
                  "a-file-nobody-reads.txt", "some/folder/x.bin"):
            self.assertEqual(keys([f]), st.ALL, f)
            self.assertEqual(keys(["scripts/gate_test.py", f]), st.ALL, f)

    def test_a1_a_driver_adds_the_smoke_patch(self):
        patches = {pc.SMOKE_PATCH: "# expect-fail: cargo test -p rcfd-particles --test breakup_momentum_f323\n",
                   "crates/z/tests/zt.mutation.patch": "# expect-fail: cargo test -p z --test zt\n"}
        for f in DRIVERS:
            self.assertEqual(set(pc.select_patches([f], DIRS, patches, [])), {pc.SMOKE_PATCH}, f)
        for f in OTHERS:
            self.assertEqual(set(pc.select_patches([f], DIRS, patches, [])), set(), f)

    def test_a2_the_smoke_list_exists(self):
        for c, b in st.SMOKE:
            root = f"crates/{c}/src/lib.rs" if b == c.replace("-", "_") else f"crates/{c}/tests/{b}.rs"
            self.assertTrue(os.path.isfile(os.path.join(ROOT, root)), root)
        with open(os.path.join(ROOT, pc.SMOKE_PATCH), encoding="utf-8") as fh:
            text = fh.read()
        self.assertIn(tuple(pc.test_binary(text).split("/")), st.SMOKE)
        self.assertTrue(pm.expect_fail(text).startswith("cargo test "))
        for f in DRIVERS:
            self.assertTrue(os.path.isfile(os.path.join(ROOT, f)), f)


if __name__ == "__main__":
    unittest.main()
