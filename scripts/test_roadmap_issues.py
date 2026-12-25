"""Tests of scripts/roadmap_issues.py: what is planned and what is written, against a stand-in for GitHub."""
import json
import os
import unittest

import roadmap_issues as r

ROOT = r.ROOT


def item(n=1, status="todo", **more):
    return {"id": f"F-{n:03d}", "title": "A title", "phase": 9, "deps": [], "status": status, "acceptance": "Holds.", **more}


class Hub:
    """Issues as GitHub returns them."""

    def __init__(self):
        self.issues, self.slept = [], []

    def call(self, method, path, fields):
        if method == "POST":
            self.issues.append({"number": len(self.issues) + 1, "state": "open", "user": {"login": r.BOT}})
        issue = self.issues[-1 if method == "POST" else int(path.split("/")[1]) - 1]
        issue.update({k: [{"name": n} for n in v] if k == "labels" else v for k, v in fields.items()})
        return issue

    def sync(self, items, areas=None):
        calls = r.plan(items, areas or {}, self.issues)
        r.write(calls, self.call, self.slept.append)
        return calls


class RoadmapIssues(unittest.TestCase):
    def test_a_second_run_changes_nothing(self):
        hub, items = Hub(), [item(1, "done"), item(2, "partial", gap="A part.", note="N."), item(3, deps=["F-001"])]
        self.assertEqual([c[0] for c in hub.sync(items, {"F-002": "Meshing"})], ["create"] * 3)
        state = {r.MARKER.search(i["body"]).group(1): i["state"] for i in hub.issues}
        self.assertEqual(state, {"F-001": "closed", "F-002": "open", "F-003": "open"})
        self.assertEqual(hub.sync(items, {"F-002": "Meshing"}), [])

    def test_status_text_and_a_reopened_issue_follow_the_roadmap(self):
        hub = Hub()
        hub.sync([item(1)])
        hub.issues[0]["labels"].append({"name": "bug"})
        hub.sync([item(1, "done", note="ADR 1.")])
        self.assertEqual(hub.issues[0]["state"], "closed")
        self.assertIn("ADR 1.", hub.issues[0]["body"])
        self.assertEqual({x["name"] for x in hub.issues[0]["labels"]}, {"bug", "roadmap", "status: done"})
        hub.issues[0]["state"] = "open"
        self.assertEqual(hub.sync([item(1, "done", note="ADR 1.")]), [("update", 1, {"state": "closed"})])

    def test_an_issue_of_somebody_else_is_never_taken(self):
        hub = Hub()
        hub.sync([item(1)])
        hub.issues[0]["user"] = {"login": "somebody"}
        self.assertEqual(hub.sync([item(1)])[0][0], "create")
        self.assertEqual(len(hub.issues), 2)

    def test_no_mention_no_number_link_no_html(self):
        text = r.wanted(item(1, note="@name, #12, <tag>"), None)["body"]
        for bad in ("@name", "#12", "<tag>"):
            self.assertNotIn(bad, text)

    def test_a_long_list_is_written_slowly(self):
        hub = Hub()
        hub.sync([item(n) for n in range(1, r.SLOW_FROM + 2)])
        self.assertEqual(set(hub.slept), {r.SLOW})
        self.assertLess((3600 / r.SLOW), 500)

    def test_the_real_roadmap(self):
        with open(os.path.join(ROOT, "docs/roadmap.json"), encoding="utf-8") as fh:
            items = json.load(fh)
        with open(os.path.join(ROOT, "scripts/roadmap_progress.py"), encoding="utf-8") as fh:
            areas = r.categories(fh.read())
        self.assertEqual({i["id"] for i in items} - set(areas), set())
        self.assertEqual(areas["F-040"], "Turbulence")  # the name, not the family beside it
        for c in r.plan(items, areas, []):
            self.assertLessEqual(len(c[2]["title"]), 256)
            self.assertLess(len(c[2]["body"]), 65536)
            self.assertLessEqual(max(map(len, c[2]["labels"])), 50)


if __name__ == "__main__":
    unittest.main()
