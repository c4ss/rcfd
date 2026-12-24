"""Self-test of one rule of scripts/select_tests.py (ADR 1516, F-1404): a backtick in a comment of a `.rs` file begins no
string literal, and no literal of Rust code is lost by that. No cargo is started.

    python -m unittest scripts/test_select_tests_f1404.py
"""
import os
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import select_tests as st  # noqa: E402
import select_tests_replay as rp  # noqa: E402

ROOT = os.path.dirname(HERE)
PAGE = "docs/reference-data.md"


def without_comments(t):
    """Rust text with its comments cut out, read character by character: written apart from select_tests.RUST."""
    out, i, n = [], 0, len(t)
    while i < n:
        c = t[i]
        if t.startswith("//", i):
            j = t.find("\n", i)
            i = n if j < 0 else j
        elif t.startswith("/*", i):
            depth, i = 1, i + 2
            while depth and i < n:
                if t.startswith("/*", i):
                    depth, i = depth + 1, i + 2
                elif t.startswith("*/", i):
                    depth, i = depth - 1, i + 2
                else:
                    i += 1
            out.append(" ")
        elif c == "r" and i + 1 < n and t[i + 1] in '#"' and not (i and (t[i - 1].isalnum() or t[i - 1] == "_") and t[i - 1] != "b"):
            k = i + 1
            while k < n and t[k] == "#":
                k += 1
            if k < n and t[k] == '"':
                end = t.find('"' + "#" * (k - i - 1), k + 1)
                end = n if end < 0 else end + (k - i)
                out.append(t[i:end])
                i = end
            else:  # a raw identifier, r#type
                out.append(c)
                i += 1
        elif c == '"':
            j = i + 1
            while j < n and t[j] != '"':
                j += 2 if t[j] == "\\" else 1
            out.append(t[i:j + 1])
            i = j + 1
        elif c == "'" and i + 2 < n and (t[i + 1] == "\\" or t[i + 2] == "'"):
            j = i + 3 if t[i + 1] == "\\" else i + 2
            while j < n and t[j] != "'":
                j += 1
            out.append(t[i:j + 1])
            i = j + 1
        else:
            out.append(c)
            i += 1
    return "".join(out)


def reads(text, rust=True, page=PAGE):
    return st.how_read(st.digest(text, rust), page)


class Fixture(unittest.TestCase):
    def test_t4_a_backtick_quotes_only_inside_a_string(self):
        for text in (f"// see `{PAGE}`\n", f"/// see `{PAGE}`\nfn f() {{}}\n", f"//! `{PAGE}`\n", f"/* a\n `{PAGE}` */ fn f() {{}}\n",
                     f"let c = '\"'; // `{PAGE}`\n", f'let a = "x // y"; // `{PAGE}`\n', f"fn f<'a>(x: &'a str) {{}} // `{PAGE}`\n"):
            self.assertIsNone(reads(text), text)
            self.assertEqual(reads(text, rust=False), "direct", text)  # as before, and as in a TypeScript source
        for text in (f'let s = "`{PAGE}`";\n', f'let s = r#"a "b" // `{PAGE}`\n"#;\n', f'let s = "// `{PAGE}`";\n',
                     f'let s = br##"/* `{PAGE}` */"##;\n'):
            self.assertEqual(reads(text), reads(text, rust=False), text)
        self.assertEqual(reads(f'let s = r#"a // `{PAGE}`\n"#;\n'), "direct")
        self.assertEqual(reads(f'let p = root.join("{PAGE}"); // `x`\n'), "direct")
        self.assertEqual(reads(f"const p = `{PAGE}`;\n", rust=False), "direct")


class Checkout(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.srcs = st.worktree_sources(ROOT)
        mans = {}
        for d in sorted({p.split("/")[1] for p in cls.srcs if p.startswith("crates/")}):
            p = f"crates/{d}/Cargo.toml"
            with open(os.path.join(ROOT, p), encoding="utf-8") as fh:
                mans[p] = rp.manifest(fh.read())
        cls.model = rp.tree_model(ROOT, {p: p for p in [*mans, *cls.srcs]}, {}, mans)

    def test_t1_no_literal_of_code_is_lost(self):
        files = [p for p in self.srcs if p.endswith(".rs")]
        self.assertGreater(len(files), 2000)
        lost, gone = [], 0
        for p in files:
            with open(os.path.join(ROOT, p), encoding="utf-8", errors="replace") as fh:
                text = fh.read()
            if "`" not in text:
                continue
            old, new = st.chains(text), st.chains(st.rust_text(text))
            code = st.chains(without_comments(text))
            for k in (0, 1):
                d = set(old[k]) - set(new[k])
                gone += len(d)
                lost += [(p, x[:120]) for x in sorted(d & set(code[k]))]
        self.assertEqual(lost, [])
        self.assertGreater(gone, 10000)  # the comparison is not of equal scans

    def test_t2_t3_the_readers_of_the_reference_page(self):
        sel = st.select([PAGE], self.model, self.srcs)[0]
        for key in (("rcfd-particles", "erosion_presets"), ("rcfd-api", "erosion_presets_f254")):
            self.assertIn(key, sel)
            self.assertIn(f"reads {PAGE} (", sel[key])  # by its path, or by its name and its folder
        self.assertEqual([k for k, why in sel.items() if "crates/rcfd-core/src/fluids.rs" in why], [])


if __name__ == "__main__":
    unittest.main()
