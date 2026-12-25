#!/usr/bin/env python3
"""Mirror docs/roadmap.json into GitHub issues, one issue per item, so that the roadmap can be browsed there.

    python scripts/roadmap_issues.py              print what would change, write nothing
    python scripts/roadmap_issues.py --write      create, update, close and reopen issues

Run daily on main by .github/workflows/roadmap-issues.yml. It needs `gh` and a token that may write issues. One way only: the
roadmap is the source, and an edit of a mirrored title, text or state is overwritten by the next run. Comments and labels of
other names are left alone. An item that is done is a closed issue, every other item an open one. Labels: the status, the
category (scripts/roadmap_progress.py) and `roadmap`. An issue belongs to an item by the hidden marker in its text, and only
when the workflow's own account wrote it: this repository is public, and anyone can write a marker.
"""
import argparse
import ast
import json
import os
import re
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REPO = os.environ.get("GITHUB_REPOSITORY", "c4ss/rcfd")
BOT = "github-actions[bot]"
MARKER = re.compile(r"<!-- roadmap-item: (F-\d+) -->")
OURS = ("roadmap", "status: ", "area: ")
COLORS = {"roadmap": "5319e7", "status: todo": "ededed", "status: partial": "fbca04", "status: done": "0e8a16"}
# GitHub allows about 500 new issues, comments and edits an hour: a long list is written slowly, a daily one is not.
SLOW_FROM, SLOW, FAST = 60, 8.0, 1.0


def plain(text):
    """The roadmap's text without mentions, links to unrelated numbers and HTML: a zero-width space after @, <, and # before a digit."""
    return re.sub(r"[@<]|#(?=\d)", lambda m: m.group(0) + "\u200b", text)


def categories(source):
    """The name of each item's category, from the literal CATEGORIES of scripts/roadmap_progress.py (not imported: it writes files)."""
    out = {}
    for node in ast.parse(source).body:
        if isinstance(node, ast.Assign) and getattr(node.targets[0], "id", "") == "CATEGORIES":
            for _family, name, numbers in ast.literal_eval(node.value):
                out.update({f"F-{n:03d}": name for n in numbers})
    return out


def area_label(area):
    """The label of a category. GitHub refuses a comma in a label's name and more than 50 characters."""
    return f"area: {area}".replace(", ", " / ").replace(",", " ")[:50].strip()


def wanted(item, area):
    """Title, text, state and labels of an item's issue."""
    link = f"https://github.com/{REPO}/issues?q=" + "in%3Atitle+label%3Aroadmap+"
    parts = [f"<!-- roadmap-item: {item['id']} -->",
             f"**Status: {item['status']}**" + (f" · {area}" if area else "")]
    if item["deps"]:
        parts.append("**Depends on:** " + ", ".join(f"[{d}]({link}{d})" for d in item["deps"]))
    for key, head in (("acceptance", "Acceptance"), ("gap", "What is missing"), ("note", "Notes")):
        if item.get(key):
            parts.append(f"### {head}\n\n{plain(item[key])}")
    if item.get("milestones"):
        parts.append("**Milestones:** " + ", ".join(item["milestones"]))
    parts.append(f"---\n*Written daily from [docs/roadmap.json](https://github.com/{REPO}/blob/main/docs/roadmap.json). "
                 "Changes made here are overwritten; comments are kept.*")
    title = f"{item['id']}: {plain(item['title'])}"
    return {"title": title if len(title) <= 256 else title[:255] + "…", "body": "\n\n".join(parts),
            "state": "closed" if item["status"] == "done" else "open",
            "labels": sorted(["roadmap", f"status: {item['status']}"] + ([area_label(area)] if area else []))}


def same_text(a, b):
    return (a or "").replace("\r\n", "\n").strip() == b.strip()


def plan(items, areas, issues):
    """The calls that bring the issues to the roadmap: (what, issue number or None, fields). Open items come first."""
    have, out = {}, []
    for i in sorted(issues, key=lambda i: -i["number"]):  # the oldest issue of an item wins
        m = MARKER.search(i.get("body") or "")
        if m and i["user"]["login"] == BOT and "pull_request" not in i:
            have[m.group(1)] = i
    for item in sorted(items, key=lambda i: i["status"] == "done"):
        want, issue = wanted(item, areas.get(item["id"])), have.get(item["id"])
        if issue is None:
            out.append(("create", None, want))
            continue
        labels = {x["name"] for x in issue["labels"]}
        labels = sorted({n for n in labels if not n.startswith(OURS)} | set(want["labels"]))
        change = {}
        if issue["title"] != want["title"]:
            change["title"] = want["title"]
        if not same_text(issue["body"], want["body"]):
            change["body"] = want["body"]
        if issue["state"] != want["state"]:
            change["state"] = want["state"]
        if labels != sorted(x["name"] for x in issue["labels"]):
            change["labels"] = labels
        if change:
            out.append(("update", issue["number"], change))
    return out


def gh(method, path, fields=None, pages=False):
    cmd = ["gh", "api", "-X", method, f"repos/{REPO}/{path}"] + (["--paginate", "--slurp"] if pages else [])
    cmd += ["--input", "-"] if fields is not None else []
    run = subprocess.run(cmd, input=json.dumps(fields) if fields is not None else None, capture_output=True, text=True,
                         encoding="utf-8")
    if run.returncode:
        raise RuntimeError(f"{method} {path}: {run.stderr.strip() or run.stdout.strip()}")
    data = json.loads(run.stdout) if run.stdout.strip() else None
    return [x for page in data for x in page] if pages else data


def write(calls, call=gh, sleep=time.sleep):
    pause = SLOW if len(calls) > SLOW_FROM else FAST
    for what, number, fields in calls:
        if what == "create":
            number = call("POST", "issues", {k: fields[k] for k in ("title", "body", "labels")})["number"]
            sleep(pause)
            fields = {"state": "closed"} if fields["state"] == "closed" else None
        if fields:
            call("PATCH", f"issues/{number}", fields)
            sleep(pause)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--write", action="store_true", help="change the issues; without it only the plan is printed")
    args = ap.parse_args(argv)
    with open(os.path.join(ROOT, "docs/roadmap.json"), encoding="utf-8") as fh:
        items = json.load(fh)
    with open(os.path.join(ROOT, "scripts/roadmap_progress.py"), encoding="utf-8") as fh:
        areas = categories(fh.read())
    calls = plan(items, areas, gh("GET", "issues?state=all&per_page=100", pages=True))
    made = sum(c[0] == "create" for c in calls)
    print(f"{len(items)} roadmap items: {made} issues to create, {len(calls) - made} to update")
    for what, number, fields in calls[:50]:
        print(f"  {what} {fields['title'][:100] if number is None else f'#{number}: ' + ', '.join(sorted(fields))}")
    if not args.write:
        return 0
    labels = {x["name"] for x in gh("GET", "labels?per_page=100", pages=True)}
    for name in sorted({n for c in calls for n in c[2].get("labels", []) if n.startswith(OURS)} - labels):
        gh("POST", "labels", {"name": name, "color": COLORS.get(name, "bfd4f2")})
    write(calls)
    print("written")
    return 0


if __name__ == "__main__":
    sys.exit(main())
