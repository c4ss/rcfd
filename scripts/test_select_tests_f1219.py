"""Self-test of the narrowed rules of scripts/select_tests.py (ADR 1236, F-1219): a file under a crate that is no Rust
source selects the binaries that read it from a crate's folder, and a workflow change that only moves an action's pin
selects no Rust test. No cargo is started.

    python scripts/test_select_tests_f1219.py
"""
import contextlib
import io
import json
import os
import re
import subprocess
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pr_check as pc  # noqa: E402
import select_tests as st  # noqa: E402
import test_push_main as base  # noqa: E402  (its test classes are not run from here)
import test_select_tests as t1  # noqa: E402  (the fixture: b on a, c on b, m on a; z and a-x on nothing)

of, keys = t1.of, t1.keys
CRATE_A = of("a", "b", "c", "m")  # the crate rule of a file of crate a
DATA = "crates/a/tests/data/x.json"
MANIFEST = 'let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("data");\n'


class Narrow(unittest.TestCase):
    def test_n1_an_own_reader_gives_its_binaries_and_not_the_crate(self):
        own = {"crates/a/tests/at1.rs": MANIFEST}
        self.assertEqual(keys([DATA], own), {("a", "at1")})  # not at2, the lib, the bin, nor b, c, m
        sel = st.select([DATA], t1.MODEL, t1.src(own))[0]
        self.assertEqual(sel[("a", "at1")], f"crates/a/tests/at1.rs reads {DATA} (folder, from a crate's folder)")
        # beside a Rust source of another crate each file keeps its own rule
        self.assertEqual(keys([DATA, "crates/z/src/lib.rs"], own), {("a", "at1")} | of("z"))

    def test_n2_without_an_own_reader_the_crate_rule_stays(self):
        self.assertEqual(keys([DATA]), CRATE_A)
        self.assertEqual(keys([DATA], {"crates/a/tests/at1.rs": 'let other = "tests/elsewhere";\n'}), CRATE_A)
        # a reader in another crate is added and does not switch the crate rule off
        foreign = {"crates/z/tests/zt.rs": 'let d = here().join("../a/tests/data");\n'}
        self.assertEqual(keys([DATA], foreign), CRATE_A | {("z", "zt")})
        # a test of the crate that lists its whole tests/ folder is a sweep
        self.assertEqual(keys([DATA], {"crates/a/tests/at2.rs": 'walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests"));\n'}), CRATE_A)
        # an example of the crate is no test binary: no own reader
        self.assertEqual(keys([DATA], {"crates/a/examples/e.rs": MANIFEST}), CRATE_A)

    def test_n3_the_forms_of_a_read(self):
        at1, at2 = "crates/a/tests/at1.rs", "crates/a/tests/at2.rs"
        self.assertEqual(keys(["crates/a/tests/ref.tsv"], {at1: 'read("tests/ref.tsv");\n'}), {("a", "at1")})  # direct
        self.assertEqual(keys(["crates/a/tests/other.tsv"], {at1: 'read("tests/ref.tsv");\n'}), CRATE_A)
        golden = {at2: 'const G: &str = include_str!("golden/g.json");\n'}  # relative to the including file
        self.assertEqual(keys(["crates/a/tests/golden/g.json"], golden), {("a", "at2")})
        self.assertEqual(keys(["crates/a/golden/g.json"], golden), CRATE_A)
        module = {"crates/m/tests/common/mod.rs": 'pub fn d() -> &\'static str { "tests/data" }\n',
                  "crates/m/tests/mt1.rs": "mod common;\n", "crates/m/tests/mt2.rs": "// not declared\n"}
        self.assertEqual(keys(["crates/m/tests/data/x.json"], module), {("m", "mt1")})
        for text in ('let p = format!("{}/tests/cases/{n}.toml", env!("CARGO_MANIFEST_DIR"));\n', 'let p = format!("tests/cases/{n}.toml");\n'):
            self.assertEqual(keys(["crates/a/tests/cases/k.toml"], {at1: text}), {("a", "at1")}, text)
        self.assertEqual(st.cleaned(["{}/tests/cases/{n}.toml", "./tests/x.tsv", "a/*/b", "{x}", "/"]), ({"tests/x.tsv"}, {"tests/cases", "a"}))
        # readers of other crates are added: by `..` from their folder, and from crates/ (a folder one level below a's counts here)
        others = {at1: MANIFEST, "crates/z/tests/zt.rs": 'let d = here().join("../a/tests/data");\n',
                  "crates/z/tests/zsweep.rs": 'let p = crates().join(format!("a/tests/{f}/x.json"));\n'}
        self.assertEqual(keys([DATA], others), {("a", "at1"), ("z", "zt"), ("z", "zsweep")})
        # a reader under src/ gives its crate and the dependents, for a folder read too
        self.assertEqual(keys([DATA], {at1: MANIFEST, "crates/b/src/lib.rs": 'pub fn d() -> &\'static str { "../a/tests/data" }\n'}),
                         {("a", "at1")} | of("b", "c"))
        rules = {"crates/a/src/data.rs": 'pub const R: &str = include_str!("../rules/r.json");\n'}
        self.assertEqual(keys(["crates/a/rules/r.json"], rules), CRATE_A)

    def test_n4_what_is_never_narrowed(self):
        at1 = "crates/a/tests/at1.rs"
        self.assertEqual(keys(["crates/a/tests/at2.rs"], {at1: 'read("tests/at2.rs");\n'}), CRATE_A)  # a .rs file
        self.assertEqual(keys(["crates/a/src/schema.toml"], {at1: 'read("src/schema.toml");\n'}), CRATE_A)  # under src/
        self.assertEqual(keys([DATA], {at1: MANIFEST, "crates/a/build.rs": "fn main() {}\n"}), CRATE_A)  # a build script
        self.assertEqual(keys([DATA], {at1: MANIFEST, "crates/b/build.rs": "fn main() {}\n"}), {("a", "at1")})  # another crate's
        self.assertEqual(keys(["crates/a/Cargo.toml"], {at1: 'read("Cargo.toml");\n'}), st.ALL)
        self.assertEqual(keys([DATA, "Cargo.lock"], {at1: MANIFEST}), st.ALL)


def diff(old, new, head="diff --git a/w.yml b/w.yml\nindex 1..2 100644\n--- a/w.yml\n+++ b/w.yml\n"):
    return head + "@@ -1 +1 @@\n" + "".join(f"-{ln}\n" for ln in old) + "".join(f"+{ln}\n" for ln in new)


CHECKOUT = "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1"
MOVED = "      - uses: actions/checkout@0123456789abcdef0123456789abcdef01234567 # v7.0.2"
WORKFLOW = "on: push\njobs:\n  a:\n    runs-on: ubuntu-24.04\n    timeout-minutes: 5\n    steps:\n%s\n      - run: echo ok\n"


class Pins(unittest.TestCase):
    def test_p1_a_diff_that_only_moves_pins(self):
        self.assertTrue(st.pins_only(diff([CHECKOUT], [MOVED])))
        tool = ["        uses: dtolnay/rust-toolchain@aaaa # master", "        uses: dtolnay/rust-toolchain@v1"]
        self.assertTrue(st.pins_only(diff([CHECKOUT, tool[0]], [MOVED, tool[1]])))
        self.assertTrue(st.pins_only(diff(['  - uses: "a/b/c@v1"'], ['  - uses: "a/b/c@v2"'])))
        for old, new in (([CHECKOUT], [MOVED.replace("actions/checkout", "evil/checkout")]),  # another action
                         ([CHECKOUT], ["  " + MOVED]),                                         # another place
                         ([CHECKOUT], [MOVED, "        with: {fetch-depth: 0}"]),              # an added line
                         ([CHECKOUT, "    timeout-minutes: 5"], [MOVED, "    timeout-minutes: 500"]),
                         ([CHECKOUT], []), ([], [MOVED]), ([], []),
                         (["      - uses: ./local"], ["      - uses: ./other"]),
                         (["      - uses: docker://alpine:3.8"], ["      - uses: docker://alpine:3.9"]),
                         (["      - run: echo a/b@v1"], ["      - run: echo a/b@v2"])):
            self.assertFalse(st.pins_only(diff(old, new)), (old, new))
        for mode in ("new file mode 100644\n", "deleted file mode 100644\n"):
            self.assertFalse(st.pins_only(diff([CHECKOUT], [MOVED], "diff --git a/w.yml b/w.yml\n" + mode + "--- a/w.yml\n+++ b/w.yml\n")))
        # a removed line that begins with `--` is a line, not a header
        self.assertFalse(st.pins_only(diff([CHECKOUT, "-- x"], [MOVED, "++ x"])))


class PinsInARepository(base.TempRepo):
    def test_p2_the_command_line_the_plan_and_the_pull_request_check(self):
        wf, meta = ".github/workflows/w.yml", os.path.join(self.d, "target", "meta.json")
        self.put(wf, WORKFLOW % CHECKOUT)
        self.put("crates/z/src/lib.rs", "// z\n")
        self.commit("crates/z/tests/zt.rs", "the base")
        first = self.g("rev-parse", "HEAD")
        self.put("target/meta.json", json.dumps(t1.metadata(self.d)))
        wrapper = os.path.join(self.d, "target", "sel.py")  # the pull-request check starts the selector with --base and --head only
        self.put("target/sel.py", "import subprocess, sys\nsys.exit(subprocess.call([sys.executable, %r, '--root', %r, '--metadata', %r] "
                                  "+ sys.argv[1:]))\n" % (os.path.join(HERE, "select_tests.py"), self.d, meta))
        unit = {"cmd": "cargo test -p z --release --test zt", "crate": "z", "binary": "zt"}
        idx = {"crates": t1.CRATES, "tests": [{"crate": "z", "kind": "test", "target": "zt", "binary": "zt"}]}

        def answers(since):
            since, head, out = self.g("rev-parse", since), self.g("rev-parse", "HEAD"), io.StringIO()
            with contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
                code = st.main(["--root", self.d, "--metadata", meta, "--base", since])
                group = st.plan_group(self.d, {"sha": head, "first": since, "files": self.g("diff", "--name-only", since, head).split()},
                                      idx, [], set(), lambda crates: [unit])
            plan = dict(pc.plan(self.d, since, head, wrapper, meta))
            return code, out.getvalue(), plan["mode"], plan["only"], group

        self.put(wf, WORKFLOW % MOVED)
        self.g("commit", "-q", "-am", "the pin moves")
        pin = self.g("rev-parse", "HEAD")
        self.assertEqual(st.pin_only(self.d, first, pin, [wf, "crates/z/src/lib.rs"]), {wf})
        self.assertEqual(answers(first), (0, "", "none", "", []))
        self.commit("crates/z/src/lib.rs", "z changes beside it")
        self.assertEqual(answers(first), (0, "z/z\nz/zsweep\nz/zt\n", "list", "z/z z/zsweep z/zt " + pc.BASELINE, [unit]))
        # the negative control: another line of the workflow, and a new workflow file
        self.put(wf, (WORKFLOW % MOVED).replace("timeout-minutes: 5", "timeout-minutes: 50"))
        self.g("commit", "-q", "-am", "another line")
        self.assertEqual(st.pin_only(self.d, pin, "HEAD", [wf]), set())
        self.assertEqual(answers(pin), (0, "z/z\nz/zsweep\nz/zt\n", "list", "z/z z/zsweep z/zt " + pc.BASELINE, [unit]))
        self.assertEqual(answers(first)[1:3], ("z/z\nz/zsweep\nz/zt\n", "list"))
        self.commit(".github/workflows/new.yml", "a new workflow", WORKFLOW % CHECKOUT)
        self.assertEqual(answers("HEAD~1")[1:3], ("", "none"))
        # a fault while the diff is read leaves the file on the select-everything list
        self.assertEqual(st.pin_only(self.d, "no-such-revision", pin, [wf]), set())
        self.assertEqual(st.select([wf], t1.MODEL, {})[0], {})
        self.assertEqual(st.select([wf], t1.MODEL, {}, pins={wf}), ({}, [f"no Rust binary: {wf} only moves the pin of an action"]))


class Guard(unittest.TestCase):
    def test_g1_no_manifest_names_a_build_script(self):
        root = os.path.dirname(HERE)
        names = subprocess.run(["git", "ls-files", "-z", "--", "Cargo.toml", "*/Cargo.toml"], cwd=root, check=True,
                               stdout=subprocess.PIPE).stdout.decode("utf-8", "replace").split("\0")
        names = [n for n in names if n]
        self.assertGreater(len(names), 15)
        for n in names:
            with open(os.path.join(root, n), encoding="utf-8") as fh:
                self.assertIsNone(re.search(r'^\s*build\s*=\s*"', fh.read(), re.M), f"{n} names a build script: ADR 1236 D1")


if __name__ == "__main__":
    unittest.main()
