#!/usr/bin/env python3
"""The replay of scripts/select_tests.py over main's history (ADR 1133 D7, F-1186): what the selector would have named
for every first-parent commit, against the tests the recorded gates showed newly failing for a cause in code, and the
share of the recorded test seconds it selects.

    python scripts/select_tests_replay.py --head REV --metadata META.json --times PATH [--since ISO] [--out DIR] [--root DIR]

--metadata  `cargo metadata --no-deps --format-version 1` of the checkout at --head (it names the binaries).
--times     a times TSV of scripts/gate_test.py, or a folder of them (the recorded seconds of one gate run).
--out       where replay.tsv (one line per commit) and replay.json (the summary) are written.
It changes nothing in the repository and starts no cargo. The four parts, in order (the ids are ADR 1133's):
 V1  the model read from the tree of --head (crates from the manifests, targets by auto-discovery) equals the metadata's;
 R3  three planted changes on the tree of --head: a leaf crate, a root crate, a file in a test-data folder;
 R1  each test of CULPRITS is selected for the commit that brought its failure in;
 R2  the median over the commits of the share of recorded seconds selected (LIMIT), and the same with the files of
     UNREAD selecting nothing when no test reads them (reported, no limit).
Python 3.9 standard library only.
"""
import argparse
import json
import os
import re
import statistics
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import push_main as pm  # noqa: E402
import select_tests as st  # noqa: E402

SINCE = "2026-11-12T00:00:00+00:00"
LIMIT = 0.101  # the registered limit of R2 (ADR 1133; the number is ADR 1132's)
UNREAD = ("CHANGELOG.md", "wiki/")  # question 1 of ADR 1133: reported, not registered
# R1: the first-parent commit that brought the failure in, and the (crate, binary) of the tests the next gate showed failing
CULPRITS = (
    ("075d8fc8f", "F-471, gate 44599067147", [("rcfd-fv", b) for b in (
        "overset_f335_records", "overset_f338", "overset_f368", "overset_f450", "overset_f472", "overset_f479", "overset_f487",
        "overset_motion_f442")] + [("rcfd-workspace", "shipped_store_f834")]),
    ("33fbf2c9d", "F-1038, gate 46713851695", [("rcfd-fem", "sa_beam_opt_ins_default_f672_bits")]),
    ("9af50ef23", "F-1116, gate 47634447379", [("rcfd-api", "feature_registry_f1112"), ("rcfd-api", "feature_registry_f1113")]),
    ("65c78c476", "ADR 0739, gate 44276505780", [("rcfd-runner", "sites_adr0739")]),
)
# the number of tests behind the binaries above (two of overset_f335_records): ADR 1133 counts tests
CULPRIT_TESTS = 14
PLANTED = {"leaf": "crates/rcfd-mcp/src/lib.rs", "root": "crates/rcfd-core/src/lib.rs",
           "data": "crates/rcfd-mcp/tests/validate_case_feature_rules_f1116/planted.toml"}


def manifest(text):
    """(package name, the names at the start of a line of every `...dependencies` section) of a Cargo.toml."""
    name, deps, section = None, set(), ""
    for ln in text.splitlines():
        m = re.match(r"\s*\[+([^\]]+)\]+\s*(?:#.*)?$", ln)
        if m:
            section = m.group(1).strip()
            t = re.match(r"(?:.*\.)?(?:dev-|build-)?dependencies\.([A-Za-z0-9_-]+)$", section)
            if t:
                deps.add(t.group(1))
            continue
        if section == "package":
            m = re.match(r'\s*name\s*=\s*"([^"]+)"', ln)
            name = m.group(1) if m and name is None else name
        elif section.endswith("dependencies"):
            m = re.match(r"\s*([A-Za-z0-9_-]+)\s*(?:=|\.)", ln)
            if m:
                deps.add(m.group(1))
    return name, deps


def tree_model(root, blobs, known, cache):
    """The model of a tree: `blobs` is {path: blob id} of the commit, `known` {root file: (kind, target)} from the
    metadata, `cache` {blob id: manifest(text)}."""
    mans = {p: b for p, b in blobs.items() if p.startswith("crates/") and p.endswith("/Cargo.toml")}
    for b, text in st.read_blobs(root, [b for b in mans.values() if b not in cache]).items():
        cache[b] = manifest(text)
    dirs = {p[:-len("/Cargo.toml")]: cache[b] for p, b in mans.items() if cache[b][0]}
    names = {n for n, _ in dirs.values()}
    crates = {n: {"dir": d, "deps": sorted(x for x in deps if x in names and x != n)} for d, (n, deps) in dirs.items()}
    targets = []
    for p in blobs:
        if not p.endswith(".rs"):
            continue
        head, _, leaf = p.rpartition("/")
        if head.endswith("/tests") and head[:-len("/tests")] in dirs:
            d, kind, target = head[:-len("/tests")], "test", leaf[:-3]
        elif head.endswith("/src") and leaf in ("lib.rs", "main.rs") and head[:-len("/src")] in dirs:
            d, kind = head[:-len("/src")], "lib" if leaf == "lib.rs" else "bin"
            target = dirs[d][0].replace("-", "_") if kind == "lib" else dirs[d][0]
        elif head.endswith("/src/bin") and head[:-len("/src/bin")] in dirs:
            d, kind, target = head[:-len("/src/bin")], "bin", leaf[:-3]
        else:
            continue
        kind, target = known.get(p, (kind, target))
        targets.append({"crate": dirs[d][0], "kind": kind, "target": target, "binary": target.replace("-", "_"), "root": p})
    return {"crates": crates, "targets": targets}


def target_set(model):
    return {(t["crate"], t["kind"], t["binary"], t["root"]) for t in model["targets"]}


def commits(root, head, since):
    """[(sha, files)] of the first-parent commits of `head` since `since`, oldest first, each against its first parent."""
    out = st.git(root, "-c", "core.quotepath=false", "log", "--first-parent", "--diff-merges=first-parent", "--name-only",
                 "--no-renames", f"--since={since}", "--format=@%H", head).decode("utf-8", "replace")
    got = []
    for ln in out.splitlines():
        if ln.startswith("@"):
            got.append((ln[1:], []))
        elif ln:
            got[-1][1].append(ln)
    return got[::-1]


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--root", default=".")
    ap.add_argument("--head", required=True)
    ap.add_argument("--metadata", required=True)
    ap.add_argument("--times", required=True)
    ap.add_argument("--since", default=SINCE)
    ap.add_argument("--out", default=".")
    a = ap.parse_args(argv)
    root = os.path.abspath(a.root)
    head = st.git(root, "rev-parse", f"{a.head}^{{commit}}").decode("ascii").strip()
    with open(a.metadata, encoding="utf-8") as fh:
        meta_model = st.model_from_metadata(json.load(fh))
    known = {t["root"]: (t["kind"], t["target"]) for t in meta_model["targets"]}
    digests, manifests, summary = {}, {}, {"head": head, "since": a.since}

    def at(sha):
        blobs = st.tree_blobs(root, sha)
        return tree_model(root, blobs, known, manifests), st.tree_sources(root, sha, digests, blobs)

    # V1: the tree's model at the head against the metadata's
    model, srcs = at(head)
    v1 = model["crates"] == meta_model["crates"] and target_set(model) == target_set(meta_model)
    summary["V1"] = {"met": v1, "crates": len(model["crates"]), "targets": len(model["targets"]),
                     "only_tree": sorted(map(str, target_set(model) - target_set(meta_model)))[:10],
                     "only_metadata": sorted(map(str, target_set(meta_model) - target_set(model)))[:10],
                     "crates_differ": sorted(c for c in set(model["crates"]) | set(meta_model["crates"])
                                             if model["crates"].get(c) != meta_model["crates"].get(c))}
    print(f"V1 {'MET' if v1 else 'MISSED'}: {len(model['crates'])} crates, {len(model['targets'])} targets; {summary['V1']}", flush=True)

    # R3: the planted changes, on the head's tree and the metadata's model
    crates = meta_model["crates"]
    every = {(t["crate"], t["binary"]) for t in meta_model["targets"]}

    def of(cs):
        return {k for k in every if k[0] in cs}
    planted = {k: st.select([f], meta_model, srcs)[0] for k, f in PLANTED.items()}
    leaf, rootc, data = planted["leaf"], planted["root"], planted["data"]
    core = {"rcfd-core"} | set(pm.dependents(crates, ["rcfd-core"]))
    mcp = {"rcfd-mcp"} | set(pm.dependents(crates, ["rcfd-mcp"]))
    want = {("rcfd-api", "feature_registry_f1112"), ("rcfd-api", "feature_registry_f1113")}
    r3 = {"leaf": leaf != st.ALL and of({"rcfd-mcp"}) <= set(leaf) and len(leaf) < len(every) / 2,
          "root": len(core) == 18 and (rootc == st.ALL or of(core) <= set(rootc)),
          "data": "rcfd-api" not in mcp and (data == st.ALL or want <= set(data))}
    summary["R3"] = {"met": all(r3.values()), **r3, "binaries": len(every),
                     "selected": {k: (v if v == st.ALL else len(v)) for k, v in planted.items()},
                     "data_reasons": {} if data == st.ALL else {f"{c}/{b}": data[(c, b)] for c, b in sorted(want & set(data))}}
    print(f"R3 {'MET' if all(r3.values()) else 'MISSED'}: {summary['R3']}", flush=True)

    # R1: each culprit commit selects the binaries of the tests it broke
    rows, misses = [], 0
    for k, what, bins in CULPRITS:
        sha = st.git(root, "rev-parse", f"{k}^{{commit}}").decode("ascii").strip()
        files = [f for f in st.git(root, "-c", "core.quotepath=false", "diff", "--name-only", "--no-renames", sha + "^", sha)
                 .decode("utf-8", "replace").splitlines() if f]
        m, s = at(sha)
        sel, notes = st.select(files, m, s, pins=st.pin_only(root, sha + "^", sha, files))
        for c, b in bins:
            ok = sel == st.ALL or (c, b) in sel
            misses += not ok
            rows.append({"commit": k, "what": what, "binary": f"{c}/{b}", "selected": ok,
                         "reason": notes[0] if sel == st.ALL else sel.get((c, b), "not selected"),
                         "selection": sel if sel == st.ALL else len(sel)})
            print(f"R1 {k} {c}/{b}: {'selected' if ok else 'NOT SELECTED'} ({rows[-1]['reason']}; the commit selects {rows[-1]['selection']})")
    summary["R1"] = {"met": misses == 0, "binaries": len(rows), "tests": CULPRIT_TESTS, "missed": misses, "rows": rows}
    print(f"R1 {'MET' if misses == 0 else 'MISSED'}: {len(rows) - misses} of {len(rows)} binaries ({CULPRIT_TESTS} tests) selected", flush=True)

    # R2: the share of recorded seconds selected, per commit
    per = {}
    for (b, _), s in pm.read_times(a.times).items():
        per[b] = per.get(b, 0.0) + s
    total = sum(per.values())
    shares, variant, n_all, why_all, lines = [], [], 0, {}, ["commit\tfiles\tbinaries\tshare\tshare_unread\treason_of_all"]
    todo = commits(root, head, a.since)
    for i, (sha, files) in enumerate(todo):
        m, s = at(sha)
        pins = st.pin_only(root, sha + "^", sha, files)
        sel, notes = st.select(files, m, s, pins=pins)
        sel2 = st.select(files, m, s, UNREAD, pins)[0] if sel == st.ALL and notes[0].startswith("read by no test found") else sel

        def share(x):
            return 1.0 if x == st.ALL else sum(per.get(b, 0.0) for b in {b for _, b in x}) / total
        shares.append(share(sel))
        variant.append(share(sel2))
        if sel == st.ALL:
            n_all += 1
            key = notes[0].split(":")[0] + ": " + (notes[0].split(": ", 1)[1].split("/")[0] if "/" in notes[0] else notes[0].split(": ", 1)[1])
            why_all[key] = why_all.get(key, 0) + 1
        lines.append(f"{sha}\t{len(files)}\t{'ALL' if sel == st.ALL else len(sel)}\t{shares[-1]:.5f}\t{variant[-1]:.5f}\t"
                     f"{notes[0] if sel == st.ALL else ''}")
        if (i + 1) % 200 == 0:
            print(f"replay: {i + 1} of {len(todo)} commits", flush=True)
    med = statistics.median(shares)
    summary["R2"] = {"met": med <= LIMIT, "limit": LIMIT, "commits": len(shares), "oldest": todo[0][0], "median": med,
                     "mean": sum(shares) / len(shares), "above_limit": sum(1 for x in shares if x > LIMIT), "all": n_all,
                     "why_all": dict(sorted(why_all.items(), key=lambda kv: -kv[1])), "total_seconds": total, "binaries_timed": len(per),
                     "quartiles": [sorted(shares)[int(q * (len(shares) - 1))] for q in (0.25, 0.5, 0.75, 0.9)],
                     "unread": {"paths": UNREAD, "median": statistics.median(variant), "mean": sum(variant) / len(variant),
                                "above_limit": sum(1 for x in variant if x > LIMIT), "all": sum(1 for x in variant if x == 1.0)}}
    print(f"R2 {'MET' if med <= LIMIT else 'MISSED'}: median share {med:.4f} over {len(shares)} commits (limit {LIMIT}); {summary['R2']}")
    os.makedirs(a.out, exist_ok=True)
    with open(os.path.join(a.out, "replay.tsv"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(lines) + "\n")
    with open(os.path.join(a.out, "replay.json"), "w", encoding="utf-8", newline="\n") as fh:
        json.dump(summary, fh, indent=1)
    return 0


if __name__ == "__main__":
    sys.exit(main())
