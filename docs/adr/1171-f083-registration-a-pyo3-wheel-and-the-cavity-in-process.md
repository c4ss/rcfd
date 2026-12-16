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

## Addendum 1: results (2026-12-16)

No limit was changed after a run; no test was ignored, skipped or edited. Commits on `f083-pyo3-wheel` after B:
9485ce83b (this registration, alone), 31383ae4b (the crate and the test), f4c29a712 (`docs/python.md`), 510c72ee6
(amendment 1), and the commit of this addendum, the proposal file and the mutation patch. Logs are in `S/logs`.

Environment: Python 3.14.11 (`py -3.14`), maturin 1.16.0 in `S/venv-build`, numpy 2.5.5 in `S/venv-test`, rustc
1.99.0. The reference CLI: `cargo build --release --locked -p rcfd-cli` at B into `S/target` (10 min 22 s).

| Id | Limit | Measured | Met |
|---|---|---|---|
| W1 | exit 0, one wheel, `cp39-abi3` | exit 0 in 5 min 53 s; one file `rcfd_py-0.1.0-cp39-abi3-win_amd64.whl` ("Built wheel for abi3 Python >= 3.9"; maturin generated the Windows import library itself, no toolchain installed) | met |
| W2 | exit 0 | `pip install numpy` exit 0; `pip install <wheel>` "Successfully installed rcfd-py-0.1.0", exit 0 | met |
| W3 | exit 0 | `python -I -c "import rcfd_py"` exit 0 | met |
| C1 | bit for bit; control unequal | 121 steps in-process, CLI exit 0 (converged); `ux`, `uy`, `uz`, `p` float64 (1024,), `U` and `cell_centres()` (1024, 3); `ux == U[:, 0]`, `uy == U[:, 1]`, `uz == U[:, 2]`, `p == p`, `U == U` all True bit for bit; the one-ulp control differs (True) | met |
| C2 | <= 0.02 | max \|u - Ghia\| = 0.00316 at y = 0.9531 over 17 stations (estimate 0.005) | met |
| D1 | owned files only | `git diff --stat B..HEAD`: `docs/adr/1171-...md`, `docs/python.md`, `docs/roadmap/proposals/1171-F-083.json`, `python/rcfd-py/` (`Cargo.lock`, `Cargo.toml`, `pyproject.toml`, `src/lib.rs`, `tests/test_cavity.py`, `tests/test_cavity.mutation.patch`); nothing under `crates/`, no root `Cargo.toml` or `Cargo.lock`, no golden or hash table | met |
| L1 | no version changed; added among ADR 1170's 20 | 0 packages changed in version or source; 20 added, exactly ADR 1170's list (autocfg 1.5.2 ... target-lexicon 0.13.6), besides the crate itself | met |
| L2 | exit 0 | `bans ok, licenses ok, sources ok`, exit 0 (warnings: duplicate `miniz_oxide` and `syn`, four allowed licences not encountered) | met |
| L3 | no advisory beyond the root's | new manifest: RUSTSEC-2026-0649, -0650, -0659 (advisories FAILED); root at B: the same three (advisories FAILED); none new | met |
| L4 | no `unsafe`; forbid line present | 0 occurrences of `unsafe` in `src/`; `unsafe_code = "forbid"` at line 18 of the manifest; W1 built with it | met |
| F1 | exit 0 each | `cargo fmt --check` exit 0; `cargo clippy --release --all-targets -- -D warnings` exit 0 | met |
| F2 | passes | `docs_site`: 2 passed, 0 failed | met |
| P | exit 0; only a generated file not current | `roadmap_proposals.py check --start 1209` exit 0 (F-083 partial to done; F-1209, F-1210 new); `process_report.py --check`: 1 failure, `docs/adr/index.md` not current (generated, left to the lead by rule 7) | met |

**Mutations** (each run once per set-up; amendment 1):

| Id | First run (`S/mut`, without `docs/`) | Corrected run (`S/mut2`) |
|---|---|---|
| M1 `ux` returns `uy` | not caught by a test: `rcfd-api` did not compile (no `docs/glossary.md`) | caught by C1 (`ux == U[:, 0]` False); C2 also fails (1.01297) |
| M2 last value dropped | not caught by a test: same build failure | caught by C1 (shape (1023,) != (1024,)); C2 passes (0.00316) |
| M3 x and y of the centres swapped | not caught by a test: same build failure | caught by C2 (1.01966 at y = 0.9766); C1 passes |

M1 is committed as `python/rcfd-py/tests/test_cavity.mutation.patch` (`git apply --check` exit 0). Its command fails
without the mutation too when no environment with maturin, numpy and `RCFD_BIN` is active, so the push script cannot
tell a caught mutation from a missing environment; the CI follow-up (F-1209 proposed) is the remedy.

**Deviations.** (1) The first command of W1 did not start maturin: the shell's `PATH` was given `E:/...`, whose colon
split the entry, so `maturin: command not found` (exit 127) before any build; the same command with `/e/...` is the
one W1 run above. (2) The mutation copy left out `docs/` (amendment 1). (3) `docs/python.md` also had three sentences
that said there is no extension or wheel; they were corrected beside the new section (the same owned file).

**Not run.** The test on Python 3.9 or any version but 3.14.11 (the wheel's floor 3.9 is untested); Linux and macOS;
`baseline_hashes` (no shared solver file touched); `--lib` tests (the crate has no Rust test).

Size (actual): done; 0; 3; 0; 100000. Three heavy builds: the CLI (10 min), the wheel (6 min), `docs_site` (rcfd-cli
tests); the mutation builds were incremental.

**Decision by the registered rule: done.** W1 to W3 hold, C1 and C2 hold in the registered run with no amendment
(amendment 1 concerns only the copy of the mutations), L2 and L3 hold, D1 holds and M1 is caught.

## Open questions for the maintainer

1. A CI job that builds the wheel and runs the cavity test (it edits `.github/workflows`). Options: (a) a follow-up
   item (F-1209 proposed) with a Windows and a Linux job; (b) local only. Recommended: (a); without it the committed
   mutation cannot be told from a missing environment, and nothing checks the wheel on Linux.
2. Scope: F-083's title also names a mirror of the settings tree and the commands, which its acceptance does not ask.
   Options: (a) F-083 done by its acceptance, the rest as the follow-up F-1210 proposed; (b) F-083 stays partial until
   that is done. Recommended: (a), the acceptance is met as written.

## For the lead: roadmap entries

> Status: done.

> Note: ADR 1171, 2026-12-16, done: python/rcfd-py, a PyO3 0.30 extension of rcfd-api outside the root workspace (rule 5 v7), builds the abi3 wheel rcfd_py-0.1.0-cp39-abi3-win_amd64.whl that installs and imports in a fresh Python 3.14 environment; its test runs the Re = 100 cavity in-process with ux, uy, uz, p and U as float64 numpy arrays equal bit for bit to the CLI's solution.vtu, and u on the vertical centreline within 0.00316 of Ghia (1982) Table I (limit 0.02); cargo deny licenses, bans and sources pass, 3 of 3 mutations caught.

> Follow-up: "CI job that builds the rcfd_py wheel and runs its cavity test", deps F-083, acceptance: Every limit not stated here is registered in the ADR before the run. A job of .github/workflows builds the rcfd_py wheel with maturin on Windows and on Linux, installs it in a fresh environment of one Python version per platform, and runs python/rcfd-py/tests/test_cavity.py with a release rcfd; both rows of ADR 1171 (C1 bit for bit, C2 within 0.02 of Ghia 1982 Table I) pass on both platforms in one dispatched run, and the committed mutation patch of that test fails there.

> Follow-up: "rcfd_py: commands beyond run (check, the case's reports and monitors) and a typed mirror of the settings tree", deps F-083, acceptance: Every limit not stated here is registered in the ADR before the run. rcfd_py gives check diagnostics equal to `rcfd check --json` for the case files of example-projects/quick-start/cases, the report values and monitors of a run equal bit for bit to the CLI's monitors.json of the same case, and attribute access to every settings section of the schema whose values equal Case.get of the same dotted path for those cases.

The same entries are in `docs/roadmap/proposals/1171-F-083.json`.

## Amendment 2 (2026-12-16): the committed patch kept as a record; a run on Python 3.9

Written at the controller's review of f7e44ac01 and committed before the run it registers.

**The patch is renamed.** `scripts/push_main.py` takes every file of a merge whose name ends in `.mutation.patch`
(`patch_paths`, line 403), applies it and requires its `# expect-fail:` command to fail (`verify_patch`, line 730). The
command of this item's patch also fails when no environment with maturin, numpy and `RCFD_BIN` is active, so the push
script would count a missing environment as a caught mutation (addendum 1). The patch is therefore renamed, its content
unchanged, from `python/rcfd-py/tests/test_cavity.mutation.patch` to
`python/rcfd-py/tests/test_cavity.mutation-record.patch`, a name the push script does not pick up; neither script nor
its tests are edited. Rule 16's committed patch is kept as a record that is run by hand: from the repository root, in a
virtual environment (Python 3.14 here) with maturin and numpy installed and active, `RCFD_BIN` set to a release `rcfd`
and `CARGO_TARGET_DIR` set: `git apply python/rcfd-py/tests/test_cavity.mutation-record.patch`, then the command of
its first line, `python -m pip install --no-build-isolation --force-reinstall --no-deps ./python/rcfd-py && python -I
-m unittest discover -s python/rcfd-py/tests -p test_cavity.py`, which must fail in
`test_c1_fields_are_float64_arrays_equal_to_the_cli`, then `git apply -R` of the same file. The run of M1 recorded in
addendum 1 (corrected run) is that run. The CI follow-up proposed in addendum 1 is where it would run automatically.

**A run on Python 3.9.** The floor `abi3-py39` (D3) was untested. Python 3.9.13 is on the machine (`py -3.9`, the
Microsoft Store install). Registered here, each run once, with the same limits as the rows of the same name and the
same command forms:

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| W2-39 | `py -3.9 -m venv S/venv-test39` (fresh); `pip install numpy`; `pip install S/dist/rcfd_py-0.1.0-cp39-abi3-win_amd64.whl`, the wheel of W1, sha256 `1dd914347def0d9e78aa97f8e894f0d0dd0e701a147436b450cd46ae0f4fbef6` (checked before the install) | exit 0 | F-083 acceptance; D3 | holds (abi3, cp39 tag) | exact | code verification |
| W3-39 | `S/venv-test39/Scripts/python.exe -I -c "import rcfd_py"` | exit 0 | the brief | holds | exact | code verification |
| C1-39 | the test of C1, once, as in the registered run but with `S/venv-test39/Scripts/python.exe` | as C1 | as C1 | holds | exact | code verification |
| C2-39 | the test of C2, in the same run | <= 0.02 | as C2 | 0.00316 (the solver is the same compiled code) | 6.3 | validation |

C1-39 and C2-39 are the one run of `python -I -m unittest discover -s python/rcfd-py/tests -p test_cavity.py -v`, with
`RCFD_BIN=S/target/release/rcfd.exe`, `TMP` and `TEMP` `S/tmp`. A miss is recorded as a miss, and the floor sentence
of `docs/python.md` then says so. These rows do not enter the decision rule; addendum 1's decision stands.

## Addendum 2: results of amendment 2 (2026-12-16)

The patch was renamed in 54dbc55d4 (with amendment 2), its content unchanged. The run on Python 3.9.13 (numpy 2.0.2,
the last numpy for 3.9), each row once, with the wheel of W1 (sha256 `1dd914347def0d9e78aa97f8e894f0d0dd0e701a147436b450cd46ae0f4fbef6`, checked before the install):

| Id | Limit | Measured | Met |
|---|---|---|---|
| W2-39 | exit 0 | `pip install numpy` exit 0; the wheel "Successfully installed rcfd-py-0.1.0", exit 0 | met |
| W3-39 | exit 0 | `python -I -c "import rcfd_py"` exit 0 | met |
| C1-39 | as C1 | 121 steps, CLI exit 0; `ux`, `uy`, `uz`, `p`, `U` equal to the CLI bit for bit; the one-ulp control differs | met |
| C2-39 | <= 0.02 | 0.00316 at y = 0.9531 | met |

So the abi3 floor is tested: the one wheel installs, imports and passes the cavity test on Python 3.9.13 and 3.14.11,
on Windows. `docs/python.md` says so (9d3fe3c79). `docs_site` was run again on 9d3fe3c79, the last change to that
page: 2 passed, 0 failed (the first run, F2, was on f4c29a712). The three sentences corrected beside the new section
of `docs/python.md` (deviation 3 of addendum 1) are on the topic page of this item's subject, which rule 9 lets this
work update. The decision of addendum 1 (done) is unchanged; these rows were outside the decision rule. For the lead:
the proposal file and the quoted note of addendum 1 are unchanged; the note's "Python 3.14" may be read as "Python 3.9
and 3.14".
