"""ADR 1162 (F-269) check C6: `limit_audit.py --inline` scans inline #[cfg(test)] modules of src files, and only with
the option. Run: python scripts/test_limit_audit_inline.py"""
import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))

INLINE = '''pub fn two() -> i32 {
    2
}

#[cfg(test)]
mod tests {
    #[test]
    fn planted_inline_early_return() {
        if std::env::var("CI").is_ok() {
            return;
        }
        assert_eq!(super::two(), 2);
    }
}
'''
# no #[cfg(test)]: must not be read even though it holds a #[test] with a silent skip
PLAIN = INLINE.replace("#[cfg(test)]\n", "")
CLEAN = '''#[test]
fn clean() {
    assert_eq!(1 + 1, 2 + 0 * std::process::id() as i32);
}
'''


class Inline(unittest.TestCase):
    def run_audit(self, root, *flags):
        r = subprocess.run([sys.executable, os.path.join(HERE, "limit_audit.py"), *flags, root],
                           capture_output=True, text=True, check=True)
        return r.stdout, r.stderr

    def test_inline_module_listed_only_with_the_option(self):
        with tempfile.TemporaryDirectory() as root:
            for rel, text in (("crates/x/src/lib.rs", INLINE), ("crates/x/src/plain.rs", PLAIN),
                              ("crates/x/tests/a.rs", CLEAN)):
                p = os.path.join(root, *rel.split("/"))
                os.makedirs(os.path.dirname(p), exist_ok=True)
                with open(p, "w", encoding="utf-8") as fh:
                    fh.write(text)
            out, err = self.run_audit(root)
            self.assertEqual(out, "")
            self.assertTrue(err.startswith("limit_audit: 0 hits"), err)
            self.assertNotIn("inline", err)
            out, err = self.run_audit(root, "--inline")
            self.assertEqual(out.splitlines(), ["crates/x/src/lib.rs:10: (iv) return;"])
            self.assertTrue(err.rstrip().endswith("inline files: 1"), err)


if __name__ == "__main__":
    unittest.main()
