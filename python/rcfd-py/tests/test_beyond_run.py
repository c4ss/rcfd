"""ADR 1378, F-1216: rcfd_py beyond run: check, the monitors and reports of a run, the settings by attribute.

The reference is the release `rcfd` of the same commit, another process: `check --json`, the monitors.json of `run`,
`schema` and `run --print-settings`. Equal means the same types, names and lengths, and the same 64 bits of every float.
Needs RCFD_BIN, the path of that `rcfd`; without it the tests fail.
"""

import copy
import json
import keyword
import math
import os
import re
import struct
import subprocess
import tempfile
import tomllib
import unittest

import rcfd_py

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
CASES = os.path.join(ROOT, "example-projects", "quick-start", "cases")
NAMES = ("cavity-re100", "cavity-re400", "heated-cavity-ra1e3", "heated-cavity-ra1e4")
SOURCE = os.path.join(ROOT, "python", "rcfd-py", "src", "lib.rs")
TYPES = {"number": float, "integer": int, "boolean": bool, "string": str, "array": list}
ABSENT = object()


def path_of(name):
    return os.path.join(CASES, name + ".toml")


def cli(*args):
    """The finished process of `rcfd <args>`; its output stays bytes, which json reads as UTF-8 on every system."""
    return subprocess.run([os.environ["RCFD_BIN"], *args], capture_output=True)


def cli_json(*args):
    return json.loads(cli(*args).stdout)


def difference(a, b, at=""):
    """Where `a` and `b` first differ, or None. 1 and 1.0 differ, and so do two floats with other bits."""
    if type(a) is not type(b):
        return f"{at}: {type(a).__name__} and {type(b).__name__}"
    if isinstance(a, dict):
        if set(a) != set(b):
            return f"{at}: names {sorted(set(a) ^ set(b))}"
        pairs = [(k, a[k], b[k]) for k in a]
    elif isinstance(a, list):
        if len(a) != len(b):
            return f"{at}: lengths {len(a)} and {len(b)}"
        pairs = [(i, x, y) for i, (x, y) in enumerate(zip(a, b))]
    elif isinstance(a, float):
        return None if struct.pack("<d", a) == struct.pack("<d", b) else f"{at}: {a!r} and {b!r}"
    else:
        return None if a == b else f"{at}: {a!r} and {b!r}"
    return next((d for k, x, y in pairs if (d := difference(x, y, f"{at}.{k}"))), None)


def entries_of(node):
    """The schema of a collection's entries, or None for a section or a key."""
    e = node.get("additionalProperties")
    return e if isinstance(e, dict) else None


def schema_paths(node, path=""):
    """[(path, node)] of everything below `node`, parents first, with `p` for the name of a collection's entry."""
    below = {"p": entries_of(node)} if entries_of(node) else node.get("properties", {})
    out = []
    for name, n in below.items():
        q = f"{path}.{name}".lstrip(".")
        out += [(q, n), *schema_paths(n, q)]
    return out


def mirror_paths(section, path=""):
    """{path: value} found from the mirror alone: its names, then each as an attribute."""
    out = {}
    for name in section:
        q, v = f"{path}.{name}".lstrip("."), getattr(section, name)
        out[q] = v
        if isinstance(v, rcfd_py.Settings):
            out.update(mirror_paths(v, q))
    return out


def missing_and_extra(schema, mirror):
    want = {p for p, _ in schema_paths(schema)}
    return sorted(want - set(mirror)), sorted(set(mirror) - want)


def full_case():
    """The cavity with the one entry `p` in every collection."""
    case = rcfd_py.Case.load(path_of(NAMES[0]))
    for path, node in schema_paths(SCHEMA):
        if entries_of(node):
            case.set(path, {"p": {}})
    return case


def setUpModule():
    global SCHEMA
    SCHEMA = cli_json("schema")


class Check(unittest.TestCase):
    def test_a1_check_equals_the_cli(self):
        for name in NAMES:
            with self.subTest(name):
                path = path_of(name)
                want = cli_json("check", path, "--json")
                self.assertEqual(set(want), {"ok", "exit_code", "diagnostics", "rules", "mesh"})
                by_path, by_case = rcfd_py.check(path), rcfd_py.check(rcfd_py.Case.load(path))
                print(f"\nA1 {name}: exit {want['exit_code']}, {want['mesh']['n_cells']} cells", end="")
                self.assertIsNone(difference(by_path, want))
                self.assertIsNone(difference(by_case, want))

    def test_a2_check_of_faulty_cases_equals_the_cli(self):
        def edited(name, *edits):
            with open(path_of(name), encoding="utf-8") as f:
                text = f.read()
            for old, new in edits:
                self.assertEqual(text.count(old), 1, old)
                text = text.replace(old, new)
            return text

        faulty = {
            "unknown_key": (3, edited(NAMES[0], ("\nnx = 32\n", "\nnx = 32\nnq = 3\n"))),
            "no_such_patch": (3, edited(NAMES[0], ('patch = "lid"', 'patch = "lidd"'))),
            "another_boundary": (3, edited(NAMES[0], ("[boundaries.lid]", "[boundaries.lidd]"))),
            "long_cells": (0, edited(NAMES[2], ("nx = 40", "nx = 4000"), ("ny = 40", "ny = 2"))),
            "no_file": (3, None),
        }
        with tempfile.TemporaryDirectory() as tmp:
            for name, (code, text) in faulty.items():
                with self.subTest(name):
                    path = os.path.join(tmp, name + ".toml")
                    if text is not None:
                        with open(path, "w", encoding="utf-8", newline="\n") as f:
                            f.write(text)
                    want = cli_json("check", path, "--json")
                    print(f"\nA2 {name}: exit {want['exit_code']}, {want['diagnostics']} {want['rules']}", end="")
                    self.assertEqual(want["exit_code"], code)
                    self.assertTrue(want["diagnostics"] or want["rules"], "the CLI finds nothing")
                    self.assertIsNone(difference(rcfd_py.check(path), want))


class Run(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.runs = {}
        with tempfile.TemporaryDirectory() as tmp:
            for name in NAMES:
                sim = rcfd_py.Simulation(rcfd_py.Case.load(path_of(name)))
                sim.run()
                out = os.path.join(tmp, name)
                done = cli("run", path_of(name), "--out", out, "--quiet")
                if done.returncode != 0:
                    raise AssertionError(f"rcfd run {name}: exit {done.returncode}: {done.stderr}")
                with open(os.path.join(out, "monitors.json"), "rb") as f:
                    cls.runs[name] = (sim, json.load(f))

    def test_b1_monitors_equal_the_cli(self):
        for name, (sim, want) in self.runs.items():
            with self.subTest(name):
                got = sim.monitors()
                print(f"\nB1 {name}: {({k: len(s['x']) for k, s in want['series'].items()})}", end="")
                self.assertTrue(want["series"])
                self.assertIsNone(difference(got, want))
                moved = copy.deepcopy(got)
                y = moved["series"]["res_u"]["y"]
                y[len(y) // 2] = math.nextafter(y[len(y) // 2], math.inf)
                self.assertIsNotNone(difference(moved, want), "control: the next float")

    def test_b2_reports_equal_the_cli(self):
        for name, (sim, monitors) in self.runs.items():
            with self.subTest(name):
                with open(path_of(name), "rb") as f:
                    names = tomllib.load(f)["reports"]
                want = {n: monitors["series"][n]["y"][-1] for n in names}
                print(f"\nB2 {name}: {want}", end="")
                self.assertTrue(want and all(want.values()))
                self.assertIsNone(difference(sim.reports(), want))


class Mirror(unittest.TestCase):
    def assertValue(self, value, node, got, path):
        """`value`, read by attribute, has the type of the schema and equals `got`, the value of Case.get."""
        self.assertIs(type(value), TYPES[node["type"]], path)
        self.assertIsNone(difference(value, got), path)

    def test_c1_every_setting_of_the_cases(self):
        self.assertIsNotNone(difference(1, 1.0), "control: 1 and 1.0")
        for name in NAMES:
            with self.subTest(name):
                case = rcfd_py.Case.load(path_of(name))
                count = {"sections": 0, "collections": 0, "keys": 0, "not printed": 0}

                def compare(m, node, path, printed):
                    entries = entries_of(node)
                    if entries is None and "properties" not in node:
                        count["keys"] += 1
                        self.assertValue(m, node, case.get(path), path)
                        if printed is ABSENT:
                            count["not printed"] += 1
                            printed = node.get("default", [])
                        self.assertIsNone(difference(m, printed), path)
                        return
                    self.assertIs(type(m), rcfd_py.Settings, path)
                    if entries is None:
                        count["sections"] += 1
                        below = node["properties"]
                    else:
                        count["collections"] += 1
                        below = dict.fromkeys({} if printed is ABSENT else printed, entries)
                    self.assertEqual(sorted(m), sorted(below), path)
                    self.assertEqual(dir(m), sorted(below), path)
                    for k, n in below.items():
                        inner = ABSENT if printed is ABSENT else printed.get(k, ABSENT)
                        compare(getattr(m, k), n, f"{path}.{k}".lstrip("."), inner)

                compare(case.settings, SCHEMA, "", cli_json("run", path_of(name), "--print-settings"))
                print(f"\nC1 {name}: {count}", end="")
                self.assertGreater(count["keys"], 500)

    def test_c2_every_key_of_the_schema(self):
        case = full_case()
        mirror = mirror_paths(case.settings)
        missing, extra = missing_and_extra(SCHEMA, mirror)
        keys = 0
        for path, node in schema_paths(SCHEMA):
            if node["type"] == "object":
                self.assertIsInstance(mirror.get(path, ABSENT), (rcfd_py.Settings, type(ABSENT)), path)
            elif path in mirror:
                keys += 1
                self.assertValue(mirror[path], node, case.get(path), path)
        print(f"\nC2: {keys} keys, {len(mirror) - keys} sections and collections; missing {missing}, extra {extra}", end="")
        self.assertGreater(keys, 1000)
        self.assertEqual((missing, extra), ([], []))
        # controls: a key that only the schema has, and one that only the mirror has
        more = copy.deepcopy(SCHEMA)
        more["properties"]["physics"]["properties"]["f1216"] = {"type": "number", "default": 0.0}
        self.assertEqual(missing_and_extra(more, mirror), (["physics.f1216"], []))
        self.assertEqual(missing_and_extra(SCHEMA, {**mirror, "physics.f1216": 0.0}), ([], ["physics.f1216"]))

    def test_c3_names_that_are_no_python_names(self):
        case = full_case()
        s = case.settings
        odd = [p for p, _ in schema_paths(SCHEMA) if keyword.iskeyword(n := p.split(".")[-1]) or not n.isidentifier()]
        print(f"\nC3: {odd}", end="")
        self.assertIn("restart.from", odd)
        for path in odd:
            parent, _, name = path.rpartition(".")
            section, want = s[parent] if parent else s, case.get(path)
            for got in (section[name], s[path], getattr(section, name)):
                self.assertIsNone(difference(got, want), path)
        s.restart["from"] = "a.rst"
        self.assertEqual((case.get("restart.from"), s["restart.from"]), ("a.rst", "a.rst"))
        first, second = entries_of(SCHEMA["properties"]["boundaries"])["properties"]["velocity"]["enum"][:2]
        for name in ("inlet-1", "2nd"):
            s[f"boundaries.{name}.velocity"] = first
            self.assertIn(name, list(s.boundaries))
            self.assertEqual(s.boundaries[name].velocity, first)
            s.boundaries[name].velocity = second
            self.assertEqual(s[f"boundaries.{name}.velocity"], second)
            setattr(getattr(s.boundaries, name), "velocity", first)
            self.assertEqual(case.get(f"boundaries.{name}.velocity"), first)

    def test_c4_assignment_and_errors(self):
        case = rcfd_py.Case.load(path_of(NAMES[0]))
        physics = case.settings.physics
        physics.nu = 0.02
        printed = cli_json("run", path_of(NAMES[0]), "--print-settings", "--set", "physics.nu=0.02")
        self.assertEqual(printed["physics"]["nu"], 0.02)
        now = case.get("physics")
        self.assertIsNone(difference({k: now[k] for k in printed["physics"]}, printed["physics"]))
        self.assertIsNone(difference(physics.nu, 0.02))
        with self.assertRaises(ValueError):
            physics.nu = "thin"
        with self.assertRaises(ValueError):
            physics.no_such_key = 1.0
        with self.assertRaises(AttributeError):
            physics.no_such_key
        self.assertFalse(hasattr(physics, "no_such_key"))
        with self.assertRaises(KeyError):
            physics["no_such_key"]
        self.assertIsNone(difference(case.get("physics"), now), "a refused assignment changes nothing")

    def test_s1_the_mirror_names_no_setting(self):
        def literals(text):
            return set(re.findall(r'"([^"]*)"', re.sub(r"//.*", "", text)))

        with open(SOURCE, encoding="utf-8") as f:
            text = f.read()
        begin, end = text.index("struct Settings"), text.index("fn check<")
        names = {p.split(".")[-1] for p, _ in schema_paths(SCHEMA)}
        found = literals(text[begin:end])
        print(f"\nS1: {len(names)} names; the mirror's literals {sorted(found)}", end="")
        self.assertTrue(begin < end and found)
        self.assertEqual(found & names, set())
        self.assertEqual(literals('if name == "physics" {') & names, {"physics"}, "control")


if __name__ == "__main__":
    unittest.main()
