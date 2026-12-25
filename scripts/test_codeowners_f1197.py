"""Self-test of .github/CODEOWNERS (ADR 1512, F-1197): each pattern matches the files meant and no source file, and every
golden is owned.

    python -m unittest scripts/test_codeowners_f1197.py
"""
import os
import re
import subprocess
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OWNER = "@c4ss"
# what each pattern is meant to match; a folder (a `/` at the end) is all its files, with at least the number named here
FILES = {"/crates/rcfd-api/tests/baseline_hashes.rs", "/crates/rcfd-api/tests/case_hashes_w48u.rs",
         "/crates/rcfd-api/tests/w48v_case_hashes.rs", "/crates/rcfd-api/tests/w48ab_fingerprints.rs",
         "/crates/rcfd-fv/tests/overset_fingerprints_adr0748.rs", "/crates/rcfd-mcp/tests/golden_every_tool_f1001.rs",
         "/crates/rcfd-mcp/tests/start_run_golden_f1002.rs", "/.github/CODEOWNERS"}
FOLDERS = {"/crates/rcfd-api/tests/fixtures/": 2, "/crates/rcfd-mcp/tests/golden/": 4, "/crates/rcfd-mcp/tests/project_golden/": 1,
           "/docs/process/exceptions/": 1}
GOLDEN = re.compile(r"golden|baseline_hashes|case_hashes|fingerprints")


def rules():
    """[(pattern, [owners])] of the file, in order."""
    with open(os.path.join(ROOT, ".github", "CODEOWNERS"), encoding="utf-8") as fh:
        rows = [ln.split("#")[0].split() for ln in fh]
    return [(r[0], r[1:]) for r in rows if r]


def tracked():
    out = subprocess.run(["git", "-C", ROOT, "ls-files", "-z"], check=True, capture_output=True).stdout.decode("utf-8")
    return [p for p in out.split("\0") if p]


def matches(pattern, path):
    """GitHub's reading of the two forms used here: a path from the root, or a folder from the root with all below it."""
    p = pattern[1:]
    return path.startswith(p) if p.endswith("/") else path == p


class Owners(unittest.TestCase):
    def test_o1_each_pattern_matches_the_files_meant(self):
        got = rules()
        self.assertEqual(sorted(p for p, _ in got), sorted(FILES | set(FOLDERS)))
        files = tracked()
        for pattern, owners in got:
            self.assertEqual(owners, [OWNER], pattern)
            self.assertRegex(pattern, r"^/[A-Za-z0-9_./-]+$")  # no wildcard: matches() would not read it as GitHub does
            hits = [f for f in files if matches(pattern, f)]
            if pattern in FOLDERS:
                self.assertGreaterEqual(len(hits), FOLDERS[pattern], pattern)
            else:
                self.assertEqual(hits, [pattern[1:]])

    def test_o2_no_source_file_is_owned(self):
        owned = [f for f in tracked() if any(matches(p, f) for p, _ in rules())]
        self.assertGreater(len(owned), 15)
        self.assertEqual([f for f in owned if "/src/" in f or f.startswith(("scripts/", "apps/"))], [])
        self.assertEqual([f for f in owned if f.startswith("crates/") and "/tests/" not in f], [])

    def test_o3_every_golden_is_owned(self):
        golden = [f for f in tracked() if re.match(r"crates/[^/]+/tests/", f) and GOLDEN.search(f) and not f.endswith(".mutation.patch")]
        self.assertGreaterEqual(len(golden), 11)
        self.assertEqual([f for f in golden if not any(matches(p, f) for p, _ in rules())], [],
                         "a golden without an owner: add its path to .github/CODEOWNERS and to this test")


if __name__ == "__main__":
    unittest.main()
