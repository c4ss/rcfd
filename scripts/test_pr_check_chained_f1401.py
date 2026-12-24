"""Self-test of .github/workflows/pr-check.yml on chained pull requests (ADR 1511, F-1401): the check runs whatever the base
branch, once per pull request, and measures the diff from the base the pull request names.

    python -m unittest scripts/test_pr_check_chained_f1401.py
"""
import os
import unittest

WORKFLOW = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".github", "workflows", "pr-check.yml")


def trigger_keys(text):
    """The keys under `on:`, with their indentation and without comments."""
    on = text.split("\non:\n", 1)[1].split("\n\n", 1)[0]
    return [ln.rstrip() for ln in on.splitlines() if ln.strip() and not ln.lstrip().startswith("#")]


class Chained(unittest.TestCase):
    def setUp(self):
        with open(WORKFLOW, encoding="utf-8") as f:
            self.text = f.read()

    def test_no_filter_on_the_base_branch(self):
        self.assertEqual(trigger_keys(self.text), ["  pull_request:"])
        # negative control: the filter that was there is seen
        old = self.text.replace("  pull_request:\n", "  pull_request:\n    branches: [main]\n", 1)
        self.assertEqual(trigger_keys(old), ["  pull_request:", "    branches: [main]"])

    def test_diff_from_the_base_and_one_run_per_pull_request(self):
        self.assertIn("plan --base HEAD^1 --head HEAD", self.text)
        self.assertIn("group: pr-check-${{ github.ref }}\n", self.text)


if __name__ == "__main__":
    unittest.main()
