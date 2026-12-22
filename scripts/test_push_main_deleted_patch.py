"""A mutation patch that the merge deletes is not verified by scripts/push_main.py (found at the push of 2026-12-22)."""
import os
import subprocess
import tempfile
import unittest

import push_main as pm

GONE = "crates/a/tests/gone.mutation.patch"
NEW = "crates/a/tests/new.mutation.patch"


class DeletedPatch(unittest.TestCase):
    def test_merge_info_names_the_deleted_files_and_the_rest_are_kept(self):
        with tempfile.TemporaryDirectory() as d:
            def g(*a):
                subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false", *a],
                               cwd=d, check=True, stdout=subprocess.PIPE)

            os.makedirs(os.path.join(d, "crates/a/tests"))
            open(os.path.join(d, GONE), "w").write("# expect-fail: t\n")
            g("init", "-q", "-b", "main")
            g("add", "-A")
            g("commit", "-q", "-m", "first")
            g("checkout", "-q", "-b", "f001-work")
            os.remove(os.path.join(d, GONE))
            open(os.path.join(d, NEW), "w").write("# expect-fail: t2\nother\nlines\n")
            g("add", "-A")
            g("commit", "-q", "-m", "one patch out, one in")
            g("checkout", "-q", "main")
            g("merge", "-q", "--no-ff", "f001-work", "-m", "Merge branch 'f001-work'")
            info = pm.merge_info(d, "HEAD")
        self.assertIn(GONE, info["deleted"])
        self.assertNotIn(NEW, info["deleted"])
        self.assertEqual(pm.patch_paths([f for f in info["files"] if f not in info["deleted"]], []), [NEW])


if __name__ == "__main__":
    unittest.main()
