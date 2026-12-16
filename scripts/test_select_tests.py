"""Self-test of scripts/select_tests.py (ADR 1133, F-1186): the crate rule, the readers, the select-everything list, the
command line, the planted changes and the one call in push_main's plan. No cargo is started.

    python scripts/test_select_tests.py
"""
import contextlib
import glob
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import push_main as pm  # noqa: E402
import select_tests as st  # noqa: E402
import test_push_main as base  # noqa: E402  (its test classes are not run from here: unittest reads this module's names)

# b depends on a, c on b, m on a (m has no dependent); z and a-x on nothing
CRATES = {"a": {"dir": "crates/a", "deps": []}, "a-x": {"dir": "crates/a/x", "deps": []}, "b": {"dir": "crates/b", "deps": ["a"]},
          "c": {"dir": "crates/c", "deps": ["b"]}, "m": {"dir": "crates/m", "deps": ["a"]}, "z": {"dir": "crates/z", "deps": []}}
TESTS = {"a": ["at1", "at2"], "a-x": ["axt"], "b": ["bt"], "c": ["ct"], "m": ["mt1", "mt2"], "z": ["zt", "zsweep"]}


def model(crates=CRATES, tests=TESTS, bins=(("a", "abin"),)):
    targets = []
    for c, info in crates.items():
        d = info["dir"]
        targets.append({"crate": c, "kind": "lib", "target": c, "binary": c.replace("-", "_"), "root": d + "/src/lib.rs"})
        targets += [{"crate": c, "kind": "test", "target": t, "binary": t, "root": f"{d}/tests/{t}.rs"} for t in tests.get(c, [])]
    targets += [{"crate": c, "kind": "bin", "target": b, "binary": b, "root": f"{crates[c]['dir']}/src/main.rs"} for c, b in bins]
    return {"crates": crates, "targets": targets}


MODEL = model()


def of(*crates):
    """Every binary of the crates."""
    return {(t["crate"], t["binary"]) for t in MODEL["targets"] if t["crate"] in crates}


def src(texts):
    return {p: st.digest(t) for p, t in texts.items()}


def keys(files, texts=None, **kw):
    sel = st.select(files, MODEL, src(texts or {}), **kw)[0]
    return sel if sel == st.ALL else set(sel)


class Crates(unittest.TestCase):
    def test_c1_a_touched_crate_gives_its_binaries_and_those_of_its_dependents(self):
        self.assertEqual(keys(["crates/a/src/lib.rs"]), of("a", "b", "c", "m"))  # lib, bin and tests; none of z or a-x
        self.assertIn(("a", "abin"), keys(["crates/a/tests/at1.rs"]))
        self.assertEqual(keys(["crates/m/src/x.rs"]), of("m"))
        self.assertEqual(keys(["crates/b/build.rs"]), of("b", "c"))
        self.assertEqual(keys(["crates/a/x/src/lib.rs"]), of("a-x"))  # the longer prefix owns the file
        self.assertEqual(keys(["crates/z/tests/zt.rs", "crates/m/src/x.rs"]), of("z", "m"))
        sel = st.select(["crates/a/src/lib.rs"], MODEL, {})[0]
        self.assertEqual(sel[("a", "at1")], "crate a is touched (crates/a/src/lib.rs)")
        self.assertEqual(sel[("c", "ct")], "crate c depends on a touched crate (a)")


READERS = {
    "crates/z/tests/zt.rs": 'let p = root.join("cases/k/x.toml");\n',
    "crates/b/tests/bt.rs": 'for e in std::fs::read_dir(root.join("cases")).unwrap() {}\n',
    "crates/m/tests/common/mod.rs": 'pub fn dir() -> PathBuf { root().join("cases").join("k") }\n',
    "crates/m/tests/mt1.rs": "mod common;\n",
    "crates/m/tests/mt2.rs": "// mod common is not declared here\n",
    "crates/c/src/lib.rs": 'pub const X: &str = include_str!("../../../cases/k/x.toml");\n',
    "crates/a/src/data.rs": 'pub fn cases(root: &Path) -> PathBuf { root.join("cases") }\n',
    "crates/z/tests/zsweep.rs": '// cases/k/x.toml without quotes\nlet a = "cases/k/x.toml.bak"; let b = "cases/k/x.tomlx"; let c = "mycases/k";\n',
    "crates/a/benches/bench.rs": 'let p = "cases/k/x.toml";\n',
}


class Readers(unittest.TestCase):
    def test_r1_direct_folder_module_and_src_readers(self):
        got = keys(["cases/k/x.toml"], READERS)
        self.assertEqual(got, {("z", "zt"), ("b", "bt"), ("m", "mt1"), ("c", "c"), ("c", "ct"), ("a", "a"), ("a", "abin")})
        sel = st.select(["cases/k/x.toml"], MODEL, src(READERS))[0]
        self.assertEqual(sel[("z", "zt")], "crates/z/tests/zt.rs reads cases/k/x.toml (direct)")
        self.assertEqual(sel[("b", "bt")], "crates/b/tests/bt.rs reads cases/k/x.toml (folder)")
        self.assertEqual(sel[("m", "mt1")], "crates/m/tests/common/mod.rs reads cases/k/x.toml (folder)")
        # a src/ source that names the file directly gives the crate and its dependents: b's src gives b and c
        direct = dict(READERS, **{"crates/b/src/lib.rs": 'include_bytes!("../../../cases/k/x.toml")'})
        self.assertEqual(keys(["cases/k/x.toml"], direct), got | of("b", "c"))
        # a file of another folder is read by the folder readers of that folder only
        self.assertEqual(keys(["cases/other.toml"], READERS), {("b", "bt"), ("a", "a"), ("a", "abin")})
        # the readers add to the crate rule: a data file under crate m that z's test names
        named = {"crates/z/tests/zt.rs": 'let p = "crates/m/tests/data/x.json";\n'}
        self.assertEqual(keys(["crates/m/tests/data/x.json"], named), of("m") | {("z", "zt")})

    def test_r2_the_names_of_a_list_are_folders(self):
        texts = {"crates/z/tests/zsweep.rs": 'for d in ["cases", "bench"] { walk(&root.join(d)); }\n',
                 "crates/z/tests/zt.rs": 'let p = root.join("cases").join("sub");\n',
                 "crates/b/tests/bt.rs": 'let p: PathBuf = ["cases", "x.toml"].iter().collect();\n'}
        self.assertEqual(keys(["cases/x.toml"], texts), {("z", "zsweep"), ("b", "bt")})
        self.assertEqual(st.chains(texts["crates/z/tests/zsweep.rs"]), (["cases/bench"], ["cases", "bench"]))
        self.assertEqual(st.chains(texts["crates/z/tests/zt.rs"]), (["cases/sub"], []))
        # by ADR 1072 alone the chain `cases/bench` reads no file of `cases/`: the name of the list does
        self.assertEqual(st.how_read(st.digest(texts["crates/z/tests/zsweep.rs"]), "cases/x.toml"), "folder")
        self.assertIsNone(st.how_read(st.digest(texts["crates/z/tests/zsweep.rs"]), "cases/x.toml", names=False))
        # a name alone is a folder, never a direct read of a file of that name elsewhere
        self.assertIsNone(st.how_read(st.digest(texts["crates/b/tests/bt.rs"]), "other/x.toml"))
        self.assertEqual(st.how_read(st.digest(texts["crates/b/tests/bt.rs"]), "cases/x.toml"), "direct")
        self.assertEqual(keys(["other/x.toml"], texts), st.ALL)

    def test_r3_the_scan_is_push_mains(self):
        texts = dict(READERS)
        for p in sorted(glob.glob(os.path.join(HERE, "*.py"))):
            with open(p, encoding="utf-8", errors="replace") as fh:
                texts["scripts/" + os.path.basename(p)] = fh.read()
        self.assertGreater(len(texts), 40)
        pages = ["docs/adr/index.md", "docs/roadmap.json", "docs/process/ledger.tsv", "cases/cavity/cavity.toml", "cases/k/x.toml",
                 "crates/rcfd-api/src/ui.rs", "CHANGELOG.md", "scripts/push_main.py", "Cargo.toml"]
        reads = 0
        for name, text in texts.items():
            paths = pm.literal_paths(text)
            self.assertEqual(st.chains(text)[0], paths, name)
            d = st.digest(text)
            for page in pages:
                want = pm.page_read(paths, page)
                self.assertEqual(st.how_read(d, page, names=False), want, (name, page))
                reads += want is not None
        self.assertGreater(reads, 20)  # the comparison is not of empty answers only


class Everything(unittest.TestCase):
    def test_e1_the_registered_list_and_a_file_no_test_reads(self):
        reader = {"crates/z/tests/zt.rs": 'let a = "Cargo.lock"; let b = "CHANGELOG.md"; let c = "wiki";\n'}
        for f in ("Cargo.lock", "Cargo.toml", "crates/a/Cargo.toml", "rust-toolchain", "rust-toolchain.toml", ".cargo/config.toml",
                  ".github/workflows/gate.yml", ".github/dependabot.yml") + st.EVERYTHING_FILES:
            for files in ([f], ["crates/z/src/lib.rs", f]):
                sel, notes = st.select(files, MODEL, src(reader))
                self.assertEqual((sel, notes), (st.ALL, [f"select-everything list: {f}"]), files)
        self.assertEqual(len(st.EVERYTHING_FILES), 8)
        # a file no test reads
        for f in ("wiki/x.md", "CHANGELOG.md", "bench/speed/s1.toml"):
            self.assertEqual(st.select([f], MODEL, {}), (st.ALL, [f"read by no test found: {f}"]), f)
            self.assertEqual(st.select(["crates/z/src/lib.rs", f], MODEL, {})[0], st.ALL, f)
        # with a reader it is not everything
        self.assertEqual(keys(["CHANGELOG.md"], reader), {("z", "zt")})
        self.assertEqual(keys(["wiki/x.md"], reader), {("z", "zt")})
        for path in ("scripts/test_x.py", "apps/studio-web/tests/unit/x.spec.ts"):
            sel, notes = st.select(["CHANGELOG.md"], MODEL, src({path: 'open("CHANGELOG.md")\n'}))
            self.assertEqual((sel, notes), ({}, [f"no Rust binary: {path} reads CHANGELOG.md (direct)"]), path)
        # a script that is no test is no reader
        self.assertFalse(st.wanted("scripts/process_report.py"))
        # placed without a Rust binary, and docs
        self.assertEqual(keys(["scripts/x.py", "apps/studio-web/src/x.ts"]), set())
        with_cli = model(dict(CRATES, **{"rcfd-cli": {"dir": "crates/rcfd-cli", "deps": []}}), dict(TESTS, **{"rcfd-cli": ["docs_site", "o"]}))
        self.assertEqual(set(st.select(["docs/x.md"], with_cli, {})[0]), {("rcfd-cli", "docs_site")})
        self.assertEqual(keys(["docs/x.md"]), set())
        # the replay's parameter
        self.assertEqual(keys(["wiki/x.md", "CHANGELOG.md"], unread=("CHANGELOG.md", "wiki/")), set())
        self.assertEqual(keys(["wiki/x.md", "NOTICE"], unread=("CHANGELOG.md", "wiki/")), st.ALL)


def metadata(d):
    """A `cargo metadata` result of MODEL for the folder `d`."""
    pkgs = []
    for c, info in CRATES.items():
        pkgs.append({"name": c, "manifest_path": os.path.join(d, info["dir"], "Cargo.toml"),
                     "dependencies": [{"name": x, "path": "p"} for x in info["deps"]] + [{"name": "serde"}],
                     "targets": [{"kind": [t["kind"]], "name": t["target"], "src_path": os.path.join(d, t["root"]), "test": True}
                                 for t in MODEL["targets"] if t["crate"] == c]
                     + [{"kind": ["example"], "name": "ex", "src_path": os.path.join(d, info["dir"], "examples/ex.rs")}]})
    return {"workspace_root": d, "packages": pkgs}


class Cli(base.TempRepo):
    def call(self, *args):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
            code = st.main(["--root", self.d, "--metadata", os.path.join(self.d, "target", "meta.json"), *args])
        return code, out.getvalue()

    def test_k1_lines_explain_all_and_a_fault(self):
        self.assertEqual(st.model_from_metadata(metadata("/w"))["crates"], CRATES)
        self.assertEqual(sorted(map(str, st.model_from_metadata(metadata("/w"))["targets"])), sorted(map(str, MODEL["targets"])))
        self.put("crates/z/tests/zt.rs", 'let p = "cases/x.toml";\n')
        self.put("crates/m/src/lib.rs", "// m\n")
        self.commit("cases/x.toml", "the base")
        first = self.g("rev-parse", "HEAD")
        self.commit("cases/x.toml", "the case changes")
        self.commit("crates/m/src/lib.rs", "m changes")
        self.put("target/meta.json", json.dumps(metadata(self.d)))
        self.assertEqual(self.call("--base", first), (0, "m/m\nm/mt1\nm/mt2\nz/zt\n"))
        self.assertEqual(self.call("--base", "HEAD~1"), (0, "m/m\nm/mt1\nm/mt2\n"))
        self.assertEqual(self.call("--base", first, "--head", "HEAD~1"), (0, "z/zt\n"))
        self.assertEqual(self.call("--base", "HEAD"), (0, ""))
        self.assertEqual(self.call("--base", first, "--explain"),
                         (0, "m/m\tcrate m is touched (crates/m/src/lib.rs)\nm/mt1\tcrate m is touched (crates/m/src/lib.rs)\n"
                             "m/mt2\tcrate m is touched (crates/m/src/lib.rs)\nz/zt\tcrates/z/tests/zt.rs reads cases/x.toml (direct)\n"))
        self.commit("Cargo.lock", "the lock file changes")
        self.assertEqual(self.call("--base", first), (0, "ALL\n"))
        self.assertEqual(self.call("--base", first, "--explain"), (0, "ALL\tselect-everything list: Cargo.lock\n"))
        # a fault selects everything, and the exit code stays 0
        self.assertEqual(self.call("--base", "no-such-revision"), (0, "ALL\n"))
        p = subprocess.run([sys.executable, os.path.join(HERE, "select_tests.py"), "--root", self.d, "--base", "HEAD~1", "--metadata",
                            os.path.join(self.d, "no-such-file.json")], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        self.assertEqual((p.returncode, p.stdout), (0, "ALL\n"))
        self.assertIn("select_tests: fault, everything is selected", p.stderr)


class Planted(unittest.TestCase):
    def test_p1_a_leaf_crate_a_root_crate_and_a_test_data_folder(self):
        self.assertEqual(pm.dependents(CRATES, ["m"]), [])  # the leaf
        self.assertEqual(keys(["crates/m/src/lib.rs"]), of("m"))
        self.assertEqual(pm.dependents(CRATES, ["a"]), ["b", "c", "m"])  # the root
        self.assertEqual(keys(["crates/a/src/lib.rs"]), of("a", "b", "c", "m"))
        # a test-data folder: z's test lists a folder under m's tests/, and z does not depend on m
        sweep = {"crates/z/tests/zsweep.rs": 'walk(&root.join("crates").join("m").join("tests").join("data"), &mut files);\n'}
        planted = ["crates/m/tests/data/planted.toml"]
        self.assertNotIn(("z", "zsweep"), keys(planted))  # the crate rule alone misses it
        self.assertEqual(keys(planted), of("m"))
        self.assertEqual(keys(planted, sweep), of("m") | {("z", "zsweep")})
        every = {"crates/z/tests/zsweep.rs": 'for c in std::fs::read_dir(r.join("crates")).unwrap() { walk(&c.join("tests")); }\n'}
        self.assertEqual(keys(planted, every), of("m") | {("z", "zsweep")})


class Plan(unittest.TestCase):
    """The one call in push_main.make_plan, with the fixture of test_push_main (a; a-x and b on a; c on b; d)."""

    def info(self, *files):
        return {"sha": "0" * 40, "first": "1" * 40, "branch": "f001-work", "items": [], "adrs": [], "files": list(files)}

    def folder(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        p = os.path.join(tmp.name, "crates", "d", "tests", "dt.rs")
        os.makedirs(os.path.dirname(p))
        with open(p, "w", encoding="utf-8") as fh:
            fh.write('let p = root.join("cases/x.toml");\n')
        return tmp.name

    def test_m1_make_plan_adds_what_the_selector_names_after_the_dependents(self):
        d = self.folder()
        dt = "cargo test -p d --release --test dt"
        plan = pm.make_plan(d, self.info("cases/x.toml", "crates/b/src/lib.rs"), base.IDX, base.TIMES, [], 30.0, 60)
        self.assertEqual([u["target"] for u in plan["selected"]], ["bt", "ct", "dt"])
        self.assertEqual((plan["selector_added"], plan["left"]), ([dt], []))
        cut = pm.make_plan(d, self.info("cases/x.toml", "crates/b/src/lib.rs"), base.IDX, base.TIMES, [], 0.0, 60)
        self.assertEqual(([u["target"] for u in cut["left"]], cut["selected"], cut["selector_added"]), (["bt", "ct", "dt"], [], [dt]))
        every = {f"cargo test -p {c} --release --test {t}" for c, t in (("a", "fast"), ("a", "norec"), ("a", "slow"), ("b", "bt"),
                                                                        ("c", "ct"), ("d", "dt"))}
        for files in (["wiki/x.md"], ["Cargo.lock", "crates/b/src/lib.rs"]):
            plan = pm.make_plan(d, self.info(*files), base.IDX, base.TIMES, [], 30.0, 60)
            self.assertEqual({u["cmd"] for u in plan["selected"] + plan["left"]}, every, files)
            self.assertEqual(set(plan["selector_added"]) | {u["cmd"] for u in plan["selected"] if u["crate"] in plan["touched"] + ["c"]},
                             every, files)
        real = st.select

        def boom(*a, **k):
            raise ValueError("a fault")
        st.select = boom
        try:
            with contextlib.redirect_stderr(io.StringIO()):
                plan = pm.make_plan(d, self.info("crates/d/src/lib.rs"), base.IDX, base.TIMES, [], 30.0, 60)
        finally:
            st.select = real
        self.assertEqual({u["cmd"] for u in plan["selected"] + plan["left"]}, every)
        self.assertEqual(len(plan["selector_added"]), 5)

    def test_m2_a_merge_the_crate_rule_covers_plans_as_before(self):
        d = self.folder()
        real = st.plan_group
        for files in (["crates/a/src/lib.rs"], ["crates/b/src/lib.rs", "crates/d/tests/dt.rs"], ["crates/d/tests/data/x.json"],
                      ["docs/x.md"], ["scripts/x.py", "apps/studio-web/src/x.ts"]):
            plan = pm.make_plan(d, self.info(*files), base.IDX, base.TIMES, [], 30.0, 60)
            st.plan_group = lambda *a, **k: []
            try:
                before = pm.make_plan(d, self.info(*files), base.IDX, base.TIMES, [], 30.0, 60)
            finally:
                st.plan_group = real
            self.assertEqual(plan, before, files)
            self.assertNotIn("selector_added", plan, files)


if __name__ == "__main__":
    unittest.main()
