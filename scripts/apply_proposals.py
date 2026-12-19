#!/usr/bin/env python3
"""The job that applies merged roadmap proposals on main (ADR 1240, F-1196; the process of ADR 1144, step 4), the
logic of .github/workflows/roadmap-apply.yml, and the done/partial rule of the pull request's check.

    python scripts/apply_proposals.py run [--before REV] [--after REV] [--root DIR] [--write] [--refusals FILE]
    python scripts/apply_proposals.py issues FILE
    python scripts/apply_proposals.py check --base REV --head REV [--root DIR]

run    applies the proposal files (docs/roadmap/proposals/*.json, form 1 of ADR 0755) that before..after added or
       changed, one by one in the order of (ADR, item): status, note, gap, and the follow-ups numbered from the next
       free number, each put in the category of its parent in scripts/roadmap_progress.py. --before is by default the
       commit of the newest ledger line of kind `roadmap`. Without --write nothing is written (the dry run). With it:
       docs/roadmap.json, the categories, the generated pages and a ledger line are written,
       `process_report.py --check` must pass, and one commit is made; it never pushes. A proposal that cannot be
       applied (stale-item, ...) is refused and changes nothing; --refusals writes the refusals as JSON.
       Exit status: 0, 1 when the result failed its check (the tree is restored), 2 for a fault of the call.
issues opens one GitHub issue per refusal of FILE with `gh`, unless one of the same title exists.
check  exits 1 when a proposal that base..head added or changed has status done and its ADR records a missed check
       (a "met" cell of a results table that starts no, miss, not met or fail) or an amendment (a heading).
Python 3.9 standard library only.
"""
import argparse
import glob
import json
import os
import pathlib
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import process_report as pr  # noqa: E402
import push_main as pm  # noqa: E402
import roadmap_proposals as rp  # noqa: E402
import roadmap_shards as rs  # noqa: E402

PROPOSALS = "docs/roadmap/proposals/"
CATEGORIES = "scripts/roadmap_progress.py"
REGENERATE = (("scripts/process_report.py", "--write"), ("scripts/roadmap_progress.py",), ("scripts/render_roadmap.py",),
              ("scripts/roadmap_milestones.py",))
CHECK = ("scripts/process_report.py", "--check")
CATEGORY_LINE = re.compile(r"^(\s*\('[^']*', '[^']*', \[)([0-9, ]*)(\]\),?\s*)$")
RESULTS = re.compile(r"^#{1,6} .*Addendum \d+.*results", re.I)
AMENDMENT = re.compile(r"^#{1,6} +((?:Amendment\b|Addendum \d+: (?:results of )?amendment\b).*)$", re.I | re.M)
MISSED = re.compile(r"(no\b|miss|not met|fail)")


class Fault(Exception):
    """A fault of the call: exit status 2."""


def git(root, *args):
    p = subprocess.run(["git", *args], cwd=root, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, encoding="utf-8")
    if p.returncode:
        raise Fault(f"git {' '.join(args)}: {p.stderr.strip()}")
    return p.stdout


def python(root, args):
    """(exit status, output) of one of the repository's own scripts, run in `root`."""
    p = subprocess.run([sys.executable, *args], cwd=root, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                       encoding="utf-8", errors="replace")
    return p.returncode, p.stdout


def roadmap(root):
    return rs.read_json(pathlib.Path(root, rp.ROADMAP))


def changed_proposals(root, before, after):
    names = git(root, "diff", "--name-only", "--no-renames", "--diff-filter=AM", before, after, "--", PROPOSALS)
    return sorted(n for n in names.splitlines() if n.endswith(".json"))


def ledger_before(root):
    """The commit of the newest ledger line of kind `roadmap`: where the last run that applied something ended."""
    rows = [r for r in pm.read_ledger(os.path.join(root, pm.LEDGER)) if r["kind"] == "roadmap" and r["commit"]]
    if not rows:
        raise Fault("the ledger has no line of kind roadmap: give --before")
    return rows[-1]["commit"]


def add_to_category(text, parent, new):
    """The text of scripts/roadmap_progress.py with the number `new` at the end of the list that holds `parent`."""
    lines = text.split("\n")
    for n, line in enumerate(lines):
        m = CATEGORY_LINE.match(line)
        if m and parent in [int(x) for x in m.group(2).split(",") if x.strip()]:
            lines[n] = f"{m.group(1)}{m.group(2)}, {new}{m.group(3)}"
            return "\n".join(lines)
    raise rp.ProposalError("no-category", f"F-{parent:03d} is in no list of CATEGORIES of {CATEGORIES}")


def plan(root, files):
    """The proposals of `files` applied one by one in memory: (items before, items after, category text, applied,
    refused). applied is [(file, proposal, new ids)], refused [(file, name, message)]."""
    before = items = roadmap(root)
    with open(os.path.join(root, CATEGORIES), encoding="utf-8") as f:
        cats = f.read()
    base_items = rp.git_base_items(root, "HEAD")
    read, applied, refused = [], [], []
    for name in files:
        try:
            read.append((name, rp.read_proposal(os.path.join(root, name))))
        except rp.ProposalError as error:
            refused.append((name, error.name, str(error)))
    for name, proposal in sorted(read, key=lambda r: (r[1]["adr"], rp.number(r[1]["item"]))):
        try:
            out = rp.apply(items, [proposal], base_items=base_items)  # no start: the highest number plus one
            new = [e["id"] for e in out[len(items):]]
            text = cats
            for item_id in new:
                text = add_to_category(text, rp.number(proposal["item"]), rp.number(item_id))
        except rp.ProposalError as error:
            refused.append((name, error.name, str(error)))
            continue
        items, cats = out, text
        applied.append((name, proposal, new))
    return before, items, cats, applied, refused


def refusal(root, before, after, name, kind, message):
    """The issue of one refusal. The blob id makes a corrected file a new issue."""
    p = subprocess.run(["git", "rev-parse", f"HEAD:{name}"], cwd=root, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    blob = p.stdout.strip()[:8] or "no blob"
    return {"file": name, "name": kind, "message": message,
            "title": f"Roadmap proposal refused: {os.path.basename(name)} at {blob} ({kind})",
            "body": f"The roadmap job (scripts/apply_proposals.py, ADR 1240) did not apply `{name}` from the range "
                    f"{before[:10]}..{after[:10]}:\n\n    {message}\n\nNothing of it was written to main. The lead applies "
                    "it by hand and notes the refusal in the item (docs/process/lead-process.md, \"Merging and pushing\"), "
                    "or the proposal is corrected in a further pull request."}


def run(root, before=None, after="HEAD", write=False, regenerate=REGENERATE, check=CHECK, date=None, out=print):
    """(exit status, refusals). See the head of the file."""
    after_sha = git(root, "rev-parse", after).strip()
    before = git(root, "rev-parse", before or ledger_before(root)).strip()
    if write:
        if after_sha != git(root, "rev-parse", "HEAD").strip():
            raise Fault("--write needs --after to be HEAD")
        if git(root, "status", "--porcelain", "--untracked-files=no").strip():
            raise Fault("--write needs a tree with no modified tracked file")
    files = changed_proposals(root, before, after_sha)
    items, new_items, cats, applied, refused = plan(root, files)
    refusals = [refusal(root, before, after_sha, *r) for r in refused]
    out(f"apply_proposals: {before[:10]}..{after_sha[:10]}: {len(files)} proposal files, {len(applied)} applied, "
        f"{len(refused)} refused" + ("" if write else " (dry run: nothing is written)"))
    for line in rp.summary(items, new_items):
        out("  " + line)
    for r in refusals:
        out(f"  refused {r['file']}: {r['message']}")
    if not applied:
        return 0, refusals
    names = [os.path.basename(name)[:-5] for name, _, _ in applied]
    detail = f"applied={','.join(names)};new={','.join(i for _, _, new in applied for i in new)}"
    if refused:
        detail += ";refused=" + ",".join(f"{os.path.basename(name)[:-5]}:{kind}" for name, kind, _ in refused)
    line = pm.ledger_line(date=date or pm.today(), kind="roadmap", commit=after_sha[:10],
                          items=",".join(p["item"] for _, p, _ in applied), adrs=",".join(p["adr"] for _, p, _ in applied),
                          result="pass", detail=detail)
    out("  ledger: " + line)
    if not write:
        return 0, refusals
    rp.write_atomically(os.path.join(root, rp.ROADMAP), rs.encode(new_items))
    with open(os.path.join(root, CATEGORIES), "w", encoding="utf-8", newline="\n") as f:
        f.write(cats)
    pm.append_ledger(os.path.join(root, pm.LEDGER), line)
    for command in (*regenerate, check):
        status, text = python(root, command)
        if status:
            git(root, "checkout", "HEAD", "--", ".")
            message = f"`python {' '.join(command)}` exits {status} on the result: " + " | ".join(text.strip().splitlines()[-8:])
            out("  " + message + "; the tree is restored and nothing is committed")
            return 1, refusals + [refusal(root, before, after_sha, ",".join(n for n, _, _ in applied), "check-failed", message)]
    git(root, "add", "-u")
    git(root, "commit", "-q", "-m", f"Roadmap: proposals of {after_sha[:10]} applied ({', '.join(names)})")
    out("  committed " + git(root, "rev-parse", "HEAD").strip()[:10])
    return 0, refusals


def gh(args):
    return subprocess.run(["gh", *args], check=True, stdout=subprocess.PIPE, text=True, encoding="utf-8").stdout


def issues(refusals, gh=gh, out=print):
    """One issue per refusal, unless an issue of exactly its title exists, open or closed."""
    for r in refusals:
        listed = json.loads(gh(["issue", "list", "--state", "all", "--search", f'"{r["title"]}" in:title', "--json", "title",
                                "--limit", "100"]) or "[]")
        if any(i.get("title") == r["title"] for i in listed):
            out(f"apply_proposals: an issue exists: {r['title']}")
            continue
        out("apply_proposals: issue opened: " + gh(["issue", "create", "--title", r["title"], "--body", r["body"]]).strip())


def adr_record(text):
    """What the done rule reads in an ADR: (a results table was read, the ids of its missed rows, the amendment headings)."""
    lines = text.splitlines()
    start = next((n for n, line in enumerate(lines) if RESULTS.match(line)), None)
    read, missed = False, []
    for n, head, rows in pr.tables(text):
        met = next((i for i, c in enumerate(head) if c.startswith("met")), None)
        if start is None or n < start or met is None or not any(c.startswith("limit") for c in head):
            continue
        read = True
        missed += [row[0] for row in rows if len(row) == len(head) and MISSED.match(row[met].lower().lstrip("*_ "))]
    return read, missed, AMENDMENT.findall(text)


def done_check(root, base, head, out=print):
    """0, or 1 when a proposal of base..head cannot be read or says done against its ADR."""
    bad = 0
    for name in changed_proposals(root, base, head):
        try:
            proposal = rp.read_proposal(os.path.join(root, name))
        except rp.ProposalError as error:
            out(str(error))
            bad += 1
            continue
        if proposal["status"] != "done":
            continue
        adrs = glob.glob(os.path.join(root, "docs", "adr", proposal["adr"] + "-*.md"))
        if len(adrs) != 1:
            out(f"refused-done: {name}: {len(adrs)} files docs/adr/{proposal['adr']}-*.md")
            bad += 1
            continue
        with open(adrs[0], encoding="utf-8") as f:
            read, missed, amended = adr_record(f.read())
        why = ([f"a missed check ({', '.join(missed)})"] if missed else []) + ([f"an amendment ({amended[0][:60]})"] if amended else [])
        if why:
            out(f"refused-done: {name}: ADR {proposal['adr']} records {' and '.join(why)}; propose partial, or the lead "
                "writes done by docs/process/lead-process.md, \"Status by the registered rule\"")
            bad += 1
        else:
            out(f"{name}: done" + ("" if read else "; not read: the ADR has no results table with the columns limit and met"))
    return 1 if bad else 0


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("--before", help="default: the commit of the newest ledger line of kind roadmap")
    r.add_argument("--after", default="HEAD")
    r.add_argument("--root", default=".")
    r.add_argument("--write", action="store_true", help="write, check and commit (default: a dry run)")
    r.add_argument("--refusals", help="write the refusals to this file as JSON")
    i = sub.add_parser("issues")
    i.add_argument("file")
    c = sub.add_parser("check")
    c.add_argument("--base", required=True)
    c.add_argument("--head", default="HEAD")
    c.add_argument("--root", default=".")
    a = ap.parse_args(argv)
    try:
        if a.cmd == "run":
            status, refusals = run(os.path.abspath(a.root), a.before or None, a.after, a.write)
            if a.refusals:
                with open(a.refusals, "w", encoding="utf-8", newline="\n") as f:
                    json.dump(refusals, f, indent=1)
            return status
        if a.cmd == "issues":
            with open(a.file, encoding="utf-8") as f:
                issues(json.load(f))
            return 0
        return done_check(os.path.abspath(a.root), a.base, a.head)
    except Fault as fault:
        print(f"apply_proposals: {fault}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
