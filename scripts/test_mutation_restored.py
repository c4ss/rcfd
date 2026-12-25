"""A planted fault is taken out by putting the files back, not by `git apply -R`, which can take another place."""
import os
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import push_main as pm

SAME = ["call(", "    wall,", "    {},", "    out,", ")"]


def source(first, second):
    """Two calls that differ only in their third line, with other lines between them."""
    a, b = ([x.format(v) for x in SAME] for v in (first, second))
    return "\n".join(["head"] * 5 + a + ["between"] * 50 + b) + "\n"


class Restored(unittest.TestCase):
    def tree(self, text, patch):
        d = tempfile.mkdtemp()
        subprocess.run(["git", "init", "-q", d], check=True)
        for name, data in (("a.rs", text), ("p.mutation.patch", patch)):
            with open(os.path.join(d, name), "w", encoding="utf-8", newline="\n") as fh:
                fh.write(data)
        return d

    def read(self, d, name="a.rs"):
        with open(os.path.join(d, name), encoding="utf-8", newline="") as fh:
            return fh.read()

    def test_the_place_that_reads_the_same_is_left_alone(self):
        text = source("None", "Some(v)")
        # the stated line is nearer to the first call, which already reads as the second does after the change
        patch = ("# expect-fail: test\n--- a/a.rs\n+++ b/a.rs\n@@ -8,3 +8,3 @@\n     wall,\n-    Some(v),\n+    None,\n     out,\n")
        d, seen = self.tree(text, patch), []

        def run(cmd, root):
            seen.append(self.read(d))
            return 1, 0.0, ""
        self.assertTrue(pm.verify_patch(d, "p.mutation.patch", run=run)[0])
        self.assertEqual(seen, [source("None", "None")])
        self.assertEqual(self.read(d), text)
        # what happened before: git takes the first call
        for a in ([], ["-R"]):
            subprocess.run(["git", "apply", *a, "p.mutation.patch"], cwd=d, check=True)
        self.assertEqual(self.read(d), source("Some(v)", "None"))

    def test_a_new_file_is_removed_and_a_deleted_one_is_back(self):
        patch = ("# expect-fail: test\n--- /dev/null\n+++ b/new.rs\n@@ -0,0 +1 @@\n+x\n--- a/a.rs\n+++ /dev/null\n@@ -1 +0,0 @@\n-y\n")
        d = self.tree("y\n", patch)

        def run(cmd, root):
            self.assertEqual((os.path.exists(os.path.join(d, "a.rs")), self.read(d, "new.rs")), (False, "x\n"))
            return 1, 0.0, ""
        self.assertTrue(pm.verify_patch(d, "p.mutation.patch", run=run)[0])
        self.assertEqual((self.read(d), os.path.exists(os.path.join(d, "new.rs"))), ("y\n", False))


if __name__ == "__main__":
    unittest.main()
