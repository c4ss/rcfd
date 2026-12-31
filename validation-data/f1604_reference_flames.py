"""Reference flames of F-1604 (ADR 1689, addendum 1): Cantera 3.2.0 as a finished program on the mechanism files that rcfd reads.

    pip install cantera==3.2.0
    python validation-data/fetch.py fetch gri-mech-30
    python validation-data/fetch.py --manifest validation-data/f1683-c3mech-manifest.json fetch
    python validation-data/f1604_reference_flames.py

Writes validation-data/data/f1604-reference/reference.json (not committed), read by f1604_causes.rs.
"""

import json
import multiprocessing
import pathlib
import subprocess
import sys
import time

DATA = pathlib.Path(__file__).resolve().parent / "data"
OUT = DATA / "f1604-reference"
G, C = DATA / "gri-mech-30", DATA / "f1683-c3mechcore"
FILES = {
    "gri": (G / "berkeley-grimech30.dat", G / "berkeley-thermo30.dat", G / "berkeley-transport.dat"),
    "c3": (C / "C3MechCoreV4.2.0_IC.MECH", C / "C3MechCoreV4.2.0.THERM", C / "C3MechCoreV4.2.0.TRAN"),
}
ATM = 101325.0
MIX, MULTI, SORET, FINE = "mix", "multi", "multi+soret", "mix fine"
ALL = (MIX, MULTI, SORET)


def with_air(fuel, oxygen, ratio):
    return {fuel: ratio, "O2": oxygen, "N2": oxygen * 79 / 21}


def flames():
    out = []
    for r in (0.8, 1.2, 1.4, 1.45):
        out.append(("gri", f"CH4 1bar {r}", 1e5, 300.0, with_air("CH4", 2, r), ALL if r == 0.8 else (MIX,)))
    for r in (0.8, 1.1, 1.3):
        out.append(("gri", f"CH4 5atm {r}", 5 * ATM, 300.0, with_air("CH4", 2, r), ALL if r == 0.8 else (MIX,)))
    for p, r in ((1, 0.6), (1, 1.0), (1, 2.0), (5, 1.0)):
        out.append(("gri", f"H2 {p}atm {r}", p * ATM, 300.0, with_air("H2", 0.5, r), ALL if r == 1.0 else (MIX,)))
    for p, t in ((1, 298.0), (5, 300.0)):
        for r, x in ((0.8, (3.25, 20.33, 76.42)), (1.1, (4.42, 20.08, 75.50)), (1.3, (5.18, 19.92, 74.90))):
            out.append(("c3", f"C3H8 {p}atm {r}", p * ATM, t, dict(zip(("C3H8", "O2", "N2"), x)), ALL if r == 0.8 else (MIX,)))
    fine = ("CH4 1bar 0.8", "CH4 1bar 1.2", "CH4 5atm 0.8", "C3H8 1atm 0.8", "C3H8 1atm 1.3", "C3H8 5atm 0.8", "C3H8 5atm 1.3")
    out = [(*o[:5], o[5] + (FINE,) if o[1] in fine or o[1].startswith("H2") else o[5]) for o in out]
    return [(m, n, p, t, x, model) for m, n, p, t, x, models in out for model in models]


def flame(job):
    import cantera as ct

    mech, name, p, t, x, model = job
    start = time.time()
    try:
        gas = ct.Solution(str(OUT / f"{mech}.yaml"))
        gas.TPX = t, p, x
        f = ct.FreeFlame(gas, width=0.03 * (ATM / p) ** 0.5)
        f.transport_model = "mixture-averaged"
        f.set_refine_criteria(ratio=2.0, slope=0.03, curve=0.03, prune=0.0)
        f.solve(loglevel=0, auto=True)
        if model == FINE:
            f.set_max_grid_points(f.flame, 6000)
            f.set_refine_criteria(ratio=2.0, slope=0.01, curve=0.01, prune=0.0)
            f.solve(loglevel=0, auto=False)
        elif model != MIX:
            f.transport_model = "multicomponent"
            f.soret_enabled = model == SORET
            f.solve(loglevel=0, auto=False)
        got = {"speed": float(100 * f.velocity[0]), "nodes": len(f.grid), "t_burnt": float(f.T[-1])}
    except Exception as e:  # a flame that fails is reported and does not stop the others
        got = {"error": str(e)[:400]}
    print(f"{name} {model}: {got}, {time.time() - start:.0f} s", flush=True)
    return name, model, got


def states(mech):
    import cantera as ct

    gas = ct.Solution(str(OUT / f"{mech}.yaml"))
    gas.transport_model = "mixture-averaged"
    out = []
    for t in (900.0, 1500.0, 2100.0):
        for p in (ATM, 5 * ATM):
            gas.TPX = t, p, [1.0 / gas.n_species] * gas.n_species
            f, r = gas.forward_rates_of_progress, gas.reverse_rates_of_progress
            out.append({"t": t, "p": p, "net": list(1e3 * (f - r)), "size": [1e3 * max(a, b) for a, b in zip(f, r)],
                        "lambda": gas.thermal_conductivity, "d": list(gas.mix_diff_coeffs)})
    return {"species": gas.species_names, "equations": gas.reaction_equations(), "states": out}


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for mech, (kin, thermo, tran) in FILES.items():
        subprocess.run([sys.executable, "-m", "cantera.ck2yaml", f"--input={kin}", f"--thermo={thermo}", f"--transport={tran}",
                        f"--output={OUT / (mech + '.yaml')}", "--permissive"], check=True)
    result = {"flames": {}, "states": {m: states(m) for m in FILES}}
    with multiprocessing.Pool(4) as pool:
        for name, model, got in pool.imap_unordered(flame, flames(), chunksize=1):
            result["flames"].setdefault(name, {})[model] = got
    (OUT / "reference.json").write_text(json.dumps(result), encoding="utf-8")


if __name__ == "__main__":
    main()
