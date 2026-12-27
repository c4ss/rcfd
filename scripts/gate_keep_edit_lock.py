"""Keep the project folders of a failed edit-lock test of the gate (ADR 1161, F-858).

    gate_keep_edit_lock.py --tsv TIMES.tsv [TIMES.tsv ...] --out DIR

For each of the binaries edit_lock_f751, edit_lock_f755 and edit_lock_f855 with a FAILED or TIMEOUT row in the tsv files,
the folders `rcfd-project-fNNN-*` its tests left (crates/rcfd-project/tests/common/mod.rs, `scratch`) are written into
DIR/edit_lock_folders_<binary>.zip, the hidden `.rcfd` (locks, claims, journal) included. Nothing failed there: nothing
is written and nothing printed. The exit is 0 in every case; the gate's result is that of its tests."""
import argparse
import glob
import os
import sys
import tempfile
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gate_attribute as ga  # noqa: E402
import run_root  # noqa: E402

BINARIES = ("edit_lock_f751", "edit_lock_f755", "edit_lock_f855")


def roots():
    """The folders a test's `scratch` may have used: RCFD_PROJECT_SCRATCH, else the temporary folder (each name once), else what
    gate_test.py saved of its tests' own folders before it deleted them (ADR 1602)."""
    seen, out = set(), []
    if not os.environ.get("RCFD_PROJECT_SCRATCH"):
        out = sorted(glob.glob(os.path.join(glob.escape(run_root.artifacts_folder()), "*", "g*", "*")))
    for d in [os.environ.get(k) for k in ("RCFD_PROJECT_SCRATCH", "TMP", "TEMP", "TMPDIR")] + [tempfile.gettempdir()]:
        if d and os.path.isdir(d):
            key = os.path.normcase(os.path.realpath(d))
            if key not in seen:
                seen.add(key)
                out.append(d)
    return out


def keep(tsv, out):
    """Write one zip per failed edit-lock binary; returns the zip paths."""
    fails, _, _, _ = ga.read_failures(tsv, None)
    failed = sorted({f["binary"] for f in fails} & set(BINARIES))
    made = []
    for b in failed:
        prefix = "rcfd-project-" + b.rsplit("_", 1)[1] + "-"
        dirs = [os.path.join(r, n) for r in roots() for n in sorted(os.listdir(r))
                if n.startswith(prefix) and os.path.isdir(os.path.join(r, n))]
        os.makedirs(out, exist_ok=True)
        z = os.path.join(out, f"edit_lock_folders_{b}.zip")
        with zipfile.ZipFile(z, "w", zipfile.ZIP_DEFLATED) as zf:
            for d in dirs:
                base = os.path.dirname(d)
                for here, _, files in os.walk(d):
                    for f in files:
                        p = os.path.join(here, f)
                        try:
                            zf.write(p, os.path.relpath(p, base))
                        except OSError as e:
                            print(f"gate_keep_edit_lock: {p}: {e}")
        print(f"gate_keep_edit_lock: {b} failed; {len(dirs)} folders in {z}")
        made.append(z)
    return made


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("--tsv", nargs="+", required=True)
    p.add_argument("--out", required=True)
    a = p.parse_args(argv)
    try:
        keep(a.tsv, a.out)
    except Exception as e:  # never change the gate's result
        print(f"gate_keep_edit_lock: {e}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
