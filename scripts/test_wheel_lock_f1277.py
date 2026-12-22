#!/usr/bin/env python3
"""The lock file of the Python wheel, python/rcfd-py/Cargo.lock, against the manifests it is made from (F-1277, ADR 1328).

The wheel's crate lies outside the root workspace, so a dependency added to a workspace crate does not reach its lock file,
and `cargo build --locked` of the wheel then stops. When this fails: run `cargo metadata --manifest-path
python/rcfd-py/Cargo.toml --format-version 1` and commit the lock file."""
import os
import re
import tempfile
import tomllib
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WHEEL = "python/rcfd-py"


def load(path):
    with open(path, "rb") as f:
        return tomllib.load(f)


def satisfies(version, req):
    """True when `version` meets `req`, by Cargo's exact and caret rules; None for a form that is not read here."""
    m = re.fullmatch(r"\s*([=^]?)\s*(\d+(?:\.\d+){0,2})\s*", req)
    v = [int(x) for x in re.match(r"\d+\.\d+\.\d+", version).group().split(".")]
    if not m:
        return None
    want = [int(x) for x in m.group(2).split(".")]
    if m.group(1) == "=":
        return v[:len(want)] == want
    # caret: nothing left of, or at, the first part that is not zero may change
    fixed = next((n for n, x in enumerate(want) if x), len(want) - 1) + 1
    return v[:fixed] == want[:fixed] and v >= want


def dependencies(manifest, folder, root, shared):
    """name in the lock file -> (requirement or None, folder of a path dependency or None, optional)"""
    out = {}
    for table in [manifest, *manifest.get("target", {}).values()]:
        for kind in ("dependencies", "build-dependencies"):
            for key, spec in table.get(kind, {}).items():
                spec, base = ({"version": spec} if isinstance(spec, str) else spec), folder
                optional = spec.get("optional", False)
                if spec.get("workspace"):
                    spec, base = shared[key], root
                    spec = {"version": spec} if isinstance(spec, str) else spec
                path = os.path.normpath(os.path.join(base, spec["path"])) if "path" in spec else None
                out[spec.get("package", key)] = (spec.get("version"), path, optional)
    return out


def faults(root):
    space = load(os.path.join(root, "Cargo.toml")).get("workspace", {})
    locked = {}
    for p in load(os.path.join(root, WHEEL, "Cargo.lock"))["package"]:
        locked.setdefault(p["name"], []).append(p)
    out, todo, seen = [], [os.path.normpath(os.path.join(root, WHEEL))], set()
    while todo:
        folder = todo.pop()
        if folder in seen:
            continue
        seen.add(folder)
        manifest = load(os.path.join(folder, "Cargo.toml"))
        name, version = manifest["package"]["name"], manifest["package"]["version"]
        if isinstance(version, dict):
            version = space["package"]["version"]
        deps = dependencies(manifest, folder, root, space.get("dependencies", {}))
        todo += [path for _, path, optional in deps.values() if path and not optional]
        entry = next((p for p in locked.get(name, []) if "source" not in p), None)
        if entry is None:
            out.append(f"{name}: not in the lock file")
            continue
        if entry["version"] != version:
            out.append(f"{name}: locked as {entry['version']}, its manifest says {version}")
        # "name", or "name version" where the lock file holds several versions of the crate
        listed = {d.split()[0]: d.split()[1:2] for d in entry.get("dependencies", [])}
        out += [f"{name}: {d} is missing" for d, (_, _, optional) in deps.items() if d not in listed and not optional]
        out += [f"{name}: {d} is locked but not in its manifest" for d in listed if d not in deps]
        for d in sorted(set(listed) & set(deps)):
            req, path, _ = deps[d]
            if path or req is None:
                continue
            v = (listed[d] or [p["version"] for p in locked.get(d, [])] or [None])[0]
            if v is None:
                out.append(f"{name}: {d} has no package in the lock file")
                continue
            met = satisfies(v, req)
            if not met:
                out.append(f"{name}: {d} {v} does not meet {req}" if met is False else f"{name}: {d}: requirement {req} is not read")
    return sorted(out)


class WheelLock(unittest.TestCase):
    def test_the_lock_file_of_the_wheel_is_current(self):
        self.assertEqual(faults(ROOT), [], "python/rcfd-py/Cargo.lock is stale; see the head of this file")

    def tree(self, manifest_a, lock_a, extra_lock="", version="0.1.0"):
        """The faults of a wheel that depends on crate `a` of a workspace, `a` with the given tables and lock entry."""
        with tempfile.TemporaryDirectory() as root:
            def put(path, text):
                os.makedirs(os.path.dirname(os.path.join(root, path)), exist_ok=True)
                with open(os.path.join(root, path), "w", encoding="utf-8") as f:
                    f.write(text)
            put("Cargo.toml", '[workspace]\n[workspace.package]\nversion = "0.1.0"\n[workspace.dependencies]\nserde = "1"\n'
                'b = { path = "crates/b" }\n')
            put("crates/a/Cargo.toml", '[package]\nname = "a"\nversion.workspace = true\n' + manifest_a)
            put("crates/b/Cargo.toml", '[package]\nname = "b"\nversion = "0.2.0"\n')
            put(WHEEL + "/Cargo.toml", '[workspace]\n[package]\nname = "w"\nversion = "0.1.0"\n[dependencies]\n'
                'a = { path = "../../crates/a" }\n')
            put(WHEEL + "/Cargo.lock", '[[package]]\nname = "w"\nversion = "0.1.0"\ndependencies = ["a"]\n'
                f'[[package]]\nname = "a"\nversion = "{version}"\ndependencies = {lock_a}\n'
                '[[package]]\nname = "serde"\nversion = "1.0.9"\nsource = "r"\n' + extra_lock)
            return faults(root)

    def test_names(self):
        serde = "[dependencies]\nserde.workspace = true\n"
        self.assertEqual(self.tree(serde, '["serde"]'), [])
        self.assertEqual(self.tree(serde, "[]"), ["a: serde is missing"])
        self.assertEqual(self.tree("", '["serde"]'), ["a: serde is locked but not in its manifest"])
        self.assertEqual(self.tree('[dependencies]\ns = { package = "serde", version = "1" }\n', '["serde"]'), [])
        self.assertEqual(self.tree("[target.'cfg(windows)'.dependencies]\nserde = \"1\"\n", "[]"), ["a: serde is missing"])
        self.assertEqual(self.tree('[build-dependencies]\nserde = "1"\n', "[]"), ["a: serde is missing"])
        optional = '[dependencies]\nserde = { version = "1", optional = true }\n'
        self.assertEqual((self.tree(optional, "[]"), self.tree(optional, '["serde"]')), ([], []))
        self.assertEqual(self.tree('[dev-dependencies]\nserde = "1"\n', "[]"), [])

    def test_crates_and_versions(self):
        b = "[dependencies]\nb.workspace = true\n"
        self.assertEqual(self.tree(b, "[]"), ["a: b is missing", "b: not in the lock file"])
        self.assertEqual(self.tree(b, '["b"]', '[[package]]\nname = "b"\nversion = "0.2.0"\n'), [])
        self.assertEqual(self.tree("", "[]", version="0.0.9"), ["a: locked as 0.0.9, its manifest says 0.1.0"])
        self.assertEqual(self.tree('[dependencies]\nserde = "=1.0.8"\n', '["serde"]'), ["a: serde 1.0.9 does not meet =1.0.8"])
        self.assertEqual(self.tree('[dependencies]\nserde = ">=1"\n', '["serde"]'), ["a: serde: requirement >=1 is not read"])
        two = '[[package]]\nname = "serde"\nversion = "2.0.0"\nsource = "r"\n'
        self.assertEqual(self.tree('[dependencies]\nserde = "2"\n', '["serde 2.0.0"]', two), [])
        for v, req, met in (("1.4.0", "1", True), ("2.0.0", "1", False), ("1.0.9", "1.1", False), ("0.30.1", "0.30", True),
                            ("0.31.0", "0.30", False), ("0.0.4", "0.0.3", False), ("0.9.1", "=0.9.1", True), ("0.9.2", "=0.9.1", False)):
            self.assertIs(satisfies(v, req), met, (v, req))


if __name__ == "__main__":
    unittest.main()
