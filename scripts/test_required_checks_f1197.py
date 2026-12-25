"""Self-test of the list of required checks in docs/process/pull-requests.md (ADR 1512, F-1197): each name is a check that a
workflow really gives a pull request to main. A required name that nothing produces blocks every merge.

    python -m unittest scripts/test_required_checks_f1197.py      (needs pyyaml, as ci.yml's self-test job installs)
"""
import glob
import itertools
import os
import re
import unittest

import yaml

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PAGE = os.path.join(ROOT, "docs", "process", "pull-requests.md")
BY_EVENT = re.compile(r"\$\{\{ github\.event_name == '(\w+)' && '([^']*)' \|\| '([^']*)' \}\}")


def required():
    """The names in the table under the heading "Required checks"."""
    with open(PAGE, encoding="utf-8") as fh:
        part = fh.read().split("\n### Required checks\n", 1)[1].split("\n#", 1)[0]
    return re.findall(r"^\| `([^`]+)` \|", part, re.M)


def names(job_id, job, event):
    """The check names a job gives for `event`; None for a name or a matrix that is known only at run time."""
    name = str(job.get("name", job_id))
    matrix = (job.get("strategy") or {}).get("matrix") or {}
    if not isinstance(matrix, dict) or any(isinstance(v, str) for v in matrix.values()):
        return [None]
    axes = {k: v for k, v in matrix.items() if k not in ("include", "exclude")}
    left_out = [{k: BY_EVENT.sub(lambda m: m[2] if m[1] == event else m[3], str(v)) for k, v in e.items()}
                for e in matrix.get("exclude", [])]
    out = []
    for combo in itertools.product(*axes.values()):
        row = dict(zip(axes, map(str, combo)))
        if any(all(row.get(k) == v for k, v in e.items()) for e in left_out):
            continue
        n = re.sub(r"\$\{\{ matrix\.(\w+) \}\}", lambda m: row[m[1]], name)
        out.append(None if "${{" in n else n)
    return out


def checks(event):
    """[(name, workflow, job id, its condition)] for `event` on main (a pull request to it, or a push)."""
    out = []
    for p in sorted(glob.glob(os.path.join(ROOT, ".github", "workflows", "*.yml"))):
        with open(p, encoding="utf-8") as fh:
            wf = yaml.safe_load(fh)
        on = wf.get("on", wf.get(True))  # YAML 1.1 reads the key `on` as true
        on = {on: None} if isinstance(on, str) else dict.fromkeys(on) if isinstance(on, list) else on
        if event not in on:
            continue
        conf = on[event] or {}
        if "main" not in conf.get("branches", ["main"]) or set(conf) - {"branches"}:
            continue  # another base, or a filter by path, tag or activity
        for job_id, job in wf["jobs"].items():
            out += [(n, os.path.basename(p), job_id, job.get("if")) for n in names(job_id, job, event)]
    return out


class Required(unittest.TestCase):
    def test_n1_each_name_is_produced_on_a_pull_request_to_main(self):
        want, got = required(), {n: cond for n, _, _, cond in checks("pull_request") if n}
        self.assertEqual(len(want), len(set(want)))
        self.assertGreaterEqual(len(want), 7)
        self.assertEqual([n for n in want if n not in got], [])
        # a job that a condition skips counts as passed, and would let a pull request through unchecked
        self.assertEqual([(n, got[n]) for n in want if got[n] not in (None, "always()")], [])

    def test_n2_the_windows_unit_tests_are_not_a_check_of_a_pull_request(self):
        windows = "unit tests, windows-latest (integration tests run only in the full gate)"
        self.assertNotIn(windows, [n for n, *_ in checks("pull_request")])
        self.assertIn(windows, [n for n, *_ in checks("push")])
        self.assertNotIn(windows, required())

    def test_n3_names_are_unique_and_no_studio_job_is_required(self):
        got = [n for n, *_ in checks("pull_request")]
        self.assertEqual([n for n in required() if got.count(n) != 1], [])
        self.assertEqual([n for n in required() if n.startswith("studio-web")], [])
        self.assertEqual(sum(1 for n in got if n and n.startswith("studio-web")), 2)


if __name__ == "__main__":
    unittest.main()
