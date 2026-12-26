"""ADR 1373 P1 (F-992): check_studio_artifacts.py finds a planted token, person or environment in what the studio-web job
would upload, wherever it stands, never prints it, and passes a clean folder.
Run from the workspace root: python -m unittest scripts/test_check_studio_artifacts.py -v"""
import base64
import contextlib
import io
import json
import os
import shutil
import sys
import tempfile
import unittest
import urllib.parse
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import check_studio_artifacts as c  # noqa: E402
import run_root  # noqa: E402

TOKEN = 'pl@nted/"value"+for the check=1'
ENV = {"SOME_TOKEN": TOKEN, "RUNNER_TRACKING_ID": "github_0f0f0f0f-1111", "PATH": "/usr/bin", "EMPTY_SECRET": ""}
PEOPLE = {"Ada Example", "ada@example.org"}
CLEAN = b'{"title": "a page", "url": "file:///D:/a/rcfd/x.html", "tmp": "C:\\\\Users\\\\RUNNER~1\\\\AppData", "home": "/home/runner/work"}'


def zipped(name, data):
    b = io.BytesIO()
    with zipfile.ZipFile(b, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("0-trace.trace", CLEAN)
        z.writestr(name, data)
    return b.getvalue()


class Check(unittest.TestCase):
    def run_on(self, name, data):
        d = tempfile.mkdtemp(prefix="f992_")
        self.addCleanup(run_root.remove_tree, d)
        os.makedirs(os.path.join(d, "test-results/a-test"))
        for n, x in (("clean.json", CLEAN), (name, data)):
            with open(os.path.join(d, "test-results/a-test", n), "wb") as f:
                f.write(x)
        # the temporary folder's own path is not what is under test: read by relative paths
        old, out = os.getcwd(), io.StringIO()
        os.chdir(d)
        try:
            with contextlib.redirect_stdout(out):
                code = c.main(["test-results", "not-there"], ENV, PEOPLE)
        finally:
            os.chdir(old)
        return code, out.getvalue()

    def finds(self, data, kind, name="x.txt"):
        code, out = self.run_on(name, data)
        self.assertEqual(code, 1, (name, data[:80], out))
        self.assertIn(kind, out)
        for secret in [TOKEN, "Ada", "0f0f0f0f", *(["ghp_"] if b"ghp_" in data else [])]:
            self.assertNotIn(secret, out)

    def test_a_clean_folder_passes(self):
        for name, data in (("x.txt", CLEAN), ("trace.zip", zipped("resources/a.html", CLEAN)), ("p.png", bytes(range(256)))):
            code, out = self.run_on(name, data)
            self.assertEqual(code, 0, out)
            self.assertIn("0 finding(s)", out)

    def test_nothing_to_read_is_not_a_pass(self):
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(c.main(["not-there"], ENV, PEOPLE), 2)

    def test_a_token_in_each_place(self):
        kind, t = "the value of SOME_TOKEN", b"before " + TOKEN.encode() + b" after"
        page = b"<script>window.x = 'data:application/zip;base64," + base64.b64encode(zipped("report.json", t)) + b"'</script>"
        self.finds(t, kind)
        self.finds(zipped("resources/a.html", t), kind, "trace.zip")
        self.finds(zipped("inner.zip", zipped("0-trace.network", t)), kind, "trace.zip")
        self.finds(page, kind, "index.html")

    def test_a_token_in_each_form(self):
        kind = "the value of SOME_TOKEN"
        self.finds(json.dumps({"a": TOKEN}).encode(), kind)
        self.finds(urllib.parse.quote(TOKEN, safe="").encode(), kind)
        for before in ("", "a", "ab", "abc", "user:"):
            for after in ("", "z", "zz"):
                self.finds(b"[" + base64.b64encode((before + TOKEN + after).encode()) + b"]", kind)

    def test_the_known_forms_of_keys(self):
        for kind, text in (
            ("a GitHub token", "ghp_" + "a1B2" * 9),
            ("a GitHub token", "github_pat_" + "a1B2" * 12),
            ("the checkout's credential", base64.b64encode(b"x-access-token:abc").decode()),
            ("a cloud access key", "AKIA" + "ABCD" * 4),
            ("a model service key", "sk-ant-" + "a1-B" * 8),
            ("a private key", "-----BEGIN OPENSSH " + "PRIVATE KEY-----"),
            ("an authorization header", '"Authorization": "Bearer ' + "a1B2" * 6 + '"'),
        ):
            self.finds(text.encode(), kind)

    def test_a_person_and_the_environment(self):
        self.finds(b'"author": "Ada Example"', "the commit's author")
        self.finds(b"<ada@example.org>", "the commit's author")
        self.finds(b"RUNNER_TRACKING_ID=github_0f0f0f0f-1111", "the job's environment")
        for home in (rb"C:\Users\ada\x", rb'"C:\\\\Users\\\\ada\\\\x"', b"file:///C:/Users/ada/x", b"C%3A/Users/ada", b"/home/ada/x", b"/Users/ada/x"):
            self.finds(home, "a home folder of a person")


if __name__ == "__main__":
    unittest.main()
