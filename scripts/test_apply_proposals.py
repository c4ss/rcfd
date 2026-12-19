"""Self-test of scripts/apply_proposals.py, .github/workflows/roadmap-apply.yml and the step of pr-check.yml (ADR 1240,
F-1196). The ids in the test docstrings are the rows of the table of checks of ADR 1240. No workflow is run and nothing
is pushed; the repositories written to are temporary ones and one clone of this repository (A2).

    python -m unittest scripts/test_apply_proposals.py
"""
import ast
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)
import apply_proposals as ap  # noqa: E402
import process_report as pr  # noqa: E402
import push_main as pm  # noqa: E402
import roadmap_proposals as rp  # noqa: E402
import roadmap_shards as rs  # noqa: E402

try:
    import yaml
except ImportError:
    yaml = None

# stand-ins for the generators and the check: a page written from the roadmap, and a check that passes
PAGE = ("-c", "import json; d = json.load(open('docs/roadmap.json', encoding='utf-8')); "
              "open('docs/page.txt', 'w', newline='\\n').write(' '.join(i['id'] + '=' + i['status'] for i in d) + '\\n')")
PASS, FAIL = ("-c", "pass"), ("-c", "import sys; print('FAIL a lint'); sys.exit(1)")
CATS = "CATEGORIES = [\n    ('Solver', 'Numerics', [1, 2]),\n    ('Project', 'Quality', [3]),\n]\n"


def git(root, *args):
    return subprocess.run(["git", *args], cwd=root, check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True).stdout


def write(root, path, text):
    full = os.path.join(root, path)
    os.makedirs(os.path.dirname(full), exist_ok=True)
    with open(full, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


def read(root, path):
    with open(os.path.join(root, path), encoding="utf-8", newline="") as f:
        return f.read()


def item(n, status="todo"):
    return {"id": f"F-{n:03d}", "title": f"t{n}", "phase": 1, "deps": [], "status": status, "acceptance": "a"}


def follow(title):
    return {"title": title, "deps": [], "acceptance": "the registration gives the limits"}


def identity(root):
    git(root, "config", "user.email", "t@example.invalid")
    git(root, "config", "user.name", "t")
    git(root, "config", "core.autocrlf", "false")


class Repo(unittest.TestCase):
    """A temporary repository: three items, two categories, a ledger and a generated page."""

    def setUp(self):
        self.root = tempfile.mkdtemp(prefix="apply_proposals_")
        self.addCleanup(shutil.rmtree, self.root, ignore_errors=True)
        git(self.root, "init", "-q")
        identity(self.root)
        write(self.root, rp.ROADMAP, rs.encode([item(1), item(2), item(3)]))
        write(self.root, ap.CATEGORIES, CATS)
        write(self.root, pm.LEDGER, "\t".join(pm.COLUMNS) + "\n")
        write(self.root, "docs/page.txt", "old\n")
        self.base = self.commit("base")
        self.said = []

    def commit(self, message):
        git(self.root, "add", "-A")
        git(self.root, "commit", "-q", "-m", message)
        return git(self.root, "rev-parse", "HEAD").strip()

    def merge(self, n, adr, status="done", base=None, **more):
        """A commit of main that brings the proposal of ADR `adr` for item n; the proposal's file name."""
        p = {"form": 1, "adr": adr, "item": f"F-{n:03d}", "base": base or self.base, "status": status,
             "note": f"ADR {adr}, 2026-12-18, {status}: one sentence.", **more}
        name = f"{ap.PROPOSALS}{adr}-F-{n:03d}.json"
        write(self.root, name, json.dumps(p))
        self.commit(f"merge of ADR {adr}")
        return name

    def run_job(self, before=None, write=True, check=PASS):
        return ap.run(self.root, before, "HEAD", write, regenerate=(PAGE,), check=check, date="2026-12-18", out=self.said.append)

    def state(self):
        return (git(self.root, "rev-parse", "HEAD"), git(self.root, "status", "--porcelain"), read(self.root, rp.ROADMAP),
                read(self.root, pm.LEDGER), read(self.root, ap.CATEGORIES))

    def items(self):
        return {i["id"]: i for i in ap.roadmap(self.root)}

    def test_write_applies_and_commits(self):
        """A1"""
        self.merge(2, "0901", "partial", gap="what is missing", follow_ups=[follow("a follow-up")])
        head = git(self.root, "rev-parse", "HEAD").strip()
        status, refusals = self.run_job(self.base)
        self.assertEqual((status, refusals), (0, []))
        items = self.items()
        self.assertEqual((items["F-002"]["status"], items["F-002"]["gap"], items["F-002"]["note"]),
                         ("partial", "what is missing", "ADR 0901, 2026-12-18, partial: one sentence."))
        self.assertEqual((items["F-004"]["title"], items["F-004"]["status"]), ("a follow-up", "todo"))
        self.assertEqual(read(self.root, "docs/page.txt"), "F-001=todo F-002=partial F-003=todo F-004=todo\n")
        self.assertIn("[1, 2, 4]", read(self.root, ap.CATEGORIES))
        row = pm.read_ledger(os.path.join(self.root, pm.LEDGER))[-1]
        self.assertEqual((row["kind"], row["commit"], row["items"], row["adrs"], row["result"], row["detail"]),
                         ("roadmap", head[:10], "F-002", "0901", "pass", "applied=0901-F-002;new=F-004"))
        self.assertEqual(git(self.root, "rev-list", "--count", f"{head}..HEAD").strip(), "1")
        self.assertEqual(git(self.root, "status", "--porcelain").strip(), "")

    def test_dry_run_writes_nothing(self):
        """A3, the negative control of A1"""
        self.merge(2, "0901", "partial", gap="what is missing", follow_ups=[follow("a follow-up")])
        before = self.state()
        self.assertEqual(self.run_job(self.base, write=False), (0, []))
        self.assertEqual(self.state(), before)
        said = "\n".join(self.said)
        self.assertIn("F-002: todo -> partial", said)
        self.assertIn("F-004: new", said)
        self.assertIn("dry run", said)

    def test_two_merges_get_distinct_numbers(self):
        """N1 and N2: two branches cut at the same base, each with a proposal naming two follow-ups"""
        ups = lambda k: [follow(f"{k} one"), follow(f"{k} two")]  # noqa: E731
        base_items = ap.roadmap(self.root)
        both = [{"form": 1, "adr": adr, "item": f"F-00{n}", "base": self.base, "status": "done",
                 "note": f"ADR {adr}, 2026-12-18, done: x.", "follow_ups": ups(adr)} for n, adr in ((1, "0901"), (3, "0902"))]
        alone = [[e["id"] for e in rp.apply(base_items, [p])[3:]] for p in both]
        self.assertEqual(alone[0], alone[1])  # N2: numbered apart, the two branches collide
        self.merge(1, "0901", follow_ups=ups("0901"))
        self.assertEqual(self.run_job(self.base)[0], 0)
        self.merge(3, "0902", follow_ups=ups("0902"))
        self.assertEqual(self.run_job(), (0, []))
        new = [i for i in self.items() if i not in ("F-001", "F-002", "F-003")]
        self.assertEqual(new, ["F-004", "F-005", "F-006", "F-007"])
        self.assertEqual([self.items()[i]["title"] for i in new], ["0901 one", "0901 two", "0902 one", "0902 two"])
        self.assertEqual(ast.literal_eval(read(self.root, ap.CATEGORIES).split("=", 1)[1].strip()),
                         [("Solver", "Numerics", [1, 2, 4, 5]), ("Project", "Quality", [3, 6, 7])])

    def stale(self):
        """The lead edits F-002 on main after the base; then a proposal written against the base is merged."""
        items = ap.roadmap(self.root)
        items[1]["note"] = "Lead (2026-12-18): edited."
        write(self.root, rp.ROADMAP, rs.encode(items))
        self.commit("the lead edits F-002")
        return self.merge(2, "0901")

    def test_stale_proposal_opens_an_issue_and_changes_nothing(self):
        """S1"""
        name = self.stale()
        before = self.state()
        status, refusals = self.run_job(self.base)
        self.assertEqual(status, 0)
        self.assertEqual([(r["file"], r["name"]) for r in refusals], [(name, "stale-item")])
        self.assertEqual(self.state(), before)
        calls = []

        def gh(args):
            calls.append(args)
            return "[]" if args[1] == "list" else "https://example.invalid/issues/1\n"

        ap.issues(refusals, gh=gh, out=self.said.append)
        created = [c for c in calls if c[:2] == ["issue", "create"]]
        self.assertEqual(len(created), 1)
        title = created[0][created[0].index("--title") + 1]
        self.assertIn("0901-F-002.json", title)
        self.assertIn("stale-item", title)
        self.assertEqual(self.state(), before)

    def test_one_stale_of_two(self):
        """S2"""
        self.stale()
        self.merge(3, "0902")
        stale_entry = self.items()["F-002"]
        status, refusals = self.run_job(self.base)
        self.assertEqual((status, [r["name"] for r in refusals]), (0, ["stale-item"]))
        self.assertEqual(self.items()["F-002"], stale_entry)
        self.assertEqual(self.items()["F-003"]["status"], "done")
        self.assertEqual(pm.read_ledger(os.path.join(self.root, pm.LEDGER))[-1]["detail"],
                         "applied=0902-F-003;new=;refused=0901-F-002:stale-item")
        self.assertEqual(git(self.root, "status", "--porcelain").strip(), "")

    def test_issue_not_opened_twice(self):
        """S3"""
        self.stale()
        _, refusals = self.run_job(self.base)
        calls = []

        def gh(args):
            calls.append(args)
            return json.dumps([{"title": refusals[0]["title"]}])

        ap.issues(refusals, gh=gh, out=self.said.append)
        self.assertEqual([c[1] for c in calls], ["list"])

    def test_range_from_the_ledger(self):
        """L1"""
        self.assertEqual(ap.main(["run", "--root", self.root]), 2)  # no ledger line of kind roadmap, no --before
        self.merge(1, "0901")
        self.assertEqual(self.run_job(self.base), (0, []))
        self.merge(3, "0902")
        self.said.clear()
        self.assertEqual(self.run_job(), (0, []))
        self.assertIn("1 proposal files, 1 applied", self.said[0])
        self.assertEqual([self.items()[i]["status"] for i in ("F-001", "F-003")], ["done", "done"])
        self.assertEqual(self.items()["F-001"]["note"].count("ADR 0901"), 1)

    def test_failed_check_restores_the_tree(self):
        """F1"""
        self.merge(1, "0901")
        before = self.state()
        status, refusals = self.run_job(self.base, check=FAIL)
        self.assertEqual((status, [r["name"] for r in refusals]), (1, ["check-failed"]))
        self.assertIn("FAIL a lint", refusals[0]["message"])
        self.assertEqual(self.state(), before)

    def test_done_rule(self):
        """D1"""
        table = "## Addendum 1: results\n\n| Id | Check | Limit | Measured | Met |\n| --- | --- | --- | --- | --- |\n"
        texts = {
            "0911": table + "| C1 | x | 1 | 2 | missed |\n",                       # (a)
            "0912": table + "| C1 | x | 1 | 1 | yes |\n\n## Amendment 1 (2026-12-18): the set-up\n",  # (b)
            "0913": table + "| C1 | x | 1 | 1 | yes |\n| C2 | y | 1 | 1 | met |\n",  # (c)
            "0914": table + "| C1 | x | 1 | 2 | missed |\n",                       # (d), partial
            "0915": "## Addendum 1: results\n\nEvery check was met.\n",             # (e)
            "0916": table + "| C1 | `a | b` | 1 | 2 | **no**, a miss |\n",          # (f)
        }
        verdicts = {}
        for n, (adr, text) in enumerate(sorted(texts.items()), 1):
            write(self.root, f"docs/adr/{adr}-f00{n}-registration-x.md", "# ADR\n\n| Id | Limit | Met |\n| --- | --- | --- |\n| C0 | 1 | no |\n\n" + text)
            base = git(self.root, "rev-parse", "HEAD").strip()
            self.merge(1, adr, "partial" if adr == "0914" else "done")
            said = []
            verdicts[adr] = (ap.done_check(self.root, base, "HEAD", out=said.append), " ".join(said))
        self.assertEqual({a: v[0] for a, v in verdicts.items()},
                         {"0911": 1, "0912": 1, "0913": 0, "0914": 0, "0915": 0, "0916": 1})
        self.assertIn("a missed check (C1)", verdicts["0911"][1])
        self.assertIn("an amendment (Amendment 1", verdicts["0912"][1])
        self.assertNotIn("not read", verdicts["0913"][1])
        self.assertIn("not read", verdicts["0915"][1])
        self.assertIn("a missed check (C1)", verdicts["0916"][1])


class Texts(unittest.TestCase):
    def test_category_text(self):
        """C1, on this repository's scripts/roadmap_progress.py"""
        text = read(ROOT, ap.CATEGORIES)
        old = pr.load_categories(ROOT)
        parent = old[3][2][0]
        new_text = ap.add_to_category(text, parent, 99999)
        tree = ast.parse(new_text)
        new = next(ast.literal_eval(n.value) for n in tree.body if isinstance(n, ast.Assign) and n.targets[0].id == "CATEGORIES")
        want = [(f, name, ids + [99999] if k == 3 else ids) for k, (f, name, ids) in enumerate(old)]
        self.assertEqual([(f, name, list(ids)) for f, name, ids in new], want)
        self.assertEqual(len(new_text), len(text) + len(", 99999"))
        with self.assertRaises(rp.ProposalError) as raised:
            ap.add_to_category(text, 99998, 99999)
        self.assertEqual(raised.exception.name, "no-category")

    @unittest.skipIf(yaml is None, "PyYAML is not installed")
    def test_workflow_text(self):
        """W1"""
        with open(os.path.join(ROOT, ".github", "workflows", "roadmap-apply.yml"), encoding="utf-8") as f:
            wf = yaml.safe_load(f)
        on = wf.get("on", wf.get(True))  # YAML 1.1 reads the key `on` as true
        self.assertEqual(list(on), ["workflow_dispatch"])
        self.assertEqual(on["workflow_dispatch"]["inputs"]["dry_run"], {**on["workflow_dispatch"]["inputs"]["dry_run"],
                                                                        "type": "boolean", "default": True})
        self.assertEqual(wf["permissions"], {"contents": "read"})
        self.assertEqual(wf["concurrency"], {"group": "roadmap-apply", "cancel-in-progress": False})
        self.assertEqual(sorted(wf["jobs"]), ["apply", "dry-run"])
        self.assertNotIn("permissions", wf["jobs"]["dry-run"])
        self.assertEqual(wf["jobs"]["dry-run"]["if"], "${{ inputs.dry_run }}")
        self.assertEqual(wf["jobs"]["apply"]["if"], "${{ !inputs.dry_run }}")
        dry = " ".join(s.get("run", "") for s in wf["jobs"]["dry-run"]["steps"])
        self.assertIn("apply_proposals.py run", dry)
        for word in ("--write", "git push", "issues", "git commit"):
            self.assertNotIn(word, dry)
        with open(os.path.join(ROOT, ".github", "workflows", "pr-check.yml"), encoding="utf-8") as f:
            required = yaml.safe_load(f)["jobs"]["required"]
        step = next(s for s in required["steps"] if "apply_proposals.py" in s.get("run", ""))
        self.assertIn("python3 scripts/apply_proposals.py check --base HEAD^1 --head HEAD", step["run"])
        self.assertIn("pipefail", step["run"])
        self.assertEqual(required["steps"][0]["with"], {"fetch-depth": 2})

    def test_page_states_the_rule(self):
        """P1"""
        self.assertIn("no pull request edits a status of `docs/roadmap.json` by hand",
                      " ".join(read(ROOT, "docs/process/roadmap-job.md").split()))


class Real(unittest.TestCase):
    def test_real_repository(self):
        """A2: the real generators and `process_report.py --check` on a clone of this repository"""
        tmp = tempfile.mkdtemp(prefix="apply_proposals_real_")
        self.addCleanup(shutil.rmtree, tmp, ignore_errors=True)
        clone = os.path.join(tmp, "clone")
        subprocess.run(["git", "-c", "core.autocrlf=false", "clone", "-q", "--shared", ROOT, clone], check=True,
                       env={**os.environ, "GIT_LFS_SKIP_SMUDGE": "1"}, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        identity(clone)
        base = git(clone, "rev-parse", "HEAD").strip()
        items = ap.roadmap(clone)
        parent = next(i["id"] for i in items if i["status"] == "todo")
        top = max(rp.number(i["id"]) for i in items)
        write(clone, f"{ap.PROPOSALS}9990-{parent}.json", json.dumps({
            "form": 1, "adr": "9990", "item": parent, "base": base, "status": "partial", "gap": "A gap written by a test.",
            "note": "ADR 9990, 2026-12-18, partial: an entry written by a test.",
            "follow_ups": [{"title": "A follow-up written by a test", "deps": [parent],
                            "acceptance": "Every limit is registered in the ADR before the run."}]}))
        git(clone, "add", "-A")
        git(clone, "commit", "-q", "-m", "a merge with a proposal")
        said = []
        status, refusals = ap.run(clone, base, "HEAD", True, out=said.append)
        self.assertEqual((status, refusals), (0, []), "\n".join(said))  # 0: process_report.py --check passed on the result
        self.assertEqual(git(clone, "rev-list", "--count", f"{base}..HEAD").strip(), "2")
        self.assertEqual(git(clone, "status", "--porcelain", "--untracked-files=no").strip(), "")
        new = rp.new_id(top + 1)
        after = {i["id"]: i for i in ap.roadmap(clone)}
        self.assertEqual((after[parent]["status"], after[new]["title"]), ("partial", "A follow-up written by a test"))
        category = pr.item_category(pr.load_categories(clone))
        self.assertEqual(category[new], category[parent])
        self.assertEqual(pm.read_ledger(os.path.join(clone, pm.LEDGER))[-1]["kind"], "roadmap")
        self.assertIn(new, read(clone, "docs/ROADMAP.md"))


if __name__ == "__main__":
    unittest.main()
