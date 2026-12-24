"""Tests of scripts/studio_counts.py (F-1245, ADR 1488): the counts of the Studio inventory after a merge.

    python scripts/test_studio_counts.py
"""
import contextlib
import io
import json
import os
import re
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import studio_counts as sc  # noqa: E402

FILES = (sc.INVENTORY, sc.PAGE)


def read(root):
    out = []
    for f in FILES:
        with open(os.path.join(root, f), encoding="utf-8", newline="") as h:
            out.append(h.read().replace("\r\n", "\n"))
    return out


def write(root, texts):
    for f, t in zip(FILES, texts):
        os.makedirs(os.path.dirname(os.path.join(root, f)), exist_ok=True)
        with open(os.path.join(root, f), "w", encoding="utf-8", newline="") as h:
            h.write(t)


def run(root, *args):
    with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
        return sc.main(["--root", root, *args])


def with_key(texts, name):
    """Both texts with the case key `name` at its place, counted."""
    row = f'    {{"id":"case:{name}","kind":"case_key","source":"settings.schema","type":"number"}},\n'
    after = next(m for m in re.finditer(r'^    \{"id":"case:([^"]*)"', texts[0], re.M) if m.group(1) > name)
    return list(sc.recount(texts[0][:after.start()] + row + texts[0][after.start():], texts[1]))


class Counts(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.root = d.name
        self.start = list(sc.recount(*read(os.path.join(HERE, ".."))))
        write(self.root, self.start)

    def git(self, *args):
        subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "core.autocrlf=false", *args],
                       cwd=self.root, check=True, capture_output=True)

    def test_c1_a_clean_merge_of_two_new_keys(self):
        self.git("init", "-q", "-b", "main")
        self.git("add", ".")
        self.git("commit", "-qm", "start")
        for branch, key in (("one", "turbulence.aaa"), ("two", "turbulence.variant_x")):
            self.git("checkout", "-q", "-b", branch, "main")
            write(self.root, with_key(self.start, key))
            self.assertEqual(run(self.root), 0)
            self.git("commit", "-qam", branch)
        self.git("merge", "-q", "--no-edit", "one")  # a conflict would raise
        self.assertEqual(run(self.root), 1)
        self.assertEqual(run(self.root, "--write"), 0)
        self.assertEqual(run(self.root), 0)
        old, new = json.loads(self.start[0])["counts"], json.loads(read(self.root)[0])["counts"]
        self.assertEqual(new, {**old, "case_key": old["case_key"] + 2, "total": old["total"] + 2})
        n = self.start[0].count('"id":"case:turbulence.')  # counted here, not by the script
        self.assertIn(f"`turbulence` ({n + 2}),", read(self.root)[1])
        both = with_key(with_key(self.start, "turbulence.aaa"), "turbulence.variant_x")
        self.assertEqual(read(self.root), both)

    def test_every_number_is_corrected(self):
        head, rows = self.start[0].split('  "capabilities": [')
        a, counts = head.split('  "counts": {')
        zero = [a + '  "counts": {' + re.sub(r": \d+", ": 0", counts) + '  "capabilities": [' + rows,
                re.sub(r"\((\d+)\)", "(0)", re.sub(r"^(\| .* \| \**)\d+(\** \|)$", r"\g<1>0\2", self.start[1], flags=re.M))]
        write(self.root, zero)
        self.assertEqual(run(self.root), 1)
        self.assertEqual(read(self.root), zero, "the check writes nothing")
        self.assertEqual(run(self.root, "--write"), 0)
        self.assertEqual(read(self.root), self.start)

    def test_c3_refuses_what_it_cannot_correct(self):
        lines = self.start[0].split("\n")
        i = next(i for i, s in enumerate(lines) if '"case:' in s)
        repeated = "\n".join(lines[:i] + [lines[i]] + lines[i:])
        swapped = "\n".join(lines[:i] + [lines[i + 1], lines[i]] + lines[i + 2:])
        no_heading = self.start[1].replace("## Case schema keys (", "## Case keys (")
        for bad in ([repeated, self.start[1]], [swapped, self.start[1]], [self.start[0], no_heading]):
            write(self.root, bad)
            self.assertEqual(run(self.root, "--write"), 2)
            self.assertEqual(read(self.root), bad)

    def test_c4_the_repository(self):
        self.assertEqual(run(os.path.join(HERE, "..")), 0, "after a merge: python scripts/studio_counts.py --write")


if __name__ == "__main__":
    unittest.main()
