#!/usr/bin/env python3
"""A pull request's required check (ADR 1168, F-1195), the logic of .github/workflows/pr-check.yml.

    python scripts/pr_check.py plan --base REV --head REV [--root DIR] [--selector PATH] [--metadata FILE]
    python scripts/pr_check.py mutations PATCH...
    python scripts/pr_check.py mutations --base REV --head REV --shard K/N --digest D
    python scripts/pr_check.py every
    python scripts/pr_check.py mutations --every --shard K/N --digest D
    python scripts/pr_check.py names --base REV --head REV --digest D
    python scripts/pr_check.py verdict        (reads PLAN_MODE, PLAN_PATCHES and NEEDS, the JSON of the jobs' needs)

plan prints `key=value` lines for $GITHUB_OUTPUT:
  mode     list, all or none: the selector's names (scripts/select_tests.py over base..head, by gate_test's
           resolve_selection), ALL, or no name. Any fault of the selector is mode all. A list that is not empty also
           runs rcfd-api/baseline_hashes; mode none builds no test binary.
  only     the names of a list, separated by spaces
  only_digest  of these names; the jobs compare their own selection with it (as patch_digest)
  shards   [1, 2, 3, 4] for all; for a list one shard for each LIST_SHARD names begun, at most 4 (ADR 1511)
  hooks    true when rcfd-project/edit_lock_f755 runs (listed, or mode all): gate.yml's test-hooks step
  patches  the mutation patches to verify, separated by spaces: every tracked *.mutation.patch that is in the diff,
           patches a changed file, or lies under a crate the diff touches and has its test binary among the names (ADR
           1517; mode all, and a command that names no binary: whatever the names). A fault of this step selects every patch.
  studio   true when a selected patch lies under apps/studio-web/
  mutation_shards  the matrix of the job `mutations` (ADR 1511, F-1401): shard, of, studio (a Studio patch in it) and
           os, the runner: UBUNTU_PATCHES have a shard of their own on Ubuntu (ADR 1527, F-1418)
  patch_digest     of the selected list, empty when no patch is selected; the job compares its own selection with it
  summary  one line
`only` and `patches` stay out of the job's outputs: several hundred names fit in no Windows environment variable.
plan then exits 1, naming them on standard error, when any tracked *.mutation.patch does not pass `git apply --check`
(push_main.stale_patches; F-1242, ADR 1247): every patch, whatever the diff, with no exception.
every prints mutation_shards, patch_digest and a summary for all tracked patches, and mutations --every verifies one part
of them: the weekly run (.github/workflows/mutations-weekly.yml, ADR 1517).
names selects again and prints the names one per line; it exits 2 when their digest is not the plan's.
mutations verifies each patch by push_main.verify_patch (apply, its `# expect-fail:` command must fail, remove) with
caught_by (the output must show that the patch's own test failed; ADR 1518, F-1406), and
exits 1 when any is not caught; with --shard it selects the patches again and verifies part K of N, and exits 2 before
any patch when the digest or the count of shards is not the plan's. verdict exits 1 unless plan succeeded, tests succeeded (or was skipped in mode none)
and mutations succeeded (or was skipped with no patch).
Python 3.9 standard library only.
"""
import argparse
import hashlib
import json
import math
import os
import re
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gate_test as gt  # noqa: E402
import push_main as pm  # noqa: E402
import select_tests as st  # noqa: E402

BASELINE = "rcfd-api/baseline_hashes"
HOOKS = "rcfd-project/edit_lock_f755"
SHARDS_ALL = 4  # the scheduled gate's shards (ADR 0653 Amendment 4)
LIST_SHARD = 500  # names of a list in one shard of the tests; a shard of everything has about 350 (ADR 1511 amendment 1)
# Seconds counted per patch, by the crate its command tests: measured, ADR 1511 amendment 2. The new times stand in the result lines.
PATCH_SECONDS = {"rcfd-api": 152, "rcfd-workspace": 146, "rcfd-mcp": 92, "rcfd-cli": 84, "rcfd-fem": 70, "rcfd-post": 68,
                 "rcfd-fv": 67, "rcfd-mesh": 48, "rcfd-turb": 47, "rcfd-io": 39, "rcfd-particles": 35, "rcfd-runner": 32,
                 "rcfd-project": 18, "rcfd-linalg": 17, "rcfd-core": 11}
OTHER_CRATE_SECONDS, STUDIO_SECONDS, SCRIPT_SECONDS = 82, 28, 11
SHARD_SECONDS = 6000  # of counted time in one shard of the mutations
MUTATION_SHARDS_MAX = 8  # of the 20 hosted jobs at once, 8 are ci.yml's and 4 the tests'
STUDIO = "apps/studio-web/"
WINDOWS, UBUNTU = "windows-latest", "ubuntu-24.04"
# Patches that a Windows runner cannot judge, each with the reason; verified in a shard of their own on UBUNTU (ADR 1527, F-1418).
UBUNTU_PATCHES = {
    "apps/studio-web/tests/e2e/workspace-first-open.spec.mutation.patch":
        "its test needs a WebGPU adapter and skips on windows-latest, which has none (ADR 0818, amendment 3)",
    "apps/studio-web/tests/e2e/crash-notice-f1402.ended.spec.mutation.patch":
        "its test needs a core dump by Linux and skips elsewhere (ADR 1514)",
    "apps/studio-web/tests/e2e/crash-notice-f1402.spec.mutation.patch":
        "its test needs a core dump by Linux and skips elsewhere (ADR 1514)",
    "crates/rcfd-cli/tests/solid_contact_fit_f1694.mutation.patch":
        "on windows-latest the test passes with the fault in place, probably because the memory watch starts too late for so short "
        "a run (not measured); on Linux it is caught (ADR 1779, amendment 4)",
}
PATCHED = re.compile(r"^diff --git a/(\S+) b/(\S+)", re.M)


def patched_files(text):
    """The files a patch changes, by its `diff --git a/X b/Y` lines."""
    return {f for pair in PATCHED.findall(text) for f in pair}


def test_binary(text):
    """`crate/binary` of the test a patch's command runs, by its `-p` and its `--test` or `--lib`; None without them."""
    cmd = pm.expect_fail(text) or ""
    crate, test = re.search(r"\s-p\s+(\S+)", cmd), re.search(r"\s--test\s+(\S+)", cmd)
    if not crate or not (test or re.search(r"\s--lib(\s|$)", cmd)):
        return None
    return f"{crate[1]}/{(test or crate)[1].replace('-', '_')}"


# verified when a file that drives the test run changes (select_tests.DRIVERS, ADR 1519 D1): its test is one of SMOKE
SMOKE_PATCH = "crates/rcfd-particles/tests/breakup_momentum_f323.mutation.patch"


def select_patches(files, crates, patches, names=None):
    """The patches of `patches` ({path: text}) to verify for the changed `files`: in the diff, patching a changed file, or
    under a touched crate of `crates` (select_tests' model). With `names`, the selected test binaries, a patch chosen by its
    crate alone needs its own among them (ADR 1517). A file that drives the test run adds SMOKE_PATCH."""
    changed = set(files) | ({SMOKE_PATCH} if any(map(st.DRIVERS.fullmatch, files)) else set())
    touched = set(pm.touched_crates(files, crates))
    out = []
    for p, text in sorted(patches.items()):
        owner = (pm.touched_crates([p], crates) or [None])[0]
        binary = None if names is None else test_binary(text)
        by_crate = owner and owner in touched and (binary is None or binary in names)
        if p in changed or by_crate or patched_files(text) & changed:
            out.append(p)
    return out


def digest(names):
    """A short digest of a selected list; empty for an empty one."""
    return hashlib.sha256("\n".join(names).encode("utf-8")).hexdigest()[:16] if names else ""


def test_shards(mode, names):
    """The shards of the tests."""
    return list(range(1, (SHARDS_ALL if mode == "all" else max(1, min(SHARDS_ALL, math.ceil(len(names) / LIST_SHARD)))) + 1))


def split(root, patches):
    """The parts of `patches`, one list per shard: each patch in exactly one, those of one crate and test binary together,
    neighbours in path order in the same shard, about equal counted seconds. Those of UBUNTU_PATCHES are the last part."""
    groups = {}  # (crate, test binary) -> [seconds, paths], in the order of the first path
    for p in patches:
        if p in UBUNTU_PATCHES:
            continue
        with open(os.path.join(root, p), encoding="utf-8", errors="replace") as f:
            cmd = pm.expect_fail(f.read()) or p
        crate, test = (re.search(rf"\s{o}\s+(\S+)", cmd) for o in ("-p", "--test"))
        sec = (STUDIO_SECONDS if p.startswith(STUDIO) else PATCH_SECONDS.get(crate[1], OTHER_CRATE_SECONDS) if crate
               else SCRIPT_SECONDS)
        g = groups.setdefault((crate and crate[1], test[1] if test else cmd), [0, []])
        g[0] += sec
        g[1].append(p)
    total = sum(sec for sec, _ in groups.values())
    n = min(MUTATION_SHARDS_MAX, math.ceil(total / SHARD_SECONDS))
    parts, done = [[] for _ in range(n)], 0
    for sec, paths in groups.values():
        parts[int((done + sec / 2) * n / total)] += paths
        done += sec
    return [part for part in [*parts, [p for p in patches if p in UBUNTU_PATCHES]] if part]


def shard_matrix(root, patches):
    """The matrix of a job that verifies `patches`: one entry for each part of split."""
    parts = split(root, patches)
    return [{"shard": k, "of": len(parts), "studio": any(p.startswith(STUDIO) for p in part),
             "os": UBUNTU if part[0] in UBUNTU_PATCHES else WINDOWS} for k, part in enumerate(parts, 1)]


def on_ubuntu(patches):
    """The end of a plan's summary: the patches of `patches` verified on UBUNTU, by name."""
    own = [p for p in patches if p in UBUNTU_PATCHES]
    return f"; on {UBUNTU}: {' '.join(own)}" if own else ""


def tracked_patches(root):
    """{path: text} of every tracked *.mutation.patch in the checkout `root`."""
    names = st.git(root, "ls-files", "-z", "--", "*.mutation.patch").decode("utf-8", "replace").split("\0")
    out = {}
    for n in filter(None, names):
        with open(os.path.join(root, n), encoding="utf-8", errors="replace") as f:
            out[n] = f.read()
    return out


def metadata(root, path=None):
    if path:
        with open(path, encoding="utf-8") as f:
            return json.load(f)
    return json.loads(subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=root,
                                     stdout=subprocess.PIPE, check=True).stdout)


def plan(root, base, head, selector, meta_path=None):
    """The outputs of the plan job, as an ordered list of (key, value)."""
    sel = dict(gt.resolve_selection("", base, head, selector))
    mode, names, why = sel["mode"], sel["only"].split(), sel["selection"]
    if mode == "list" and not names:
        mode = "none"
    if mode == "list" and BASELINE not in names:
        names.append(BASELINE)
    try:
        files = [f for f in st.git(root, "diff", "--name-only", "--no-renames", base, head).decode("utf-8", "replace")
                 .splitlines() if f]
        patches = select_patches(files, st.model_from_metadata(metadata(root, meta_path))["crates"], tracked_patches(root),
                                 None if mode == "all" else names)
    except Exception as e:  # noqa: BLE001  (a fault selects every patch)
        print(f"pr_check: fault in the patch selection, every patch is selected: {e!r}", file=sys.stderr)
        patches = sorted(tracked_patches(root))
    shards = test_shards(mode, names)
    matrix = shard_matrix(root, patches)
    return [("mode", mode), ("only", " ".join(names)), ("only_digest", digest(names)), ("shards", json.dumps(shards)),
            ("hooks", "true" if mode == "all" or HOOKS in names else "false"), ("patches", " ".join(patches)),
            ("studio", "true" if any(p.startswith(STUDIO) for p in patches) else "false"),
            ("mutation_shards", json.dumps(matrix)), ("patch_digest", digest(patches)),
            ("summary", f"mode {mode}: {why}; {len(names)} names; {len(patches)} mutation patches in {len(matrix)} shards"
             + on_ubuntu(patches))]


VALUE_FLAGS = {"-p", "--package", "--test", "--bin", "--example", "--bench", "--features", "-F", "--target-dir", "--target",
               "--manifest-path", "--profile", "-j", "--jobs", "--color", "--skip", "--test-threads", "--format", "--message-format"}
CARGO_LIST = re.compile(r"^failures:\n((?:    \S.*\n)+)\n+test result: FAILED", re.M)  # the names, after the tests' own output
UNITTEST = re.compile(r"^FAIL: \S+ \(\S+\)", re.M)  # not ERROR: a missing module or tool gives that with or without the patch
PLAYWRIGHT = re.compile(r"^ +\d+ failed\n +\[[^\]\n]+\] \S+ \S+\.spec\.ts:\d+", re.M)


def test_filters(cmd):
    """(name filters, whether --exact) of the `cargo test` in a command."""
    words = re.split(r"\s(?:&&|\|\||;|\|)\s", cmd[cmd.index("cargo test") + len("cargo test"):])[0].replace('"', "").split()
    names = [w for before, w in zip([""] + words, words) if not w.startswith("-") and before not in VALUE_FLAGS]
    return names, "--exact" in words


def caught_by(text, cmd, out, again):
    """None when the failure `out` of a patch's command shows the patch caught, else the reason why it does not count."""
    out = re.sub(r"\x1b\[[0-9;]*m", "", out).replace("\r\n", "\n")
    stops = re.match(r"[^\n]*\n# stops-the-build:[ \t]*(\S[^\r\n]*)", text)
    if stops:
        return None if stops[1].strip() in out else f"its output does not hold the text of stops-the-build: {stops[1].strip()}"
    if "cargo test" not in cmd:
        if UNITTEST.search(out) or PLAYWRIGHT.search(out) or again() == 0:
            return None
        return "no failed test is named in its output, and it fails without the patch too"
    names, exact = test_filters(cmd)
    failed = [n.strip() for part in CARGO_LIST.findall(out) for n in part.splitlines()]
    failed = [n.removesuffix(" - should panic") for n in failed]
    if any(not names or any(n == w if exact else w in n for w in names) for n in failed):
        return None
    if failed:
        return f"another test than its own failed: {' '.join(failed[:5])}"
    if re.search(r"^error: could not compile|^error\[E\d+\]", out, re.M):
        return "the build failed, so its test did not run (a patch meant to stop the build says so: # stops-the-build: <text>)"
    if re.search(r"^error: no (?:\w+ )?target|^error: package ID specification", out, re.M):
        return "cargo knows no such target"
    if not re.search(r"^running [1-9]\d* tests?$", out, re.M):
        return "no test ran"
    return "the test program ended without naming a failed test"


# Cargo could not replace a program that still runs: a run that an earlier patch's failed test left behind (ADR 1518, amendment 5).
HELD = re.compile(r"^error: failed to (?:remove|link or copy) [^\n]*\n(?:[^\n]*\n){0,6}?[^\n]*\(os error (?:5|32)\)", re.M)
HELD_WAITS = (15, 30, 60, 120, 240, 240)  # seconds; such a run ends by itself


def unheld(cmd, cwd, sleep=None):
    """The command's result; run again after each of HELD_WAITS while its build cannot replace a program that still runs."""
    got = pm.sh(cmd, cwd, capture=True)
    for wait in HELD_WAITS:
        if not got[0] or not HELD.search(got[2].replace("\r\n", "\n")):
            break
        print(f"pr_check: a program of an earlier test still runs and holds its file; again in {wait} s", flush=True)
        (sleep or time.sleep)(wait)
        got = pm.sh(cmd, cwd, capture=True)
    return got


def run_command(cmd, cwd):
    """A patch's command, its output kept. The tests of rcfd-mcp and rcfd-runner start the programs beside their own, which
    `cargo test -p` does not build: they are built first, from the patched tree; without them the tests fail whatever
    the patch does (ADR 1518, amendment 4)."""
    if re.search(r"\bcargo test\b.*\s-p\s+rcfd-(?:mcp|runner)\s", cmd):
        where = re.search(r"\s--target-dir\s+\S+", cmd)
        built = unheld("cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp" + (where[0] if where else ""), cwd)
        if built[0]:
            return built
    return unheld(cmd, cwd)


def mutations(root, patches, run=run_command):
    """Verify each patch; 0 when every one is caught, 1 otherwise. A patch that cannot be removed stops at once."""
    bad = []
    for p in patches:
        t0 = time.time()
        ok, msg = pm.verify_patch(root, p, run=run, judge=caught_by)
        print(f"pr_check: mutation {msg} ({time.time() - t0:.0f} s)", flush=True)
        if not ok:
            bad.append(p)
            if "could not remove" in msg:
                break
    print(f"pr_check: {len(patches) - len(bad)} of {len(patches)} mutations caught" + (f"; not: {' '.join(bad)}" if bad else ""))
    return 1 if bad else 0


def shard_part(root, patches, shard, want):
    """The patches of shard "K/N"; a ValueError when the selection or its split is not the plan's."""
    k, n = map(int, shard.split("/"))
    if digest(patches) != want:
        raise ValueError(f"the {len(patches)} patches selected here are not the plan's (digest {digest(patches)}, plan {want})")
    parts = split(root, patches)
    if len(parts) != n or not 1 <= k <= n:
        raise ValueError(f"shard {shard}, but the patches split into {len(parts)}")
    return parts[k - 1]


def verdict(mode, patches, needs):
    """(ok, reason) of the required check from the plan's mode and patches and the needs' results."""
    res = {k: (v or {}).get("result") for k, v in needs.items()}
    if res.get("plan") != "success":
        return False, f"plan: {res.get('plan')}"
    for job, idle in (("tests", mode == "none"), ("mutations", not patches.strip())):
        r = res.get(job)
        if not (r == "success" or (idle and r == "skipped")):
            return False, f"{job}: {r}"
    return True, "every job as planned"


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("plan")
    p.add_argument("--base", required=True)
    p.add_argument("--head", default="HEAD")
    p.add_argument("--root", default=".")
    p.add_argument("--selector", default=os.path.join(HERE, "select_tests.py"))
    p.add_argument("--metadata")
    m = sub.add_parser("mutations")
    m.add_argument("patches", nargs="*")
    m.add_argument("--root", default=".")
    m.add_argument("--base")
    m.add_argument("--head", default="HEAD")
    m.add_argument("--shard", help="K/N")
    m.add_argument("--every", action="store_true", help="of all tracked patches, not of a diff's")
    sub.add_parser("every").add_argument("--root", default=".")
    m.add_argument("--digest", default="")
    m.add_argument("--selector", default=os.path.join(HERE, "select_tests.py"))
    m.add_argument("--metadata")
    n = sub.add_parser("names")
    n.add_argument("--base", required=True)
    n.add_argument("--head", default="HEAD")
    n.add_argument("--digest", required=True)
    n.add_argument("--root", default=".")
    n.add_argument("--selector", default=os.path.join(HERE, "select_tests.py"))
    n.add_argument("--metadata")
    sub.add_parser("verdict")
    a = ap.parse_args(argv)
    if a.cmd == "plan":
        root = os.path.abspath(a.root)
        base, head = (st.git(root, "rev-parse", r).decode().strip() for r in (a.base, a.head))
        for k, v in plan(root, base, head, a.selector, a.metadata):
            print(f"{k}={v}")
        stale = pm.stale_patches(root)
        if stale:
            print("pr_check: mutation patches that do not apply (git apply --check): " + " ".join(stale), file=sys.stderr)
        return 1 if stale else 0
    if a.cmd == "every":
        root = os.path.abspath(a.root)
        patches = sorted(tracked_patches(root))
        matrix = shard_matrix(root, patches)
        print(f"mutation_shards={json.dumps(matrix)}\npatch_digest={digest(patches)}\n"
              f"summary=every tracked mutation patch: {len(patches)} in {len(matrix)} shards{on_ubuntu(patches)}")
        return 0
    if a.cmd == "names":
        root = os.path.abspath(a.root)
        base, head = (st.git(root, "rev-parse", r).decode().strip() for r in (a.base, a.head))
        names = dict(plan(root, base, head, a.selector, a.metadata))["only"].split()
        if digest(names) != a.digest:
            print(f"pr_check: the {len(names)} names selected here are not the plan's (digest {digest(names)}, plan {a.digest})",
                  file=sys.stderr)
            return 2
        print("\n".join(names))
        return 0
    if a.cmd == "mutations":
        root, patches = os.path.abspath(a.root), a.patches
        if a.shard:
            if a.every:
                patches = sorted(tracked_patches(root))
            else:
                base, head = (st.git(root, "rev-parse", r).decode().strip() for r in (a.base, a.head))
                patches = dict(plan(root, base, head, a.selector, a.metadata))["patches"].split()
            try:
                patches = shard_part(root, patches, a.shard, a.digest)
            except ValueError as e:
                print(f"pr_check: {e}", file=sys.stderr)
                return 2
            print(f"pr_check: shard {a.shard}, {len(patches)} patches", flush=True)
        return mutations(root, patches)
    ok, why = verdict(os.environ.get("PLAN_MODE", ""), os.environ.get("PLAN_PATCHES", ""), json.loads(os.environ.get("NEEDS", "{}")))
    print(f"required check: {'green' if ok else 'red'} ({why})")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
