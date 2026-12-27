#!/usr/bin/env python3
"""Release test stage of the gate (ADR 0127): the same tests as `cargo test --workspace --release --no-fail-fast`, run as one
process per test from a single pool, so tests of different binaries overlap instead of waiting for the slowest test of each binary.

Usage (from the workspace root):
    python scripts/gate_test.py [--jobs N] [--order prev.tsv] [--tsv out.tsv] [cargo package selection, default --workspace]
--jobs     concurrent test processes (default RUST_TEST_THREADS, else 3): the same number of tests at once as one cargo test binary.
--order    a TSV written by an earlier run: start its slowest tests first. Ordering only; every test still runs.
--order-dir DIR  (ADR 1156, F-1201; the sharded gate) in place of --order: the folders under DIR, one per shard of an earlier
           run, each with its times.tsv and progress.log. Each folder's times are scaled by its build time over the longest
           build time of that run, so the split is for equal machines. If a folder has no build time (its shard downloaded its
           binaries), all are scaled by clippy_seconds.txt, the seconds of the shard's clippy step (ADR 1459, F-1212); if a
           folder lacks that too, none is scaled.
--tsv      write binary, test, outcome, seconds, peak working set (MB) for every test.
--heartbeat S  every S seconds (default 300; 0 off) write a progress line to stderr: tests done of total, failures so far,
           elapsed, estimated time left, and the longest-running tests still going.
--shard K/N  run only shard K of N (1 <= K <= N). The tests are dealt to the N shards by their seconds in the --order TSV so that
           the shards carry about equal recorded time; with the same --order file the N runs together run every test once. The
           ignored tests and the doc-tests are reported by shard 1 only, so the sums over the N logs equal those of one run. The
           split does not depend on the order of the binaries, and a line `gate_test: shard K/N runs m of M tests, split DIGEST`
           lets scripts/gate_shards_check.py show that the N runs dealt from one list (ADR 0653 Amendment 3; gate.yml input `shards`).
--no-doc   skip the closing doc-tests (ADR 0681: a run restricted with `--test NAME`, where `cargo test --doc` is an error). Cargo options
           in the selection come after `--`: gate_test.py --no-doc -- -p CRATE --features F --test NAME.
--timeout-factor F, --timeout-min S, --timeout-max S (ADR 0129; defaults 5, 600, 3600): a test's time limit is
           clamp(F * its seconds in the --order TSV, min, max), max if it has no record; --timeout-max 0 turns the limit off. On expiry
           the test's process tree (never cargo) is killed and the test fails with outcome TIMEOUT; the other tests go on.
--limits FILE (ADR 0740; off by default; the gate passes scripts/gate_limits.tsv): a table with the columns binary, test, limit_s, adr.
           A test named by a row has the limit of its row, whatever the three options above and the --order record give; every other
           test keeps the limit it has without the table. --timeout-max 0 still turns every limit off.
--skip-pattern REGEX (off by default; docs/process/documentation-process-review.md I2): every test runs with `--show-output`, and
           the TSV gains a last column `skipped` with the output lines of a PASSED test that match REGEX, joined by " | ". The closing
           `gate_test:` line then also gives the number of passed tests that reported a skip. Suggested REGEX: SKIP_SUGGESTED below.
           It matches 24 of the 26 print lines of the test sources that contain "skip" (13 files, 2026-11-18); some of those lines
           report a skipped part or a skipped input, not a skipped test, so the count is an upper bound until an item fixes the pattern.
           The child-process entry points that pass without doing anything print nothing and are not found this way.
--save-build FILE (F-1190, ADR 1140): build as a run does, write the kept compiler-artifact messages to FILE as JSON lines and
           stop (exit status of the build; no file after a failed build). The gate's job `decide` builds once this way.
--binaries FILE (F-1190, ADR 1140): take the binaries from a FILE of --save-build instead of building. If FILE is missing, empty or
           broken, or names an executable that is not there, the reason is printed and the run builds as without the option.
--only-file PATH (ADR 1134, F-1186; off by default): run only the test binaries named one per line in PATH as `crate/binary`
           (the package name and the binary column of the TSV; `#` lines and empty lines are skipped). A name that is malformed
           or matches no test target of `cargo metadata` is an error before the build. The build keeps `--workspace` and adds
           target filters (--lib, --bin, --test, ...) for the selected targets; a line `gate_test: selected k of M test binaries`
           follows the build. Implies --no-doc; no cargo selection may be given beside it. Sharding works on the selection.
           It is a selection: the schedule-only list is not read (a line says so), and --scheduled or --schedule-only beside it
           is an error (ADR 1134 amendment 5). Names may also be `crate/target` (a dash read as `_`); one integration test of
           each package with a bin is built and not run, so the executables tests start exist (amendments 2 and 3).
--resolve-selection --only TEXT --select-base REV --head REV [--selector PATH] (ADR 1134): no build; print the lines mode=,
           only=, selection= for gate.yml's decide job. Neither input: the full run; only: the names of TEXT; select_base: the
           names that PATH (default scripts/select_tests.py) prints for REV..HEAD, and any fault of it selects everything.
--schedule-only FILE (ADR 1138, F-1189): the list of tests that run only weekly, columns crate, binary, test, reason, adr, approved.
           Without the option it is scripts/gate_schedule_only.tsv when no selection is given and that file exists from the
           working folder (the gate). A listed test is left out of the run, before the shard split, and a `gate_test: schedule-only`
           line says how many and where they run. A row that names no non-ignored test of the run ends the run before any test.
--scheduled  run exactly the tests of the list instead (.github/workflows/gate-weekly.yml); without a selection the build is
           `-p CRATE` for each crate of the list, and an empty list builds and runs nothing.
--linux-skip FILE (ADR 1418, F-1343; off by default): the tests that a gate on Linux does not run, columns as --schedule-only's.
           It acts on Linux only; elsewhere the file is read for its form, a line says it was not applied, and every test runs.
           A listed test is not started: shard 1 reports it as `test NAME ... skipped on Linux: REASON` and as `skipped` in the
           TSV, outside the counts of passed, failed and ignored. A row that names no test of the run (by crate, binary and
           name) ends the run before any test. Not beside --only-file or --scheduled, which run exactly the names they are given.
Progress goes to stderr: phase markers, one `[k/N outcome seconds MB elapsed] binary::test` line per finished test and the
heartbeat lines. The run works in a temporary root of its own (scripts/run_root.py, ADR 1602), each test in a folder of its own
there; an entry left in Temp itself fails the run (status 122) and names the test. Output keeps the libtest lines (`Running`, `test X ... ok`, `test result:`), so the gate's summing awk works unchanged. Afterwards
`cargo test --doc` runs the doc-tests. Exit status 0 only if the build, every test and the doc-tests pass.
"""
import argparse
import hashlib
import concurrent.futures as cf
import itertools
import json
import os
import re
import signal
import subprocess
import sys
import threading
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import run_root  # noqa: E402

RESULT = re.compile(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", re.M)


# "skipped" as a word, not after the count 0 ("0 skipped" is a tally, not a skip).
SKIP_SUGGESTED = r"(?i)(?<!\b0 )\bskipped\b"


def skip_lines(out, pattern):
    """The lines of a test's output that match the compiled pattern, stripped; tabs become spaces so they fit a TSV cell."""
    return [ln.strip().replace("\t", " ") for ln in out.splitlines() if pattern.search(ln)]


def tsv_row(stem, test, outcome, seconds, mb, skipped=None):
    """One TSV row; `skipped` (a list of lines, or None when --skip-pattern is off) adds the last column."""
    row = f"{stem}\t{test}\t{outcome}\t{seconds}\t{mb}"
    return row if skipped is None else row + "\t" + " | ".join(skipped)


_PROGRESS = threading.Lock()


def hms(sec):
    sec = int(max(sec, 0))
    return f"{sec // 3600:d}:{sec // 60 % 60:02d}:{sec % 60:02d}"


def progress(msg):
    """A progress line on stderr, flushed at once (the gate shows stderr live in the Actions log)."""
    with _PROGRESS:  # one write per line, so the pool's threads never interleave within a line
        sys.stderr.write(msg + "\n")
        sys.stderr.flush()


def shard_of(seconds, n, default=1.0):
    """The shard (0 to n-1) of each test, given the recorded seconds of the tests in the order they would start (None where
    there is no record, counted as `default`). Each test goes to the shard with the least seconds so far, the lowest-numbered
    on a tie, so the same order and records always give the same split and the shards carry about equal recorded time."""
    load = [0.0] * n
    out = []
    for s in seconds:
        k = min(range(n), key=lambda i: (load[i], i))
        load[k] += default if s is None else s
        out.append(k)
    return out


def shard_split(keys, seconds, n):
    """The split of ADR 0653 Amendment 3: `keys` are (binary, manifest path, test) and `seconds` the recorded seconds (None
    without a record) of all tests, in any order. Returns (order, part, digest): the indices in the order the tests are
    dealt (longest first, then by key, so the order does not depend on the order of the binaries), the shard (0 to n-1)
    of each test in that order, and the SHA-256 of the ordered list, which shards with the same input share."""
    order = sorted(range(len(keys)), key=lambda k: (-(seconds[k] or 0.0), keys[k]))
    secs = [seconds[k] for k in order]
    text = "".join(f"{keys[k][0]}\t{keys[k][1]}\t{keys[k][2]}\t{seconds[k]}\n" for k in order)
    return order, shard_of(secs, n), hashlib.sha256(text.encode("utf-8")).hexdigest()


def read_times(path):
    """The seconds of an --order TSV: {(binary, test): seconds} of every row after the header; rows that do not parse are
    skipped and a later row of the same test wins."""
    out = {}
    for ln in open(path, encoding="utf-8").read().splitlines()[1:]:
        f = ln.split("\t")
        try:
            out[(f[0], f[1])] = float(f[3])
        except (IndexError, ValueError):
            pass
    return out


BUILD_LINE = re.compile(r"^gate_test: build finished in (\d+):(\d\d):(\d\d),", re.M)
BUILD_SKIPPED = re.compile(r"^gate_test: \d+ test binaries from .+, build skipped$", re.M)


def build_seconds(text):
    """The wall time of the first build a progress.log records (the workspace build; shard 1's log adds the test-hooks
    build after it), in seconds; None without one."""
    m = BUILD_LINE.search(text)
    return 3600 * int(m.group(1)) + 60 * int(m.group(2)) + int(m.group(3)) if m else None


def clippy_seconds(folder):
    """The seconds of the shard's clippy step (ADR 1459, F-1212), which gate.yml writes to clippy_seconds.txt; None without a
    positive whole number there."""
    try:
        with open(os.path.join(folder, "clippy_seconds.txt"), encoding="utf-8") as fh:
            s = fh.read().strip()
    except (OSError, UnicodeDecodeError):
        return None
    return int(s) if re.fullmatch(r"[0-9]{1,6}", s) and int(s) > 0 else None


def read_order_dir(root):
    """--order-dir (ADR 1156, F-1201): the times of every folder under root that holds a non-empty times.tsv (one per shard
    of the order run, as gate.yml downloads them), each scaled by its folder's build time over the longest build time of
    the run (progress.log), so the split deals the times the tests would take on equal machines (the slowest of the run).
    If a folder lacks a build time, the seconds of the clippy step take its place in every folder (ADR 1459, F-1212); if one
    lacks those too, no time is scaled. Returns ({(binary, test): seconds}, a line that says which)."""
    shards = []
    for d in sorted(os.listdir(root)):
        tsv = os.path.join(root, d, "times.tsv")
        if not os.path.isfile(tsv) or os.path.getsize(tsv) == 0:
            continue
        log = os.path.join(root, d, "progress.log")
        text = open(log, encoding="utf-8", errors="replace").read() if os.path.isfile(log) else ""
        # a shard on downloaded binaries has no build time: a build line in its log is the test-hooks step's (ADR 1459 D3)
        b = None if BUILD_SKIPPED.search(text) else build_seconds(text)
        shards.append((d, read_times(tsv), b))
    builds = [b for _, _, b in shards]
    scale = bool(shards) and all(builds)
    ref = max(builds) if scale else 1
    clippy = [clippy_seconds(os.path.join(root, d)) for d, _, _ in shards]
    if shards and not scale and all(clippy):  # shards on downloaded binaries (ADR 1459)
        ref = max(clippy)
        out = {k: v * ref / c for (_, times, _), c in zip(shards, clippy) for k, v in times.items()}
        return out, f"gate_test: order from {root}: {len(shards)} folders, scaled to the slowest clippy step, {ref} s (clippy steps {clippy})"
    out = {}
    for _, times, b in shards:
        for k, v in times.items():
            out[k] = v * ref / b if scale else v
    how = (f"scaled to the slowest build, {ref} s (builds {builds})" if scale
           else f"not scaled (a folder has no build time: builds {builds})")
    return out, f"gate_test: order from {root}: {len(shards)} folders, {how}"


def parse_shard(text):
    """"K/N" as (K, N) with 1 <= K <= N."""
    m = re.fullmatch(r"(\d+)/(\d+)", text or "")
    if not m or not 1 <= int(m.group(1)) <= int(m.group(2)):
        raise SystemExit(f"gate_test: --shard takes K/N with 1 <= K <= N, not {text!r}")
    return int(m.group(1)), int(m.group(2))


NAME = re.compile(r"[A-Za-z0-9_-]+/[A-Za-z0-9_-]+")  # crate/binary, or crate/target as push_main sends it (ADR 1134 amendment 2)
REV = re.compile(r"[0-9A-Za-z._/~^-]+")
LIB_KINDS = {"lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"}


def name_key(name):
    """(package, binary stem) of a name: a target's `-` is the stem's `_` (crate/target and crate/binary select alike)."""
    crate, binary = name.split("/")
    return crate, binary.replace("-", "_")


def parse_names(text):
    """`crate/binary` names split on spaces, commas and newlines, in order without repeats; a malformed one is a ValueError."""
    names = []
    for n in re.split(r"[\s,]+", text or ""):
        if not n or n in names:
            continue
        if not NAME.fullmatch(n):
            raise ValueError(f"not a crate/binary name: {n!r}")
        names.append(n)
    return names


def read_only_file(path):
    """The names of an --only-file: one per line, `#` lines and empty lines skipped."""
    names = []
    for ln in open(path, encoding="utf-8").read().splitlines():
        ln = ln.strip()
        if not ln or ln.startswith("#"):
            continue
        if not NAME.fullmatch(ln):
            raise SystemExit(f"gate_test: --only-file {path}: not a crate/binary name: {ln!r}")
        if ln not in names:
            names.append(ln)
    return names


def workspace_test_targets(meta):
    """The test binaries `cargo test --workspace` builds, from `cargo metadata --no-deps`: (package, stem, kind, target name,
    package id) of every test-enabled target of a workspace member; kind is lib, bin, test, example or bench."""
    members = set(meta.get("workspace_members") or [])
    out = []
    for p in meta["packages"]:
        if members and p["id"] not in members:
            continue
        for t in p["targets"]:
            if t.get("test"):
                kind = "lib" if LIB_KINDS & set(t["kind"]) else t["kind"][0]
                out.append((p["name"], t["name"].replace("-", "_"), kind, t["name"], p["id"]))
    return out


def bin_owner_tests(targets):
    """One integration test (the first by name) of each package with a bin target: building it makes cargo build the
    package's normal executables, which tests start at run time, as the full build does (ADR 1134 amendment 3)."""
    out = []
    for pkg in sorted({t[0] for t in targets if t[2] == "bin"}):
        tests = sorted(t[3] for t in targets if t[0] == pkg and t[2] == "test")
        if tests:
            out.append(tests[0])
    return out


def target_filters(sel, extra_tests=()):
    """cargo's target filters for the selected targets: --lib once, then --bin/--test/--example/--bench NAME, sorted;
    `extra_tests` are integration tests built and not run."""
    out = ["--lib"] if any(t[2] == "lib" for t in sel) else []
    for kind in ("bin", "test", "example", "bench"):
        for name in sorted({t[3] for t in sel if t[2] == kind} | (set(extra_tests) if kind == "test" else set())):
            out += [f"--{kind}", name]
    return out


def resolve_selection(only, base, head, selector, timeout=600):
    """The selection of a gate run (ADR 1134 D2) as [(key, value)] for mode, only, selection. A ValueError for both inputs
    or a malformed one; every fault of the selector gives mode all."""
    only, base, head = (only or "").strip(), (base or "").strip(), (head or "").strip()
    if only and base:
        raise ValueError("give only or select_base, not both")
    if not only and not base:
        return [("mode", ""), ("only", ""), ("selection", "")]
    if only:
        names = parse_names(only)
        return [("mode", "list"), ("only", " ".join(names)), ("selection", f"{len(names)} names from input only")]
    for r in (base, head):
        if not REV.fullmatch(r):
            raise ValueError(f"not a revision: {r!r}")
    span = f"{base}..{head}"
    fault = None
    if not os.path.isfile(selector):
        fault = f"{selector} not found"
    else:
        try:
            r = subprocess.run([sys.executable, selector, "--base", base, "--head", head], stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE, timeout=timeout)
            lines = [ln.strip() for ln in r.stdout.decode("utf-8", "replace").splitlines() if ln.strip()]
            if r.returncode != 0:
                err = r.stderr.decode("utf-8", "replace").strip().splitlines()
                fault = f"exit {r.returncode}" + (f": {err[-1]}" if err else "")
            elif lines == ["ALL"]:
                return [("mode", "all"), ("only", ""), ("selection", f"ALL from select_tests.py over {span}")]
            elif "ALL" in lines:
                fault = "ALL beside names"
            else:
                try:
                    names = parse_names("\n".join(lines))
                except ValueError as e:
                    fault = str(e)
                else:
                    return [("mode", "list"), ("only", " ".join(names)),
                            ("selection", f"{len(names)} names from select_tests.py over {span}")]
        except (OSError, subprocess.SubprocessError) as e:
            fault = f"{type(e).__name__}: {e}"
    return [("mode", "all"), ("only", ""), ("selection", "ALL (selector fault: " + " ".join(fault.split())[:200] + ")")]


def limit_s(rec, factor, lo, hi):
    """Time limit of one test (ADR 0129): clamp(factor * recorded seconds, lo, hi); hi without a record; None if hi <= 0 (off)."""
    if hi <= 0:
        return None
    if rec is None:
        return hi
    return min(max(factor * rec, lo), hi)


def read_limits(path):
    """The table of --limits (ADR 0740): {(binary, test): seconds}. Lines that are empty or start with `#` are skipped and the
    first other line is the header. A row with fewer than four cells, a limit that is not a positive number or a test named
    twice ends the run with a message that names the line."""
    table, header = {}, False
    with open(path, encoding="utf-8") as fh:
        for n, raw in enumerate(fh.read().splitlines(), 1):
            if not raw.strip() or raw.lstrip().startswith("#"):
                continue
            f = [c.strip() for c in raw.split("\t")]
            if not header:
                header = True
                if f[:4] != ["binary", "test", "limit_s", "adr"]:
                    raise SystemExit(f"gate_test: {path} line {n}: the header is not binary, test, limit_s, adr")
                continue
            if len(f) < 4 or not f[0] or not f[1]:
                raise SystemExit(f"gate_test: {path} line {n}: a row needs binary, test, limit_s, adr")
            try:
                sec = float(f[2])
            except ValueError:
                sec = 0.0
            if not 0.0 < sec < float("inf"):
                raise SystemExit(f"gate_test: {path} line {n}: the limit {f[2]!r} is not a positive number of seconds")
            if (f[0], f[1]) in table:
                raise SystemExit(f"gate_test: {path} line {n}: {f[0]}::{f[1]} is named twice")
            table[(f[0], f[1])] = sec
    return table


SCHEDULE_ONLY = "scripts/gate_schedule_only.tsv"
SCHEDULE_COLUMNS = ["crate", "binary", "test", "reason", "adr", "approved"]
WEEKLY = ".github/workflows/gate-weekly.yml"


def read_schedule_only(path):
    """The list of --schedule-only (ADR 1138): {(binary, test): crate}, in the order of the file. Lines that are empty or start
    with `#` are skipped and the first other line is the header. A wrong header, a row with fewer than six cells or an empty
    crate, binary, test or approved, or a test named twice ends the run with a message that names the line."""
    return {k: f[0] for k, f in read_test_list(path).items()}


def read_test_list(path):
    """The rows of a list in the form of --schedule-only: {(binary, test): cells}; the faults are those named there."""
    rows, header = {}, False
    with open(path, encoding="utf-8") as fh:
        for n, raw in enumerate(fh.read().splitlines(), 1):
            if not raw.strip() or raw.lstrip().startswith("#"):
                continue
            f = [c.strip() for c in raw.split("\t")]
            if not header:
                header = True
                if f[:6] != SCHEDULE_COLUMNS:
                    raise SystemExit(f"gate_test: {path} line {n}: the header is not {', '.join(SCHEDULE_COLUMNS)}")
                continue
            if len(f) < 6 or not all(f[k] for k in (0, 1, 2, 5)):
                raise SystemExit(f"gate_test: {path} line {n}: a row needs crate, binary, test, reason, adr and approved")
            if (f[1], f[2]) in rows:
                raise SystemExit(f"gate_test: {path} line {n}: {f[1]}::{f[2]} is named twice")
            rows[(f[1], f[2])] = f
    return rows


def read_linux_skip(path):
    """The list of --linux-skip (ADR 1418): {(crate, binary, test): reason}. A row without a reason ends the run."""
    rows = {}
    for (binary, test), f in read_test_list(path).items():
        if not f[3]:
            raise SystemExit(f"gate_test: {path}: {binary}::{test} has no reason")
        rows[(f[0], binary, test)] = f[3]
    return rows


def linux_skip_filter(keys, ignored, rows):
    """The indices of the tests `keys` (crate, binary, test) that are not in the list `rows`. Rows that name no test of `keys`
    (an ignored test included) end the run, all of them named."""
    have = set(keys)
    missing = [f"{'/'.join(k[:2])}::{k[2]} names {'an ignored test' if k in ignored else 'no test of this run'}"
               for k in rows if k not in have]
    if missing:
        raise SystemExit(f"gate_test: --linux-skip: {len(missing)} rows to take off the list: " + "; ".join(missing))
    return [j for j, k in enumerate(keys) if k not in rows]


def schedule_default(select, exists=os.path.exists):
    """The list a run reads without --schedule-only: SCHEDULE_ONLY for a run of the whole workspace (no selection words) from
    the workspace root, where the file is; none otherwise (the test-hooks step, a run in another folder)."""
    return SCHEDULE_ONLY if not select and exists(SCHEDULE_ONLY) else None


def scheduled_select(rows):
    """The selection of a --scheduled run without selection words: `-p CRATE` for each crate of the list, first seen first."""
    return [w for c in dict.fromkeys(rows.values()) for w in ("-p", c)]


def schedule_filter(keys, ignored, rows, scheduled):
    """Which of the run's tests `keys` (binary, test) to keep: in a gate those not in the list, with --scheduled only those in
    it. Returns (kept indices, number left out). A row that names no test of `keys` (an ignored test included) ends the run."""
    have = set(keys)
    missing = [k for k in rows if k not in have]
    if missing:
        k = missing[0]
        why = "an ignored test" if k in ignored else "no test of this run"
        raise SystemExit(f"gate_test: the schedule-only row {k[0]}::{k[1]} names {why} ({len(missing)} such rows)")
    keep = [j for j, k in enumerate(keys) if (k in rows) == scheduled]
    return keep, len(keys) - len(keep)


def schedule_line(path, rows, left):
    """The summary line of a gate that read the list."""
    return f"gate_test: schedule-only {path}: {len(rows)} rows, {left} tests left out of this run; they run weekly in {WEEKLY}"


PLATFORM = sys.platform  # a name of its own, so that a unit test can stand on another system


def test_limit(key, rec, factor, lo, hi, table=None):
    """Time limit of the test `key` = (binary, test): its row of the --limits table if it has one (ADR 0740), else `limit_s`;
    None if hi <= 0 (every limit off)."""
    if hi > 0 and table and key in table:
        return table[key]
    return limit_s(rec, factor, lo, hi)


def peak_mb(proc, field="PeakWorkingSetSize"):
    """Peak (or current, with field="WorkingSetSize") working set of a child (Windows only; 0 elsewhere)."""
    if os.name != "nt":
        return 0
    import ctypes
    from ctypes import wintypes

    class PMC(ctypes.Structure):
        _fields_ = [("cb", wintypes.DWORD), ("PageFaultCount", wintypes.DWORD)] + [
            (n, ctypes.c_size_t)
            for n in ("PeakWorkingSetSize", "WorkingSetSize", "QuotaPeakPagedPoolUsage", "QuotaPagedPoolUsage",
                      "QuotaPeakNonPagedPoolUsage", "QuotaNonPagedPoolUsage", "PagefileUsage", "PeakPagefileUsage")
        ]

    c = PMC()
    c.cb = ctypes.sizeof(c)
    # proc._handle: the process handle stays open after wait() until the Popen object is dropped.
    ok = ctypes.windll.kernel32.K32GetProcessMemoryInfo(wintypes.HANDLE(int(proc._handle)), ctypes.byref(c), c.cb)
    return getattr(c, field) / 2**20 if ok else 0


def win_descendants(root):
    """Pids of root and its descendants, leaving out cargo.exe and its subtree (Windows; Toolhelp snapshot)."""
    import ctypes
    from ctypes import wintypes

    k = ctypes.windll.kernel32
    k.CreateToolhelp32Snapshot.restype = wintypes.HANDLE
    k.OpenProcess.restype = wintypes.HANDLE

    class PE(ctypes.Structure):
        _fields_ = [("dwSize", wintypes.DWORD), ("cntUsage", wintypes.DWORD), ("pid", wintypes.DWORD),
                    ("heap", ctypes.c_size_t), ("module", wintypes.DWORD), ("threads", wintypes.DWORD),
                    ("ppid", wintypes.DWORD), ("prio", wintypes.LONG), ("flags", wintypes.DWORD),
                    ("exe", wintypes.WCHAR * 260)]

    def created(pid):
        h = k.OpenProcess(0x1000, False, pid)  # PROCESS_QUERY_LIMITED_INFORMATION
        if not h:
            return None
        t = [wintypes.FILETIME() for _ in range(4)]
        ok = k.GetProcessTimes(wintypes.HANDLE(h), *[ctypes.byref(x) for x in t])
        k.CloseHandle(wintypes.HANDLE(h))
        return (t[0].dwHighDateTime << 32 | t[0].dwLowDateTime) if ok else None

    snap = k.CreateToolhelp32Snapshot(2, 0)  # TH32CS_SNAPPROCESS
    kids = {}
    e = PE()
    e.dwSize = ctypes.sizeof(e)
    more = k.Process32FirstW(wintypes.HANDLE(snap), ctypes.byref(e))
    while more:
        kids.setdefault(e.ppid, []).append((e.pid, e.exe))
        more = k.Process32NextW(wintypes.HANDLE(snap), ctypes.byref(e))
    k.CloseHandle(wintypes.HANDLE(snap))
    pids, todo = [root], [root]
    while todo:
        q = todo.pop()
        tq = created(q)
        for c, exe in kids.get(q, []):
            tc = created(c)
            # a parent pid can be stale and reused: a real child was created after its parent
            if exe.lower() != "cargo.exe" and c not in pids and tq is not None and tc is not None and tc >= tq:
                pids.append(c)
                todo.append(c)
    return pids


def kill_tree(p):
    """Kill a timed-out test and the processes it started (never cargo, never anything the runner did not start)."""
    if os.name == "nt":
        pids = win_descendants(p.pid)
        subprocess.run(["taskkill", "/F", *[x for c in pids for x in ("/PID", str(c))]],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    else:
        # shortcut: the whole process group, a cargo started by the test included; the gate runs on Windows
        os.killpg(p.pid, signal.SIGKILL)
    p.kill()


LIVE = set()  # running test processes, for the memory sampler
LIVE_LOCK = threading.Lock()


def run(cmd, cwd, env, limit=None):
    """Run one process; returns exit code, output, seconds, peak MB, timed out."""
    t = time.time()
    p = subprocess.Popen(cmd, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                         start_new_session=os.name != "nt")
    with LIVE_LOCK:
        LIVE.add(p)
    timed_out = False
    if "RCFD_RUN_TEST" in env:
        run_root.note_test(env["RCFD_RUN_TEST"], env["RCFD_RUN_SLOT"], p.pid, t)
    try:
        out = p.communicate(timeout=limit)[0]
    except subprocess.TimeoutExpired:
        timed_out = True
        kill_tree(p)
        try:
            out = p.communicate(timeout=30)[0]
        except subprocess.TimeoutExpired:  # a process outside the killed tree holds the pipe
            p.wait()
            out = b"gate_test: output lost, the pipe stayed open after the kill"
    finally:
        with LIVE_LOCK:
            LIVE.discard(p)
        if "RCFD_RUN_TEST" in env:
            run_root.note_test(env["RCFD_RUN_TEST"], env["RCFD_RUN_SLOT"], p.pid, t, time.time())
    return p.returncode, (out or b"").decode("utf-8", "replace"), time.time() - t, peak_mb(p), timed_out


def sample_memory(stop, peak):
    """Largest summed working set of the running test processes, sampled every 2 s (ADR 0129 D2)."""
    while not stop.wait(2):
        with LIVE_LOCK:
            procs = list(LIVE)
        peak[0] = max(peak[0], sum(peak_mb(q, "WorkingSetSize") for q in procs))


FILTER_CHARS = 24000  # Windows starts no command line above 32 767 characters; the rest is for the fixed part


def filter_parts(filters, limit=FILTER_CHARS):
    """The target filters in runs of at most `limit` characters; a kind and its name stay together."""
    parts, size, i = [[]], 0, 0
    while i < len(filters):
        one = filters[i:i + (1 if filters[i] == "--lib" else 2)]
        n = sum(len(x) + 1 for x in one)
        if parts[-1] and size + n > limit:
            parts.append([])
            size = 0
        parts[-1] += one
        size, i = size + n, i + len(one)
    return parts


def cargo_build(select, filters=()):
    """The build of every run (ADR 0127): (exit status, the compiler-artifact messages of test executables). A selection too
    long for one command line is built by several commands into the same folder."""
    bins, seen = [], set()
    for part in filter_parts(list(filters)):
        build = subprocess.run(
            ["cargo", "test", *select, "--release", "--no-fail-fast", "--no-run", "--message-format=json-render-diagnostics", *part],
            stdout=subprocess.PIPE,
        )
        for line in build.stdout.decode("utf-8", "replace").splitlines():
            m = json.loads(line) if line.startswith("{") else {}
            if m.get("reason") == "compiler-artifact" and m["profile"]["test"] and m.get("executable") and m["executable"] not in seen:
                seen.add(m["executable"])
                bins.append(m)
        if build.returncode:
            break
    return build.returncode, bins


def load_binaries(path):
    """The messages of a --save-build FILE (F-1190, ADR 1140): (bins, None), or (None, reason) when they cannot be used."""
    try:
        with open(path, encoding="utf-8") as fh:
            bins = [json.loads(ln) for ln in fh.read().splitlines() if ln.strip()]
    except (OSError, ValueError) as e:
        return None, f"{path} cannot be read ({e})"
    if not bins:
        return None, f"{path} names no binary"
    for b in bins:
        exe = b.get("executable") if isinstance(b, dict) else None
        if not exe or not os.path.isfile(exe):
            return None, f"{exe or 'a line without an executable'} is not there"
    return bins, None


def order_of(a):
    """The recorded seconds the run orders and splits by (ADR 1156 amendment 1): --order-dir's scaled times (its line on
    stderr) when it names a folder, else --order's when the file exists, else none."""
    if a.order_dir and os.path.isdir(a.order_dir):
        prev, line = read_order_dir(a.order_dir)
        progress(line)
        return prev
    if a.order and os.path.exists(a.order):
        return read_times(a.order)
    return {}


def parse_args(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--jobs", type=int, default=int(os.environ.get("RUST_TEST_THREADS", "3")))
    ap.add_argument("--order")
    ap.add_argument("--order-dir")
    ap.add_argument("--tsv")
    ap.add_argument("--heartbeat", type=float, default=300.0)
    ap.add_argument("--timeout-factor", type=float, default=5.0)
    ap.add_argument("--timeout-min", type=float, default=600.0)
    ap.add_argument("--timeout-max", type=float, default=3600.0)
    ap.add_argument("--limits")
    ap.add_argument("--no-doc", action="store_true")
    ap.add_argument("--skip-pattern")
    ap.add_argument("--shard")
    ap.add_argument("--save-build")
    ap.add_argument("--binaries")
    ap.add_argument("--only-file")
    ap.add_argument("--resolve-selection", action="store_true")
    ap.add_argument("--only", default="")
    ap.add_argument("--select-base", default="")
    ap.add_argument("--head", default="HEAD")
    ap.add_argument("--selector", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), "select_tests.py"))
    ap.add_argument("--schedule-only")
    ap.add_argument("--scheduled", action="store_true")
    ap.add_argument("--linux-skip")
    ap.add_argument("select", nargs="*")
    return ap.parse_args(argv)


def main():
    a = parse_args()
    if a.resolve_selection:
        try:
            pairs = resolve_selection(a.only, a.select_base, a.head, a.selector)
        except ValueError as e:
            print(f"gate_test: {e}", file=sys.stderr)
            return 2
        print("\n".join(f"{k}={v}" for k, v in pairs))
        return 0
    if a.only_file and (a.scheduled or a.schedule_only):
        raise SystemExit("gate_test: --only-file is a selection of its own; give neither --scheduled nor --schedule-only beside it")
    if a.linux_skip and (a.only_file or a.scheduled):
        raise SystemExit("gate_test: --linux-skip is for a full run; give neither --only-file nor --scheduled beside it")
    lskip = read_linux_skip(a.linux_skip) if a.linux_skip else {}
    if a.linux_skip and not PLATFORM.startswith("linux"):
        line = f"gate_test: linux-skip {a.linux_skip}: acts on Linux only, not applied on {PLATFORM}; every test runs"
        progress(line)
        print(line, flush=True)
        lskip = {}
    # ADR 1134 amendment 5: --only-file is a selection, so ADR 1138's default list (no selection given) is not read
    sched_path = a.schedule_only or (None if a.only_file else schedule_default(a.select))
    if a.only_file and schedule_default(a.select):
        line = "gate_test: schedule-only list not applied: --only-file runs exactly its names"
        progress(line)
        print(line, flush=True)
    sched = read_schedule_only(sched_path) if sched_path else None
    if a.scheduled and not sched:
        print(f"gate_test: --scheduled: the list {sched_path or SCHEDULE_ONLY} has no row (or is absent); nothing to run", flush=True)
        return 0
    only, filters, wanted = None, [], set()
    if a.only_file:
        if a.select:
            raise SystemExit("gate_test: --only-file selects from the workspace; give no cargo selection beside it")
        only = read_only_file(a.only_file)
        a.no_doc = True  # doc-tests are not binaries of the list
        meta = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked"], stdout=subprocess.PIPE)
        if meta.returncode != 0:
            print(f"gate_test: build failed (cargo metadata exit {meta.returncode})")
            return meta.returncode or 101
        targets = workspace_test_targets(json.loads(meta.stdout.decode("utf-8", "replace")))
        known = {(t[0], t[1]) for t in targets}
        missing = [n for n in only if name_key(n) not in known]
        if missing:
            raise SystemExit(f"gate_test: --only-file {a.only_file} names no test binary of the workspace: {', '.join(missing)}")
        wanted = {name_key(n) for n in only}
        sel = [t for t in targets if (t[0], t[1]) in wanted]
        pkg_name = {t[4]: t[0] for t in targets}
        extra = bin_owner_tests(targets)
        filters = target_filters(sel, extra)
        progress(f"gate_test: built and not run, for the workspace's executables: {' '.join(extra) or 'none'}")

        def selected_line(k):
            line = f"gate_test: selected {k} of {len(targets)} test binaries ({len(only)} names from {a.only_file})"
            progress(line)
            print(line, flush=True)

        if not sel:
            selected_line(0)
            if a.tsv:
                open(a.tsv, "w", encoding="utf-8").write("binary\ttest\toutcome\tseconds\tpeak_mb\n")
            return 0
    select = a.select or (scheduled_select(sched) if a.scheduled else ["--workspace"])
    shard = parse_shard(a.shard) if a.shard else None
    first = shard is None or shard[0] == 1  # the ignored tests and the doc-tests are reported by shard 1 only
    a.no_doc = a.no_doc or not first
    skip_re = re.compile(a.skip_pattern) if a.skip_pattern else None
    show = ["--show-output"] if skip_re else []
    table = read_limits(a.limits) if a.limits else None

    bins, why = None, None
    if a.binaries:
        # A selected run builds only its targets (ADR 1134); the full build of `decide` is not used for it (ADR 1140 amendment 1).
        bins, why = (None, "--only-file builds its selection") if a.only_file else load_binaries(a.binaries)
    if bins is not None:
        progress(f"gate_test: {len(bins)} test binaries from {a.binaries}, build skipped")
    else:
        if why:
            progress(f"gate_test: --binaries not used: {why}; building")
        t_build = time.time()
        progress(f"gate_test: building test binaries ({' '.join(select)}, release)")
        code, bins = cargo_build(select, filters)
        progress(f"gate_test: build finished in {hms(time.time() - t_build)}, {len(bins)} test binaries (exit {code})")
        if code != 0:
            print(f"gate_test: build failed (exit {code})")
            return code or 101
        if only is not None:
            key = lambda b: (pkg_name.get(b["package_id"]), os.path.basename(b["executable"]).rsplit("-", 1)[0])
            bins = [b for b in bins if key(b) in wanted]
            unbuilt = sorted(wanted - {key(b) for b in bins})
            if unbuilt:
                raise SystemExit("gate_test: the build made no executable for " + ", ".join("/".join(u) for u in unbuilt))
            selected_line(len(bins))
        if a.save_build:
            with open(a.save_build, "w", encoding="utf-8") as fh:
                fh.write("".join(json.dumps(b) + "\n" for b in bins))
            progress(f"gate_test: {len(bins)} test binaries written to {a.save_build}")
            return 0

    env = dict(os.environ)
    if bins:
        env["PATH"] = os.path.dirname(bins[0]["executable"]) + os.pathsep + env.get("PATH", "")

    def listing(b, *extra):
        cwd = os.path.dirname(b["manifest_path"])
        code, out, _, _, _ = run([b["executable"], "--list", *extra], cwd, dict(env, CARGO_MANIFEST_DIR=cwd))
        if code != 0:
            raise SystemExit(f"gate_test: listing failed for {b['executable']}:\n{out}")
        return [ln[: -len(": test")] for ln in out.splitlines() if ln.endswith(": test")]

    progress(f"gate_test: listing the tests of {len(bins)} binaries")
    with cf.ThreadPoolExecutor(a.jobs) as ex:
        alls = list(ex.map(listing, bins))
        ign = list(ex.map(lambda b: set(listing(b, "--ignored")), bins))

    prev = order_of(a)
    stem = [os.path.basename(b["executable"]).rsplit("-", 1)[0] for b in bins]
    jobs = [(i, t) for i, names in enumerate(alls) for t in names if t not in ign[i]]
    if sched is not None:
        ignored = {(stem[i], t) for i, names in enumerate(ign) for t in names}
        keep, left = schedule_filter([(stem[i], t) for i, t in jobs], ignored, sched, a.scheduled)
        jobs = [jobs[j] for j in keep]
        if not a.scheduled:
            line = schedule_line(sched_path, sched, left)
            progress(line)
            print(line, flush=True)
    crate = [os.path.basename(os.path.dirname(b["manifest_path"].replace("\\", "/"))) for b in bins]
    if lskip:
        ignored = {(crate[i], stem[i], t) for i, names in enumerate(ign) for t in names}
        keep = linux_skip_filter([(crate[i], stem[i], t) for i, t in jobs], ignored, lskip)
        line = f"gate_test: linux-skip {a.linux_skip}: {len(lskip)} rows, {len(jobs) - len(keep)} tests skipped"
        jobs = [jobs[j] for j in keep]
        progress(line)
        print(line, flush=True)
    jobs.sort(key=lambda j: -prev.get((stem[j[0]], j[1]), 0.0))
    if shard:
        keys = [(stem[i], bins[i]["manifest_path"].replace("\\", "/"), t) for i, t in jobs]
        order, part, digest = shard_split(keys, [prev.get((stem[i], t)) for i, t in jobs], shard[1])
        total = len(jobs)
        jobs = [jobs[k] for k, sh in zip(order, part) if sh == shard[0] - 1]
        line = f"gate_test: shard {shard[0]}/{shard[1]} runs {len(jobs)} of {total} tests, split {digest}"
        progress(line)
        print(line, flush=True)
    if table is not None:
        named = sum((stem[i], t) in table for i, t in jobs)
        line = f"gate_test: limits {a.limits}: {len(table)} rows, {named} name a test of this run"
        progress(line)
        print(line, flush=True)
    n_ign = sum(len(x) for x in ign) if first else 0
    progress(f"gate_test: {len(jobs)} tests to run ({n_ign} ignored) in {len(bins)} binaries, jobs={a.jobs}"
             + (f", order from {a.order_dir or a.order}" if prev else ""))
    lock = threading.Lock()
    state = {"done": 0, "failed": 0, "busy": 0.0}
    running = {}

    slots, numbers = run_root.slots(), itertools.count()

    def one(job):
        i, t = job
        b = bins[i]
        cwd = os.path.dirname(b["manifest_path"])
        lim = test_limit((stem[i], t), prev.get((stem[i], t)), a.timeout_factor, a.timeout_min, a.timeout_max, table)
        with lock:
            running[job] = time.time()
        own = run_root.slot(slots, next(numbers), f"{stem[i]}::{t}")  # its own temporary folder (ADR 1602)
        code, out, dt, mb, to = run([b["executable"], t, "--exact", "--test-threads=1", *show], cwd,
                                    dict(env, CARGO_MANIFEST_DIR=cwd, **own), lim)
        r = (RESULT.findall(out) or [None])[-1] if skip_re else RESULT.search(out)
        r = r if r is None or isinstance(r, tuple) else r.groups()
        ok = "TIMEOUT" if to else "ok" if code == 0 and r == ("1", "0", "0") else "FAILED"
        with lock:
            running.pop(job, None)
            state["done"] += 1
            state["failed"] += ok != "ok"
            state["busy"] += dt
            k = state["done"]
        progress(f"[{k}/{len(jobs)} {ok} {dt:7.1f}s {mb:6.0f}MB {hms(time.time() - t0)}] {stem[i]}::{t}")
        return job, ok, out, dt, mb, lim

    t0 = time.time()
    stop, mem = threading.Event(), [0.0]
    threading.Thread(target=sample_memory, args=(stop, mem), daemon=True).start()

    def heartbeat():
        while not stop.wait(a.heartbeat):
            now = time.time()
            with lock:
                done, failed, busy = state["done"], state["failed"], state["busy"]
                live = sorted(((now - st, f"{stem[j[0]]}::{j[1]}") for j, st in running.items()), reverse=True)
            el = now - t0
            # estimate from the average process seconds per finished test, spread over the pool
            left = (len(jobs) - done) * (busy / done) / a.jobs if done else 0.0
            progress(f"gate_test: heartbeat {done}/{len(jobs)} done ({100.0 * done / max(len(jobs), 1):.1f}%), {failed} failed, "
                     f"elapsed {hms(el)}, about {hms(left)} left, summed working set {mem[0]:.0f} MB peak; running: "
                     + ("; ".join(f"{n} {hms(d)}" for d, n in live[:a.jobs]) or "none"))

    if a.heartbeat > 0:
        threading.Thread(target=heartbeat, daemon=True).start()
    with cf.ThreadPoolExecutor(a.jobs) as ex:
        res = {j: (ok, out, dt, mb, lim) for j, ok, out, dt, mb, lim in ex.map(one, jobs)}
    stop.set()
    wall = time.time() - t0
    ratio = max([dt / lim for _, _, dt, _, lim in res.values() if lim] or [0.0])

    fails = 0
    rows = ["binary\ttest\toutcome\tseconds\tpeak_mb" + ("\tskipped" if skip_re else "")]
    n_skip = 0
    for i, b in enumerate(bins):
        rel = os.path.relpath(b["target"]["src_path"], os.path.dirname(b["manifest_path"]))
        kind = "unittests " if b["target"]["kind"] != ["test"] else ""
        print(f"     Running {kind}{rel} ({b['executable']})\n\nrunning {len(alls[i])} tests")
        p = f = 0
        secs = 0.0
        for t in alls[i]:
            if t in ign[i]:
                if not first:
                    continue
                print(f"test {t} ... ignored")
                rows.append(tsv_row(stem[i], t, "ignored", "0", "0", [] if skip_re else None))
                continue
            why = lskip.get((crate[i], stem[i], t))
            if why:
                if first:
                    print(f"test {t} ... skipped on Linux: {why}")
                    rows.append(tsv_row(stem[i], t, "skipped", "0", "0", [] if skip_re else None))
                continue
            if (i, t) not in res:
                continue  # a test of another shard
            outcome, out, dt, mb, lim = res[(i, t)]
            ok = outcome == "ok"
            secs += dt
            print(f"test {t} ... {'ok' if ok else 'FAILED'}" + (f" (timeout after {lim:.0f} s)" if outcome == "TIMEOUT" else ""))
            sk = (skip_lines(out, skip_re) if ok else []) if skip_re else None
            n_skip += bool(sk)
            rows.append(tsv_row(stem[i], t, outcome, f"{dt:.2f}", f"{mb:.0f}", sk))
            p, f = p + ok, f + (not ok)
            if not ok:
                # indented so the gate's `^test result` sum does not count the inner summary a second time
                print(f"---- {t} output ----\n" + "".join("    " + ln + "\n" for ln in out.splitlines()))
        fails += f
        status = "ok" if f == 0 else "FAILED"
        print(f"\ntest result: {status}. {p} passed; {f} failed; {len(ign[i]) if first else 0} ignored; 0 measured; 0 filtered out; "
              f"finished in {secs:.2f}s (process seconds)\n")
    print(f"gate_test: {len(jobs)} test processes, {len(bins)} binaries, jobs={a.jobs}, wall {wall:.1f}s, "
          f"peak summed working set {mem[0]:.0f} MB, max time/limit {ratio:.3f}"
          + (f", {n_skip} passed tests reported a skip" if skip_re else ""))
    if a.tsv:
        open(a.tsv, "w", encoding="utf-8").write("\n".join(rows) + "\n")

    sys.stdout.flush()
    if a.no_doc:
        progress(f"gate_test: tests finished in {hms(wall)}, {fails} failed; doc-tests skipped (--no-doc)")
        return 101 if fails else 0
    progress(f"gate_test: tests finished in {hms(wall)}, {fails} failed; running the doc-tests")
    t_doc = time.time()
    doc = subprocess.run(["cargo", "test", *select, "--release", "--no-fail-fast", "--doc"])
    progress(f"gate_test: doc-tests finished in {hms(time.time() - t_doc)} (exit {doc.returncode})")
    return 101 if fails or doc.returncode else 0


if __name__ == "__main__":
    if os.environ.get("RCFD_RUN_ROOT") or "--resolve-selection" in sys.argv or {"-h", "--help"} & set(sys.argv):
        sys.exit(main())
    sys.exit(run_root.run([sys.executable, os.path.abspath(__file__), *sys.argv[1:]], lane="gate_test",  # ADR 1602
                          keep=["g*/*/rcfd-project-f*"]))  # gate_keep_edit_lock.py reads them after a failure
