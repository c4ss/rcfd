"""Labels that GitHub accepts: the first run on main (51612016611) ended at `POST labels`, 422, on a name with a comma."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import roadmap_issues as r


class Labels(unittest.TestCase):
    def test_no_label_of_the_roadmap_has_a_comma_or_is_too_long(self):
        with open(os.path.join(r.ROOT, "scripts/roadmap_progress.py"), encoding="utf-8") as fh:
            areas = set(r.categories(fh.read()).values())
        self.assertTrue(any("," in a for a in areas), "no name with a comma left: this test shows nothing")
        labels = {r.area_label(a) for a in areas}
        self.assertEqual(len(labels), len(areas))
        for name in labels:
            self.assertNotIn(",", name)
            self.assertLessEqual(len(name), 50)
            self.assertTrue(name.startswith(r.OURS))

    def test_an_issue_gets_the_label(self):
        item = {"id": "F-001", "title": "t", "status": "todo", "deps": []}
        self.assertIn("area: Command line / Python and API", r.wanted(item, "Command line, Python and API")["labels"])


if __name__ == "__main__":
    unittest.main()
