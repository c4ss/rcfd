"""ADR 1171, F-083: the cavity at Re = 100 through the in-process extension rcfd_py.

C1 (code verification): the fields are float64 numpy arrays, one value per cell, equal bit for bit to the CLI's run of
the same file (solution.vtu writes every value with Rust's `{:?}`, which Python's float reads back exactly).
C2 (validation): u on the vertical centreline against Ghia, Ghia and Shin (1982) Table I, Re = 100, within 2 percent of
the lid speed (cases/cavity/case.json, F-028). Needs RCFD_BIN, the path of a release `rcfd`; without it the test fails.
"""

import csv
import os
import subprocess
import tempfile
import unittest
import xml.etree.ElementTree as ET

import numpy as np

import rcfd_py

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
CASE = os.path.join(ROOT, "example-projects", "quick-start", "cases", "cavity-re100.toml")
GHIA = os.path.join(ROOT, "cases", "cavity", "reference", "ghia1982_u_centerline.csv")
N = 32 * 32  # the case's mesh: nx = ny = 32


def vtu_cell_arrays(path):
    """{name: float64 array} of the CellData of an ASCII .vtu; vectors as (n, components)."""
    out = {}
    cells = next(ET.parse(path).getroot().iter("CellData"))
    for da in cells.iter("DataArray"):
        vals = np.array([float(t) for t in (da.text or "").split()], dtype=np.float64)
        k = int(da.get("NumberOfComponents", "1"))
        out[da.get("Name")] = vals.reshape(-1, k) if k > 1 else vals
    return out


def same_bits(a, b):
    a, b = np.ascontiguousarray(a, dtype=np.float64), np.ascontiguousarray(b, dtype=np.float64)
    return a.shape == b.shape and np.array_equal(a.view(np.uint64), b.view(np.uint64))


def lagrange(xs, ys, x):
    """4-point Lagrange interpolation on sorted abscissae (crates/rcfd-fv/tests/cavity.rs lines 29 to 45)."""
    n = len(xs)
    j = min(max(int(np.searchsorted(xs, x, side="left")), 1), n - 1)
    j = min(max(j - 2, 0), n - 4)
    px, py = xs[j:j + 4], ys[j:j + 4]
    s = 0.0
    for a in range(4):
        term = py[a]
        for b in range(4):
            if a != b:
                term *= (x - px[b]) / (px[a] - px[b])
        s += term
    return s


def u_centreline(cc, ux):
    """u on x = 0.5 as (y, u) with the wall values (crates/rcfd-fv/tests/cavity.rs lines 84 to 112)."""
    n = int(round(np.sqrt(len(ux))))
    h = 1.0 / n
    line, count = np.zeros(n), np.zeros(n)
    for c in range(len(ux)):
        along = int(np.floor(cc[c, 1] / h))
        w = max(1.0 - abs(cc[c, 0] - 0.5) / h, 0.0)
        if w > 0.0:
            line[along] += w * ux[c]
            count[along] += w
    ys = np.concatenate(([0.0], (np.arange(n) + 0.5) * h, [1.0]))
    us = np.concatenate(([0.0], line / count, [1.0]))
    return ys, us


class Cavity(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        sim = rcfd_py.Simulation(rcfd_py.Case.load(CASE))
        cls.steps = sim.run()
        cls.names = sim.field_names()
        cls.f = {n: sim.field(n) for n in ("ux", "uy", "uz", "p", "U")}
        cls.cc = sim.cell_centres()
        binary = os.environ["RCFD_BIN"]  # KeyError fails the class: the test is never skipped
        cls.tmp = tempfile.TemporaryDirectory()
        proc = subprocess.run([binary, "run", CASE, "--out", cls.tmp.name, "--quiet"], capture_output=True, text=True)
        cls.cli_code, cls.cli_err = proc.returncode, proc.stderr
        cls.cli = vtu_cell_arrays(os.path.join(cls.tmp.name, "solution.vtu"))

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_c1_fields_are_float64_arrays_equal_to_the_cli(self):
        print(f"\nC1: {self.steps} steps in-process; CLI exit {self.cli_code}; field_names {self.names}")
        for n in ("ux", "uy", "uz", "p"):
            self.assertIsInstance(self.f[n], np.ndarray, n)
            self.assertEqual(self.f[n].dtype, np.float64, n)
            self.assertEqual(self.f[n].shape, (N,), n)
        self.assertEqual(self.f["U"].shape, (N, 3))
        self.assertEqual(self.cc.shape, (N, 3))
        u_cli, p_cli = self.cli["U"], self.cli["p"]
        results = {f"{n} == U[:, {k}]": same_bits(self.f[n], u_cli[:, k]) for k, n in enumerate(("ux", "uy", "uz"))}
        results["p == p"] = same_bits(self.f["p"], p_cli)
        results["U == U"] = same_bits(self.f["U"], u_cli)
        moved = self.f["ux"].copy()
        moved[N // 2] = np.nextafter(moved[N // 2], np.inf)
        results["control: ux moved one ulp differs"] = not same_bits(moved, u_cli[:, 0])
        for k, v in results.items():
            print(f"C1: {k}: {v}")
        self.assertEqual(results, {k: True for k in results})

    def test_c2_u_centreline_against_ghia_re100(self):
        with open(GHIA, newline="") as fh:
            rows = [(float(r["y"]), float(r["u_Re100"])) for r in csv.DictReader(fh)]
        ys, us = u_centreline(self.cc, self.f["ux"])
        errs = [(abs(lagrange(ys, us, y) - u_ref), y) for y, u_ref in rows]
        worst, at = max(errs)
        print(f"\nC2: max |u - Ghia| = {worst:.5f} at y = {at} over {len(rows)} stations; limit 0.02")
        self.assertLessEqual(worst, 0.02)


if __name__ == "__main__":
    unittest.main()
