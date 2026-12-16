#!/usr/bin/env python3
"""Measure two finer test selections beside scripts/select_tests.py (ADR 1157, F-1188). A measurement only: nothing calls it.

    python scripts/finer_selection.py covrun --prof DIR -- <scripts/gate_test.py arguments>
        gate_test.py with one LLVM_PROFILE_FILE folder per test (run it with RUSTFLAGS=-Cinstrument-coverage)
    python scripts/finer_selection.py index --prof DIR --root SRC --llvm BIN --exes DIR --out cov.json [--jobs 3]
        per test, the files with a covered region (llvm-profdata merge, llvm-cov export -summary-only)
    python scripts/finer_selection.py graph --scip index.scip --root SRC --metadata meta.json --out graph.json
        the file graph of a SCIP index and the files each test binary reaches
    python scripts/finer_selection.py compare --repo REPO --base REV --metadata meta.json --graph graph.json --cov cov.json
        --shard times.tsv --seconds 'base/*/times.tsv' --merges merges.txt --export-s S --slowdown X --out result.json
        the three selections of each merge and of F-1186's replay tests, their shares of the seconds, the decision

The SCIP fields read are those of scip.proto (Index.documents 2; Document.relative_path 1, occurrences 2, symbols 3;
Occurrence.symbol 2, symbol_roles 3; SymbolInformation.symbol 1, kind 5; SymbolRole.Definition 0x1). Python 3.9
standard library only.
"""
import argparse
import concurrent.futures as cf
import glob
import json
import os
import re
import statistics
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import select_tests as st  # noqa: E402  (F-1186's selection, model and scan)

ALL = st.ALL
LIMIT = 0.101  # ADR 1133 R2 (ADR 1132's 10.1 %): the share F-1186 leaves to F-1188
SAFE = re.compile(r"[^A-Za-z0-9_.-]")
IMPL = re.compile(r"impl#\[((?:[^\[\]]|\[[^\]]*\])*)\](?:\[((?:[^\[\]]|\[[^\]]*\])*)\])?")
TYPE = re.compile(r"(?:^|[/#.])([^/#.\[\]()`]+|`[^`]+`)#$")
# the fourteen tests of ADR 1133's R1 and the commit K that brought each failure in
REPLAY = [("overset_f335_records", "r2_prime_opted_in_with_one_outer_iteration_gives_the_records", "075d8fc8f"),
          ("overset_f335_records", "r2b_taylor_green_level_1_record", "075d8fc8f"),
          ("overset_f338", "r2e_implicit_euler_chosen_by_the_method_gives_the_records", "075d8fc8f"),
          ("overset_f368", "d1_defaults_fingerprint_equals_the_base_tree", "075d8fc8f"),
          ("overset_f450", "b1_defaults_bit_identical", "075d8fc8f"),
          ("overset_f472", "d1b_opt_in_fingerprint_equals_the_base_tree", "075d8fc8f"),
          ("overset_f479", "a6_without_the_opt_in_every_bit_is_kept", "075d8fc8f"),
          ("overset_f487", "d1c_l_fingerprint_equals_the_base_tree", "075d8fc8f"),
          ("overset_motion_f442", "f0_defaults_fingerprint_equals_the_base_tree", "075d8fc8f"),
          ("shipped_store_f834", "d1_the_store_of_every_non_adaptive_shipped_case_is_unchanged", "075d8fc8f"),
          ("sa_beam_opt_ins_default_f672_bits", "b_m_the_record_of_main", "33fbf2c9d"),
          ("feature_registry_f1112", "z3c_solid_files_accepted_and_no_violation", "9af50ef23"),
          ("feature_registry_f1113", "z3c_solid_files_accepted_and_no_violation", "9af50ef23"),
          ("sites_adr0739", "s1_s2_results_on_the_site_equal_local_ones_and_a_mesh_goes_once", "65c78c476")]


# ---------------------------------------------------------------- the instrumented run (ADR 1157 D2)


def profile_env(cmd, env, prof):
    """(folder, env) of one process gate_test starts: a test gets prof/<binary>/<test>/, a listing prof/_listing/."""
    if len(cmd) > 1 and cmd[1] == "--list":
        d = os.path.join(prof, "_listing")
    else:
        d = os.path.join(prof, os.path.basename(cmd[0]).rsplit("-", 1)[0], SAFE.sub("_", cmd[1]))
    return d, dict(env, LLVM_PROFILE_FILE=os.path.join(d, "%p-%m.profraw"))


def wrap_run(run, prof):
    """gate_test's `run` with the profile folder of D2; the executable and the test are written beside the profiles."""
    def wrapped(cmd, cwd, env, limit=None):
        d, env = profile_env(cmd, env, prof)
        if not d.endswith("_listing"):
            os.makedirs(d, exist_ok=True)
            with open(os.path.join(d, "exe.txt"), "w", encoding="utf-8") as fh:
                fh.write(f"{cmd[0]}\n{cmd[1]}\n")
        return run(cmd, cwd, env, limit)
    return wrapped


def covrun(prof, args):
    import gate_test as gt
    gt.run = wrap_run(gt.run, prof)
    os.environ["LLVM_PROFILE_FILE"] = os.path.join(prof, "_build", "%p-%m.profraw")
    sys.argv = ["gate_test.py", *args]
    return gt.main()


# ---------------------------------------------------------------- the coverage record (ADR 1157 D3)


def covered_files(text, root):
    """(covered, mapped) of an `llvm-cov export -summary-only` text: the files under `root` with a covered region, and
    those with any region; paths relative to `root` with `/`."""
    root = root.replace("\\", "/").rstrip("/") + "/"
    cov, mapped = set(), set()
    for data in json.loads(text).get("data", []):
        for f in data.get("files", []):
            p = f["filename"].replace("\\", "/")
            if not p.lower().startswith(root.lower()):
                continue
            regions = f.get("summary", {}).get("regions", {})
            if regions.get("count", 0) > 0:
                mapped.add(p[len(root):])
            if regions.get("covered", 0) > 0:
                cov.add(p[len(root):])
    return cov, mapped


def index(a):
    t0 = time.time()
    exe = ".exe" if os.name == "nt" else ""
    extra = sorted(glob.glob(os.path.join(a.exes, "*" + exe))) if a.exes else []
    dirs = sorted(os.path.dirname(p) for p in glob.glob(os.path.join(a.prof, "*", "*", "exe.txt")))

    def one(d):
        binary, test = open(os.path.join(d, "exe.txt"), encoding="utf-8").read().splitlines()[:2]
        key = f"{os.path.basename(binary).rsplit('-', 1)[0]}\t{test}"
        raws = sorted(glob.glob(os.path.join(d, "*.profraw")))
        if not raws:
            return key, None, "no profile"
        pd = os.path.join(d, "t.profdata")
        r = subprocess.run([os.path.join(a.llvm, "llvm-profdata" + exe), "merge", "-sparse", *raws, "-o", pd], capture_output=True)
        if r.returncode:
            return key, None, "merge failed: " + r.stderr.decode("utf-8", "replace")[:200]
        objs = [binary] + (extra if len({os.path.basename(x).split("-", 1)[-1] for x in raws}) > 1 else [])
        cmd = [os.path.join(a.llvm, "llvm-cov" + exe), "export", "-summary-only", "-instr-profile", pd, objs[0]]
        for o in objs[1:]:
            cmd += ["-object", o]
        r = subprocess.run(cmd, capture_output=True)
        if r.returncode:
            return key, None, "export failed: " + r.stderr.decode("utf-8", "replace")[:200]
        return key, covered_files(r.stdout.decode("utf-8", "replace"), a.root), None

    tests, mapped, fails = {}, set(), {}
    with cf.ThreadPoolExecutor(a.jobs) as ex:
        for key, res, err in ex.map(one, dirs):
            if err:
                fails[key] = err
            else:
                tests[key] = sorted(res[0])
                mapped |= res[1]
    out = {"tests": tests, "mapped": sorted(mapped), "no_record": fails, "dirs": len(dirs), "wall_s": round(time.time() - t0, 1)}
    with open(a.out, "w", encoding="utf-8") as fh:
        json.dump(out, fh)
    out["bytes_written"] = sum(os.path.getsize(p) for p in glob.glob(os.path.join(a.prof, "*", "*", "t.profdata"))) + os.path.getsize(a.out)
    out["bytes_profraw"] = sum(os.path.getsize(p) for p in glob.glob(os.path.join(a.prof, "*", "*", "*.profraw")))
    print(json.dumps({k: v for k, v in out.items() if k not in ("tests", "mapped")}, indent=1))
    return 0


# ---------------------------------------------------------------- the symbol graph (ADR 1157 D4)


def _varint(b, i):
    r = s = 0
    while True:
        c = b[i]
        i += 1
        r |= (c & 0x7F) << s
        s += 7
        if c < 0x80:
            return r, i


def _fields(b):
    """(field, wire type, value) of a protobuf message: an int for varints, a memoryview for the rest."""
    i, n = 0, len(b)
    while i < n:
        k, i = _varint(b, i)
        f, w = k >> 3, k & 7
        if w == 0:
            v, i = _varint(b, i)
        elif w == 2:
            m, i = _varint(b, i)
            v, i = b[i:i + m], i + m
        elif w == 1:
            v, i = b[i:i + 8], i + 8
        elif w == 5:
            v, i = b[i:i + 4], i + 4
        else:
            raise ValueError(f"protobuf wire type {w}")
        yield f, w, v


def read_scip(data):
    """[(path, [(symbol, roles)], {symbol: kind})] of the documents of a SCIP index."""
    docs = []
    for f, w, v in _fields(memoryview(data)):
        if f != 2 or w != 2:
            continue
        path, occ, kinds = "", [], {}
        for g, gw, u in _fields(v):
            if g == 1 and gw == 2:
                path = bytes(u).decode("utf-8", "replace").replace("\\", "/")
            elif g == 2 and gw == 2:
                sym, roles = "", 0
                for h, hw, x in _fields(u):
                    if h == 2 and hw == 2:
                        sym = bytes(x).decode("utf-8", "replace")
                    elif h == 3 and hw == 0:
                        roles = x
                occ.append((sym, roles))
            elif g == 3 and gw == 2:
                sym, kind = "", 0
                for h, hw, x in _fields(u):
                    if h == 1 and hw == 2:
                        sym = bytes(x).decode("utf-8", "replace")
                    elif h == 5 and hw == 0:
                        kind = x
                kinds[sym] = kind
        docs.append((path, occ, kinds))
    return docs


def simple(name):
    """The simple name of a type in an impl descriptor: no backticks, no generic arguments, the last path segment."""
    return name.strip("`").split("<")[0].split("::")[-1].strip()


def graph(docs):
    """(files, edges, defs): the reference edges and the impl edges of D4 between the documents."""
    defs = {}
    for p, occ, _ in docs:
        for s, r in occ:
            if r & 1 and not s.startswith("local "):
                defs.setdefault(s, p)
    files = {p for p, _, _ in docs}
    edges = {p: set() for p in files}
    for p, occ, _ in docs:
        for s, r in occ:
            if r & 1 or s.startswith("local ") or s.endswith("/"):
                continue
            q = defs.get(s)
            if q and q != p:
                edges[p].add(q)
    types, impls = {}, {}
    for s, p in defs.items():
        parts = s.split(" ", 4)
        if len(parts) < 5:
            continue
        pkg, desc = parts[2], parts[4]
        m = TYPE.search(desc)
        if m:
            types.setdefault((pkg, simple(m.group(1))), set()).add(p)
        for m in IMPL.finditer(desc):
            for name in (m.group(1), m.group(2)):
                if name:
                    impls.setdefault((pkg, simple(name)), set()).add(p)
    for k, fs in types.items():
        for q in impls.get(k, ()):
            for p in fs:
                if q != p:
                    edges[p].add(q)
    return files, edges, defs


def seeds(target, crates, paths, srcs):
    """The seeds of D4: the root; a lib or bin target's src/ files; an integration test's declared module folders."""
    d = crates[target["crate"]]["dir"].rstrip("/")
    out = {target["root"]}
    if target["kind"] in ("lib", "bin"):
        out |= {p for p in paths if p.startswith(d + "/src/") and p.endswith(".rs")}
    else:
        mods = srcs[target["root"]][3] if target["root"] in srcs else set()
        tdir = d + "/tests/"
        out |= {p for p in paths if p.startswith(tdir) and p.endswith(".rs") and "/" in p[len(tdir):]
                and p[len(tdir):].split("/")[0] in mods}
    return out


def reach(start, edges):
    seen, todo = set(start), list(start)
    while todo:
        for q in edges.get(todo.pop(), ()):
            if q not in seen:
                seen.add(q)
                todo.append(q)
    return seen


def file_class(syms):
    """D4 (iii): "trait impl", "macro" or "other", by the symbols a file defines."""
    if any(m.group(2) for s in syms for m in IMPL.finditer(s)):
        return "trait impl"
    if any(s.endswith("!") for s in syms) and not any(s.endswith(").") for s in syms):
        return "macro"
    return "other"


def cmd_graph(a):
    t0 = time.time()
    with open(a.scip, "rb") as fh:
        docs = read_scip(fh.read())
    files, edges, defs = graph(docs)
    with open(a.metadata, encoding="utf-8") as fh:
        model = st.model_from_metadata(json.load(fh))
    srcs = st.worktree_sources(a.root)
    paths = set(srcs) | files
    out_reach = {}
    for t in model["targets"]:
        key = f"{t['crate']}/{t['binary']}"
        out_reach[key] = sorted(reach(seeds(t, model["crates"], paths, srcs), edges) | {t["root"]})
    kinds = {s: k for _, _, ks in docs for s, k in ks.items()}
    by_file = {}
    for s, p in defs.items():
        by_file.setdefault(p, []).append(s)
    out = {"files": len(files), "edges": sum(map(len, edges.values())), "reach": out_reach,
           "trait_method_refs": sum(1 for _, occ, _ in docs for s, r in occ if not r & 1 and kinds.get(s) == 70),
           "impl_files": sorted(p for p, ss in by_file.items() if file_class(ss) == "trait impl"),
           "classes": {p: file_class(ss) for p, ss in by_file.items()},
           "fn_defs": sorted(s.split(" ", 4)[-1] for s in defs if s.endswith(").")), "read_s": round(time.time() - t0, 1)}
    with open(a.out, "w", encoding="utf-8") as fh:
        json.dump(out, fh)
    print(json.dumps({k: out[k] for k in ("files", "edges", "trait_method_refs", "read_s")} | {"impl_files": len(out["impl_files"])}))
    return 0


# ---------------------------------------------------------------- the selections (ADR 1157 D5)


def readers(f, model, srcs):
    """The binaries whose sources read `f` by F-1186's D3 (select_tests.select's reader part), as {(crate, binary)}."""
    crates, per, roots, out = model["crates"], {}, {}, set()
    for t in model["targets"]:
        per.setdefault(t["crate"], []).append(t)
        if t["kind"] == "test" and t.get("root"):
            roots[t["root"]] = t
    for path, d in srcs.items():
        if not path.endswith(".rs"):
            continue
        how = st.how_read(d, f)
        c = (st.pm.touched_crates([path], crates) or [None])[0] if how else None
        if not c:
            continue
        rest = path[len(crates[c]["dir"].rstrip("/")) + 1:]
        if rest.startswith("tests/"):
            rest, tdir = rest[len("tests/"):], crates[c]["dir"].rstrip("/") + "/tests/"
            hits = ([roots[path]] if path in roots else []) if "/" not in rest else [
                t for r, t in roots.items() if r.startswith(tdir) and "/" not in r[len(tdir):] and r in srcs
                and rest.split("/")[0] in srcs[r][3]]
        elif rest.startswith("src/"):
            hits = ([t for cc in [c] + st.pm.dependents(crates, [c]) for t in per.get(cc, [])] if how == "direct"
                    else [t for t in per.get(c, []) if t["kind"] in ("lib", "bin")])
        else:
            hits = []
        out |= {(t["crate"], t["binary"]) for t in hits}
    return out


def in_crate(f, model):
    return bool(st.pm.touched_crates([f], model["crates"]))


def by_symbol(files, model, srcs, reach_of, index_files):
    """ALL or {(crate, binary)}: the symbol graph's selection with its fallback (D5)."""
    if st.select(files, model, srcs)[0] == ALL:
        return ALL
    out = set()
    for f in files:
        if f.endswith(".rs") and f in index_files and in_crate(f, model):
            out |= {b for b, r in reach_of.items() if f in r} | readers(f, model, srcs)
        else:
            s = st.select([f], model, srcs)[0]
            if s == ALL:
                return ALL
            out |= set(s)
    return out


def by_coverage(files, model, srcs, tests, cov, mapped):
    """ALL or {(binary, test)} of `tests`: the coverage record's selection with its fallback (D5). `cov` is
    {(binary, test): covered files} for the tests with a record."""
    base = st.select(files, model, srcs)[0]
    if base == ALL:
        return ALL
    base_b = {b for _, b in base}
    out = set()
    for f in files:
        if f.endswith(".rs") and f in mapped:
            rb = {b for _, b in readers(f, model, srcs)}
            out |= {t for t in tests if (t in cov and f in cov[t]) or t[0] in rb}
        else:
            s = st.select([f], model, srcs)[0]
            if s == ALL:
                return ALL
            sb = {b for _, b in s}
            out |= {t for t in tests if t[0] in sb}
    return out | {t for t in tests if t not in cov and t[0] in base_b}


def tests_of(sel, tests):
    """The tests of `tests` whose binary a binary selection holds."""
    if sel == ALL:
        return set(tests)
    names = {b for _, b in sel}
    return {t for t in tests if t[0] in names}


def share(sel_tests, scope, secs):
    total = sum(secs.get(t, 0.0) for t in scope)
    return sum(secs.get(t, 0.0) for t in sel_tests if t in scope) / total if total else 0.0


# ---------------------------------------------------------------- the decision (ADR 1157, decision rule)


def decide(missed, shares, shares_1186, cost_ok, limit=LIMIT):
    """("build" or "do not build", reasons): (a) no replay test missed, (b) at the merges where F-1186 selects more
    than `limit`, the method's median share at most `limit` (no such merge: not met), (c) the cost fits."""
    hi = [s for s, b in zip(shares, shares_1186) if b > limit]
    med = statistics.median(hi) if hi else None
    a, b = missed == 0, med is not None and med <= limit
    why = {"a_missed": missed, "b_merges_above": len(hi), "b_median": med, "c_cost_ok": cost_ok}
    return ("build" if a and b and cost_ok else "do not build"), why


def read_tsv(paths):
    rows = []
    for p in paths:
        for ln in open(p, encoding="utf-8").read().splitlines()[1:]:
            f = ln.split("\t")
            if len(f) >= 4 and f[0] != "binary":
                rows.append(f)
    return rows


def cmd_compare(a):
    with open(a.metadata, encoding="utf-8") as fh:
        model = st.model_from_metadata(json.load(fh))
    srcs = st.sources(a.repo, a.base)
    with open(a.graph, encoding="utf-8") as fh:
        g = json.load(fh)
    reach_of = {tuple(k.split("/", 1)): set(v) for k, v in g["reach"].items()}
    index_files = set().union(*reach_of.values()) | set(g["classes"])
    with open(a.cov, encoding="utf-8") as fh:
        c = json.load(fh)
    cov = {tuple(k.split("\t", 1)): set(v) for k, v in c["tests"].items()}
    mapped = set(c["mapped"])
    secs = {}
    for f in read_tsv(sorted(glob.glob(a.seconds))):
        try:
            secs[(f[0], f[1])] = secs.get((f[0], f[1]), 0.0) + float(f[3])
        except ValueError:
            pass
    workspace = set(secs)
    shard = sorted({(f[0], f[1]) for f in read_tsv([a.shard]) if f[2] in ("ok", "FAILED", "TIMEOUT")})

    def files_of(sha):
        return [x for x in st.git(a.repo, "diff", "--name-only", "--no-renames", f"{sha}^1", sha).decode("utf-8", "replace").splitlines() if x]

    def three(files):
        base = st.select(files, model, srcs)[0]
        sym = by_symbol(files, model, srcs, reach_of, index_files)
        cv = by_coverage(files, model, srcs, shard, cov, mapped)
        return base, sym, cv

    rows = []
    for sha in [ln.split()[0] for ln in open(a.merges, encoding="utf-8").read().splitlines() if ln.strip()]:
        files = files_of(sha)
        base, sym, cv = three(files)
        rows.append({"merge": sha[:9], "files": len(files),
                     "f1186_ws": share(tests_of(base, workspace), workspace, secs),
                     "sym_ws": share(tests_of(sym, workspace), workspace, secs),
                     "f1186_shard": share(tests_of(base, shard), shard, secs),
                     "sym_shard": share(tests_of(sym, shard), shard, secs),
                     "cov_shard": share(set(shard) if cv == ALL else cv, shard, secs),
                     "all": base == ALL})
    replay = []
    for binary, test, k in REPLAY:
        files = files_of(k)
        base, sym, cv = three(files)
        key = (binary, test)
        replay.append({"test": f"{binary}::{test}", "k": k, "f1186": base == ALL or binary in {b for _, b in base},
                       "sym": sym == ALL or binary in {b for _, b in sym},
                       "cov": cv == ALL or (key in cv if key in shard else binary in {b for _, b in base}),
                       "cov_by": "record" if key in cov else ("fallback, in the shard" if key in shard else "fallback, outside the shard")})
    med = {k: statistics.median(r[k] for r in rows) for k in ("f1186_ws", "sym_ws", "f1186_shard", "sym_shard", "cov_shard")}
    tot = {k: sum(r[k] for r in rows) / len(rows) for k in med}
    ends = set()
    for s in g["fn_defs"]:
        ends.update(s[i:] for i in range(len(s)) if s[i] == "/")
    unresolved = [f"{b}::{t}" for b, t in shard if "/" + t.replace("::", "/") + "()." not in ends]
    missed_pairs, missed_files = 0, {}
    by_bin = {}
    for (cr, b), r in reach_of.items():
        by_bin.setdefault(b, set()).update(r)
    for (b, t), fs in cov.items():
        for f in fs - by_bin.get(b, set()):
            missed_pairs += 1
            missed_files[f] = g["classes"].get(f, "not in the index")
    classes = {}
    for f, k in missed_files.items():
        classes[k] = classes.get(k, 0) + 1
    hosted = 2504.8 * a.slowdown / 60.0
    dec = {"symbol": decide(sum(not r["sym"] for r in replay), [r["sym_ws"] for r in rows], [r["f1186_ws"] for r in rows],
                            a.export_s <= 30 * 60),
           "coverage": decide(sum(not r["cov"] for r in replay), [r["cov_shard"] for r in rows],
                              [r["f1186_shard"] for r in rows], hosted <= 290)}
    out = {"merges": rows, "median": med, "mean": tot, "replay": replay, "tests_without_a_definition": unresolved,
           "covered_outside_reach": {"pairs": missed_pairs, "files": len(missed_files), "classes": classes,
                                     "list": missed_files},
           "trait_method_refs": g["trait_method_refs"], "impl_files": len(g["impl_files"]),
           "coverage_hosted_minutes": round(hosted, 1), "decision": dec}
    with open(a.out, "w", encoding="utf-8") as fh:
        json.dump(out, fh, indent=1)
    print(json.dumps({k: v for k, v in out.items() if k not in ("merges", "covered_outside_reach")}, indent=1))
    print(json.dumps({k: v for k, v in out["covered_outside_reach"].items() if k != "list"}))
    return 0


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    if argv[:1] == ["covrun"]:
        i = argv.index("--")
        return covrun(argv[argv.index("--prof") + 1], argv[i + 1:])
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("index")
    for x in ("--prof", "--root", "--llvm", "--out"):
        p.add_argument(x, required=True)
    p.add_argument("--exes")
    p.add_argument("--jobs", type=int, default=3)
    p = sub.add_parser("graph")
    for x in ("--scip", "--root", "--metadata", "--out"):
        p.add_argument(x, required=True)
    p = sub.add_parser("compare")
    for x in ("--repo", "--base", "--metadata", "--graph", "--cov", "--shard", "--seconds", "--merges", "--out"):
        p.add_argument(x, required=True)
    p.add_argument("--export-s", type=float, required=True)
    p.add_argument("--slowdown", type=float, required=True)
    a = ap.parse_args(argv)
    return {"index": index, "graph": cmd_graph, "compare": cmd_compare}[a.cmd](a)


if __name__ == "__main__":
    sys.exit(main())
