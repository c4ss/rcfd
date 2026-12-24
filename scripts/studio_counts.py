"""Recounts the Studio capability inventory from its rows (F-1245, ADR 1488).

    python scripts/studio_counts.py            # name each wrong line, exit status 1 if there is one
    python scripts/studio_counts.py --write    # correct them

Two branches that each add one row write the same new number, and git takes it once: run this after such a merge. It corrects
the numbers of apps/studio-web/capabilities/inventory.json and docs/studio-coverage.md and never a row. Exit status 2, and
nothing written: a repeated id, rows out of order, or a page of another form; `npm run capabilities` in apps/studio-web writes
both files from the engine.
"""
import argparse
import collections
import json
import os
import re
import sys

INVENTORY = "apps/studio-web/capabilities/inventory.json"
PAGE = "docs/studio-coverage.md"
# KINDS and KIND_TITLES of apps/studio-web/tests/support/capabilities.ts
TITLES = {"service_method": "Service methods", "mcp_tool": "MCP tools", "cli_command": "CLI commands", "cli_option": "CLI options",
          "case_key": "Case schema keys", "monitor_format_key": "Monitor format keys"}


class Unfit(Exception):
    pass


def replace_once(text, pattern, new, what):
    text, n = re.subn(pattern, lambda _: new, text, flags=re.M)
    if n != 1:
        raise Unfit(f"{what}: found {n} times, not once")
    return text


def names_line(kind, rows):
    """The line of the page under the heading of a kind (inventoryReport of capabilities.ts)."""
    if not rows:
        return "None."
    names = [r["id"].split(":", 1)[1] for r in rows]
    if kind == "case_key":
        label, groups = "By section: ", collections.Counter(n.split(".")[0] for n in names)
    elif kind == "cli_option":
        label, groups = "By command: ", collections.Counter(r["parent"][4:] for r in rows)
    else:
        return ", ".join(f"`{n}`" for n in names) + "."
    return label + ", ".join(f"`{g}` ({n})" for g, n in groups.items()) + "."


def recount(inventory, page):
    """Both texts with the numbers of the inventory's rows."""
    rows = json.loads(inventory)["capabilities"]
    kinds = list(TITLES)
    keys = [(kinds.index(r["kind"]), r["id"]) for r in rows]
    repeated = [i for i, n in collections.Counter(r["id"] for r in rows).items() if n > 1]
    if repeated:
        raise Unfit(f"{INVENTORY}: repeated id {', '.join(repeated)}")
    if keys != sorted(keys):
        raise Unfit(f"{INVENTORY}: rows out of order at {next(b[1] for a, b in zip(keys, keys[1:]) if b < a)}")
    by_kind = {k: [r for r in rows if r["kind"] == k] for k in kinds}
    counts = {k: len(v) for k, v in by_kind.items()}
    counts["total"] = len(rows)
    lines = ",\n".join(f'    "{k}": {n}' for k, n in counts.items())
    inventory = replace_once(inventory, r'^  "counts": \{\n[^}]*\}', f'  "counts": {{\n{lines}\n  }}', f"{INVENTORY}: counts")
    page = replace_once(page, r"^\| \*\*All\*\* \| \*\*\d+\*\* \|$", f"| **All** | **{len(rows)}** |", f"{PAGE}: the total")
    for k, title in TITLES.items():
        page = replace_once(page, rf"^\| {title} \| \d+ \|$", f"| {title} | {counts[k]} |", f"{PAGE}: summary of {title}")
        page = replace_once(page, rf"^## {title} \(\d+\)\n\n.*$", f"## {title} ({counts[k]})\n\n{names_line(k, by_kind[k])}",
                            f"{PAGE}: section {title}")
    return inventory, page


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--write", action="store_true", help="correct the two files")
    ap.add_argument("--root", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."), help="repository folder")
    a = ap.parse_args(argv)
    paths = [os.path.join(a.root, INVENTORY), os.path.join(a.root, PAGE)]
    old = []
    for p in paths:
        with open(p, encoding="utf-8") as f:
            old.append(f.read())
    try:
        new = recount(*old)
    except Unfit as e:
        print(f"studio_counts: {e}; run `npm run capabilities` in apps/studio-web", file=sys.stderr)
        return 2
    wrong = [f"{name}:{i}" for name, o, n in zip((INVENTORY, PAGE), old, new)
             for i, (x, y) in enumerate(zip(o.split("\n"), n.split("\n")), 1) if x != y]
    if not wrong:
        print("studio_counts: the numbers are those of the rows")
        return 0
    if a.write:
        for p, o, n in zip(paths, old, new):
            if o != n:
                with open(p, "w", encoding="utf-8", newline="\n") as f:
                    f.write(n)
    print(f"studio_counts: {'corrected' if a.write else 'wrong, run with --write'}: {', '.join(wrong)}")
    return 0 if a.write else 1


if __name__ == "__main__":
    sys.exit(main())
