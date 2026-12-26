"""ADR 1461, F-1371: scripts/fmt_check.py with the real rustfmt: a crate with 1000 test files, a badly formatted file in every
kind of target and module, and the same files as cargo's own list of targets.
Run: python -m unittest scripts/test_fmt_check_f1371.py -v"""
import contextlib
import io
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import fmt_check as fc  # noqa: E402
import run_root  # noqa: E402

WINDOWS_LIMIT = 32767
GOOD, BAD = "fn f() {}\n", "fn f( ) { }\n"


def rustfmt_runs():
    exe = shutil.which("rustfmt")  # a rustup proxy without the component is there and does not run
    return bool(exe) and subprocess.run([exe, "--version"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode == 0


@unittest.skipUnless(rustfmt_runs(), "rustfmt is not installed")
class RealRustfmt(unittest.TestCase):
    def setUp(self):
        self.root = tempfile.mkdtemp(prefix="f1371_")
        self.addCleanup(run_root.remove_tree, self.root)
        self.put("Cargo.toml", '[workspace.package]\nedition = "2021"\n')
        self.lines = []

    def put(self, rel, text):
        p = os.path.join(self.root, *rel.split("/"))
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "w", encoding="utf-8", newline="\n") as h:
            h.write(text)

    def check(self, crate):
        def run(cmd, cwd=None):
            self.lines.append(subprocess.list2cmdline(cmd))
            return subprocess.run(cmd, cwd=cwd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = fc.main([crate], root=self.root, run=run)
        return code, out.getvalue()

    def test_f1_a_crate_with_a_thousand_test_files(self):
        self.put("crates/big/src/lib.rs", GOOD)
        for i in range(1000):
            self.put(f"crates/big/tests/a_test_file_with_a_name_of_usual_length_{i:04d}.rs", GOOD)
        code, out = self.check("big")
        self.assertEqual(code, 0)
        self.assertIn("1001 target files in 26 batches", out)
        self.assertEqual(len(self.lines), 26)
        self.assertLess(max(map(len, self.lines)), WINDOWS_LIMIT)

    def test_f2_one_badly_formatted_file_anywhere_is_red(self):
        c = "crates/c/"
        files = {
            c + "build.rs": "", c + "src/lib.rs": "mod a;\n", c + "src/main.rs": "", c + "src/bin/x.rs": "",
            c + "src/bin/y/main.rs": "", c + "src/a.rs": "mod b;\n", c + "src/a/b.rs": "", c + "tests/t.rs": "mod common;\n",
            c + "tests/d/main.rs": "", c + "tests/common/mod.rs": "", c + "benches/n.rs": "", c + "examples/e.rs": "",
        }
        for p, head in files.items():
            self.put(p, head + GOOD)
        self.assertEqual(self.check("c")[0], 0)
        for p, head in files.items():
            self.put(p, head + BAD)
            self.assertEqual(self.check("c")[0], 1, p)
            self.put(p, head + GOOD)
        for i in range(84):
            self.put(c + f"tests/z{i:02d}.rs", GOOD)
        self.put(c + "tests/d/main.rs", GOOD)
        self.assertEqual(self.check("c")[0], 0)
        self.put(c + "tests/z00.rs", BAD)  # not in the last batch
        self.assertEqual(self.check("c")[0], 1)


@unittest.skipUnless(shutil.which("cargo"), "cargo is not installed")
class Targets(unittest.TestCase):
    def test_f3_the_files_are_the_targets_of_cargo(self):
        root = pathlib.Path(HERE).parent.resolve()
        r = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked"], cwd=root, stdout=subprocess.PIPE,
                           check=True)
        same = lambda p: os.path.normcase(os.path.realpath(p))  # noqa: E731
        packages = json.loads(r.stdout.decode("utf-8"))["packages"]
        self.assertGreater(len(packages), 1)
        for p in packages:
            want = {same(t["src_path"]) for t in p["targets"]}
            self.assertEqual({same(f) for f in fc.roots(root / "crates" / p["name"])}, want, p["name"])
            self.assertEqual({t["edition"] for t in p["targets"]}, {fc.edition(root)}, p["name"])


if __name__ == "__main__":
    unittest.main()
