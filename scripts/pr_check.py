#!/usr/bin/env python3
"""A pull request's required check (ADR 1168, F-1195), the logic of .github/workflows/pr-check.yml.

    python scripts/pr_check.py plan --base REV --head REV [--root DIR] [--selector PATH] [--metadata FILE]
    python scripts/pr_check.py mutations PATCH...
    python scripts/pr_check.py verdict        (reads PLAN_MODE, PLAN_PATCHES and NEEDS, the JSON of the jobs' needs)

plan prints `key=value` lines for $GITHUB_OUTPUT:
  mode     list, all or none: the selector's names (scripts/select_tests.py over base..head, by gate_test's
           resolve_selection), ALL, or no name. Any fault of the selector is mode all. A list that is not empty also
           runs rcfd-api/baseline_hashes; mode none builds no test binary.
  only     the names of a list, separated by spaces
  shards   [1] for a list, [1, 2, 3, 4] for all
  hooks    true when rcfd-project/edit_lock_f755 runs (listed, or mode all): gate.yml's test-hooks step
  patches  the mutation patches to verify, separated by spaces: every tracked *.mutation.patch that is in the diff, lies
           under a crate the diff touches, or patches a changed file. A fault of this step selects every patch.
  studio   true when a selected patch lies under apps/studio-web/
  summary  one line
plan then exits 1, naming them on standard error, when any tracked *.mutation.patch does not pass `git apply --check`
(push_main.stale_patches; F-1242, ADR 1247): every patch, whatever the diff, with no exception.
mutations verifies each patch by push_main.verify_patch (apply, its `# expect-fail:` command must fail, remove) and
exits 1 when any is not caught. verdict exits 1 unless plan succeeded, tests succeeded (or was skipped in mode none)
and mutations succeeded (or was skipped with no patch).
Python 3.9 standard library only.
"""
import argparse
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gate_test as gt  # noqa: E402
import push_main as pm  # noqa: E402
import select_tests as st  # noqa: E402

BASELINE = "rcfd-api/baseline_hashes"
HOOKS = "rcfd-project/edit_lock_f755"
SHARDS_ALL = 4  # the scheduled gate's shards (ADR 0653 Amendment 4)
PATCHED = re.compile(r"^diff --git a/(\S+) b/(\S+)", re.M)


def patched_files(text):
    """The files a patch changes, by its `diff --git a/X b/Y` lines."""
    return {f for pair in PATCHED.findall(text) for f in pair}


def select_patches(files, crates, patches):
    """The patches of `patches` ({path: text}) to verify for the changed `files`: in the diff, under a touched crate of
    `crates` (select_tests' model), or patching a changed file."""
    changed = set(files)
    touched = set(pm.touched_crates(files, crates))
    out = []
    for p, text in sorted(patches.items()):
        owner = (pm.touched_crates([p], crates) or [None])[0]
        if p in changed or (owner and owner in touched) or patched_files(text) & changed:
            out.append(p)
    return out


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
        patches = select_patches(files, st.model_from_metadata(metadata(root, meta_path))["crates"], tracked_patches(root))
    except Exception as e:  # noqa: BLE001  (a fault selects every patch)
        print(f"pr_check: fault in the patch selection, every patch is selected: {e!r}", file=sys.stderr)
        patches = sorted(tracked_patches(root))
    shards = list(range(1, SHARDS_ALL + 1)) if mode == "all" else [1]
    return [("mode", mode), ("only", " ".join(names)), ("shards", json.dumps(shards)),
            ("hooks", "true" if mode == "all" or HOOKS in names else "false"), ("patches", " ".join(patches)),
            ("studio", "true" if any(p.startswith("apps/studio-web/") for p in patches) else "false"),
            ("summary", f"mode {mode}: {why}; {len(names)} names; {len(patches)} mutation patches")]


def mutations(root, patches, run=pm.sh):
    """Verify each patch; 0 when every one is caught, 1 otherwise. A patch that cannot be removed stops at once."""
    bad = []
    for p in patches:
        ok, msg = pm.verify_patch(root, p, run=run)
        print("pr_check: mutation " + msg, flush=True)
        if not ok:
            bad.append(p)
            if "could not remove" in msg:
                break
    print(f"pr_check: {len(patches) - len(bad)} of {len(patches)} mutations caught" + (f"; not: {' '.join(bad)}" if bad else ""))
    return 1 if bad else 0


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
    if a.cmd == "mutations":
        return mutations(os.path.abspath(a.root), a.patches)
    ok, why = verdict(os.environ.get("PLAN_MODE", ""), os.environ.get("PLAN_PATCHES", ""), json.loads(os.environ.get("NEEDS", "{}")))
    print(f"required check: {'green' if ok else 'red'} ({why})")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
