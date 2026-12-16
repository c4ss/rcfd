# ADR 1171: F-083 registration: a PyO3 wheel and the cavity in-process

Status: **REGISTERED 2026-12-16, written before any code of F-083 and before any run of its checks.** What was done
before this text: reading (below), `py -3.14 --version` (Python 3.14.11), `rustc --version` (1.99.0), the free commit
memory (31.8 GB), and the start of a release build of the existing `rcfd-cli` at the base into the scratch folder (the
reference of row C1; it builds the base unchanged and runs no check). No code is written in the worktree and no check
of this registration was run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background subagent of the controller of F-083. It answers the
brief `docs/adr/briefs/f083-pyo3-wheel.md` ([the brief](briefs/f083-pyo3-wheel.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f083-pyo3-wheel`, at the
brief's commit c6b8aa87c (`c6b8aa87c45495452ec965abc8d148f36371a5d0`), named B below. Scratch folder
`E:/projects/cfd/w49i-work/f083-pyo3-wheel-scratch`, named S below.

Size (agent): done; 0; 3; 0; 95000

## The item and the maintainer's answers

F-083, "Python bindings (PyO3) mirroring the settings tree, commands and field access (numpy)", status partial. Its
acceptance, read from `docs/roadmap.json` by a script, in full: "pip-installable wheel; Python test reproduces cavity
and reads fields as numpy arrays". Clauses: **a1** a pip-installable wheel; **a2** a Python test reproduces the cavity;
**a3** it reads fields as numpy arrays.

The maintainer answered [ADR 1170](1170-f083-record-python-bindings-scoping.md) on 2026-12-16 (its addendum "Answers of
the maintainer (2026-12-16)"), relayed by the lead: "`rcfd-py` 1(a) and 2. install a newer python". So, by the
maintainer's answer and rule 5 of version 7: the crate `python/rcfd-py/`, outside the root workspace with its own
`[workspace]` table and `Cargo.lock`, may depend on pyo3 0.30 and numpy 0.30 and the crates they pull in (the 20 crates
ADR 1170 lists), with `unsafe_code = "forbid"`; and the build and the test use Python 3.14.11 (`py -3.14`), not the
default `python` 3.9.13. These are the maintainer's decisions, not this registration's.

## What was read

`AGENTS.md`, the rules (version 7), ADR 1170 and the brief, each in full, before any other work. The entry of F-083 in
`docs/roadmap.json` (by a script). Of `crates/rcfd-api/src/sim.rs`: `Simulation` (lines 1360 to 1370; `pub geom:
Arc<FvGeometry>`), `Simulation::new` (line 1476), `run` (line 4763), `field` (lines 4773 to 4880), `velocity` and
`pressure` (lines 3698 to 3720), `export_vtu` (line 5586), `set_output_dir` (line 2972). Of `crates/rcfd-api/src/case.rs`:
`Case::set` (line 171), `Case::load`/`load_with` (lines 309 to 328), `parse_toml_in`, `parse_json_in`, `Diagnostic`
(line 18, `Display` at line 27). `rcfd_api::schema::FIELD_NAMES` (`schema.rs` line 26). `rcfd-mesh`'s
`Mesh::cell_centres` (`mesh.rs` line 650) and `rcfd_core::vec3::Vec3 = [f64; 3]`. Of `crates/rcfd-io/src/vtk.rs` lines 28
to 48 (every cell value written with `{:?}`). Of `crates/rcfd-api/src/runctl.rs` `drive` (line 286, the step at line
452) and of `crates/rcfd-cli/src/main.rs` lines 600 to 720 (the CLI builds `Simulation::new(&case)` and steps it by
`drive`). `crates/rcfd-fv/tests/cavity.rs` (the sampling `centreline`, lines 84 to 112, and `lagrange`, lines 29 to
45) and `crates/rcfd-api/tests/validation_cavity_ghia.rs` lines 1 to 200. [ADR 0060](0060-wave30b-incompressible-validation.md)
lines 44 to 50 and its addendum (lines 275 to 292). [The cavity tutorial](../tutorials/cavity.md),
`example-projects/quick-start/cases/cavity-re100.toml`, `cases/cavity/case.json`,
`cases/cavity/reference/ghia1982_u_centerline.csv`, `deny.toml`, the root `Cargo.toml` (no `[profile]` table; no
`.cargo/config.toml`), `crates/rcfd-cli/Cargo.toml`, `python/rcfd/_binary.py`, `python/rcfd/case.py` (its VTU reader),
`python/tests/test_rcfd.py` lines 170 to 205, `python/tests/run_tests.py` (it discovers `python/tests` only),
[docs/python.md](../python.md), `scripts/push_main.py` (the `# expect-fail:` line, lines 40 to 50 and 390 to 400, 720 to
745), `scripts/process_report.py` (`sec_r`). Bytes read: about 95 000. PyO3 and rust-numpy are used by their published
API; nothing about them is a source of a number here.

## Design

**D1. The crate.** `python/rcfd-py/`: `Cargo.toml` with its own empty `[workspace]` table, `name = "rcfd-py"`,
`publish = false`, `license = "AGPL-3.0-only"` (the root workspace's), `[lib] name = "rcfd_py"`, `crate-type =
["cdylib"]`, `[lints.rust] unsafe_code = "forbid"`; dependencies `rcfd-api` (path `../../crates/rcfd-api`), `serde_json`
1 (already in the root lock; for setting values), `pyo3` 0.30 with the features `extension-module` and `abi3-py39`, and
`numpy` 0.30. `Cargo.lock` is the root `Cargo.lock` copied, then resolved by cargo for this manifest: every package it
keeps has the root lock's version, those the graph does not use are dropped, the new ones are added. `pyproject.toml`
with `maturin>=1,<2` as the build backend, the distribution `rcfd-py` 0.1.0, `requires-python = ">=3.9"`. A README is
written only if maturin needs one.

**D2. The module `rcfd_py`** (not `rcfd`, the existing pure-Python package). It is a thin layer over `rcfd-api`; no
solver code:

- `Case.load(path)`: `Case::load`. `Case.from_text(text, format="toml", base_dir=".")`: `Case::parse_toml_in` or
  `parse_json_in`. Diagnostics raise `ValueError` with their `Display` lines.
- `case.set(path, value)`: the value is written by Python's `json.dumps(value, allow_nan=False)` and read by
  `serde_json` (both round-trip floats exactly), then `Case::set`, which validates against the schema; an error raises
  `ValueError`.
- `Simulation(case)`: `Simulation::new(&case)`; diagnostics raise `ValueError`.
- `sim.run(steps=None)`: `Simulation::run(steps or usize::MAX)`, so `None` runs to the end (as the CLI's `drive`, which
  steps until `is_done`); returns the steps taken.
- `sim.field_names()`: `"U"` and each name of `schema::FIELD_NAMES` for which `field` gives `Ok` with one value per cell.
- `sim.field(name)`: `"U"` gives the velocity as a float64 array of shape (n, 3) from `velocity().values`; any other
  name gives `Simulation::field(name)` as a float64 array of shape (n,); an error raises `ValueError`.
- `sim.cell_centres()`: `geom.mesh.cell_centres()` as a float64 array of shape (n, 3).

The arrays are made by rust-numpy from the `Vec<f64>` the API returns (moved, not converted), so no value is changed.

**D3. The abi3 floor.** `abi3-py39`, the probe's floor (ADR 1170): the wheel is tagged `cp39-abi3`. Only Python 3.14.11
is tested; the wheel is untested below 3.14. The test is not run on 3.9.

**D4. The test** `python/rcfd-py/tests/test_cavity.py` (standard `unittest`, numpy; its head names ADR 1171 and F-083).
Once per class it loads `example-projects/quick-start/cases/cavity-re100.toml` through `rcfd_py.Case.load`, builds
`rcfd_py.Simulation`, runs it to the end in-process, and runs the CLI on the same file: `$RCFD_BIN run <file> --out
<temporary folder> --quiet`. `RCFD_BIN` must be set; without it the test fails (it is never skipped).

- **The reference of row C1, and why the CLI.** The arrays of the extension are `Simulation::field` itself, so a
  comparison in the same process would compare that call with itself and would not see a swap or a truncation in the
  binding. A Rust test of the new crate cannot hand its values to the Python test without a file between two runs. The
  CLI builds the same `Simulation::new(&case)` from the same file and steps it with `step()` until `is_done` (`drive`,
  `runctl.rs` lines 286 and 452); setting the output folder changes only particle output (`sim.rs` line 2972); and
  `solution.vtu` writes every cell value with `{:?}` (`vtk.rs` lines 40 and 45), Rust's shortest representation that
  reads back to the same `f64`, which Python's `float` reads exactly. The root `Cargo.toml` has no `[profile]` table and
  there is no `.cargo/config.toml`, so the CLI and the extension are compiled with the same release settings and no
  target flags. The CLI is the release build of `rcfd-cli` at B, into `S/target`.
- **The sampling of row C2** is the one of the existing cavity tests (`crates/rcfd-fv/tests/cavity.rs` lines 84 to 112
  and 29 to 45), written again in Python over `cell_centres()` and `field("ux")`: per row of cells, the two columns
  that bracket x = 0.5 weighted linearly (each 0.5 on this mesh), the wall values u = 0 at y = 0 and u = 1 at y = 1
  appended, then 4-point Lagrange interpolation at each station y of the table.

## Checks (rule 14)

The Python test is run as `S/venv-test/Scripts/python.exe -I -m unittest discover -s python/rcfd-py/tests -p
test_cavity.py -v` from the worktree root, with `RCFD_BIN=S/target/release/rcfd.exe` and `TMP`, `TEMP` = `S/tmp`.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| W1 | a1 | `maturin build --release --out S/dist` in `python/rcfd-py`, from the virtual environment `S/venv-build` (`py -3.14 -m venv`; `pip install maturin`), `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR=S/target` | exit 0 and exactly one file `S/dist/*.whl`, tagged `cp39-abi3` | F-083 acceptance ("pip-installable wheel"); the brief; D3 | holds (ADR 1170's probe built such a wheel) | exact | code verification |
| W2 | a1 | in a second, fresh environment `S/venv-test` (`py -3.14 -m venv`): `pip install numpy`, then `pip install <the wheel of W1>` | exit 0 | F-083 acceptance; the brief | holds | exact | code verification |
| W3 | a1 | `S/venv-test/Scripts/python.exe -I -c "import rcfd_py"` | exit 0 | the brief | holds | exact | code verification |
| C1 | a2, a3 | `test_c1_fields_are_float64_arrays_equal_to_the_cli`: `field("ux")`, `field("uy")`, `field("uz")`, `field("p")` are each `numpy.ndarray`, dtype float64, shape (1024,) (32 x 32 cells, the case's mesh); `field("U")` and `cell_centres()` have shape (1024, 3); and, compared as unsigned 64-bit views (bit for bit), `ux`, `uy`, `uz` equal the columns of the CLI's `U` and `p` its `p`, and `field("U")` equals the CLI's `U`. Negative control inside: the same comparison of `ux` with one value moved by one unit in the last place (`numpy.nextafter`) reports unequal | every equality bit for bit; the control unequal | the brief (row (i)); D4 | holds | exact | code verification |
| C2 | a2 | `test_c2_u_centreline_against_ghia_re100`: max over the 17 stations of `u_Re100` in `cases/cavity/reference/ghia1982_u_centerline.csv` of \|u(0.5, y) - u_Ghia(y)\|, lid speed 1 | <= 0.02 | `cases/cavity/case.json`, "2 percent of lid speed for centreline profiles (F-028)"; Ghia et al. (1982) Table I, Re = 100, via that file | 0.005: ADR 0060 records 0.0028 at n = 40 with the same sampling (lines 47 and 48); a second-order solution gives 0.0028 x (40/32)^2 = 0.0044 at n = 32; the tutorial records ux = -0.207 against -0.20581 at y = 0.5 (difference 0.0012) | 4.0 | validation |
| D1 | - | `git diff --stat B..HEAD`, read in full | only `python/rcfd-py/` (new), this ADR, `docs/roadmap/proposals/1171-F-083.json` and `docs/python.md`; nothing under `crates/`, neither the root `Cargo.toml` nor `Cargo.lock`, no golden, no hash table, not `python/rcfd/` or `python/tests/` | rule 3; the brief's owned files | as stated | exact | unchanged default output |
| L1 | - | the packages of `python/rcfd-py/Cargo.lock` against the root `Cargo.lock` at B (a scratch script): every package in both has the same version and source; the packages added are listed | no version changed; the added packages are among the 20 ADR 1170 lists | rule 5 (version 7: "the crates they pull in (listed in ADR 1170)") | 20 added, as in the probe | exact | code verification |
| L2 | - | `cargo deny --manifest-path python/rcfd-py/Cargo.toml --config deny.toml check licenses bans sources` (the repository's `deny.toml`; the command of the `deny` job of `.github/workflows/ci.yml`) with the controller's build `E:/projects/cfd/w49i-work/ctl-f083-python-bindings-scratch/tools/bin/cargo-deny.exe` | exit 0 | rule 5 (version 7); the brief | 0 errors (the probe's result) | exact | code verification |
| L3 | - | `cargo deny --manifest-path <manifest> --config deny.toml check advisories` on the new manifest and on the root workspace at B | every advisory named on the new manifest is also named on the root at B | the brief; ADR 1170 (three serde_json advisories on main at 5e699d995) | the same set | exact | code verification |
| L4 | - | `unsafe` in `python/rcfd-py/src/` (a search) and the `[lints.rust] unsafe_code = "forbid"` line of the manifest; the forbid lint holds in W1's build | no `unsafe` written; the line present | rule 5 (version 7) | as stated | exact | code verification |
| F1 | - | `cargo fmt --manifest-path python/rcfd-py/Cargo.toml --check`; `cargo clippy --manifest-path python/rcfd-py/Cargo.toml --release --all-targets -- -D warnings` | exit 0 each | rule 7; the brief | exit 0 | exact | code verification |
| F2 | - | `cargo test -p rcfd-cli --release --test docs_site` (this work changes `docs/python.md`), `CARGO_TARGET_DIR=S/target` | passes | rule 7 | passes | exact | unchanged default output |
| P | - | `python scripts/roadmap_proposals.py check --start 1209 docs/roadmap/proposals/1171-F-083.json`; `python scripts/process_report.py --check` | exit 0; for the report, no failure but a generated file that is only not current (rule 7) | rules 7, 9; the brief | as stated | exact | code verification |

No existing crate, test, golden, hash table or `baseline_hashes.rs` is touched (D1): the bindings crate is not a member
of the root workspace, so `cargo build`, `cargo test`, the gate and `baseline_hashes` see nothing of it, and
`baseline_hashes` is not run. No `--lib` tests exist in the new crate (it has no Rust test).

**The registered run** is local, each command once, in this order, after the code commit: W1, W2, W3, the Python test
once (C1 and C2 in the one run, output kept in `S/logs`), then L1 to L4, F1, F2. Then the mutations, the results
commit (addendum 1, the proposal file, the committed patch), then D1 and P at the head. Before each build the free
commit memory is read; below 12 GB the build waits. During the writing of the code, `cargo check` and `cargo fmt` (not
`--check`) of the new crate may be run; they are not checks of this table. Neither the Python test nor clippy is run
before the registered run.

### Negative controls and mutations (rule 16)

The control inside C1 (one ulp) is above. Mutations, each on a `git archive` copy of the code commit (`python/`,
`crates/`, `example-projects/`, `cases/`, the root `Cargo.toml`, `Cargo.lock`, `deny.toml`) in `S/mut`, applied by a
scratch script with a guard that the replaced text occurs once, then built and run by the committed patch's command in
the virtual environment `S/venv-build` (with numpy added); each run once:

| Id | Mutation in `python/rcfd-py/src/lib.rs` | Must be caught by |
|---|---|---|
| M1 | `field("ux")` returns the values of `uy` (a swapped field) | C1 (`test_c1_fields_are_float64_arrays_equal_to_the_cli`) |
| M2 | `field` drops the last value (a truncated field) | C1 |
| M3 | `cell_centres` swaps the x and y columns | C2 (`test_c2_u_centreline_against_ghia_re100`) |

M1 is committed as `python/rcfd-py/tests/test_cavity.mutation.patch`, made with `git diff`, first line `# expect-fail:
python -m pip install --no-build-isolation --force-reinstall --no-deps ./python/rcfd-py && python -I -m unittest
discover -s python/rcfd-py/tests -p test_cavity.py` (run from the repository root in a virtual environment with
maturin and numpy, `RCFD_BIN` set to a release `rcfd`). Without such an environment that command also fails, so the
lead's push script cannot tell the two apart; this is said in the addendum and is a reason for the CI follow-up.

## Decision rule

**done** for F-083 if W1, W2 and W3 hold (the wheel installs and imports), C1 and C2 hold in the registered run with no
amendment, L2 and L3 hold, D1 is empty outside the owned files and M1 is caught. **partial** otherwise. L1, L4, F1, F2
and P are rule checks: a failure is corrected before the report where the rules allow it, or reported.

## Not covered

Python other than 3.14.11; any platform but Windows x86-64; a CI job that builds the wheel and runs the test (proposed
as a follow-up); publishing the wheel and the licence notices a published wheel must carry; the rest of the item's
title (a typed mirror of the whole settings tree, every command, the JSON-RPC service), proposed as follow-ups; the
fields of passive scalars and species in `field_names()` (they are readable by `field(name)`); releasing the GIL during
`run`.

## Amendment 1 (2026-12-16): the copy of the mutations takes `docs/`

Written and committed after the first run of M1, M2 and M3 and before any further run of them. The registered list of
the `git archive` copy (`python/`, `crates/`, `example-projects/`, `cases/`, the root `Cargo.toml`, `Cargo.lock`,
`deny.toml`) leaves out `docs/`, and `rcfd-api` builds in `docs/glossary.md` and `docs/case-schema.md` by
`include_str!` (`crates/rcfd-api/src/ui.rs` lines 41 and 43). So in that first run each mutated wheel failed to
compile `rcfd-api` (`couldn't read ...docs/glossary.md`), the command exited 1 before the Python test ran, and no
mutation was caught by a test: the set-up was defective, not the test. Corrected set-up: the same copy with `docs/`
added (a new `git archive` of the head into a new folder `S/mut2`); the mutations, the scratch script, the command and
the tests that must catch each are unchanged. Each mutation is run once more on the corrected copy, and the first run
is recorded in addendum 1 as it came out. No limit, test or check is changed.
