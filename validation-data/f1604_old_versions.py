"""K11 and K12 of F-1604 (ADR 1689, addendum 2): methane flames of Cantera 2.3.0 and 2.4.0, run as finished programs.

    conda create -n ct23 -c cantera -c conda-forge python=3.6 cantera=2.3.0     (likewise 2.4.0)
    python validation-data/f1604_old_versions.py

Needs GRI-Mech 3.0 (validation-data/fetch.py fetch gri-mech-30). Prints the speeds next to the published ones. Runs on Python 3.6.
"""

import os
import subprocess
import sys
import tempfile

import cantera as ct

DATA = os.path.join(os.path.dirname(os.path.abspath(__file__)), "data", "gri-mech-30")
PUBLISHED = {0.8: 26.86, 1.2: 32.85, 1.4: 13.67, 1.45: 11.44}


def main():
    cti = os.path.join(tempfile.mkdtemp(), "gri.cti")
    names = ("--input", "berkeley-grimech30.dat"), ("--thermo", "berkeley-thermo30.dat"), ("--transport", "berkeley-transport.dat")
    files = ["{}={}".format(k, os.path.join(DATA, f)) for k, f in names]
    subprocess.check_call([sys.executable, "-m", "cantera.ck2cti", "--output=" + cti, "--permissive"] + files)
    for ratio, published in sorted(PUBLISHED.items()):
        gas = ct.Solution(cti)
        gas.TPX = 300.0, 1e5, {"CH4": ratio, "O2": 2.0, "N2": 2 * 79 / 21}
        f = ct.FreeFlame(gas, width=0.03)
        f.transport_model = "Mix"
        f.set_max_grid_points(f.flame, 6000)
        for tight in (0.03, 0.01):
            f.set_refine_criteria(ratio=2.0, slope=tight, curve=tight, prune=0.0)
            f.solve(loglevel=0, auto=tight == 0.03)
            s = 100 * f.u[0]
            row = "K11 Cantera {} ratio {}: {:.3f} cm/s on {} nodes, published {}, {:+.3f}"
            print(row.format(ct.__version__, ratio, s, f.flame.n_points, published, s - published), flush=True)


if __name__ == "__main__":
    main()
