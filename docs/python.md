# Python access (F-083, ADR 0034, ADR 1171)

The `python/rcfd` package lets you script cases, runs and studies from Python. It wraps the command line rather than linking
the solver in-process; the in-process extension `rcfd_py` (a separate wheel) is described in its own section below. This
page covers how the package finds the solver, the calls it offers, how results and errors come back, the extension, and what is
not delivered.
For the command-line behaviour it relies on, see [run control](run-control.md); for the settings paths it sets, see the
[case schema](case-schema.md).

`python/rcfd` is a pure-Python package (standard library only; numpy is used for field arrays when installed). It drives the `rcfd`
command line with argument lists (no shell). The Rust binary does all validation and all computation, so the Python object, `rcfd run
--set` and `rcfd check` agree by construction, with the same located diagnostic paths.

Locate the binary with `rcfd.find_binary()` (argument, `RCFD_BIN`, then `target*/release` or `debug` next to the repository). Use
the package from a checkout: `sys.path.insert(0, "<repo>/python")` (it also imports under `python -I`). The package has no wheel; the extension below has one.

```python
import rcfd
case = rcfd.Case.load("cases/cavity/case.toml")      # or Case.from_text(toml) / Case.from_dict(settings)
case.set("solver.dt", 0.05)                          # validated at once; SettingsError(.path, .message) on failure
case.get("solver.dt"); case.settings                 # resolved tree (defaults filled in)
case.check()                                         # rcfd check --json
res = case.run("out", max_iterations=200)            # RunResult: exit_code, state, iterations, reports, monitors(), field("p")
res.reports["q"]                                     # last value of each report
rcfd.study(case, {"k": rcfd.List("physics.conductivity", [1, 2]),
                  "dt": rcfd.Linspace("boundaries.xmin.temperature_value", 310, 350, 3)},
           outputs=["q"], parallel=2, out="study")   # StudyResult: rows, table, csv_path, exit_code
rcfd.schema()                                        # the JSON schema of the case
```

A run's non-zero run-control codes (5 not converged, 6 diverged, ...) are outcomes in `RunResult.exit_code`, not exceptions. A
case that cannot start raises `RcfdError` (`exit_code`, `stderr`, `diagnostics` as `(path, message)`). Invalid sweeps raise
`StudyError`.

The package reads fields from the ASCII `solution.vtu` (cell data first) and sends settings as `--set path=<JSON>`; Python floats
round-trip exactly. It reads no environment variable except `RCFD_BIN` and writes no file except the temporary case of
`from_text`/`from_dict`.

Tests: `python -I python/tests/run_tests.py` (needs the built binary), run by the workspace test `crates/rcfd-cli/tests/python_w20c.rs`;
without a Python interpreter that test prints `SKIPPED: ...` and returns.

## The in-process extension `rcfd_py` (F-083, ADR 1171)

`python/rcfd-py/` is a PyO3 extension that links `rcfd-api` into the Python process: no subprocess and no VTU round trip.
It is its own Cargo workspace with its own `Cargo.lock` (seeded from the root's), so the root build, tests and gate do not
see it; it depends on pyo3 0.30 and numpy 0.30, the one exception of agent rule 5 (the maintainer's answer to ADR 1170), and
forbids unsafe code. Build the wheel with maturin in a virtual environment (`pip install maturin`), from `python/rcfd-py`:
`maturin build --release --out dist`. The wheel is `abi3` for Python 3.9 and later; the same wheel has been tested on Python
3.9.13 and 3.14.11, on Windows only (ADR 1171).

```python
import rcfd_py
case = rcfd_py.Case.load("example-projects/quick-start/cases/cavity-re100.toml")  # or Case.from_text(text, "toml")
case.set("physics.nu", 0.02)            # validated by the schema; ValueError on failure
sim = rcfd_py.Simulation(case)
sim.run()                               # to the end; sim.run(50) for at most 50 steps; returns the steps taken
sim.field_names()                       # ['U', 'ux', 'uy', 'uz', 'speed', 'p', 'vorticity_z'] for this case
sim.field("ux")                         # numpy float64 array, one value per cell
sim.field("U"); sim.cell_centres()      # (n, 3) arrays
```

`python/rcfd-py/tests/test_cavity.py` runs the Re = 100 cavity in-process and checks that the arrays equal the CLI's
`solution.vtu` bit for bit and that u on the vertical centreline is within 2 % of the lid speed of Ghia et al. (1982); it
needs `RCFD_BIN`, the path of a release `rcfd`. Run it from the repository root:
`python -I -m unittest discover -s python/rcfd-py/tests -p test_cavity.py`. The workflow `.github/workflows/python-wheel.yml`
([ADR 1324](adr/1324-f1215-registration-ci-job-for-the-python-wheel.md)) builds the wheel on Windows and Linux, runs this test
in a fresh Python 3.14 environment and checks that the committed mutation is caught. It is started by hand
(`gh workflow run python-wheel.yml --ref main`) and uploads nothing.

## Not delivered

The PyO3 extension above was not possible when this package was written (ADR 0034 D5: the no-unsafe rule, an uncached
dependency and a Python 3.9 install); ADR 1170 and ADR 1171 record how that changed. Not delivered:

* access through the JSON-RPC service (`rcfd serve`);
* live access to a running solver's fields;
* commands other than run/check/study;
* a typed class per settings section (the tree is addressed by dotted path and validated by the schema of the binary).

## Where to go next

- [Parametric studies](studies.md): the study command the package drives, its table and its exit codes.
- [Run control](run-control.md): the exit codes a run returns.
