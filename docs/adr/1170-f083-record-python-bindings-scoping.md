# ADR 1170: F-083 Python bindings through PyO3 (scoping record)

Status: RECORDED 2026-12-16, a scoping record. It registers no check. It reads the gap of F-083 against main 5e699d995,
records a feasibility probe made outside the repository, names one part with its brief, and the question that must be
answered before that part can start. The part's own registration (ADR 1171) fixes its limits before any code.

Written by the controller of F-083 (Claude Opus 5.5, `claude-opus-5-5`), started by the lead on 2026-12-16 under
`w49i-work/controller-rules.md`, on the branch `ctl-f083-python-bindings` at main 5e699d995. The rules are
[docs/process/agent-rules.md](../process/agent-rules.md), version 6.

## The item

F-083, "Python bindings (PyO3) mirroring the settings tree, commands and field access (numpy)", status partial.
Acceptance: "pip-installable wheel; Python test reproduces cavity and reads fields as numpy arrays". Its gap says there
is no PyO3 extension, no pip-installable wheel, no numpy field access without a VTU round trip and no cavity
reproduction through an extension.

## What exists (main 5e699d995)

- `python/rcfd/` (ADR 0034, D5): a pure-Python package that drives the `rcfd` binary as a subprocess and reads fields
  from `solution.vtu`. `python/tests/test_rcfd.py` line 186 (`test_cavity_bitwise_equal`) compares a cavity-class run
  through the package with the CLI byte for byte. There is no `pyproject.toml` and no wheel.
- The in-process API a binding needs is public in `rcfd-api`: `Simulation::new(&Case)` (`crates/rcfd-api/src/sim.rs`
  line 1476), `Simulation::run(max_steps)` (line 4763) and `Simulation::field(name) -> Vec<f64>` (line 4773). No new
  library code is needed for the acceptance; the bindings are a thin layer over these.
- A cavity case and its reference: `example-projects/quick-start/cases/cavity-re100.toml` (32 x 32, Re = 100) and the
  Ghia et al. (1982) centreline tables (J. Comput. Phys. 48, Tables I and II) in `cases/cavity/reference/`, with the tolerance "2 percent of lid speed for
  centreline profiles (F-028)" in `cases/cavity/case.json`.
- The reasons ADR 0034 D5 gave for not building PyO3 were three: the workspace lint `unsafe_code = "forbid"`, pyo3 not
  in the offline cargo cache, and the Microsoft Store Python 3.9. The probe below re-checks each.

## Feasibility probe (2026-12-16, outside the repository)

Made by the controller in `E:/projects/cfd/w49i-work/ctl-f083-python-bindings-scratch`; nothing was installed into
the user's Python or into the repository.

- Python: `python --version` gives `Python 3.9.13`, the Microsoft Store install
  (`...\WindowsApps\PythonSoftwareFoundation.Python.3.9_qbz5n2kfra8p0\python.exe`, the only one `py -0p` lists).
  `python -m venv` made a virtual environment in the scratch folder; `pip install maturin numpy` in it installed
  maturin 1.16.0 and numpy 2.0.2 (the last numpy for Python 3.9).
- Rust: rustc 1.99.0. A first probe with pyo3 0.27.2 and numpy 0.27.1 built, but `cargo deny check advisories` named
  two RustSec advisories against pyo3 0.27.2 (RUSTSEC-2026-0176, RUSTSEC-2026-0177) that numpy 0.27's requirement
  `pyo3 = ^0.27` keeps from updating. The probe was repeated with the latest releases, pyo3 0.30.1 and numpy 0.30.0
  (rust-numpy), and the figures below are those of the repeat.
- A probe crate with its own `[workspace]` table, `[lints.rust] unsafe_code = "forbid"` (the workspace's own setting),
  pyo3 with the features `extension-module` and `abi3-py39`, and one `#[pyfunction]` returning a numpy array, built
  with `maturin build --release` and `CARGO_BUILD_JOBS=2` (41.20 s) into `rcfd_probe-0.1.0-cp39-abi3-win_amd64.whl`.
  The forbid lint did not fire: no `unsafe` is written in the crate, and PyO3's macros expanded without tripping it.
  `pip install` of the wheel into a second, fresh virtual environment and
  `python -I -c "import rcfd_probe; rcfd_probe.field(4)"` gave a `numpy.ndarray` of dtype float64, `[0. 1. 2. 3.]`.
  No Python headers, import library or other toolchain was installed: abi3 and the MSVC linker rustc already uses
  were enough.
- Crate graph: a manifest-only probe with `rcfd-api` (path), pyo3 0.30 and numpy 0.30, its lock file seeded by copying
  the repository's `Cargo.lock`, kept every version that lock already has and added these 20 crates from crates.io:
  autocfg 1.5.2, heck 0.5.0, libc 0.2.191, matrixmultiply 0.3.11, ndarray 0.17.2, num-complex 0.4.6,
  num-integer 0.1.47, num-traits 0.2.19, numpy 0.30.0, once_cell 1.21.4, portable-atomic 1.15.0,
  portable-atomic-util 0.2.8, pyo3 0.30.1, pyo3-build-config 0.30.1, pyo3-ffi 0.30.1, pyo3-macros 0.30.1,
  pyo3-macros-backend 0.30.1, rawpointer 0.2.1, rustc-hash 2.1.5, target-lexicon 0.13.6.
- `cargo deny` 0.22.3 (not installed on this machine; built into the scratch folder with
  `cargo install --locked cargo-deny --root <scratch>/tools`, which changes nothing outside it), with the repository's
  `deny.toml` beside the probe manifest: bans ok (0 errors, 2 warnings: duplicate `miniz_oxide` and `syn`), licenses ok
  (0 errors), sources ok (0 errors). So `cargo deny check licenses bans sources`, the command of the `deny` job in
  `.github/workflows/ci.yml` (line 101), passes. advisories FAILED with 3 errors, all against serde_json 1.0.154
  (RUSTSEC-2026-0649, -0650, -0659); `cargo deny check advisories` on the repository's own workspace at 5e699d995 gives
  the same three errors, so none comes from the new crates. The CI job leaves advisories out (its comment, line 98).
  The serde_json advisories are a finding for the lead, outside this item.

## Where the bindings live

In their own crate `python/rcfd-py/` with its own `[workspace]` table and its own `Cargo.lock` seeded from the
repository's. It is not a member of the root workspace, so `cargo build`, `cargo test`, `cargo clippy --workspace`, the
root `Cargo.lock`, the gate and `baseline_hashes` see nothing of it, and no existing crate, test, golden or hash table
changes. It sets `unsafe_code = "forbid"` itself. Build: `maturin build --release` in a virtual environment under the
part's scratch folder. The wheel is built locally only; publishing it is out of scope.

## What blocks the part

Agent rule 5 (version 6): "No new third-party crate, no unsafe code". The probe shows the second half can hold (the
forbid lint passes), but the first cannot: the bindings need pyo3 and numpy and the 18 other crates above. The
controller's rules allow a new dependency when `cargo deny check` passes and the reason is registered, but a change to
an agent rule needs the maintainer's word and a new version of the rules (rule 5's last sentence and the head of the
rules file); the lead cannot give it and the controller does not. Taking it is also outside rule 6, since it changes
the rules. The part is therefore written and not started.

## The part

| part | branch | ADR | brief | owns | depends on |
| --- | --- | --- | --- | --- | --- |
| 1, the extension, its wheel and the cavity test (the whole acceptance) | `f083-pyo3-wheel` | 1171 | [briefs/f083-pyo3-wheel.md](briefs/f083-pyo3-wheel.md) | `python/rcfd-py/` (new), ADR 1171, `docs/roadmap/proposals/1171-F-083.json`, a section of `docs/python.md` | the maintainer's answer to question 1 |

One part: the acceptance is one wheel and one Python test; splitting it would give two agents the same new crate.
Its registered run is local (it changes no existing crate, so there is no hosted gate).

## Out of scope

- The rest of the title: a typed mirror of the whole settings tree, every command, access through the JSON-RPC
  service. The part exposes what the acceptance asks (load a case, set dotted settings, run, read fields as arrays)
  and proposes the rest as follow-ups from F-1209.
- A CI job that builds the wheel and runs the Python test on GitHub (it edits `.github/workflows`): proposed as a
  follow-up.
- Publishing to PyPI and the licence notices a published wheel must carry.
- Python other than the machine's 3.9 (the wheel is abi3, so later versions should load it; not checked here).

## Open questions for the maintainer

1. May the bindings crate `python/rcfd-py/`, outside the root workspace, depend on pyo3 0.30 and numpy 0.30 (the
   20 crates listed above), with `unsafe_code = "forbid"` kept in the crate? Options: (a) yes, as a third exception to
   rule 5 limited to that crate, written into the rules as version 7; (b) no; F-083 is met by a pure-Python wheel of
   `python/rcfd` that drives the CLI and reads `solution.vtu` with numpy (no new crate; the gap's "without a VTU round
   trip" is dropped); (c) no; F-083 stays partial as it is. Recommended: (a). The probe built and imported a numpy
   wheel on this machine in under a minute with no toolchain installed, the crate is outside every existing build,
   and (b) keeps the VTU round trip the gap names.
2. Python 3.9 is the only interpreter here and is past its end of life. Options: (a) build abi3 for 3.9 and later and
   test on 3.9; (b) install a newer Python for the test. Recommended: (a), since nothing need be installed.

## Answers of the maintainer (2026-12-16)

Given to the lead, who relayed the two questions above, and passed to the controller by the lead the same day:
"`rcfd-py` 1(a) and 2. install a newer python".

1. Question 1, option (a): the crate `python/rcfd-py/`, outside the root workspace with its own `[workspace]` table and
   `Cargo.lock`, may depend on pyo3 0.30 and numpy 0.30 (the 20 crates listed above), keeping
   `unsafe_code = "forbid"`, as a third exception to rule 5, written as version 7 of
   [the agent rules](../process/agent-rules.md). The part f083-pyo3-wheel (ADR 1171) may start.
2. Question 2, option (b): a newer Python. The lead installed Python 3.14.11 for the user (`py -3.14`, at
   `C:/Users/rober/AppData/Local/Programs/Python/Python314/python.exe`); the default `python` is still 3.9.13. The
   part builds and tests on 3.14 in a virtual environment under its scratch folder; its registration states the abi3
   floor and that it is untested below the versions it ran.

The serde_json advisories named in the probe are handled by the lead outside this item (Dependabot pull request 47).
