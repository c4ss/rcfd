"""Tests of the selected gate run (ADR 1134, F-1186): gate_test.py --only-file and --resolve-selection, and the inputs `only`
and `select_base` of gate.yml, whose full-run plan is rendered against the base B = 3fd054ea0.
Run from the workspace root: python -m unittest scripts/test_gate_selection_f1186.py -v
Render runs the workflow's `run:` blocks with bash, cargo/python/gh replaced by shell functions; EndToEnd builds a fixture
workspace with cargo --release and runs only with GATE_TEST_E2E=1."""
import contextlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from collections import Counter

import yaml

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)
import gate_test as gt  # noqa: E402

GATE = os.path.join(HERE, "gate_test.py")
GATE_YML = os.path.join(ROOT, ".github", "workflows", "gate.yml")
BASE = "3fd054ea0"
BASE_YML = os.path.join(HERE, "test_gate_selection_f1186.base.yml")
SUFFIX = "${{ needs.decide.outputs.mode != '' && format(', selected: {0}', needs.decide.outputs.selection) || '' }}"
# ADR 1134 amendment 1: the registered SUFFIX holds ": ", which a plain YAML scalar cannot; the same name text without it
SUFFIX_1 = "${{ needs.decide.outputs.mode != '' && format(', selected{0} {1}', ':', needs.decide.outputs.selection) || '' }}"


class Done:
    def __init__(self, code=0, out=b""):
        self.returncode, self.stdout = code, out


# ---------------------------------------------------------------- OnlyFile: gate_test.main() with cargo and the tests faked

A, B = "alpha 0.1.0 (path+file:///w/alpha)", "beta 0.1.0 (path+file:///w/beta)"
META = {"workspace_members": [A, B], "packages": [
    {"name": "alpha", "id": A, "targets": [{"name": "alpha", "kind": ["lib"], "test": True},
                                           {"name": "alpha", "kind": ["bin"], "test": True},
                                           {"name": "ta", "kind": ["test"], "test": True},
                                           {"name": "ex", "kind": ["example"], "test": False}]},
    {"name": "beta", "id": B, "targets": [{"name": "beta", "kind": ["lib"], "test": True},
                                          {"name": "tb", "kind": ["test"], "test": True}]}]}


def artifact(pid, pkg, stem, h, kind, src):
    return json.dumps({"reason": "compiler-artifact", "package_id": pid, "profile": {"test": True},
                       "executable": f"/t/{stem}-{h}.exe", "target": {"kind": kind, "name": stem, "src_path": f"/w/{pkg}/{src}"},
                       "manifest_path": f"/w/{pkg}/Cargo.toml"})


BUILD = "\n".join([artifact(A, "alpha", "alpha", "11", ["lib"], "src/lib.rs"), artifact(A, "alpha", "alpha", "12", ["bin"], "src/main.rs"),
                   artifact(A, "alpha", "ta", "13", ["test"], "tests/ta.rs"), artifact(B, "beta", "beta", "21", ["lib"], "src/lib.rs"),
                   artifact(B, "beta", "tb", "22", ["test"], "tests/tb.rs")]).encode()


class OnlyFile(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp(prefix="f1186_")

    def tearDown(self):
        shutil.rmtree(self.d, ignore_errors=True)

    def names(self, *lines):
        p = os.path.join(self.d, "only.txt")
        with open(p, "w", encoding="utf-8") as h:
            h.write("\n".join(lines) + "\n")
        return p

    def main(self, *argv):
        """gate_test.main() with argv; returns (exit code or SystemExit, cargo calls, stdout)."""
        calls = []

        def fake_run(cmd, **kw):
            calls.append(list(cmd))
            if cmd[:2] == ["cargo", "metadata"]:
                return Done(0, json.dumps(META).encode())
            return Done(0, BUILD if "--no-run" in cmd else b"")

        def fake_test(cmd, cwd, env, limit=None):
            if "--list" in cmd:
                return 0, "" if "--ignored" in cmd else "t1: test\nt2: test\n", 0.0, 0, False
            return 0, "test result: ok. 1 passed; 0 failed; 0 ignored", 0.01, 0, False

        old = gt.subprocess.run, gt.run, sys.argv, sys.stderr
        gt.subprocess.run, gt.run, sys.argv = fake_run, fake_test, ["gate_test.py", "--heartbeat", "0", *argv]
        sys.stderr = open(os.devnull, "w")
        out = io.StringIO()
        try:
            with contextlib.redirect_stdout(out):
                try:
                    code = gt.main()
                except SystemExit as e:
                    code = e
        finally:
            sys.stderr.close()
            gt.subprocess.run, gt.run, sys.argv, sys.stderr = old
        return code, calls, out.getvalue()

    def rows(self, tsv):
        with open(tsv, encoding="utf-8") as h:
            return [tuple(ln.split("\t")[:3]) for ln in h.read().splitlines()[1:]]

    @unittest.skip("ADR 1134 amendment 4: record of the registered run; amendment 3 adds --test ta to this build")
    def test_o1_the_build_asks_for_the_selected_targets_only(self):
        code, calls, _ = self.main("--only-file", self.names("alpha/alpha", "beta/tb"))
        self.assertEqual(code, 0)
        self.assertEqual(calls, [["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked"],
                                 ["cargo", "test", "--workspace", "--release", "--no-fail-fast", "--no-run",
                                  "--message-format=json-render-diagnostics", "--lib", "--bin", "alpha", "--test", "tb"]])
        self.assertFalse(any("--doc" in c for c in calls))

    def test_o1b_the_build_asks_for_the_selected_targets_only(self):
        code, calls, _ = self.main("--only-file", self.names("alpha/alpha", "beta/tb"))
        self.assertEqual(code, 0)
        self.assertEqual(calls, [["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked"],
                                 ["cargo", "test", "--workspace", "--release", "--no-fail-fast", "--no-run",
                                  "--message-format=json-render-diagnostics", "--lib", "--bin", "alpha", "--test", "ta",
                                  "--test", "tb"]])
        self.assertFalse(any("--doc" in c for c in calls))

    def test_o2_an_unknown_or_malformed_name_is_an_error_before_any_build(self):
        for name in ("alpha/nope", "gamma/ta", "alpha", "a b/c"):
            code, calls, _ = self.main("--only-file", self.names("beta/tb", name))
            self.assertIsInstance(code, SystemExit, name)
            self.assertIn(name, str(code), name)
            self.assertTrue(all(c[:2] == ["cargo", "metadata"] for c in calls), (name, calls))

    def test_o3_an_empty_list_builds_nothing(self):
        code, calls, out = self.main("--only-file", self.names("# nothing selected"))
        self.assertEqual(code, 0)
        self.assertEqual(calls, [["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked"]])
        self.assertIn("gate_test: selected 0 of 5 test binaries", out)

    def test_o4_a_cargo_selection_beside_the_list_is_an_error(self):
        code, calls, _ = self.main("--only-file", self.names("beta/tb"), "--", "-p", "beta")
        self.assertIsInstance(code, SystemExit)
        self.assertEqual(calls, [])

    def test_o5_only_the_listed_binaries_run_and_the_count_is_printed(self):
        only = self.names("alpha/alpha", "beta/tb")
        tsv = os.path.join(self.d, "all.tsv")
        code, _, out = self.main("--only-file", only, "--tsv", tsv)
        self.assertEqual(code, 0)
        rows = self.rows(tsv)
        self.assertEqual(Counter(r[0] for r in rows), Counter({"alpha": 4, "tb": 2}))  # alpha's lib and bin, two tests each
        self.assertIn(f"gate_test: selected 3 of 5 test binaries (2 names from {only})", out)
        parts = []
        for k in (1, 2):
            t = os.path.join(self.d, f"s{k}.tsv")
            code, _, _ = self.main("--only-file", only, "--tsv", t, "--shard", f"{k}/2")
            self.assertEqual(code, 0)
            parts += self.rows(t)
        self.assertEqual(Counter(parts), Counter(rows))

    def test_o6_a_target_name_with_a_dash_selects_its_binary(self):
        """ADR 1134 amendment 2: push_main sends crate/target; a target's dash is the binary stem's underscore."""
        global META, BUILD
        g = "gamma 0.1.0 (path+file:///w/gamma)"
        old = META, BUILD
        META = {"workspace_members": [g], "packages": [{"name": "gamma", "id": g, "targets": [
            {"name": "gamma", "kind": ["lib"], "test": True}, {"name": "gamma-cli", "kind": ["bin"], "test": True}]}]}
        BUILD = "\n".join([artifact(g, "gamma", "gamma", "31", ["lib"], "src/lib.rs"),
                           artifact(g, "gamma", "gamma_cli", "32", ["bin"], "src/main.rs")]).encode()
        try:
            got = []
            for name in ("gamma/gamma-cli", "gamma/gamma_cli"):
                tsv = os.path.join(self.d, "g.tsv")
                code, calls, out = self.main("--only-file", self.names(name), "--tsv", tsv)
                self.assertEqual(code, 0, name)
                self.assertEqual(calls[1][-2:], ["--bin", "gamma-cli"], name)
                self.assertEqual({r[0] for r in self.rows(tsv)}, {"gamma_cli"}, name)
                got.append(calls)
            self.assertEqual(got[0], got[1])
        finally:
            META, BUILD = old
        r = dict(gt.resolve_selection("gamma/gamma-cli,a/b\nc/d", "", "H", "unused"))
        self.assertEqual((r["mode"], r["only"]), ("list", "gamma/gamma-cli a/b c/d"))

    def test_o7_each_package_with_a_bin_adds_one_integration_test_to_the_build(self):
        """ADR 1134 amendment 3: one integration test of each package with a bin is built, so cargo builds its executables."""
        global META, BUILD
        ids = {n: f"{n} 0.1.0 (path+file:///w/{n})" for n in ("alpha", "beta", "gamma")}
        tg = lambda name, kind: {"name": name, "kind": [kind], "test": True}
        old = META, BUILD
        META = {"workspace_members": list(ids.values()), "packages": [
            {"name": "alpha", "id": ids["alpha"], "targets": [tg("alpha", "lib"), tg("alpha", "bin"), tg("tz", "test"), tg("ta", "test")]},
            {"name": "beta", "id": ids["beta"], "targets": [tg("beta", "lib"), tg("tb", "test")]},
            {"name": "gamma", "id": ids["gamma"], "targets": [tg("gamma", "lib"), tg("gamma-cli", "bin")]}]}
        BUILD = "\n".join([artifact(ids["alpha"], "alpha", "ta", "41", ["test"], "tests/ta.rs"),
                           artifact(ids["beta"], "beta", "tb", "42", ["test"], "tests/tb.rs")]).encode()
        try:
            tsv = os.path.join(self.d, "b.tsv")
            code, calls, out = self.main("--only-file", self.names("beta/tb"), "--tsv", tsv)
        finally:
            META, BUILD = old
        self.assertEqual(code, 0)
        self.assertEqual(calls[1][7:], ["--test", "ta", "--test", "tb"])
        self.assertEqual({r[0] for r in self.rows(tsv)}, {"tb"})
        self.assertIn("gate_test: selected 1 of 8 test binaries", out)

    def in_tier_folder(self, *rows):
        """A folder holding scripts/gate_schedule_only.tsv (ADR 1138) with these rows; returns the folder."""
        os.makedirs(os.path.join(self.d, "scripts"), exist_ok=True)
        with open(os.path.join(self.d, "scripts", "gate_schedule_only.tsv"), "w", encoding="utf-8") as h:
            h.write("crate\tbinary\ttest\treason\tadr\tapproved\n" + "".join("\t".join(r) + "\n" for r in rows))
        return self.d

    def main_in(self, folder, *argv):
        old = os.getcwd()
        os.chdir(folder)
        try:
            return self.main(*argv)
        finally:
            os.chdir(old)

    TB = ("beta", "tb", "t1", "slow", "1138", "yes")
    NONE = ("zeta", "zz", "q", "slow", "1138", "yes")

    def test_o8_a_selected_run_does_not_apply_the_schedule_only_list(self):
        """ADR 1134 amendment 5 (E1)."""
        folder = self.in_tier_folder(self.TB, self.NONE)
        tsv = os.path.join(self.d, "e1.tsv")
        code, _, out = self.main_in(folder, "--only-file", self.names("alpha/alpha", "beta/tb"), "--tsv", tsv)
        self.assertEqual(code, 0)
        self.assertIn(("tb", "t1", "ok"), self.rows(tsv))
        self.assertIn("gate_test: schedule-only list not applied: --only-file runs exactly its names", out)
        self.assertNotIn("tests left out of this run", out)

    def test_o9_two_selections_at_once_are_refused(self):
        """ADR 1134 amendment 5 (E2)."""
        folder = self.in_tier_folder(self.TB)
        only = self.names("beta/tb")
        for extra in (["--scheduled"], ["--schedule-only", os.path.join(folder, "scripts", "gate_schedule_only.tsv")]):
            code, calls, _ = self.main_in(folder, *extra, "--only-file", only)
            self.assertIsInstance(code, SystemExit, extra)
            self.assertEqual(calls, [], extra)

    def test_o10_resolve_and_the_plain_run_keep_their_behaviour(self):
        """ADR 1134 amendment 5 (E3)."""
        folder = self.in_tier_folder(self.TB)
        code, calls, out = self.main_in(folder, "--resolve-selection")
        self.assertEqual((code, calls, out.split()), (0, [], ["mode=", "only=", "selection="]))
        tsv = os.path.join(self.d, "e3.tsv")
        code, _, out = self.main_in(folder, "--tsv", tsv)
        self.assertEqual(code, 0)
        self.assertIn("gate_test: schedule-only scripts/gate_schedule_only.tsv: 1 rows, 1 tests left out of this run; "
                      "they run weekly in .github/workflows/gate-weekly.yml", out)
        self.assertNotIn(("tb", "t1", "ok"), self.rows(tsv))


# ---------------------------------------------------------------- Resolve: --resolve-selection with stand-in selectors

STANDINS = {
    "names": "import sys\nopen(sys.argv[0] + '.argv', 'w').write(' '.join(sys.argv[1:]))\nprint('a/x')\nprint('b/y')\n",
    "all": "print('ALL')\n",
    "empty": "",
    "exit1": "import sys\nsys.stderr.write('boom\\n')\nsys.exit(1)\n",
    "bad": "print('not a name!')\n",
    "mixed": "print('ALL')\nprint('a/x')\n",
}


class Resolve(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp(prefix="f1186_sel_")
        for name, body in STANDINS.items():
            with open(os.path.join(self.d, name + ".py"), "w", encoding="utf-8") as h:
                h.write(body)

    def tearDown(self):
        shutil.rmtree(self.d, ignore_errors=True)

    def sel(self, name, base="B", head="H"):
        return dict(gt.resolve_selection("", base, head, os.path.join(self.d, name + ".py")))

    def test_r1_neither_input_is_the_full_run(self):
        for only, base in (("", ""), ("  \n ", " ")):
            r = subprocess.run([sys.executable, GATE, "--resolve-selection", "--only", only, "--select-base", base, "--head", "abc"],
                               stdout=subprocess.PIPE, cwd=ROOT)
            self.assertEqual(r.returncode, 0)
            self.assertEqual(r.stdout.decode().split(), ["mode=", "only=", "selection="])

    def test_r2_the_only_list(self):
        r = dict(gt.resolve_selection("a/x, b/y\nb/y  c/z", "", "H", "unused"))
        self.assertEqual(r, {"mode": "list", "only": "a/x b/y c/z", "selection": "3 names from input only"})
        for only, base in (("a/x bad", ""), ("", "a b"), ("", "x;rm"), ("a/x", "main")):
            with self.assertRaises(ValueError, msg=(only, base)):
                gt.resolve_selection(only, base, "H", "unused")

    def test_r3_the_selector_and_its_faults(self):
        r = self.sel("names")
        self.assertEqual(r, {"mode": "list", "only": "a/x b/y", "selection": "2 names from select_tests.py over B..H"})
        with open(os.path.join(self.d, "names.py.argv")) as h:
            self.assertEqual(h.read(), "--base B --head H")
        self.assertEqual(self.sel("all")["mode"], "all")
        self.assertEqual(self.sel("empty"), {"mode": "list", "only": "", "selection": "0 names from select_tests.py over B..H"})
        for name in ("exit1", "missing", "bad", "mixed"):
            r = self.sel(name)
            self.assertEqual(r["mode"], "all", name)
            self.assertEqual(r["only"], "", name)
            self.assertTrue(r["selection"].startswith("ALL (selector fault:"), (name, r))


# ---------------------------------------------------------------- Render: the workflow's run blocks with recorded commands

PRELUDE = r"""
export PATH="/usr/bin:$PATH"
cargo() { echo "cargo $*" >> "$PLAN"; }
# ADR 1248: fed by a pipe it reads its input to the end, as the real one does, so the upstream line is recorded first
python() { if [ -p /dev/stdin ]; then cat > /dev/null; fi; echo "python $*" >> "$PLAN"; }
date() { echo 0; }
"""
GATE_STUBS = 'python3() { echo "python3 $*" >> "$PLAN"; }\ngh() { echo "gh $*" >> "$PLAN"; }\n'
DECIDE_STUBS = r"""
python3() { command python "$@"; }
python() { command python "$@"; }
art() { mkdir -p "order/gate-windows-latest-$1"; printf 'b\tt\tok\t1\t1\n' > "order/gate-windows-latest-$1/times.tsv"; }
gh() {
  echo "gh $*" >> "$PLAN"
  case "$*" in
    *"status=success"*) printf '201\n202\n' ;;
    *"runs/201/jobs"*) echo 0 ;;
    *"runs/202/jobs"*) echo 1 ;;
    *"runs/202 --jq .head_sha"*) echo sha202 ;;
    *"status=completed"*) printf '301\n302\n' ;;
    "run download 301"*) art 301; if [ -n "$SEL301" ]; then touch order/gate-windows-latest-301/selected.txt; fi ;;
    "run download 302"*) art 302 ;;
  esac
}
"""


def ctx_for(event, shards, k, mode="", only="", selection=""):
    """Values of the expressions of gate.yml for one rendered job."""
    n = str(shards)
    return {
        "inputs.os || 'windows-latest'": "windows-latest",
        "inputs.shards || '4'": "4" if event == "schedule" else n,
        "inputs.bisect": "" if event == "schedule" else "false",
        "inputs.bisect_minutes || 30": "30",
        "inputs.only": only if mode == "list" else "",
        "inputs.select_base": "",
        "github.token": "tok", "github.repository": "o/r", "github.event_name": event, "github.ref": "refs/heads/main",
        "github.sha": "headsha", "github.workspace": "/w", "github.run_id": "999",
        "matrix.shard": str(k),
        "needs.decide.outputs.n": n,
        "needs.decide.outputs.order_run": "777",
        "needs.decide.outputs.built": "",
        "needs.decide.outputs.last_green": "greensha",
        "needs.decide.outputs.n != '1' && format('-shard-{0}', matrix.shard) || ''": f"-shard-{k}" if n != "1" else "",
        "needs.decide.outputs.mode": mode,
        "needs.decide.outputs.only": only,
        "needs.decide.outputs.selection": selection,
    }


def expand(value, ctx):
    return re.sub(r"\$\{\{\s*(.+?)\s*\}\}", lambda m: ctx.get(m.group(1), m.group(0)), str(value))


def bash_step(run, env, stubs, tmp, ws):
    """Run one `run:` block as Actions does; returns (recorded commands, exit code, summary text, outputs)."""
    plan, summary, output = (f"{tmp}/{n}" for n in ("plan", "summary", "output"))
    for p in (plan, summary, output):
        open(p, "w").close()
    script = f"{tmp}/step.sh"
    with open(script, "w", encoding="utf-8", newline="\n") as h:
        h.write(PRELUDE + stubs + run)
    full = {k: v for k, v in os.environ.items() if not k.startswith(("GATE_", "GITHUB_", "SHARD", "SEL301"))}
    full.update(env, PLAN=plan, GITHUB_STEP_SUMMARY=summary, GITHUB_OUTPUT=output, RUNNER_TEMP=tmp + "/rt",
                GITHUB_SHA="headsha", GITHUB_REPOSITORY="o/r", GITHUB_WORKSPACE=ws)
    os.makedirs(tmp + "/rt", exist_ok=True)
    # by PATH, not CreateProcess's search, which tries System32 (WSL's bash) first
    r = subprocess.run([shutil.which("bash"), "--noprofile", "--norc", "-eo", "pipefail", script], cwd=ws, env=full,
                       stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    read = lambda p: open(p, encoding="utf-8", errors="replace").read().replace(tmp, "<tmp>")
    outs = dict(ln.split("=", 1) for ln in read(output).splitlines() if "=" in ln)
    return read(plan).splitlines(), r.returncode, read(summary), outs


def render_gate(text, ctx, tmp):
    """The plan of the gate job: per step, its label, `if:`, non-empty env, commands, exit code and summary text."""
    job = yaml.safe_load(text)["jobs"]["gate"]
    ws = os.path.join(tmp, "ws")
    os.makedirs(ws, exist_ok=True)
    jenv = {k: expand(v, ctx) for k, v in (job.get("env") or {}).items()}
    plan = []
    for s in job["steps"]:
        env = dict(jenv, **{k: expand(v, ctx) for k, v in (s.get("env") or {}).items()})
        env = {k: v for k, v in env.items() if v != ""}
        item = [s.get("name") or s.get("uses"), s.get("if"), sorted(env.items()), {k: expand(v, ctx) for k, v in (s.get("with") or {}).items()}]
        if "run" in s:
            item += list(bash_step(s["run"], env, GATE_STUBS, tmp, ws)[:3])
        plan.append(item)
    return plan


def render_decide(text, ctx, tmp, sel301=False):
    """The outputs of the decide job without inputs (steps whose `if:` needs an input are skipped)."""
    job = yaml.safe_load(text)["jobs"]["decide"]
    ws = os.path.join(tmp, "dws")
    os.makedirs(ws, exist_ok=True)
    outs = {}
    for s in job["steps"]:
        if s.get("if") == "inputs.only || inputs.select_base":
            continue
        env = {k: expand(v, ctx) for k, v in (s.get("env") or {}).items()}
        if sel301:
            env["SEL301"] = "1"
        if "run" not in s:
            continue
        outs[s.get("id")] = bash_step(s["run"], env, DECIDE_STUBS, tmp, ws)[3]
    step_out = lambda m: outs.get(m.group(1), {}).get(m.group(2), "")
    return {k: re.sub(r"\$\{\{\s*steps\.(\w+)\.outputs\.(\w+)\s*\}\}", step_out, v) for k, v in job["outputs"].items()}


class Render(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        # ADR 1248: gate.yml of BASE as a committed file (test_gate_render_order_f1243.py checks it against git show), so
        # a checkout without that commit (depth 2, as pr-check.yml's) runs these tests
        with open(BASE_YML, encoding="utf-8") as h:
            cls.base = h.read().replace("\r\n", "\n")
        with open(GATE_YML, encoding="utf-8") as h:
            cls.head = h.read().replace("\r\n", "\n")

    def setUp(self):
        self.tmp = tempfile.mkdtemp(prefix="f1186_render_").replace("\\", "/")

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def gate(self, text, ctx):
        d = tempfile.mkdtemp(dir=self.tmp).replace("\\", "/")
        return render_gate(text, ctx, d), d

    @unittest.skip("ADR 1134 amendment 1: record of the registered run; its expected suffix is not valid YAML")
    def test_d1_the_full_plan_per_shard_is_unchanged(self):
        for event, n in (("schedule", 4), ("workflow_dispatch", 1), ("workflow_dispatch", 4)):
            for k in range(1, n + 1):
                ctx = ctx_for(event, n, k)
                self.assertEqual(self.gate(self.head, ctx)[0], self.gate(self.base, ctx)[0], (event, n, k))
        name = lambda t: yaml.safe_load(t)["jobs"]["gate"]["name"]
        self.assertEqual(name(self.head), name(self.base) + SUFFIX)

    def test_d1b_the_full_plan_per_shard_is_unchanged(self):
        # an action's pinned version is not part of the plan: a version update must not fail this (maintainer, 2026-12-17)
        unpin = lambda t: re.sub(r"(uses: [\w./-]+)@[0-9a-f]{40}[^\n]*", r"\1", t)
        # the base with F-858's three lines (ADR 1161) and nothing else (ADR 1140 amendment 1)
        expected = self.base
        for old, new in (("--test edit_lock_f755 > gate-out/test_hooks.log", "--test edit_lock_f755 --test edit_lock_f855 > gate-out/test_hooks.log"),
                         ("python scripts/process_report.py --check --history > gate-out/process_report.txt 2>&1 || true\n",
                          "python scripts/process_report.py --check --history > gate-out/process_report.txt 2>&1 || true\n"
                          "          python scripts/gate_keep_edit_lock.py --tsv gate-out/times.tsv gate-out/times_hooks.tsv --out gate-out || true\n"),
                         ("--feature-binary edit_lock_f755=test-hooks", "--feature-binary edit_lock_f755=test-hooks --feature-binary edit_lock_f855=test-hooks")):
            self.assertEqual(expected.count(old), 1, old)
            expected = expected.replace(old, new)
        for event, n in (("schedule", 4), ("workflow_dispatch", 1), ("workflow_dispatch", 4)):
            for k in range(1, n + 1):
                ctx = ctx_for(event, n, k)
                self.assertEqual(self.gate(unpin(self.head), ctx)[0], self.gate(unpin(expected), ctx)[0], (event, n, k))
        name = lambda t: yaml.safe_load(t)["jobs"]["gate"]["name"]
        self.assertEqual(name(self.head), name(self.base) + SUFFIX_1)

    def test_d2_decide_is_unchanged_without_inputs_and_skips_a_selected_artifact(self):
        for event, n in (("schedule", 4), ("workflow_dispatch", 1), ("workflow_dispatch", 4)):
            ctx = ctx_for(event, n, 1)
            head, base = render_decide(self.head, ctx, self.tmp + "/h"), render_decide(self.base, ctx, self.tmp + "/b")
            self.assertEqual({k: head[k] for k in ("run", "last_green", "n", "shards", "order_run")}, base, (event, n))
            self.assertEqual((head["mode"], head["only"], head["selection"]), ("", "", ""))
        ctx = ctx_for("schedule", 4, 1)
        self.assertEqual(render_decide(self.head, ctx, self.tmp + "/h2", sel301=True)["order_run"], "302")
        self.assertEqual(render_decide(self.base, ctx, self.tmp + "/b2", sel301=True)["order_run"], "301")

    def step(self, plan, label):
        return next(p for p in plan if p[0].startswith(label))

    def test_d3_a_selected_run(self):
        names = "rcfd-core/tabular rcfd-project/edit_lock_f755"
        plan, d = self.gate(self.head, ctx_for("workflow_dispatch", 1, 1, "list", names, "2 names from input only"))
        cmd = [c for c in self.step(plan, "tests (scripts")[4] if c.startswith("python scripts/gate_test.py")]
        self.assertEqual(len(cmd), 1)
        self.assertTrue(cmd[0].endswith("--only-file <tmp>/rt/only.txt"), cmd)
        with open(d + "/rt/only.txt") as h:
            self.assertEqual(h.read().split("\n"), ["rcfd-core/tabular", "rcfd-project/edit_lock_f755", ""])
        self.assertTrue(os.path.isfile(d + "/ws/gate-out/selected.txt"))
        hooks = self.step(plan, "tests with the test-hooks")
        self.assertTrue(any(c.startswith("python scripts/gate_test.py --no-doc") for c in hooks[4]), hooks)
        self.assertTrue(self.step(plan, "summary")[6].startswith("### Selected gate at"))
        plan, _ = self.gate(self.head, ctx_for("workflow_dispatch", 1, 1, "list", "rcfd-core/tabular", "1 names from input only"))
        hooks = self.step(plan, "tests with the test-hooks")
        self.assertEqual((hooks[4], hooks[5]), ([], 0))
        sel_all, d = self.gate(self.head, ctx_for("workflow_dispatch", 1, 1, "all", "", "ALL (selector fault: x)"))
        full, _ = self.gate(self.head, ctx_for("workflow_dispatch", 1, 1))
        self.assertEqual(self.step(sel_all, "tests (scripts")[4], self.step(full, "tests (scripts")[4])
        self.assertTrue(os.path.isfile(d + "/ws/gate-out/selected.txt"))

    def test_d4_the_text_of_the_new_parts(self):
        doc = yaml.safe_load(self.head)
        inputs = doc[True]["workflow_dispatch"]["inputs"]
        for k in ("only", "select_base"):
            self.assertEqual((inputs[k]["type"], inputs[k]["default"]), ("string", ""), k)
        self.assertIn("!inputs.only && !inputs.select_base", doc["jobs"]["issues"]["if"])
        d = next(s for s in doc["jobs"]["decide"]["steps"] if s.get("id") == "d")["run"]
        self.assertIn('(.name | contains(", selected") | not)', d)
        for s in doc["jobs"]["decide"]["steps"]:
            self.assertNotIn("${{ inputs.", s.get("run", ""))
        self.assertEqual(doc["run-name"], "${{ (inputs.only || inputs.select_base) && 'Selected gate' || 'Full gate' }}")

    def test_d5_negative_control(self):
        changed = self.base.replace('--heartbeat 300 "${args[@]}"', '--heartbeat 300 --x "${args[@]}"')
        self.assertNotEqual(changed, self.base)
        ctx = ctx_for("schedule", 4, 1)
        self.assertNotEqual(self.gate(changed, ctx)[0], self.gate(self.base, ctx)[0])


# ---------------------------------------------------------------- EndToEnd: a fixture workspace built with cargo

FIXTURE = {
    "Cargo.toml": '[workspace]\nmembers = ["alpha", "beta"]\nresolver = "2"\n',
    "alpha/Cargo.toml": '[package]\nname = "alpha"\nversion = "0.1.0"\nedition = "2021"\n\n[features]\nx = []\n',
    "alpha/src/lib.rs": 'pub fn f() -> u32 {\n    if cfg!(feature = "x") { 2 } else { 1 }\n}\n\n#[test]\nfn lib_t() {}\n',
    "alpha/src/main.rs": "fn main() {}\n\n#[test]\nfn bin_t() {}\n",
    "alpha/tests/ta.rs": "#[test]\nfn ta1() {}\n\n#[test]\nfn ta2() {\n    assert!(alpha::f() >= 1);\n}\n",
    "beta/Cargo.toml": '[package]\nname = "beta"\nversion = "0.1.0"\nedition = "2021"\n\n[dev-dependencies]\n'
                       'alpha = { path = "../alpha", features = ["x"] }\n',
    "beta/src/lib.rs": "#[test]\nfn beta_t() {}\n",
    "beta/tests/tb.rs": "#[test]\nfn tb1() {\n    assert_eq!(alpha::f(), 2);\n}\n",
}


@unittest.skipUnless(os.environ.get("GATE_TEST_E2E") == "1", "set GATE_TEST_E2E=1 (builds a fixture workspace with cargo --release)")
class EndToEnd(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.dir = tempfile.mkdtemp(prefix="f1186_e2e_")
        for rel, body in FIXTURE.items():
            os.makedirs(os.path.dirname(os.path.join(cls.dir, rel)), exist_ok=True)
            with open(os.path.join(cls.dir, rel), "w", encoding="utf-8", newline="\n") as h:
                h.write(body)
        cls.env = dict(os.environ, CARGO_BUILD_JOBS="2", CARGO_TARGET_DIR=os.path.join(cls.dir, "target"))
        subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=cls.dir, env=cls.env, check=True)
        cls.only = os.path.join(cls.dir, "only.txt")
        with open(cls.only, "w") as h:
            h.write("alpha/ta\nbeta/beta\n")

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.dir, ignore_errors=True)

    def gate(self, *flags):
        tsv = os.path.join(self.dir, "times.tsv")
        r = subprocess.run([sys.executable, GATE, "--heartbeat", "0", "--tsv", tsv, "--only-file", self.only, *flags], cwd=self.dir,
                           env=self.env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        out = r.stdout.decode("utf-8", "replace").replace("\r\n", "\n")
        print(f"\n--- gate_test --only-file {flags}: exit {r.returncode}\n{out}")
        with open(tsv, encoding="utf-8") as h:
            rows = [tuple(ln.split("\t")[:3]) for ln in h.read().splitlines()[1:]]
        return r.returncode, out, rows

    def test_e1_only_the_listed_binaries_run(self):
        code, out, rows = self.gate()
        self.assertEqual(code, 0)
        self.assertEqual(sorted(rows), [("beta", "beta_t", "ok"), ("ta", "ta1", "ok"), ("ta", "ta2", "ok")])
        self.assertIn("gate_test: selected 2 of 5 test binaries", out)

    def test_e2_the_narrowed_build_makes_the_full_builds_executables(self):
        code, out, _ = self.gate()
        self.assertEqual(code, 0)
        narrowed = sorted(os.path.basename(p) for p in re.findall(r"^\s+Running .+? \((.+)\)$", out, re.M))
        env = dict(self.env, CARGO_TARGET_DIR=os.path.join(self.dir, "target-full"))
        full = subprocess.run(["cargo", "test", "--workspace", "--release", "--no-run", "--message-format=json"], cwd=self.dir, env=env,
                              stdout=subprocess.PIPE, check=True).stdout.decode()
        exes = [json.loads(ln) for ln in full.splitlines() if ln.startswith("{")]
        exes = [os.path.basename(m["executable"]) for m in exes if m.get("reason") == "compiler-artifact" and m.get("executable")]
        print("narrowed", narrowed, "\nfull", sorted(exes))
        self.assertEqual(len(narrowed), 2)
        self.assertTrue(set(narrowed) <= set(exes), (narrowed, exes))

    def test_e3_two_shards_run_the_selection_once(self):
        _, _, rows = self.gate()
        parts = []
        for k in (1, 2):
            code, _, r = self.gate("--shard", f"{k}/2")
            self.assertEqual(code, 0)
            parts += r
        self.assertEqual(Counter(parts), Counter(rows))
        self.assertEqual(len(parts), 3)


if __name__ == "__main__":
    unittest.main()
