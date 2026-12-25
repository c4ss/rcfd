#!/usr/bin/env python3
"""Whether a job of .github/workflows/ci.yml concerns the change of a pull request (ADR 1519, F-1407).

    python scripts/ci_scope.py --job JOB [--base HEAD^1] [--head HEAD] [--root DIR] [--event NAME]

It prints `run=true` or `run=false` for $GITHUB_OUTPUT, and the reason on standard error; exit 0. The job's other steps
run unless the answer is false, so its name reports whatever the answer (a required check has to). JOB is one of JOBS.
Every job runs for another event than `pull_request`, for a fault, and when scripts/select_tests.py selects everything; and
each when its own text in ci.yml, what stands above the jobs, or this file changes. Beyond that:
 - the Rust jobs (clippy, unit-tests, min-toolchain) for a Rust source or any file under src/ of a crate, a manifest, the
   lock file, a toolchain or lint setting, and a deleted file that some Rust source reads; unit-tests also when the
   selector selects the library or a binary of a crate, unless a source only names a folder the file lies in (pr-check.yml
   runs those);
 - studio-web for its own files, what the packaged engine is built from (a source or manifest of ENGINE's crates and of what
   they depend on, the lock file for one of these, a file such a source names), a file that a Studio test names, and
   the folders of FOLDERS, which Studio tests copy whole.
Python 3.9 standard library only; it starts git, no cargo.
"""
import argparse
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import push_main as pm  # noqa: E402
import select_tests as st  # noqa: E402
import select_tests_replay as rp  # noqa: E402

CI, OWN = ".github/workflows/ci.yml", "scripts/ci_scope.py"
RUST = ("clippy", "unit-tests", "min-toolchain")
STUDIO = "studio-web"
JOBS = RUST + (STUDIO,)
STUDIO_DIR = "apps/studio-web/"
# the packages ci.yml's Studio job builds the engine from
ENGINE = ("rcfd-cli", "rcfd-runner", "rcfd-mcp", "rcfd-workspace", "rcfd-api")
# the scripts and the page the Studio job's own steps read
STUDIO_FILES = ("scripts/check_studio_artifacts.py", "scripts/third_party_licenses.py", "THIRD_PARTY_LICENSES.md")
# the folders outside the Studio that its tests copy or list whole; `docs` or `crates` in a test is only a part of a path
FOLDERS = ("cases/", "example-projects/")
SETTINGS = ("rust-toolchain", "rust-toolchain.toml", "clippy.toml", ".clippy.toml")


def job_texts(text):
    """{job: its text} of a workflow, comment and empty lines left out; the key "" is what stands above the jobs."""
    lines = [ln.rstrip() for ln in text.splitlines() if ln.strip() and not ln.lstrip().startswith("#")]
    out, key, inside = {"": []}, "", False
    for ln in lines:
        if ln == "jobs:":
            inside = True
        m = re.match(r"  ([\w-]+):$", ln) if inside else None
        if m:
            key = m[1]
        out.setdefault(key, []).append(ln)
    return {k: "\n".join(v) for k, v in out.items()}


def workflow_changed(old, new, job):
    """Whether the job's text or what stands above the jobs differs between two texts of ci.yml."""
    a, b = job_texts(old), job_texts(new)
    return a[""] != b[""] or a.get(job) != b.get(job)


def setting(f):
    return f in SETTINGS or f.startswith(".cargo/") or f.rsplit("/", 1)[-1] == "Cargo.toml"


def crate_source(f, crates):
    """The crate whose sources `f` belongs to: a file under src/, its build script or its manifest; else None."""
    c = (pm.touched_crates([f], crates) or [None])[0]
    rest = f[len(crates[c]["dir"].rstrip("/")) + 1:] if c else ""
    return c if rest.startswith("src/") or rest in ("build.rs", "Cargo.toml") else None


def wants(job, files, deleted, model, srcs, sel, lock):
    """The reason why `job` concerns the change, or None. `sel` is the selector's selection, `lock` its lock_crates."""
    crates = model["crates"]
    if sel == st.ALL:
        return "the selector selects everything"
    if job in RUST:
        for f in files:
            if setting(f) or f == "Cargo.lock" or crate_source(f, crates) or (f.startswith("crates/") and f.endswith(".rs")):
                return f
        if job == "unit-tests":
            units = {(t["crate"], t["binary"]) for t in model["targets"] if t["kind"] != "test"}
            for k in sorted(set(sel) & units):
                if not sel[k].endswith("(folder)"):
                    return f"{'/'.join(k)}: {sel[k]}"
        for f in deleted:
            if any(p.endswith(".rs") and st.how_read(d, f) == "direct" for p, d in srcs.items()):
                return f"{f} is deleted and a Rust source names it"
        return None
    engine = {c for e in ENGINE if e in crates for c in {e} | st.closure(crates, e)}
    for f in files:
        if f.startswith(STUDIO_DIR) or f in STUDIO_FILES or setting(f):
            return f
        c = crate_source(f, crates)
        if c in engine:
            return f"{f}: the engine is built from {c}"
        if f == "Cargo.lock" and (lock is None or lock & engine):
            return f
        if f.startswith(FOLDERS):
            return f
        for p, d in srcs.items():
            if p.startswith(STUDIO_DIR) and st.how_read(d, f) == "direct":
                return f"{p} names {f}"
            if not c and st.how_read(d, f) == "direct" and crate_source(p, crates) in engine:
                return f"{p} names {f} and is a source of the engine"
    return None


def scope(root, base, head, jobs=JOBS, caches=({}, {})):
    """{job: reason or None} of base..head."""
    def names(*a):
        return [f for f in st.git(root, "diff", "--name-only", "--no-renames", *a, base, head).decode("utf-8", "replace").splitlines() if f]
    files, deleted = names(), names("--diff-filter=D")
    if OWN in files:
        return dict.fromkeys(jobs, OWN)
    blobs = st.tree_blobs(root, head)
    model, srcs = rp.tree_model(root, blobs, {}, caches[0]), st.tree_sources(root, head, caches[1], blobs)
    lock = st.lock_crates(root, base, head, files, model["crates"])
    sel = st.select(files, model, srcs, pins=st.pin_only(root, base, head, files), lock=lock)[0]
    old, new = (st.git(root, "show", f"{r}:{CI}").decode("utf-8") for r in (base, head)) if CI in files else ("", "")
    out = {}
    for j in jobs:
        out[j] = f"its text in {CI}" if CI in files and workflow_changed(old, new, j) else wants(j, files, deleted, model, srcs, sel, lock)
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--job", required=True, choices=JOBS)
    ap.add_argument("--base", default="HEAD^1")
    ap.add_argument("--head", default="HEAD")
    ap.add_argument("--root", default=".")
    ap.add_argument("--event", default=os.environ.get("GITHUB_EVENT_NAME", ""))
    a = ap.parse_args(argv)
    if a.event != "pull_request":
        run, why = True, f"event {a.event or 'unknown'}"
    else:
        try:
            why = scope(os.path.abspath(a.root), a.base, a.head, (a.job,))[a.job]
            run, why = why is not None, why or "nothing of this change reaches it"
        except Exception as e:  # noqa: BLE001  (a fault runs the job)
            run, why = True, f"fault, the job runs: {e!r}"
    print(f"ci_scope: {a.job}: {'runs' if run else 'nothing to do'} ({why})", file=sys.stderr)
    print(f"run={'true' if run else 'false'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
