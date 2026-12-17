"""F-1191 (ADR 1143): the classes of a Linux gate's failed tests, from its shards' logs and the tests' sources.

    python -I scripts/f1191_linux_classes.py classify <run dir> <source root> [--rows]
    python -I scripts/f1191_linux_classes.py textdiff <file A> <file B>

<run dir> holds one folder per shard (s1, s2, ...) with the gate's `times.tsv` and `test.log`; <source root> holds the
`crates/` of the run's commit. `classify` prints one TSV row per FAILED test and the class counts (with `--rows`, the
proposed rows of the Linux list as a Markdown table); a FAILED row without its panic block or its source line is an
error (exit status 1). `textdiff` names what separates two texts: equal, line endings, path separators, numbers or
other. The logs are data: they are only read, never run. Standard library only.
"""

import os
import re
import sys

# Rule 2 of ADR 1143: tests that hash output text.
BYTES_NAME = re.compile(r"bytes|report_and_vtu|report_vtu|case_files")
HASH = re.compile(r"0x[0-9a-f]{8,}|digest|hash|fingerprint|bits|bit_identical|\b\d{12,}\b")
COMPARE = re.compile(r"<=|>=|<|>")
LABEL_NUMBER = re.compile(r"^[^\n]*:\s*-?\d+(\.\d+)?([eE][-+]?\d+)?\s*$")
LEFT_TEXT = re.compile(r'left: "([^"]*)"')
HEX_OR_NUMBER = re.compile(r"^(0x[0-9a-fA-F]+|-?\d+(\.\d+)?([eE][-+]?\d+)?)$")
PANIC = re.compile(r"^thread '([^']+)' \(\d+\) panicked at ([^:]+):(\d+):\d+:$")
LINUX_VALUE = re.compile(r'RECORD_LINUX|target_os\s*=\s*"linux"|cfg!\(target_os')
WINDOWS_ONLY = re.compile(r"cfg!\(windows\)|cfg\(windows\)|cfg\(not\(windows\)\)")


def classify(test, message, source_line, stdout):
    """(class, kind, rule) of one failed test by the ordered rules of ADR 1143 A."""
    if re.search(r"regenerat", test):
        return "regenerated file", "", 1
    if BYTES_NAME.search(test) or "digests differ" in message:
        return "output bytes", "", 2
    if "by more than" in message or (
        "assert!(" in source_line and COMPARE.search(source_line) and LABEL_NUMBER.match(message.strip())
    ):
        return "result beyond its tolerance", "number", 3
    if "(1 = yes)" in message:
        return "result beyond its tolerance", "discrete", 4
    m = LEFT_TEXT.search(message)
    if m and not HEX_OR_NUMBER.match(m.group(1)):
        return "result beyond its tolerance", "discrete", 4
    if HASH.search(test) or HASH.search(message) or HASH.search(stdout):
        return "recorded hash differs", "", 5
    return "other", "", 6


def read_times(path):
    """(binary, test) of the FAILED rows of a `times.tsv`."""
    out = []
    with open(path, encoding="utf-8") as f:
        for line in f.read().splitlines()[1:]:
            cols = line.split("\t")
            if len(cols) >= 3 and cols[2] == "FAILED":
                out.append((cols[0], cols[1]))
    return out


def read_blocks(path):
    """{(binary, test): (stdout, file, line, message)} of the panics in a gate's `test.log`."""
    blocks = {}
    binary = None
    lines = open(path, encoding="utf-8", errors="replace").read().splitlines()
    i = 0
    while i < len(lines):
        s = lines[i].strip()
        m = re.match(r"Running (?:tests/(\S+)\.rs|unittests \S+) \(.*?([^/\\]+)-[0-9a-f]+\)$", s)
        if m:
            binary = m.group(1) or m.group(2)
        m = re.match(r"^---- (\S+) stdout ----$", s)
        if m:
            out = []
            j = i + 1
            while j < len(lines) and not PANIC.match(lines[j].strip()):
                if lines[j].strip().startswith("---- ") or lines[j].strip().startswith("test result:"):
                    break
                out.append(lines[j].strip())
                j += 1
            if j < len(lines) and PANIC.match(lines[j].strip()):
                p = PANIC.match(lines[j].strip())
                msg = []
                k = j + 1
                while k < len(lines) and not lines[k].strip().startswith("note: run with"):
                    msg.append(lines[k].strip())
                    k += 1
                blocks[(binary, m.group(1))] = ("\n".join(out), p.group(2), int(p.group(3)), "\n".join(msg))
                i = k
        i += 1
    return blocks


def function_body(text, name):
    """The text of `fn <name>` up to its matching brace, or ''."""
    m = re.search(r"\bfn " + re.escape(name) + r"\s*\(", text)
    if not m:
        return ""
    start = text.find("{", m.end())
    depth = 0
    for k in range(start, len(text)):
        if text[k] == "{":
            depth += 1
        elif text[k] == "}":
            depth -= 1
            if depth == 0:
                return text[m.start() : k + 1]
    return text[m.start() :]


def platform(source, test):
    """(pattern, where, stale) of a hash test: pair / windows-only / none, in the test or the file, stale yes / no / n.a."""
    body = function_body(source, test.split("::")[-1])
    for text, where in ((body, "in the test"), (source, "elsewhere in the file")):
        if LINUX_VALUE.search(text):
            # it failed on Linux; a Linux value in its own function is therefore stale
            return "pair", where, "yes" if where == "in the test" else "n.a."
        if WINDOWS_ONLY.search(text):
            return "windows-only", where, "n.a."
    return "none", "", "n.a."


def run_classify(run_dir, src_root, rows=False, out=sys.stdout):
    shards = sorted(d for d in os.listdir(run_dir) if re.fullmatch(r"s\d+", d))
    records, errors = [], []
    failed_rows = 0
    for sh in shards:
        failed = read_times(os.path.join(run_dir, sh, "times.tsv"))
        failed_rows += len(failed)
        blocks = read_blocks(os.path.join(run_dir, sh, "test.log"))
        for binary, test in failed:
            b = blocks.get((binary, test))
            if b is None:
                errors.append(f"{sh} {binary} {test}: no panic block in test.log")
                continue
            stdout, file, line, message = b
            path = os.path.join(src_root, file)
            if not os.path.isfile(path):
                errors.append(f"{sh} {binary} {test}: source {file} not found")
                continue
            source = open(path, encoding="utf-8").read()
            src_lines = source.splitlines()
            if line < 1 or line > len(src_lines):
                errors.append(f"{sh} {binary} {test}: {file}:{line} not in the source")
                continue
            cls, kind, rule = classify(test, message, src_lines[line - 1], stdout)
            pat = platform(source, test) if rule == 5 else ("", "", "")
            crate = file.split("/")[1] if file.startswith("crates/") else ""
            records.append((sh, crate, binary, test, cls, kind, rule) + pat + (message.replace("\n", " / ")[:160],))
    print("shard\tcrate\tbinary\ttest\tclass\tkind\trule\tpattern\twhere\tstale\tmessage", file=out)
    for r in records:
        print("\t".join(str(x) for x in r), file=out)
    counts = {}
    for r in records:
        key = r[4] + (f" ({r[5]})" if r[5] else "")
        counts[key] = counts.get(key, 0) + 1
    print(f"# FAILED rows {failed_rows}, listed {len(records)}, errors {len(errors)}", file=out)
    for k in sorted(counts):
        print(f"# {k}: {counts[k]}", file=out)
    print(f"# sum of the classes: {sum(counts.values())}", file=out)
    for e in errors:
        print(f"# ERROR {e}", file=out)
    if rows:
        print("\n| binary | test | class |\n|---|---|---|", file=out)
        for r in sorted(records, key=lambda r: (r[2], r[3])):
            if r[6] in (1, 2, 5):
                print(f"| `{r[2]}` | `{r[3]}` | {r[4]} |", file=out)
    return records, errors, failed_rows


TOKEN = re.compile(r'[\s,;:\[\](){}"=<>]+')


def is_number(t):
    try:
        float(t)
        return True
    except ValueError:
        return False


def textdiff(a, b):
    """The verdict of ADR 1143's `textdiff` and the first five differing line pairs."""
    if a == b:
        return "equal", []
    a1, b1 = a.replace("\r\n", "\n"), b.replace("\r\n", "\n")
    if a1 == b1:
        return "line endings", []
    a2, b2 = a1.replace("\\\\", "/").replace("\\", "/"), b1.replace("\\\\", "/").replace("\\", "/")
    if a2 == b2:
        return "path separators", []
    la, lb = a2.split("\n"), b2.split("\n")
    pairs = [(x, y) for x, y in zip(la, lb) if x != y]
    numbers = len(la) == len(lb)
    for x, y in pairs:
        ta, tb = [t for t in TOKEN.split(x) if t], [t for t in TOKEN.split(y) if t]
        if len(ta) != len(tb):
            numbers = False
            break
        for p, q in zip(ta, tb):
            if p != q and not (is_number(p) and is_number(q)):
                numbers = False
    return ("numbers" if numbers else "other"), pairs[:5]


def main(argv):
    if len(argv) >= 3 and argv[0] == "classify":
        _, errors, _ = run_classify(argv[1], argv[2], rows="--rows" in argv)
        return 1 if errors else 0
    if len(argv) == 3 and argv[0] == "textdiff":
        a = open(argv[1], encoding="utf-8", newline="").read()
        b = open(argv[2], encoding="utf-8", newline="").read()
        verdict, pairs = textdiff(a, b)
        # informative only: whether the separators differ as well as what the verdict names
        print(f"textdiff: {verdict} (backslashes: A {a.count(chr(92))}, B {b.count(chr(92))})")
        for x, y in pairs:
            print(f"  A: {x[:200]}\n  B: {y[:200]}")
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
