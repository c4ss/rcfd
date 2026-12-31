"""F-1522 (ADR 1626): static inventory of the mesh builders and of what hangs on them.

Reads files only, builds and runs nothing. From the repository root:
    python docs/investigations/f1522-mesh-builder-inventory/inventory.py
writes modules, functions, families, tests, cases, files, groups and group_files (.tsv) and summary.txt beside this script.

Method. A test is a function with an attribute `#[test]`. What it uses is read from its text and, transitively, from the
functions, constants and macros of its own file and of the modules that file declares, found by name; files it includes and
repository case files it names are followed too. So: a name built at run time is missed (an undercount), and a helper that a
test calls for another reason is counted (an overcount). A test "with a recorded value" holds a 16-digit hexadecimal number
in that text, less the constants of FNV and of random generators; it is an upper bound of the tests that pin bits.
"""
import collections, json, pathlib, re, subprocess, sys, tomllib

ROOT = pathlib.Path(__file__).resolve().parents[3]
OUT = pathlib.Path(__file__).resolve().parent
FLOW = ["cavity_2d", "box_2d", "channel_2d", "channel_2d_interface", "wedge_2d", "nozzle_2d", "cylinder_ogrid", "annulus_3d",
        "annulus_3d_interface", "annulus_3d_stage", "annulus_3d_sector", "annulus_3d_cylindrical_interface",
        "annulus_3d_sector_cylindrical_interface", "pipe_sweep", "box_3d", "axial_fan_sector"]
SOLID = ["box", "fan_blade"]
BUILD_ONLY = ["registry_cavity_2d", "registry_channel", "registry_box", "registry_backward_step", "bladed_rotor_head", "bladed_rotor_blade"]
MESH, FEM = "crates/rcfd-mesh/src/", "crates/rcfd-fem/src/"
# class of a source file: block = simple blocks, parametric = a shape family, geometry = a parametric shape without a mesh
MODULES = {
    MESH + "gen.rs": "block", MESH + "sweep.rs": "block", FEM + "builders.rs": "block",
    MESH + "fan_mesh.rs": "parametric", MESH + "fan_cgrid.rs": "parametric", MESH + "fan_offset.rs": "parametric",
    MESH + "fan_gap.rs": "parametric", MESH + "rear_duct.rs": "parametric", MESH + "radial_impeller.rs": "parametric",
    MESH + "stacked_blade.rs": "parametric", MESH + "rotor_head.rs": "parametric", MESH + "valve_axisym.rs": "parametric",
    MESH + "fan.rs": "geometry", MESH + "fan_design.rs": "geometry",
    "crates/rcfd-api/src/fan_case.rs": "case hook", "crates/rcfd-api/src/refine.rs": "case hook",
    "crates/rcfd-api/src/built.rs": "case hook", "crates/rcfd-workspace/src/build.rs": "build_mesh",
}
for p in sorted((ROOT / "crates/rcfd-workspace/src/build").glob("*.rs")):
    MODULES[p.relative_to(ROOT).as_posix()] = "build_mesh"
KEEP = [MESH + f for f in ("surface.rs", "surface_remesh.rs", "tetmesh.rs", "octree.rs", "inflate.rs", "remesh.rs", "polydual.rs",
                           "adapt.rs", "layering.rs", "edit.rs", "overset.rs")]
NOT_RECORDED = {"cbf29ce484222325", "00000100000001b3", "9e3779b97f4a7c15", "bf58476d1ce4e5b9", "94d049bb133111eb", "2545f4914f6cdd1d",
                "ffffffffffffffff", "0000000000000000", "7ff0000000000000", "8000000000000000", "5851f42d4c957f2d", "14057b7ef767814f"}
HEX = re.compile(r"(?<![0-9a-zA-Z_])(?:0x)?([0-9a-f]{16})(?![0-9a-fA-F_])")
ITEM = re.compile(r"\b(?:fn|const|static|macro_rules!)\s+(?:mut\s+)?([A-Za-z_]\w*)")
WORD = re.compile(r"[A-Za-z_]\w*")


def sh(*a):
    return subprocess.run(a, cwd=ROOT, capture_output=True, text=True, encoding="utf-8", check=True).stdout


TRACKED = [f for f in sh("git", "ls-files").splitlines() if not f.startswith("docs/investigations/f1522")]


def read(rel):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except (UnicodeDecodeError, OSError):
        return ""


def lex(s):
    """(comments blanked, comments and strings blanked), both of the length of s."""
    a, b = list(s), list(s)
    i, n = 0, len(s)

    def blank(x, lo, hi):
        for k in range(lo, hi):
            if x[k] != "\n":
                x[k] = " "
    raw = re.compile(r'b?r(#*)"')
    while i < n:
        c = s[i]
        if s.startswith("//", i):
            j = s.find("\n", i)
            j = n if j < 0 else j
            blank(a, i, j), blank(b, i, j)
        elif s.startswith("/*", i):
            d, j = 1, i + 2
            while j < n and d:
                if s.startswith("/*", j):
                    d, j = d + 1, j + 2
                elif s.startswith("*/", j):
                    d, j = d - 1, j + 2
                else:
                    j += 1
            blank(a, i, j), blank(b, i, j)
        elif c in "br" and (i == 0 or not (s[i - 1].isalnum() or s[i - 1] == "_")) and (m := raw.match(s, i)):
            e = s.find('"' + m.group(1), m.end())
            j = n if e < 0 else e + 1 + len(m.group(1))
            blank(b, i, j)
        elif c == '"':
            j = i + 1
            while j < n and s[j] != '"':
                j += 2 if s[j] == "\\" else 1
            j = min(n, j + 1)
            blank(b, i, j)
        elif c == "'":
            m = re.compile(r"'(?:\\(?:x..|u\{[^}]*\}|.)|[^\\'])'").match(s, i)
            j = m.end() if m else i + 1
            if m:
                blank(b, i, j)
        else:
            j = i + 1
        i = j
    return "".join(a), "".join(b)


def close(mask, i):
    d = 0
    for k in range(i, len(mask)):
        d += mask[k] == "{"
        d -= mask[k] == "}"
        if d == 0:
            return k + 1
    return len(mask)


def items(text):
    """[(name, is_test, start, end)] of the functions, constants and macros of a file."""
    _, mask = lex(text)
    out = []
    for m in ITEM.finditer(mask):
        i, depth, kind = m.end(), 0, m.group(0).split()[0]
        while i < len(mask):
            c = mask[i]
            if c in "([":
                depth += 1
            elif c in ")]":
                depth -= 1
            elif c == ";" and depth == 0:
                i += 1
                break
            elif c == "{":
                i = close(mask, i)
                if kind in ("fn", "macro_rules!"):
                    break
                continue
            i += 1
        head = mask[max(0, m.start() - 1500):m.start()]
        attrs = re.search(r"((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+|async\s+|unsafe\s+|const\s+)*$", head).group(1)
        out.append((m.group(1), kind == "fn" and "#[test]" in attrs, m.start(), i))
    return out


def cfg_test_ranges(mask):
    return [(m.start(), close(mask, m.end() - 1)) for m in re.finditer(r"#\[cfg\(test\)\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*\{", mask)]


def code_lines(text, tests=False):
    nc, mask = lex(text)
    drop = cfg_test_ranges(mask)
    n, pos = 0, 0
    for line in nc.split("\n"):
        inside = any(lo <= pos < hi for lo, hi in drop)
        n += bool(line.strip()) and inside == tests
        pos += len(line) + 1
    return n


def module_files(rel, seen=None):
    """rel and the module files it declares (mod x; and #[path])."""
    seen = seen if seen is not None else []
    if rel in seen or not (ROOT / rel).is_file():
        return seen
    seen.append(rel)
    p = pathlib.PurePosixPath(rel)
    nc, _ = lex(read(rel))
    for m in re.finditer(r'(?:#\[path\s*=\s*"([^"]+)"\]\s*)?(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;', nc):
        for q in ([p.parent / m.group(1)] if m.group(1) else [p.parent / f"{m.group(2)}.rs", p.parent / m.group(2) / "mod.rs", p.parent / p.stem / f"{m.group(2)}.rs"]):
            r = pathlib.Path(ROOT / q).resolve()
            if r.is_file():
                module_files(r.relative_to(ROOT).as_posix(), seen)
                break
    return seen


# ---- case files
def mesh_of(d):
    return d.get("mesh") if isinstance(d, dict) and isinstance(d.get("mesh"), dict) else None


def case_info(rel):
    """(generator or None, cells or None, kind) of a case file."""
    t = read(rel)
    try:
        d = tomllib.loads(t) if rel.endswith(".toml") else json.loads(t)
    except Exception:
        return None
    m = mesh_of(d)
    if m is None or m.get("source") == "file" or ("file" in m and "generator" not in m):
        return None
    if "generator" in m and m["generator"] is None:
        return None
    if "generator" not in m and not {"nx", "ny"} & set(m):
        return None
    g = m.get("generator") or "cavity_2d"
    if not isinstance(g, str):
        return None
    if "params" in m:
        return "registry_" + g, None, "registry"
    if g in SOLID:
        dv = m.get("divisions", [])
        return "solid:" + g, (dv[0] * dv[1] * dv[2] if len(dv) == 3 else None), "solid"
    nx, ny, nz = m.get("nx", 20), m.get("ny", 20), m.get("nz", 1)
    if not all(isinstance(v, int) for v in (nx, ny, nz)):
        return g, None, "flow"
    cells = nx * ny * (nz if g.startswith(("annulus", "box_3d", "pipe")) else 1)
    if g.endswith("interface") or g.endswith("stage"):
        cells += (m.get("nx_right") or nx) * (m.get("ny_right") or ny) * ((m.get("nz_right") or nz) if g.startswith("annulus") else 1)
    return g, None if g in ("axial_fan_sector", "pipe_sweep") else cells, "flow"


CASES = {}
for f in TRACKED:
    if f.endswith((".toml", ".json")) and not f.endswith("Cargo.toml") and not f.startswith(("docs/adr", "docs/roadmap", "wiki")):
        if ci := case_info(f):
            CASES[f] = ci
CASE_BY_NAME = collections.defaultdict(set)
for f in CASES:
    parts = f.split("/")
    CASE_BY_NAME["/".join(parts[-2:])].add(f)

# ---- library functions that make a mesh or a primitive surface
FUNCS = {}  # name -> (file, class, code lines)
for rel, cls in MODULES.items():
    if not rel.startswith((MESH, FEM)):
        continue
    t = read(rel)
    nc, mask = lex(t)
    dropped = cfg_test_ranges(mask)
    for name, _, lo, hi in items(t):
        if any(a <= lo < b for a, b in dropped) or not re.search(r"pub\s+$", mask[max(0, lo - 8):lo]) or not mask.startswith("fn", lo):
            continue
        sig = mask[lo:mask.find("{", lo)]
        if re.search(r"->\s*(?:Result<)?\(?(?:Mesh|SolidMesh|CGridMesh|OffsetSeamMesh|SectorMesh|BaseMesh|Blades|BladeSurface)\b", sig):
            FUNCS[name] = (rel, cls, sum(bool(x.strip()) for x in nc[lo:hi].split("\n")))
for name in ("icosphere", "box_surface", "cube", "torus", "cylinder"):
    t = read(MESH + "surface.rs")
    nc, _ = lex(t)
    lo, hi = next((a, b) for n, _, a, b in items(t) if n == name)
    FUNCS[name] = (MESH + "surface.rs", "primitive surface", sum(bool(x.strip()) for x in nc[lo:hi].split("\n")))
GENERIC = {"channel", "cube", "torus", "cylinder", "sweep", "warp", "build", "blades", "mesh", "cavity_2d", "box_2d", "backward_step",
           "annulus_3d", "annulus_3d_stage", "annulus_3d_sector", "cylinder_ogrid", "valve_axisym"}


def uses(nocomment, mask, local, imports):
    """The builders named in a text: ({families}, {library functions})."""
    fam, lib = set(), set()
    talk = re.search(r"generator|family|build_mesh|FAMIL", nocomment)
    if talk:
        for g in FLOW + BUILD_ONLY + ["fan_blade"]:
            if re.search(r'\\?"' + g + r'\\?"', nocomment) or re.search(r"generator\s*=\s*\\?[\"']" + g + r"\b", nocomment):
                fam.add("solid:fan_blade" if g == "fan_blade" else g)
        if re.search(r'generator\W{1,8}box\W', nocomment) or re.search(r'family\W{1,8}box\W', nocomment) or re.search(r'build\w*\([^)]*"box"', nocomment):
            fam.add("solid:box")
    if not fam and re.search(r"\[mesh\]", nocomment) and re.search(r"\bnx\b\s*=", nocomment) and "generator" not in nocomment and not re.search(r'source\s*=\s*\\?"file', nocomment):
        fam.add("cavity_2d")  # the default of the two keys
    if not fam and re.search(r'generator\s*=\s*\\?["\'@{]|source\s*=\s*\\?"generator', nocomment):
        fam.add("solid:box" if re.search(r"divisions\s*=", nocomment) else "(name set at run time)")
    if re.search(r"\bLID_DRIVEN_CAVITY\b|lid_driven_cavity", nocomment) and re.search(r"TEMPLATES|template|create_case|new_case|LID_DRIVEN_CAVITY", nocomment):
        fam.add("cavity_2d")
    for m in re.finditer(r"(?:(\w+)\s*::\s*)?\b(\w+)\s*(?:::<[^>]*>)?\s*\(", mask):
        q, name = m.groups()
        if name not in FUNCS:
            continue
        stem = pathlib.PurePosixPath(FUNCS[name][0]).stem
        if q == stem or (q is None and name not in local and name in imports) or (q and imports.get(q) == stem):
            lib.add(name)
    return fam, lib


def imports_of(nocomment):
    """Names a file imports from the builder modules, and aliases of the modules."""
    out = {}
    for m in re.finditer(r"\buse\s+([^;]+);", nocomment):
        u = re.sub(r"\s+", " ", m.group(1))
        for rel in set(f for f, _, _ in FUNCS.values()):
            stem = pathlib.PurePosixPath(rel).stem
            if a := re.search(rf"\b{stem}(?:::self)? as (\w+)", u):
                out[a.group(1)] = stem
            for part in re.finditer(rf"\b{stem}::(?:\{{([^{{}}]*)\}}|(\w+|\*))", u):
                for w in WORD.findall(part.group(1) or part.group(2) or ""):
                    if w in FUNCS and FUNCS[w][0] == rel:
                        out[w] = stem
                if part.group(2) == "*" or "*" in (part.group(1) or ""):
                    out.update({w: stem for w, v in FUNCS.items() if v[0] == rel})
    return out


# ---- the tests
Test = collections.namedtuple("Test", "file name fam lib hexes ignored cases tool")
TESTS, FIXHEX = [], {}
roots = sorted(f for f in TRACKED if re.fullmatch(r"crates/[^/]+/tests/[^/]+\.rs", f) or re.fullmatch(r"python/rcfd-py/.*tests/[^/]+\.rs", f))
srcs = sorted(f for f in TRACKED if re.fullmatch(r"crates/[^/]+/src/.+\.rs", f) and re.search(r"#\[test\]", read(f)))
for rel in roots + srcs:
    files = module_files(rel) if rel in roots else [rel]
    pool, imp = collections.defaultdict(list), {}
    tests = []
    for f in files:
        t = read(f)
        nc, mask = lex(t)
        inner = cfg_test_ranges(mask) if rel in srcs and not re.search(r"tests?\.rs$|_tests\.rs$|faults", f) else None
        imp.update(imports_of(nc))
        if f.startswith(MESH) or f.startswith(FEM):  # a unit test beside the function calls it without a path
            if "use super::*" in nc or True:
                imp.update({w: pathlib.PurePosixPath(f).stem for w, v in FUNCS.items() if v[0] == f})
        for name, is_test, lo, hi in items(t):
            if inner is not None and not any(a <= lo < b for a, b in inner):
                continue
            it = (f, name, is_test, nc[lo:hi], mask[lo:hi], "#[ignore" in nc[max(0, lo - 600):lo].rsplit("}", 1)[-1])
            pool[name].append(it)
            if is_test:
                tests.append(it)
    local = set(pool)
    info = {}

    def of(it):
        k = (it[0], it[1], it[3][:80], len(it[3]))
        if k not in info:
            fam, lib = uses(it[3], it[4], local, imp)
            cases = set()
            text = it[3]
            for q in re.findall(r'"([^"\n]*\.(?:toml|json))"', text):
                parts = [x for x in q.replace("\\", "/").split("/") if x not in ("..", ".")]
                key = "/".join(parts[-2:])
                hit = CASE_BY_NAME.get(key, set())
                if len(parts) < 2:
                    hit = {f for f in CASES if f.endswith("/" + key)} if key and len({f for f in CASES if f.endswith("/" + key)}) == 1 else set()
                cases |= hit
            for c in cases:
                fam.add(CASES[c][0])
            hexes = {h for h in HEX.findall(text.lower().replace("_", "") if "0x" in text else text) if h not in NOT_RECORDED and re.search(r"\d", h)}
            tool = bool(re.search(r'"(?:build_mesh|migrate_case|refine_case_mesh)"|build_family|\bmigrate\w*\s*\(|\bbuild::', text))
            info[k] = (fam, lib, hexes, cases, set(WORD.findall(it[4])) & local, tool)
        return info[k]
    for it in tests:
        seen, todo = {it[1]}, [it]
        fam, lib, hexes, cases, tool = set(), set(), set(), set(), False
        while todo:
            x = todo.pop()
            a, b, c, d, names, e = of(x)
            tool |= e
            fam |= a; lib |= b; hexes |= c; cases |= d
            for n in names - seen:
                seen.add(n)
                todo += [y for y in pool[n] if not y[2]]
        TESTS.append(Test(rel, it[1], fam, lib, hexes, it[5], cases, tool))

BUILDER = {n for n, v in FUNCS.items() if v[1] != "primitive surface"}
used = [t for t in TESTS if t.fam or t.lib & BUILDER]

# ---- callers in the library itself
callers = collections.defaultdict(set)
for f in TRACKED:
    if not re.fullmatch(r"crates/[^/]+/(?:src|examples)/.+\.rs", f):
        continue
    t = read(f)
    nc, mask = lex(t)
    for a, b in cfg_test_ranges(mask):
        mask = mask[:a] + " " * (b - a) + mask[b:]
    if re.search(r"(?:_tests?|/tests?)\.rs$|faults_f1248", f):
        continue
    imp = imports_of(nc)
    own = {w for w, v in FUNCS.items() if v[0] == f}
    for m in re.finditer(r"(?:(\w+)\s*::\s*)?\b(\w+)\s*\(", mask):
        q, name = m.groups()
        if name in FUNCS and name not in own:
            stem = pathlib.PurePosixPath(FUNCS[name][0]).stem
            if q == stem or (q is None and name in imp) or (q and imp.get(q) == stem):
                callers[name].add(f)

milestones = json.loads(read("docs/milestones.json"))["milestones"]
ms_of = collections.defaultdict(set)
for m in milestones:
    for c in m["cases"]:
        ms_of[c].add(m["id"])


def milestone_ids(pred):
    out = set()
    for t in used:
        if pred(t):
            out |= ms_of.get(t.file, set())
    for c, (g, _, _) in CASES.items():
        if pred(Test(c, "", {g}, set(), set(), False, set(), False)):
            for k, v in ms_of.items():
                if c == k or c.startswith(k + "/"):
                    out |= v
    return sorted(out)


def write(name, head, rows):
    text = "\t".join(head) + "\n" + "".join("\t".join(str(x) for x in r) + "\n" for r in rows)
    (OUT / name).write_text(text, encoding="utf-8", newline="\n")


write("modules.tsv", ["file", "class", "code lines", "unit test lines", "in the shipped code called from"],
      [(f, c, code_lines(read(f)), code_lines(read(f), True),
        " ".join(sorted({x for n, v in FUNCS.items() if v[0] == f for x in callers[n]})) or "-") for f, c in MODULES.items()]
      + [(f, "kept: meshes any surface or changes a mesh", code_lines(read(f)), code_lines(read(f), True), "") for f in KEEP])
write("functions.tsv", ["function", "file", "class", "code lines", "test files", "tests", "tests with a recorded value", "library and example callers"],
      [(n, f, c, k, len({t.file for t in TESTS if n in t.lib}), sum(n in t.lib for t in TESTS),
        sum(n in t.lib and bool(t.hexes) for t in TESTS), " ".join(sorted(callers[n])) or "-") for n, (f, c, k) in FUNCS.items()])

ADRS = {f: read(f) for f in TRACKED if re.match(r"docs/adr/\d{4}-", f)}
DOCS = {f: read(f) for f in TRACKED if f.startswith("docs/") and f.endswith(".md") and not f.startswith(("docs/adr/", "docs/roadmap", "docs/ROADMAP", "docs/investigations"))}
fam_rows = []
for g in FLOW + ["solid:" + s for s in SOLID] + BUILD_ONLY:
    bare = g.split(":")[-1]
    ts = [t for t in used if g in t.fam]
    pat = re.compile(r"\b" + bare + r"\b") if bare != "box" else re.compile(r"generator\W{1,4}box\W|family `box`")
    fam_rows.append((g, "case key and build_mesh" if g in FLOW and "cylindrical" not in g or g.startswith("solid:") else "case key" if g in FLOW else "build_mesh",
                     sum(v[0] == g for v in CASES.values()), len({t.file for t in ts}), len(ts), sum(bool(t.hexes) for t in ts),
                     sum(bool(pat.search(x)) for x in ADRS.values()), sum(bool(pat.search(x)) for x in DOCS.values()),
                     " ".join(milestone_ids(lambda t, g=g: g in t.fam)) or "-"))
write("families.tsv", ["family", "way in", "case files", "test files", "tests", "tests with a recorded value", "ADRs that name it", "pages that name it", "milestones"], fam_rows)
write("cases.tsv", ["case file", "family", "cells"], [(f, g, c if c is not None else "") for f, (g, c, _) in sorted(CASES.items())])


def layer(t):
    a = "case" if t.fam else ""
    b = "library" if t.lib & BUILDER else ""
    return "+".join(x for x in (a, b) if x)


write("tests.tsv", ["test file", "tests", "tests that use a builder", "through a case or build_mesh", "only through a library function", "with a recorded value", "ignored among them", "families", "functions"],
      [(f, len(al), len(us), sum(bool(t.fam) for t in us), sum(not t.fam for t in us), sum(bool(t.hexes) for t in us), sum(t.ignored for t in us),
        " ".join(sorted(set().union(*[t.fam for t in us]))) or "-", " ".join(sorted(set().union(*[t.lib & BUILDER for t in us]))) or "-")
       for f in sorted({t.file for t in used}) for al in [[t for t in TESTS if t.file == f]] for us in [[t for t in used if t.file == f]]])

# ---- other files that name a generator
names = "|".join(FLOW + ["fan_blade", "bladed_rotor_head", "bladed_rotor_blade", "backward_step"])
npat = re.compile(rf"generator\W{{1,8}}(?:{names}|box)\b|\b(?:{names})\b")
AREAS = [("Studio source", r"apps/studio-web/(?:src|scripts|capabilities)/"), ("Studio tests", r"apps/studio-web/tests/"), ("Python", r"(?:python|clients)/"),
         ("scripts and benches", r"(?:scripts|bench|showcase)/"), ("shipped cases", r"cases/"), ("example projects", r"example-projects"),
         ("test goldens and fixtures", r"crates/[^/]+/tests/.*\.(?:json|txt|tsv|toml|csv)$"), ("mutation patches", r".*\.mutation\.patch$"),
         ("schema and rule data", r"crates/[^/]+/(?:src|rules)/.*\.(?:toml|json)$"), ("pages of docs", r"docs/(?!adr/|roadmap|ROADMAP|investigations)"),
         ("ADRs (append-only)", r"docs/adr/"), ("wiki", r"wiki/")]
area_files = collections.defaultdict(list)
for f in TRACKED:
    if re.search(r"\.(png|jpg|glb|wasm|gz|zip|pdf|svg|msh|rcfd|rcfdmesh)$", f) or f in ("docs/roadmap.json",):
        continue
    for a, rx in AREAS:
        if re.match(rx, f):
            if npat.search(read(f)):
                area_files[a].append(f)
            break
patches = [f for f in TRACKED if f.endswith(".mutation.patch") and re.search(r"^\+\+\+ b/(?:" + "|".join(re.escape(m) for m in MODULES) + ")", read(f), re.M)]
write("files.tsv", ["area", "file"], [(a, f) for a, _ in AREAS for f in area_files[a]] + [("mutation patch of a builder file", f) for f in patches])

# ---- summary
L = []
say = L.append
say(f"commit read: {sh('git', 'merge-base', 'HEAD', 'origin/main').strip()}")
say(f"test functions: {len(TESTS)} in {len({t.file for t in TESTS})} files; use a builder: {len(used)} in {len({t.file for t in used})} files")
say(f"  through a case text, a case file or build_mesh: {sum(bool(t.fam) for t in used)} in {len({t.file for t in used if t.fam})} files")
say(f"  only through a library function: {sum(not t.fam for t in used)} in {len({t.file for t in used if not t.fam})} files (some files hold both kinds)")
say(f"  with a recorded 16-digit value in reach: {sum(bool(t.hexes) for t in used)} in {len({t.file for t in used if t.hexes})} files")
say(f"  ignored records among them: {sum(t.ignored for t in used)}")
for cls in ("block", "parametric", "geometry", "case hook", "build_mesh"):
    fs = [f for f, c in MODULES.items() if c == cls]
    say(f"code lines, class {cls}: {sum(code_lines(read(f)) for f in fs)} in {len(fs)} files, unit test lines {sum(code_lines(read(f), True) for f in fs)}")
say(f"kept meshing code: {sum(code_lines(read(f)) for f in KEEP)} lines in {len(KEEP)} files")
par = {n for n, v in FUNCS.items() if v[1] == "parametric" or n.startswith(("fan_blade", "computer_fan"))}
blk = BUILDER - par
parf = {"axial_fan_sector", "solid:fan_blade", "bladed_rotor_head", "bladed_rotor_blade"}
isp = lambda t: bool(t.fam & parf or t.lib & par)
say(f"tests that use a parametric family: {sum(map(isp, used))} in {len({t.file for t in used if isp(t)})} files, with a recorded value {sum(isp(t) and bool(t.hexes) for t in used)}")
say(f"tests that use blocks only: {sum(not isp(t) for t in used)} in {len({t.file for t in used if not isp(t)})} files")
BOXES = {"box_mesh", "cavity_2d", "cavity_2d_rect", "box_2d", "box_2d_graded", "box_2d_coords", "rectilinear_2d", "channel", "hex_box", "tet_box",
         "upgrade_to_tet10", "warp"}
say(f"code lines of the box functions ({' '.join(sorted(BOXES))}): {sum(FUNCS[n][2] for n in BOXES)}")


def group(t):
    if t.tool:
        return "1 through build_mesh, migrate_case or refine_case_mesh"
    if isp(t):
        return "2 a parametric family (fan, fan blade, impeller, rotor head, valve)"
    if t.fam:
        return "3 a block family by a case text or case file"
    return "4 library blocks other than boxes" if t.lib & BUILDER - BOXES else "5 library boxes only"


rows = []
for g in sorted({group(t) for t in used}):
    ts = [t for t in used if group(t) == g]
    rows.append((g, len(ts), len({t.file for t in ts}), sum(t.ignored for t in ts), sum(bool(t.hexes) for t in ts), len({t.file for t in ts if t.hexes})))
    say(f"group {g}: {rows[-1][1]} tests in {rows[-1][2]} files, ignored {rows[-1][3]}, with a recorded value {rows[-1][4]} in {rows[-1][5]} files")
write("groups.tsv", ["group", "tests", "files", "ignored", "with a recorded value", "files with one"], rows)
write("group_files.tsv", ["group", "test file", "tests"], sorted((g[0], f, n) for (g, f), n in collections.Counter((group(t), t.file) for t in used).items()))

# distinct mesh blocks in case texts of the test sources, by their text
blocks = collections.Counter()
for f in sorted({t.file for t in used if t.fam} | {m for t in used if t.fam for m in ()}):
    for g in module_files(f):
        nc, _ = lex(read(g))
        for m in re.finditer(r"\[mesh\]((?:(?!\n\s*\[|\\n\[|\"#|\";|\"\s*[,)]).)*)", nc, re.S):
            keys = tuple(sorted(set(re.findall(r"(\w+)\s*=\s*(\\?\"[^\"\\]*|[-+\w.{}@\[]+)", m.group(1)))))
            if not any(k == "source" and "file" in v for k, v in keys) and any(k in ("generator", "nx", "n_blades") for k, v in keys):
                blocks[keys] += 1
fixed = [dict(k) for k in blocks if not any("{" in v or "@" in v for _, v in k)]
sizes = sorted(int(b["nx"]) * int(b["ny"]) * int(b.get("nz", "1")) for b in fixed if b.get("nx", "").isdigit() and b.get("ny", "").isdigit() and b.get("nz", "1").isdigit())
say(f"distinct [mesh] blocks in the TOML texts of test sources: {len(blocks)}, of them with every value written out {len(fixed)}, the rest are templates that build one or more meshes each")
if sizes:
    say(f"  cells of {len(sizes)} written-out blocks (nx ny nz, second blocks not counted): median {sizes[len(sizes) // 2]}, largest {sizes[-1]}, sum {sum(sizes)}")
    gen = lambda b: re.sub(r'\W', '', b.get("generator", "cavity_2d"))
    cell = lambda b: int(b["nx"]) * int(b["ny"]) * int(b.get("nz", "1"))
    boxes = {"cavity_2d", "box_2d", "channel_2d", "box_3d", ""}
    lit = [b for b in fixed if b.get("nx", "").isdigit() and b.get("ny", "").isdigit() and b.get("nz", "1").isdigit()]
    for label, ok in (("boxes", True), ("other shapes", False)):
        v = [cell(b) for b in lit if (gen(b) in boxes) == ok]
        w = [c for c in v if c <= 100000]
        say(f"  {label}: {len(v)} blocks, {sum(w)} cells without the {len(v) - len(w)} above 100 000 cells")

# bytes of the native format (container::mesh_to_bytes): points 24, face offsets, face points, owner and neighbour 8 each
import random, struct, zlib


def native(n, planar, irregular):
    nx, ny, nz = n
    rnd = random.Random(1)
    pid = lambda i, j, k: i + (nx + 1) * (j + (ny + 1) * k)
    cid = lambda i, j, k: i + nx * (j + ny * k)
    pts = [c + (rnd.uniform(-1e-3, 1e-3) if irregular else 0.0) for k in range(nz + 1) for j in range(ny + 1) for i in range(nx + 1) for c in (i / nx, j / ny, k / nz)]
    inner, outer = [], []
    for k in range(nz):
        for j in range(ny):
            for i in range(nx):
                c = cid(i, j, k)
                f = [(i + 1 < nx, (i + 1, j, k), [pid(i + 1, j, k), pid(i + 1, j + 1, k), pid(i + 1, j + 1, k + 1), pid(i + 1, j, k + 1)]),
                     (j + 1 < ny, (i, j + 1, k), [pid(i, j + 1, k), pid(i, j + 1, k + 1), pid(i + 1, j + 1, k + 1), pid(i + 1, j + 1, k)]),
                     (k + 1 < nz, (i, j, k + 1), [pid(i, j, k + 1), pid(i + 1, j, k + 1), pid(i + 1, j + 1, k + 1), pid(i, j + 1, k + 1)])]
                for ok, o, p in f:
                    (inner if ok else outer).append((c, cid(*o) if ok else -1, p))
                for low, p in ((i == 0, [pid(0, j, k), pid(0, j, k + 1), pid(0, j + 1, k + 1), pid(0, j + 1, k)]), (j == 0, [pid(i, 0, k), pid(i + 1, 0, k), pid(i + 1, 0, k + 1), pid(i, 0, k + 1)]),
                               (k == 0, [pid(i, j, 0), pid(i, j + 1, 0), pid(i + 1, j + 1, 0), pid(i + 1, j, 0)])):
                    if low:
                        outer.append((c, -1, p))
    fs = inner + outer
    ints = [4 * i for i in range(len(fs) + 1)] + [q for f in fs for q in f[2]] + [f[0] for f in fs] + [f[1] for f in inner]
    b = struct.pack(f"<{len(pts)}d", *pts) + struct.pack(f"<{len(ints)}Q", *ints)
    return len(b) / (nx * ny * nz), len(zlib.compress(b, 6)) / (nx * ny * nz)


for label, n in (("one cell deep, 64 x 64", (64, 64, 1)), ("3-D, 24 x 24 x 24", (24, 24, 24))):
    for irr in (False, True):
        a, b = native(n, n[2] == 1, irr)
        say(f"native file, {label}, {'irregular' if irr else 'uniform'} points: {a:.0f} bytes per cell, {b:.0f} after zlib")
by = collections.Counter(t.file.split('/')[1] for t in used)
say("tests that use a builder, by crate: " + ", ".join(f"{k} {v} in {len({t.file for t in used if t.file.split('/')[1] == k})} files" for k, v in by.most_common()))
unit = [t for t in used if "/src/" in t.file]
say(f"  of them unit tests under src/: {len(unit)} in {len({t.file for t in unit})} files")
say(f"case files on a builder: {len(CASES)}: " + ", ".join(f"{k} {v}" for k, v in collections.Counter(re.match(r'(cases|example-projects-linux|example-projects|bench|showcase|crates/[^/]+/tests|[^/]+)', f).group(1) for f in CASES).most_common()))
shipped = [(f, v) for f, v in CASES.items() if f.startswith(("cases/", "example-projects/"))]
say("cells of the shipped case files where the counts give them: " + ", ".join(f"{f.split('/')[-1]} {v[1]}" for f, v in shipped if v[1]))
for a, _ in AREAS:
    say(f"files that name a builder, {a}: {len(area_files[a])}")
say(f"mutation patches that change a builder file: {len(patches)}")
rec = read("crates/rcfd-api/tests/fixtures/case_hashes_6867e40.txt").splitlines()
rows = [r.split("\t") for r in rec if not r.startswith("#")]
valid = [r for r in rows if r[1] == "valid"]
on = [r[0] for r in valid if r[0] in CASES or (" block " in r[0]) or "rcfd-studio" in r[0]]
distinct = {m.group(1): int(m.group(2)) for r in valid if (m := re.search(r"mesh (\w+) cells (\d+)", r[-1]))}
say(f"case_hashes_6867e40.txt: {len(rows)} rows, {len(valid)} of them valid cases, {len(on)} of these on a builder; {len(distinct)} distinct meshes with {sum(distinct.values())} cells")
say("keys of [mesh] that only a builder reads (schema.rs, fan_case.rs), in the Studio inventory: "
    + str(sum(1 for m in re.finditer(r'"id":"case:mesh\.([\w.]+)"', read("apps/studio-web/capabilities/inventory.json"))
              if m.group(1).split(".")[0] not in ("source", "file", "scale", "transform", "adapt", "sliding", "overset", "periodic_pairs", "interfaces", "exclude")))
    + " rows")
say("milestones: " + "; ".join(f"{m['id']}: {sum(1 for c in m['cases'] if any(t.file == c for t in used) or any(k == c or k.startswith(c + '/') for k in CASES))} of {len(m['cases'])} entries on a builder" for m in milestones))
(OUT / "summary.txt").write_text("\n".join(L) + "\n", encoding="utf-8", newline="\n")
print("\n".join(L))
