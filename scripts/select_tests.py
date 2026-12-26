#!/usr/bin/env python3
"""The test binaries a range of commits affects (ADR 1133, F-1186; narrowed by ADR 1236, F-1219, and by ADR 1322, F-1235 and
F-1236; the walks of rule 2 widened by ADR 1442, F-1318; the backticks of Rust comments ignored, ADR 1516, F-1404; Cargo.lock by the
packages that changed, ADR 1519, F-1407).

    python scripts/select_tests.py --base REV [--head REV] [--explain] [--root DIR] [--metadata FILE]

Standard output: one `crate/binary` per line, sorted, or the single line `ALL`; exit 0. With --explain each line is
followed by a tab and the first reason found, and what is no Rust binary (a script test, a Studio spec) is named on
standard error. `binary` is the target's name with `-` as `_`, the `binary` column of `scripts/gate_test.py --tsv`.
The crates and targets are those of `cargo metadata --no-deps` in --root (or of --metadata FILE), so the checkout
should be at --head (default HEAD). A fault of the selector (git cannot answer, the metadata cannot be read, any
exception) prints `ALL`, with the fault on standard error, and exits 0: a fault selects everything.

The rules, for each file of `git diff --name-only --no-renames BASE HEAD` (ADR 1133 D4):
 0. a workflow file whose change only moves the pinned version of actions (`uses: owner/repo@REF # comment` lines
    that differ after the `@` only; ADR 1236 D4) is placed without a Rust binary;
 0b. Cargo.lock: every binary of the crates that reach a package whose entry in it is new or changed (ADR 1519 D2); when that cannot be decided, rule 1;
 1. a file of the select-everything list (Cargo.lock, a Cargo.toml, the toolchain files, .cargo/): ALL;
 1b. a file that drives the test run itself (DRIVERS: the gate's and the selector's scripts and workflows): SMOKE, a few quick
    binaries which show that it still builds, runs, counts and reports (ADR 1519 D1);
 2. a file under a crate: every test binary (lib, bin, test) of that crate and of the crates that depend on it. Not for
    a file that is no `.rs` file, lies outside the crate's src/ in a crate without a build.rs, and has an own reader
    (ADR 1236 D1 to D3): a source of its own crate that names it from a crate's folder (`tests/data/x.json` beside
    CARGO_MANIFEST_DIR, an include relative to the source, a folder at least two levels below the crate's, the part of a
    format string before its first `{`). Such readers of every crate are selected for it, a src/ source with its
    crate's dependents. Not for a `*.mutation.patch` either (its check is push_main.verify_patch and the pull-request
    check's job `mutations`), nor for a `.rs` file under the crate's tests/ (ADR 1322 D2 to D4): that one selects the
    test roots it is compiled into (`mod`, `path = "..."`, `include!`, followed to the root, from any crate). The crate rule
    stays for a test file that is deleted, that no root is found to reach, that a src/ source reaches, or whose root is not
    `tests/<target>.rs`. Every `.rs` file of a crate, under src/ or not, also selects the sources that hold the literal
    "rs", which walk the Rust files (ADR 1322 D4, ADR 1442 D1);
 3. every file: the binaries whose sources read it, by ADR 1072's scan of string literals (push_main.LITERAL, CHAIN_SEP),
    extended to any file, to every `.rs` source of a crate, and to the names of a list (`["bench", "cases"]`: each
    literal of a chain joined by commas is also a folder name). A root test file gives its binary; a file under
    tests/<folder>/ the roots that declare `mod <folder>;`; a file under src/ the crate's lib and bin binaries and, when it
    names the file directly, every binary of the crate and of its dependents (ADR 1101). A folder read counts: a test
    that lists a folder reads every file in it;
 4. a file under docs/: rcfd-cli/docs_site;
 5. a file under scripts/, apps/studio-web/ or .github/ is placed without a Rust binary: its tests are the script tests and the
    Studio's `npm test`, which stay all-or-nothing;
 6. a file that rules 2, 4 and 5 do not place and that no source is found reading: ALL.
The scan is a heuristic: a path built from parts that are not literals is not seen. The scheduled full gate is not
replaced by this script. Doc-tests are no binary and are not named.
Python 3.9 standard library only.
"""
import argparse
import json
import os
import posixpath
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import push_main as pm  # noqa: E402  (the literals, the chains and the crate relations are push_main's)

ALL = "ALL"
# rule 1: the select-everything list
EVERYTHING_ROOT = ("Cargo.lock", "rust-toolchain", "rust-toolchain.toml")
EVERYTHING_UNDER = (".cargo/",)
# rule 1b: what drives the test run, and what is run for it; pr_check.py adds a mutation patch of one of these
DRIVERS = re.compile(r"scripts/(?:gate_test|gate_attribute|gate_limit_check|gate_shards_check|select_tests|push_main|adr_test_index|"
                     r"pr_check|run_root)\.py|scripts/gate_limits\.tsv|\.github/workflows/(?:gate[\w-]*|pr-check|mutations-weekly)\.yml")
SMOKE = (("rcfd-core", "rcfd_core"), ("rcfd-particles", "breakup_momentum_f323"), ("rcfd-turb", "sst_true_seams_f1252"),
         ("rcfd-cli", "docs_site"))
# rule 5: placed without a Rust binary (their own tests run all together)
PLACED_UNDER = ("scripts/", "apps/studio-web/", ".github/")
# the folders whose sources are read
SCAN = ("crates", "scripts", "apps/studio-web/tests")
MOD = re.compile(r"\bmod\s+(\w+)\s*;")
INCLUDE = re.compile(r'\binclude(?:_str|_bytes)?!\s*\(\s*"((?:[^"\\\n]|\\.)*)"\s*\)')
# what joins the modules of a crate (ADR 1322 D2), and the literal of a walk over Rust files (D4)
MOD_FILE = re.compile(r"\bmod\s+(?:r#)?(\w+)\s*;")
MOD_INLINE = re.compile(r"\bmod\s+(?:r#)?(\w+)\s*\{")
MOD_PATH = re.compile(r'\bpath\s*=\s*"([^"\n]+)"')
WALKS_RS = re.compile(r'"\.?rs"')
# the comments (group 1), raw strings, strings and character literals of a Rust source (ADR 1516)
RUST = re.compile(r"""(//[^\n]*|/\*.*?\*/)|\bb?r(#*)".*?"\2|"(?:[^"\\]|\\.)*"|'(?:[^'\\\n]|\\[^\n]{1,10}?)'""", re.S)
PATCH = ".mutation.patch"
# a pinned action: what stands before the `@` is group 1 (ADR 1236 D4)
PIN = re.compile(r"""(\s*(?:-\s+)?uses:\s*["']?[\w.-]+/[\w./-]+)@[\w./-]+["']?(?:\s+#.*)?\s*""")


def everything(f):
    """True when the file `f` is on the select-everything list (rule 1)."""
    return f in EVERYTHING_ROOT or f.rsplit("/", 1)[-1] == "Cargo.toml" or f.startswith(EVERYTHING_UNDER)


# ---------------------------------------------------------------- the scan (ADR 1072 D1, extended by ADR 1133 D3)


def chains(text):
    """(paths, names) of a source text. `paths` is push_main.literal_paths(text): the path of each chain of literals.
    `names` are the literals of each chain of two or more whose separators all hold a comma (the names of a list)."""
    paths, names, cur, listed, last = [], [], [], True, 0
    for m in pm.LITERAL.finditer(text):
        s = next(g for g in m.groups() if g is not None).replace("\\\\", "/")
        if cur and pm.CHAIN_SEP.fullmatch(text, last, m.start()):
            listed = listed and "," in text[last:m.start()]
            cur.append(s)
        else:
            if cur:
                paths.append(cur)
                if len(cur) > 1 and listed:
                    names += cur
            cur, listed = [s], True
        last = m.end()
    if cur:
        paths.append(cur)
        if len(cur) > 1 and listed:
            names += cur
    return [re.sub(r"/{2,}", "/", "/".join(c)) for c in paths], [re.sub(r"/{2,}", "/", n) for n in names]


def tails(paths):
    """Every ending of each path at a `/`, the path itself included, a trailing `/` removed: a path `t` reads the folder
    `f` (ADR 1072: `t == f` or `t` ends with `/f`) exactly when `f` is in this set."""
    out = set()
    for p in paths:
        t = p.rstrip("/")
        while True:
            out.add(t)
            i = t.find("/")
            if i < 0:
                break
            t = t[i + 1:]
    return out


def cleaned(paths):
    """(whole, cut) of chain paths, as a crate's own sources write them (ADR 1236 D2): leading components that are
    empty, `.` or hold a `{` are dropped; a path is cut before its first component that holds `{` or `*` and is then in
    `cut` (it names a folder), else in `whole`."""
    whole, cut = set(), set()
    for p in paths:
        parts = p.split("/")
        while parts and (parts[0] in ("", ".") or "{" in parts[0]):
            parts.pop(0)
        k = next((i for i, x in enumerate(parts) if "{" in x or "*" in x), None)
        parts = [x for x in (parts if k is None else parts[:k]) if x]
        if parts:
            (whole if k is None else cut).add("/".join(parts))
    return whole, cut


def rust_text(text):
    """A Rust source without the backticks of its comments: they quote words there, and push_main.LITERAL would take them
    for string literals. Those inside a string stay (ADR 1516)."""
    return RUST.sub(lambda m: m[0].replace("`", " ") if m[1] else m[0], text)


def digest(text, rust=False):
    """What the rules need of one source (`rust`: of a `.rs` file): its chain paths joined by newlines, the folder endings
    of its paths, those of its list names, the modules it declares, its cleaned paths (without the arguments of its
    includes, which are relative to the source), the arguments of its includes, its joins (the modules declared in a
    file, those written inline, the paths of path attributes) and whether it holds the literal "rs"."""
    paths, names = chains(rust_text(text) if rust else text)
    includes = [a.replace("\\\\", "/") for a in INCLUDE.findall(text)]
    whole, cut = cleaned(paths)
    joins = (set(MOD_FILE.findall(text)), set(MOD_INLINE.findall(text)), [a.replace("\\\\", "/") for a in MOD_PATH.findall(text)])
    return ("\n".join(paths), tails(paths), tails(names), set(MOD.findall(text)), (whole - cleaned(includes)[0], cut), includes,
            joins, bool(WALKS_RS.search(text)))


def how_read(d, page, names=True):
    """How the source with digest `d` reads the file `page`: "direct", "folder" or None (push_main.page_read on its
    chains; with `names` the names of a list also give a folder read)."""
    joined, path_tails, name_tails = d[0], d[1], d[2]
    if page in joined and re.search(r"(?:^|/)" + re.escape(page) + r"(?![\w.-])", joined, re.M):
        return "direct"
    parts = page.split("/")[:-1]
    for k in range(1, len(parts) + 1):
        f = "/".join(parts[:k])
        if f in path_tails or (names and f in name_tails):
            return "folder"
    return None


def rel(t, b):
    """The path from the folder `b` to `t`, both from the repository's root, with `..` where `t` is not under `b`."""
    tp, bp, k = t.split("/"), [x for x in b.split("/") if x], 0
    while k < len(tp) and k < len(bp) and tp[k] == bp[k]:
        k += 1
    return "/".join([".."] * (len(bp) - k) + tp[k:])


def crate_read(d, path, sdir, f, cdir):
    """How the source `path` (digest `d`, in the crate folder `sdir`) reads the file `f` of the crate folder `cdir` by
    a path written from a crate's folder (ADR 1236 D2): ("direct", 0), ("include", 0), ("folder", n) with the folder n
    levels below `cdir`, the deepest one, or None. The bases are `sdir` and every folder above it."""
    if any(posixpath.normpath(posixpath.join(posixpath.dirname(path), a)) == f for a in d[5]):
        return "include", 0
    whole, cut = d[4]
    sp = sdir.split("/")
    bases = ["/".join(sp[:k]) for k in range(len(sp), -1, -1)]
    if any(rel(f, b) in whole for b in bases):
        return "direct", 0
    fp, depth = f.split("/"), cdir.count("/") + 1
    for n in range(len(fp) - 1, depth, -1):
        t = "/".join(fp[:n])
        for b in bases:
            r = rel(t, b)
            if r in whole or r in cut:
                return "folder", n - depth
    return None


def joins_file(d, path, f):
    """True when the source `path` (digest `d`) compiles the file `f` in: a module declaration, a path attribute or an
    include (ADR 1322 D2). An edge too many only selects more."""
    here = posixpath.dirname(path)
    declared, inline, attrs = d[6]
    if any(posixpath.normpath(posixpath.join(here, a)) == f for a in d[5] + attrs):
        return True
    if inline and any(f.endswith("/" + re.sub(r"^(?:\.{1,2}/)+", "", a)) for a in attrs):
        return True
    folder, name = posixpath.split(f[:-len(".rs")])
    if name == "mod":
        folder, name = posixpath.split(folder)
    if name not in declared:
        return False
    for base in (here, path[:-len(".rs")]):
        if folder == base or (folder.startswith(base + "/") and set(folder[len(base) + 1:].split("/")) <= inline):
            return True
    return False


def compiled_into(f, srcs):
    """The Rust sources that the file `f` is compiled into, `f` included, by the joins followed upwards."""
    joining = [(p, d) for p, d in srcs.items() if p.endswith(".rs") and (d[5] or any(d[6]))]
    seen, todo = {f}, [f]
    while todo:
        g = todo.pop()
        for p, d in joining:
            if p not in seen and joins_file(d, p, g):
                seen.add(p)
                todo.append(p)
    return seen


def pins_only(diff):
    """True when the text of `git diff -U0` of one file removes and adds only `uses:` lines, as many of each, that pair
    by rank and differ after the `@` only (ADR 1236 D4). A new or deleted file is not such a change."""
    old, new, body = [], [], False
    for ln in diff.splitlines():
        if ln.startswith("@@"):
            body = True
        elif not body:
            if ln.startswith(("new file mode", "deleted file mode")):
                return False
        elif ln.startswith("-"):
            old.append(PIN.fullmatch(ln[1:]))
        elif ln.startswith("+"):
            new.append(PIN.fullmatch(ln[1:]))
    return bool(old) and len(old) == len(new) and all(a and b and a.group(1) == b.group(1) for a, b in zip(old, new))


LOCK_ENTRY = re.compile(r'name = "([^"\n]+)"\nversion = "([^"\n]+)"\n(?:source = "[^"\n]+"\n)?(?:checksum = "[^"\n]+"\n)?'
                        r'(?:dependencies = \[\n((?: "[^"\n]+",\n)*)\]\n)?')


def lock_packages(text):
    """(what stands above the packages, {(name, version, n): (entry, [dependencies])}) of a Cargo.lock; `n` tells apart two
    entries of one name and version. A ValueError for an entry of another form."""
    head, *parts = text.replace("\r\n", "\n").split("[[package]]\n")
    out = {}
    for part in parts:
        entry = part.rstrip("\n") + "\n"
        m = LOCK_ENTRY.fullmatch(entry)
        if not m:
            raise ValueError(f"an entry of Cargo.lock that cannot be read: {entry[:80]!r}")
        n = sum(1 for k in out if k[:2] == (m[1], m[2]))
        out[(m[1], m[2], n)] = (entry, re.findall(r'"([^"]+)"', m[3] or ""))
    if not out:
        raise ValueError("a Cargo.lock without a package")
    return head, out


def lock_touched(old, new, crates):
    """The crates of `crates` that reach a new or changed package entry of Cargo.lock, from its texts `old` and `new` (ADR
    1519 D2). A package that is gone has changed the entry of each package that named it. A ValueError when it cannot be decided."""
    (head0, a), (head1, b) = lock_packages(old), lock_packages(new)
    if head0 != head1:
        raise ValueError("Cargo.lock changes above its packages")
    before = {e for e, _ in a.values()}
    users = {}
    for k, (_, deps) in b.items():
        for d in deps:
            name, version = (d.split(" ") + [None])[:2]
            hits = [x for x in b if x[0] == name and version in (None, x[1])]
            if not hits:
                raise ValueError(f"Cargo.lock names no package {d}")
            for x in hits:
                users.setdefault(x, set()).add(k)
    todo = [k for k, (e, _) in b.items() if e not in before]
    seen = set(todo)
    while todo:
        for u in users.get(todo.pop(), ()):
            if u not in seen:
                seen.add(u)
                todo.append(u)
    return {k[0] for k in seen} & set(crates)


def lock_crates(root, base, head, files, crates):
    """lock_touched between two revisions; None when Cargo.lock is not among `files` or it cannot be decided."""
    if "Cargo.lock" not in files or not base:
        return None
    try:
        return lock_touched(*(git(root, "show", f"{r}:Cargo.lock").decode("utf-8") for r in (base, head)), crates)
    except Exception as e:  # noqa: BLE001  (undecided: rule 1)
        print(f"select_tests: Cargo.lock selects everything: {e!r}", file=sys.stderr)
        return None


def pin_only(root, base, head, files):
    """The workflow files of `files` whose change in base..head only moves pins. A fault gives none: the file stays on
    the select-everything list."""
    out = set()
    for f in files:
        if f.startswith(".github/workflows/") and f.endswith((".yml", ".yaml")):
            try:
                if pins_only(git(root, "diff", "-U0", "--no-renames", base, head, "--", f).decode("utf-8", "replace")):
                    out.add(f)
            except (RuntimeError, OSError, TypeError, ValueError):
                pass
    return out


def wanted(path):
    """True for a source the scan reads: a `.rs` file under crates/, scripts/test_*.py, a Studio spec."""
    if path.startswith("crates/"):
        return path.endswith(".rs")
    if path.startswith("apps/studio-web/tests/"):
        return path.endswith((".ts", ".tsx"))
    return bool(re.fullmatch(r"scripts/test_[^/]*\.py", path))


def git(root, *args, data=None):
    p = subprocess.run(["git", *args], cwd=root, input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if p.returncode:
        raise RuntimeError(f"git {' '.join(args[:3])}: {p.stderr.decode('utf-8', 'replace').strip()}")
    return p.stdout


def tree_blobs(root, sha, under=SCAN):
    """{path: blob id} of the files of commit `sha` under the folders `under`."""
    out = {}
    for rec in git(root, "ls-tree", "-r", "-z", sha, "--", *under).decode("utf-8", "replace").split("\0"):
        head, _, path = rec.partition("\t")
        f = head.split()
        if len(f) == 3 and f[1] == "blob":
            out[path] = f[2]
    return out


def read_blobs(root, ids):
    """{blob id: text} by one `git cat-file --batch`."""
    ids = list(dict.fromkeys(ids))
    if not ids:
        return {}
    data = git(root, "cat-file", "--batch", data="".join(i + "\n" for i in ids).encode("ascii"))
    out, i = {}, 0
    for b in ids:
        j = data.index(b"\n", i)
        head = data[i:j].split()
        if len(head) < 3:
            raise RuntimeError(f"git cat-file: {b} is missing")
        size = int(head[2])
        out[b] = data[j + 1:j + 1 + size].decode("utf-8", errors="replace")
        i = j + 1 + size + 1
    return out


def tree_sources(root, sha, cache=None, blobs=None):
    """{path: digest} of the sources of commit `sha`. `cache` (blob id -> digest) is kept between calls by the replay."""
    cache = {} if cache is None else cache
    blobs = tree_blobs(root, sha) if blobs is None else blobs
    src = {p: b for p, b in blobs.items() if wanted(p)}
    rust = {b for p, b in src.items() if p.endswith(".rs")}
    for b, text in read_blobs(root, [b for b in src.values() if b not in cache]).items():
        cache[b] = digest(text, b in rust)
    return {p: cache[b] for p, b in src.items()}


def worktree_sources(root):
    """{path: digest} of the sources in the working tree of `root`."""
    out = {}
    for base in SCAN:
        for d, dirs, names in os.walk(os.path.join(root, base)):
            dirs[:] = sorted(x for x in dirs if x not in ("target", "node_modules"))
            for n in sorted(names):
                rel = os.path.relpath(os.path.join(d, n), root).replace(os.sep, "/")
                if wanted(rel):
                    try:
                        with open(os.path.join(d, n), encoding="utf-8", errors="replace") as fh:
                            out[rel] = digest(fh.read(), rel.endswith(".rs"))
                    except OSError:
                        continue
    return out


def sources(root, sha):
    """The sources of commit `sha`; when git cannot answer, those of the working tree (as push_main.docs_sources)."""
    try:
        return tree_sources(root, sha)
    except (RuntimeError, OSError, ValueError):
        return worktree_sources(root)


# ---------------------------------------------------------------- the model (ADR 1133 D1)


def model_from_metadata(meta):
    """Crates and test targets of a `cargo metadata --no-deps` result."""
    ws = meta.get("workspace_root", "")
    pkgs = meta["packages"]
    names = {p["name"] for p in pkgs}

    def rel(p):
        return os.path.relpath(p, ws).replace("\\", "/") if ws else p.replace("\\", "/")
    crates = {p["name"]: {"dir": rel(os.path.dirname(p["manifest_path"])),
                          "deps": sorted({d["name"] for d in p["dependencies"] if d["name"] in names and d.get("path")})}
              for p in pkgs}
    targets = []
    for p in pkgs:
        for t in p["targets"]:
            kind = t["kind"][0] if t["kind"] else ""
            if kind in ("lib", "bin", "test") and t.get("test", True):
                targets.append({"crate": p["name"], "kind": kind, "target": t["name"], "binary": t["name"].replace("-", "_"),
                                "root": rel(t["src_path"])})
    return {"crates": crates, "targets": targets}


def model_from_index(idx):
    """The same from the index of scripts/adr_test_index.py: one target per (crate, kind, target) with a test; the root
    of an integration test is `<crate dir>/tests/<target>.rs` (auto-discovery)."""
    crates, seen, targets = idx["crates"], set(), []
    for t in idx["tests"]:
        key = (t["crate"], t["kind"], t["target"])
        if key in seen or t["kind"] not in ("lib", "bin", "test") or t["crate"] not in crates:
            continue
        seen.add(key)
        root = f"{crates[t['crate']]['dir'].rstrip('/')}/tests/{t['target']}.rs" if t["kind"] == "test" else None
        targets.append({"crate": t["crate"], "kind": t["kind"], "target": t["target"], "binary": t["binary"], "root": root})
    return {"crates": crates, "targets": targets}


# ---------------------------------------------------------------- the selection (ADR 1133 D4)


def select(files, model, srcs, unread=(), pins=(), lock=None):
    """(selection, notes): the selection is ALL or {(crate, binary): reason}; `notes` are lines for --explain (for ALL its
    one reason). `srcs` is {path: digest}; `unread` names path prefixes for which rule 6 gives no binary (empty in every
    registered use; the replay reports with it); `pins` are the files of pin_only (rule 0), `lock` the crates of
    lock_crates (rule 0b; None: undecided)."""
    crates = model["crates"]
    pinned = [f"no Rust binary: {f} only moves the pin of an action" for f in files if f in pins]
    files = [f for f in files if f not in pins]
    for f in files:
        if f == "Cargo.lock" and lock is not None:
            continue
        if everything(f):
            return ALL, [f"select-everything list: {f}"]
    per, roots = {}, {}
    for t in model["targets"]:
        per.setdefault(t["crate"], []).append(t)
        if t["kind"] == "test" and t.get("root"):
            roots[t["root"]] = t
    sel, notes = {}, pinned

    def add(ts, reason):
        for t in ts:
            sel.setdefault((t["crate"], t["binary"]), reason)

    def with_dependents(cs):
        return [t for c in list(cs) + pm.dependents(crates, cs) for t in per.get(c, [])]

    def hits_of(path, c, wide):
        """The binaries the reading source `path` of crate `c` selects (ADR 1133 D3); with `wide` a src/ source gives its
        crate and the dependents, else the crate's lib and bin."""
        rest = path[len(crates[c]["dir"].rstrip("/")) + 1:]
        if rest.startswith("tests/"):
            rest = rest[len("tests/"):]
            if "/" not in rest:
                return [roots[path]] if path in roots else []
            folder, tdir = rest.split("/")[0], crates[c]["dir"].rstrip("/") + "/tests/"
            return [t for r, t in sorted(roots.items()) if r.startswith(tdir) and "/" not in r[len(tdir):]
                    and r in srcs and folder in srcs[r][3]]
        if rest.startswith("src/"):
            return with_dependents([c]) if wide else [t for t in per.get(c, []) if t["kind"] in ("lib", "bin")]
        return []
    src_crate = {}

    def crate_of_source(path):
        if path not in src_crate:
            src_crate[path] = (pm.touched_crates([path], crates) or [None])[0]
        return src_crate[path]
    # ADR 1236 D1 to D3: a file under a crate that is no Rust source, by the sources that name it from a crate's folder
    crate_of = {f: (pm.touched_crates([f], crates) or [None])[0] for f in files}
    narrowed, named = set(), []

    def test_file(f, c, cdir):
        """ADR 1322 D2 and D3: the hits of a `.rs` file under tests/, and whether they stand in place of the crate rule."""
        if not f.startswith(cdir + "/tests/") or f not in srcs or cdir + "/build.rs" in srcs:
            return [], False
        hits, ok = hits_of(f, c, False), True
        for path in sorted(compiled_into(f, srcs)):
            pc = crate_of_source(path)
            pdir = crates[pc]["dir"].rstrip("/") if pc else ""
            ts = [t for t in model["targets"] if t["kind"] == "test" and t.get("root") == path]
            if pc and path.startswith(pdir + "/src/"):
                hits, ok = hits + with_dependents([pc]), False
            ok = ok and all(path == f"{pdir}/tests/{t['target']}.rs" for t in ts)
            hits = hits + ts
        return hits, ok and bool(hits)
    for f in files:
        if DRIVERS.fullmatch(f):
            add([t for k in SMOKE for t in per.get(k[0], []) if t["binary"] == k[1]], f"{f} drives the test run")
    if lock is not None:
        add(with_dependents(sorted(lock)), "Cargo.lock changes a package this crate reaches")
    walkers = [(p, hits_of(p, crate_of_source(p), False)) for p in sorted(srcs) if p.endswith(".rs") and srcs[p][7] and crate_of_source(p)]
    walks = []  # those beside the crate rule: added last, so that no other reason changes (ADR 1442 D3)
    for f in files:
        c = crate_of[f]
        if c and f.endswith(PATCH):
            narrowed.add(f)
            notes.append(f"no Rust binary: {f} is a mutation patch")
        elif c and f.endswith(".rs"):
            hits, instead = test_file(f, c, crates[c]["dir"].rstrip("/"))
            if hits:
                named.append((hits, f"compiled in: {f}"))
            if instead:
                narrowed.add(f)
            (named if instead else walks).extend((ts, f"{p} walks the Rust files ({f})") for p, ts in walkers)
    for f in files:
        c = crate_of[f]
        cdir = crates[c]["dir"].rstrip("/") if c else ""
        if f not in narrowed and (not c or f.endswith(".rs") or f.startswith(cdir + "/src/") or cdir + "/build.rs" in srcs):
            continue
        for path in sorted(srcs):
            sc = crate_of_source(path) if path.endswith(".rs") else None
            how = crate_read(srcs[path], path, crates[sc]["dir"].rstrip("/"), f, cdir) if sc else None
            hits = hits_of(path, sc, True) if how else []
            if hits:
                named.append((hits, f"{path} reads {f} ({how[0]}, from a crate's folder)"))
                if sc == c and how[1] != 1:  # an own reader: not one that lists the crate's whole tests/ folder
                    narrowed.add(f)
    # rule 2: the crate and its dependents
    owner = {f: None if f in narrowed else c for f, c in crate_of.items()}
    for f in files:
        c = owner[f]
        if c:
            add(per.get(c, []), f"crate {c} is touched ({f})")
    touched = sorted({c for c in owner.values() if c})
    for c in pm.dependents(crates, touched):
        add(per.get(c, []), f"crate {c} depends on a touched crate ({','.join(d for d in touched if d in closure(crates, c))})")
    src_owner, ordered = {}, sorted(srcs)
    for f in files:
        found = False
        for path in ordered:
            how = how_read(srcs[path], f)
            if how is None:
                continue
            why = f"{path} reads {f} ({how})"
            if not path.endswith(".rs"):
                found = True
                notes.append(f"no Rust binary: {why}")
                continue
            if path not in src_owner:
                src_owner[path] = (pm.touched_crates([path], crates) or [None])[0]
            c = src_owner[path]
            if not c:
                continue
            hits = hits_of(path, c, how == "direct")
            if hits:
                found = True
                add(hits, why)
        # rule 4: docs_site for a file under docs/
        if f.startswith("docs/"):
            add([t for t in per.get("rcfd-cli", []) if t["binary"] == "docs_site"], f"docs_site reads docs/ ({f})")
        # rule 6: a file nothing places and no source reads
        if not (found or crate_of[f] or (f == "Cargo.lock" and lock is not None) or f.startswith("docs/") or f.startswith(PLACED_UNDER)):
            if any(f == u or f.startswith(u) for u in unread):
                continue
            return ALL, [f"read by no test found: {f}"]
    for hits, why in named + walks:
        add(hits, why)
    return sel, notes


def closure(crates, c):
    """The crates `c` depends on, directly or not."""
    seen, todo = set(), [c]
    while todo:
        for d in crates.get(todo.pop(), {}).get("deps", []):
            if d not in seen:
                seen.add(d)
                todo.append(d)
    return seen


def lines(sel, notes, explain=False):
    """The lines of standard output for a selection."""
    if sel == ALL:
        return [ALL + ("\t" + notes[0] if explain and notes else "")]
    return [f"{c}/{b}" + ("\t" + sel[(c, b)] if explain else "") for c, b in sorted(sel)]


# ---------------------------------------------------------------- push_main's plan (ADR 1133 D6)


def plan_group(root, info, idx, groups, skip, units_of):
    """push_main's units of what the selector names for the merge `info` beyond `groups` (the touched crates, their
    dependents) and the commands `skip` (the always group, the built group). `units_of(crates)` gives the ordered units of
    a set of crates. On ALL, and on any fault, every unit: a fault selects everything."""
    have = {u["cmd"] for g in groups for u in g} | set(skip)
    every = units_of(set(idx["crates"]))
    try:
        model = model_from_index(idx)
        sel = select(info["files"], model, sources(root, info["sha"]), pins=pin_only(root, info.get("first"), info["sha"], info["files"]),
                     lock=lock_crates(root, info.get("first"), info["sha"], info["files"], model["crates"]))[0]
    except Exception as e:  # noqa: BLE001  (any fault selects everything)
        print(f"select_tests: fault, everything is selected: {e!r}", file=sys.stderr)
        sel = ALL
    keep = every if sel == ALL else [u for u in every if (u["crate"], u["binary"]) in sel]
    return [u for u in keep if u["cmd"] not in have]


# ---------------------------------------------------------------- command line


def run(root, base, head, metadata=None):
    """(selection, notes) of base..head in the repository `root`."""
    files = [f for f in git(root, "diff", "--name-only", "--no-renames", base, head).decode("utf-8", "replace").splitlines() if f]
    sha = git(root, "rev-parse", f"{head}^{{commit}}").decode("ascii").strip()
    if metadata:
        with open(metadata, encoding="utf-8") as fh:
            meta = json.load(fh)
    else:
        meta = json.loads(subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=root,
                                         stdout=subprocess.PIPE, check=True).stdout)
    model = model_from_metadata(meta)
    return select(files, model, tree_sources(root, sha), pins=pin_only(root, base, head, files),
                  lock=lock_crates(root, base, head, files, model["crates"]))


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--base", required=True, metavar="REV", help="the commit the range starts after")
    ap.add_argument("--head", default="HEAD", metavar="REV", help="the last commit of the range (default HEAD)")
    ap.add_argument("--explain", action="store_true", help="add a tab and the reason to each line")
    ap.add_argument("--root", default=".")
    ap.add_argument("--metadata", metavar="FILE", help="cargo metadata JSON (default: run cargo metadata --no-deps)")
    a = ap.parse_args(argv)
    try:
        sel, notes = run(os.path.abspath(a.root), a.base, a.head, a.metadata)
    except Exception as e:  # noqa: BLE001  (any fault selects everything)
        print(f"select_tests: fault, everything is selected: {e!r}", file=sys.stderr)
        sel, notes = ALL, [f"selector fault: {e!r}"]
    for ln in lines(sel, notes, a.explain):
        print(ln)
    if a.explain and sel != ALL:
        for n in notes:
            print(n, file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
