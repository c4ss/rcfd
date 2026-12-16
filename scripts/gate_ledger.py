#!/usr/bin/env python3
"""A finished gate run of main into the ledger (ADR 1136, F-1187): its gate line, as `push_main.py --gate-line` writes it,
with `escaped=` filled from the ledger's merge lines.

Usage (from the workspace root, on main; the lead runs it after a scheduled gate, then commits the ledger):
    python scripts/gate_ledger.py --run N [--run N ...] [--write] [--work DIR] [--root .]
    python scripts/gate_ledger.py --backfill --since 2026-11-22 [--write] [--work DIR] [--root .]

For each run (read with `gh run view`; a run that is not of main or not completed is refused): the artifacts in
<work>/<N> (downloaded with `gh run download` when that folder is missing or empty). passed, failed, ignored: the sums of
the `test result:` lines of the shards' test*.log; the failed tests: every shard's attribution.json, then the FAILED and
TIMEOUT rows of times*.tsv that no attribution names. Red also when the run's conclusion is not success.
A test is newly failing when the previous gate line (the nearest one whose commit is the head or an ancestor of it) does
not name it in `fails=`. It is set against the merge line between the two gates that left its binary out: its entry
`left=crate/target,...` (ADR 1135) names it, or (without that entry, an upper bound) its left_out count is above 0, its cmds= do not run the
binary and it covers a commit that touches the test's crate or a dependency (gate_attribute.candidates; a `joint=` line
covers its joint merges). Of several, the attribution's bisect, else those that touch the crate itself, else all. Without
one: the bisect's commit, or the one candidate. Otherwise the test goes in `unattributed=binary::test (reason)`. A red
line without an escape gets `escaped=none`. The note ends `GitHub run N`; a run whose number (or whose commit, on a line
that names no run) is in the ledger already is skipped. Without --write nothing is written. The tag `verified` is not moved.
--backfill: every completed run of main created on or after --since, oldest first; a run without artifacts is listed as lost.
Python 3.9 standard library only.
"""
import argparse
import datetime
import glob
import json
import os
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gate_attribute as ga  # noqa: E402
import push_main as pm  # noqa: E402

RESULT = re.compile(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", re.M)
SKIPS = re.compile(r"^gate_test:.*, (\d+) passed tests reported a skip", re.M)
VIEW = "databaseId,headSha,headBranch,status,conclusion,createdAt,startedAt,updatedAt"


def run_gh(args, cwd):
    return subprocess.run(["gh", *args], cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True).stdout.decode()


# ---------------------------------------------------------------- the artifacts


def read_artifacts(folder):
    """Counts, the merged attribution and the test index of one run's artifact folder; None when it has no gate-* artifact."""
    dirs = sorted(glob.glob(os.path.join(folder, "gate-*")))
    gates = [d for d in dirs if not os.path.basename(d).startswith("gate-attribution-")]
    if not gates:
        return None
    passed = failed = ignored = 0
    skipped = None
    for d in gates:
        for log in sorted(glob.glob(os.path.join(d, "test*.log"))):
            text = open(log, encoding="utf-8", errors="replace").read()
            for m in RESULT.finditer(text):
                passed, failed, ignored = passed + int(m.group(1)), failed + int(m.group(2)), ignored + int(m.group(3))
            for m in SKIPS.finditer(text):
                skipped = (skipped or 0) + int(m.group(1))
    att = {"failures": [], "doc_failures": [], "build_failed": None}
    seen, idx = set(), None
    for d in dirs:
        if d not in gates:
            p = os.path.join(d, "attribution.json")
            if os.path.isfile(p):
                a = json.load(open(p, encoding="utf-8"))
                att["build_failed"] = att["build_failed"] or a.get("build_failed")
                for f in a.get("failures", []):
                    if (f["binary"], f["test"]) not in seen:
                        seen.add((f["binary"], f["test"]))
                        att["failures"].append(f)
                att["doc_failures"] += [x for x in a.get("doc_failures", []) if x not in att["doc_failures"]]
            ip = os.path.join(d, "adr_test_index.json")
            if idx is None and os.path.isfile(ip):
                idx = json.load(open(ip, encoding="utf-8"))
    for d in gates:
        fails, _, _, _ = ga.read_failures(sorted(glob.glob(os.path.join(d, "times*.tsv"))), [])
        for f in fails:
            if (f["binary"], f["test"]) not in seen:
                seen.add((f["binary"], f["test"]))
                att["failures"].append({**f, "adrs": [], "items": [], "primary_adr": None, "flaky": False, "bisect": None})
    return {"passed": passed, "failed": failed, "ignored": ignored, "skipped": skipped, "att": att, "idx": idx}


# ---------------------------------------------------------------- the ledger


def entry(detail, key):
    """The value of `key=` in a detail (a merge line's up to `;cmds=`), or None."""
    for part in detail.split(";cmds=", 1)[0].split(";"):
        k, eq, v = part.partition("=")
        if eq and k == key:
            return v
    return None


def fail_set(row):
    """The `binary::test` names of a gate line's fails=; empty for a green line; None when a red line names none."""
    if row["result"] == "green":
        return set()
    v = entry(row["detail"], "fails")
    return None if v is None else {x.rsplit("=", 1)[0] for x in v.split(",") if x}


def previous_gate(repo, rows, head):
    """The gate line nearest to head among those whose commit is head or an ancestor of it; of equals, the last."""
    best, best_n = None, None
    for r in rows:
        if r["kind"] != "gate" or not r["commit"]:
            continue
        ok = subprocess.run(["git", "merge-base", "--is-ancestor", r["commit"], head], cwd=repo,
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode == 0
        if ok:
            n = int(ga.git(repo, "rev-list", "--first-parent", "--count", f"{r['commit']}..{head}").strip())
            if best_n is None or n <= best_n:
                best, best_n = r, n
    return best


def line_of(rows, sha):
    """The merge line that covers a first-parent commit: its own, or the one whose joint= names it."""
    for r in rows:
        if r["kind"] == "merge" and r["commit"]:
            covers = [r["commit"]] + (entry(r["detail"], "joint") or "").split(",")
            if any(c and sha.startswith(c) for c in covers):
                return r
    return None


def ran(row, target):
    cmds = row["detail"].split(";cmds=", 1)[1] if ";cmds=" in row["detail"] else ""
    return any((m.group(1).replace("-", "_") == target) for c in cmds.split(" | ") for m in [re.search(r"--test (\S+)", c)] if m)


def left_out(row, binary, kind, covered_candidate):
    named = entry(row["detail"], "left")  # ADR 1135 D1: left=crate/target,...
    if named is not None:
        return any(t.split("/")[-1].replace("-", "_") == binary for t in named.split(","))
    try:
        count = int(row["left_out"] or 0)
    except ValueError:
        count = 0
    return kind == "test" and count > 0 and not ran(row, binary) and covered_candidate


def attribute(repo, rows, idx, window, f, cache):
    """("escaped", [commits]) or ("unattributed", reason) for one newly failing test (ADR 1136 D5)."""
    if f["binary"] == "doc":
        return "unattributed", "a doc-test"
    entry_, b = ga.lookup(idx, f["binary"], f["test"]) if idx else (None, None)
    crate = entry_["crate"] if entry_ else b["crate"] if b else None
    if crate is None:
        return "unattributed", "not in the test index"
    kind = (entry_ or b)["kind"]
    if not window:
        return "unattributed", "no commit between the two gates"
    cands = ga.candidates(repo, idx, window, crate, entry_["file"] if entry_ else b.get("file"), cache)
    by_line = {}
    for c in cands:
        r = line_of(rows, c["sha"])
        if r is not None:
            by_line.setdefault(id(r), (r, []))[1].append(c)
    out, inside = [], {id(r): r for r in (line_of(rows, s) for s in window) if r is not None}
    for r in inside.values():
        cs = by_line.get(id(r), (r, []))[1]
        if left_out(r, f["binary"], kind, bool(cs)):
            out.append((r, cs))
    bis = (f.get("bisect") or {}).get("first_failing")
    if out:
        hit = [r for r, _ in out if bis and line_of([r], bis)]
        direct = [r for r, cs in out if any(c["relation"] == "direct" for c in cs)]
        return "escaped", [r["commit"] for r in (hit or direct or [r for r, _ in out])]
    if bis and any(s == bis for s in window):
        r = line_of(rows, bis)
        return "escaped", [r["commit"] if r else bis[:10]]
    if len(cands) == 1:
        r = line_of(rows, cands[0]["sha"])
        return "escaped", [r["commit"] if r else cands[0]["sha"][:10]]
    if not cands:
        return "unattributed", "no commit between the two gates touches its crate or a dependency"
    return "unattributed", f"{len(cands)} commits touch its crate and none left it out"


def in_ledger(rows, run_id, head):
    for r in rows:
        if r["kind"] == "gate":
            named = re.search(r"\bGitHub run (\d+)\b", r["detail"])
            if (named and named.group(1) == str(run_id)) or (not named and r["commit"] and head.startswith(r["commit"])):
                return True
    return False


def minutes_of(info):
    t = [datetime.datetime.strptime(info[k], "%Y-%m-%dT%H:%M:%SZ") for k in ("startedAt", "updatedAt")]
    return str(round((t[1] - t[0]).total_seconds() / 60.0))


def build(repo, rows, info, art):
    """The values of the gate line of one run and the line itself (push_main's ledger_line and gate_detail)."""
    head = ga.git(repo, "rev-parse", info["headSha"]).strip()
    att = art["att"]
    green = (art["failed"] == 0 and not att["build_failed"] and not att["doc_failures"]
             and info.get("conclusion") == "success")
    escaped, unattributed = None, []
    if not green:
        prev = previous_gate(repo, rows, head)
        known = fail_set(prev) if prev else None
        window = ga.first_parent_range(repo, prev["commit"], head, 0)[0] if prev else []
        values, cache = [], {}
        tests = [f for f in att["failures"]] + [{"binary": "doc", "test": x["name"]} for x in att["doc_failures"]]
        for f in tests:
            name = f"{f['binary']}::{f['test']}"
            if known is not None and name in known:
                continue
            if f.get("flaky"):
                kind, what = "unattributed", "passed on re-run"
            elif known is None:
                kind, what = "unattributed", "the previous gate line names no failed tests"
            else:
                kind, what = attribute(repo, rows, art["idx"], window, f, cache)
            if kind == "escaped":
                values += [f"{c}={name}" for c in what]
            else:
                unattributed.append(f"{name} ({what})")
        escaped = values or ["none"]
    note = ([f"unattributed={','.join(unattributed)}"] if unattributed else []) + [f"GitHub run {info['databaseId']}"]
    vals = {"date": info["createdAt"][:10], "commit": head, "green": green, "minutes": minutes_of(info),
            "passed": art["passed"], "failed": art["failed"], "ignored": art["ignored"], "skipped": art["skipped"],
            "attribution": att, "escaped": escaped, "note": ";".join(note)}

    def resolve(rev):
        r = subprocess.run(["git", "rev-parse", "--verify", "--quiet", rev + "^{commit}"], cwd=repo, stdout=subprocess.PIPE,
                           stderr=subprocess.DEVNULL)
        return r.stdout.decode().strip() if r.returncode == 0 else None
    vals["line"] = pm.ledger_line(
        date=vals["date"], kind="gate", commit=head[:10], result="green" if green else "red", minutes=vals["minutes"],
        detail=pm.gate_detail(art["passed"], art["failed"], art["ignored"], att, vals["note"], art["skipped"], None,
                              pm.escaped_entry(escaped, resolve)))
    return vals


# ---------------------------------------------------------------- runs


def fetch(run_id, work, gh, cwd):
    """The artifact folder of a run, downloaded when missing or empty; None when the run has none."""
    folder = os.path.join(work, str(run_id))
    if not (os.path.isdir(folder) and os.listdir(folder)):
        os.makedirs(folder, exist_ok=True)
        try:
            gh(["run", "download", str(run_id), "--dir", folder], cwd)
        except (subprocess.CalledProcessError, OSError):
            return None
    return folder


def process(root, rows, info, work, gh):
    """(status, line or None, message) of one run; a written line is appended to rows."""
    rid = info["databaseId"]
    if info.get("conclusion") == "cancelled":
        return "skipped", None, f"run {rid}: cancelled, no line"
    if in_ledger(rows, rid, info["headSha"]):
        return "skipped", None, f"run {rid}: in the ledger"
    folder = fetch(rid, work, gh, root)
    art = read_artifacts(folder) if folder else None
    if art is None:
        return "lost", None, f"run {rid}: no gate artifacts (lost)"
    vals = build(root, rows, info, art)
    rows.append(dict(zip(pm.COLUMNS, vals["line"].split("\t"))))
    return "line", vals["line"], f"run {rid}: {'green' if vals['green'] else 'red'}"


def main(argv=None, gh=run_gh):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--root", default=".")
    ap.add_argument("--run", action="append", default=[])
    ap.add_argument("--backfill", action="store_true")
    ap.add_argument("--since", default="2026-11-22")
    ap.add_argument("--work", default=os.path.join("target", "gate_ledger"))
    ap.add_argument("--write", action="store_true")
    a = ap.parse_args(argv)
    root = os.path.abspath(a.root)
    work = a.work if os.path.isabs(a.work) else os.path.join(root, a.work)
    path = os.path.join(root, pm.LEDGER)
    rows = pm.read_ledger(path)
    if a.backfill:
        runs = json.loads(gh(["run", "list", "--workflow", "gate.yml", "--branch", "main", "--limit", "400", "--json",
                              "databaseId,createdAt,status,conclusion,headSha,headBranch,startedAt,updatedAt"], root))
        infos = sorted((r for r in runs if r["status"] == "completed" and r["createdAt"][:10] >= a.since),
                       key=lambda r: r["createdAt"])
    else:
        infos = []
        for rid in a.run:
            info = json.loads(gh(["run", "view", str(rid), "--json", VIEW], root))
            if info.get("headBranch") != "main" or info.get("status") != "completed":
                print(f"gate_ledger: run {rid} is not a finished run of main ({info.get('headBranch')}, {info.get('status')})")
                return 2
            infos.append(info)
    lines, lost = [], []
    for info in infos:
        status, line, msg = process(root, rows, info, work, gh)
        print(msg)
        if line:
            print("  " + line)
            lines.append(line)
        if status == "lost":
            lost.append(str(info["databaseId"]))
    print(f"gate_ledger: {len(lines)} lines; lost: {', '.join(lost) or 'none'}")
    if a.write:
        for line in lines:
            pm.append_ledger(path, line)
    elif lines:
        print("dry run: nothing written (use --write)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
