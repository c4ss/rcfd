# ADR 1324: F-1215 registration: a CI job that builds the rcfd_py wheel and runs its cavity test on Windows and Linux

Status: **REGISTERED 2026-12-22, written before any code of F-1215 and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. There is no brief file: the lead gave the task
by message. It follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch
`f1215-python-wheel-ci`, base d1659c0e4, scratch folder `E:/projects/cfd/w49i-work/f1215-python-wheel-ci-scratch`.

Size (agent): done; 0; 0; 0; 150000

## The acceptance (F-1215, `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. A job of .github/workflows builds the rcfd_py wheel with maturin on Windows and on Linux, installs it in a fresh environment of one Python version per platform, and runs python/rcfd-py/tests/test_cavity.py with a release rcfd; both rows of ADR 1171 (C1 bit for bit, C2 within 0.02 of Ghia 1982 Table I) pass on both platforms in one dispatched run, and the committed mutation patch of that test fails there.

Clauses: (a1) the job builds the wheel with maturin on both platforms; (a2) a fresh environment, one Python version per platform;
(a3) the test with a release `rcfd`; (a4) C1 and C2 pass on both platforms in one dispatched run; (a5) the committed mutation
patch fails the test there. The task adds: (t1) dispatch only; (t2) actions pinned by commit, `contents: read`, pinned pip
packages, no secrets; (t3) nothing uploaded; (t4) a wheel that is wrong on purpose turns the job red.

## What was read

[ADR 1171](1171-f083-registration-a-pyo3-wheel-and-the-cavity-in-process.md) in full; `python/rcfd-py/`: `pyproject.toml`,
`Cargo.toml`, `tests/test_cavity.py`, `tests/test_cavity.mutation-record.patch`; the workflows `ci.yml` and `gate-weekly.yml` for
the pins and the toolchain; the `actions/python-versions` manifest (Python 3.14.11 exists for Windows and Ubuntu 24.04, x64)
and the PyPI file lists of maturin 1.16.0 and numpy 2.5.5 (binary wheels exist for both platforms). No local build was made.
The wheel has never been built on Linux.

## Design

**D1. The file** `.github/workflows/python-wheel.yml`: `workflow_dispatch` only, one job with a matrix of `windows-latest` and
`ubuntu-24.04`, `fail-fast: false`, `timeout-minutes: 60`. No input, no schedule, no trigger on a push or a pull request.

**D2. The versions**: Rust 1.99.0 (the gate's), Python 3.14.11, maturin 1.16.0, numpy 2.5.5: those of ADR 1171's run. pip installs
binary wheels only (`--only-binary :all:`).

**D3. The steps**: `cargo build --release --locked -p rcfd-cli`; an environment for the build with maturin; `maturin build --release
--locked`; a second, fresh environment with numpy, in which the wheel is installed with `--no-index`, so that it can come from
nowhere else; the import; the test from the repository root as ADR 1171 ran it. A step after it requires `Ran 2 tests` in the
log, since a discovery that finds fewer tests must not pass.

**D4. The mutation**: `git apply` of the committed patch, then the two halves of its `# expect-fail:` line as two commands, in the
build environment. The first (`pip install`) must succeed; the second (the test) must fail and its log must name
`FAIL: test_c1_`. A build that fails is a red job, not a caught mutation.

**D5. No upload and no cache**: no `upload-artifact`, no cache action, no publishing command. The test logs are in the job's log
and summary as text. Without a cache every run compiles everything; that is accepted for a job started by hand.

**D6. How it is started before it is on the default branch.** GitHub lists a workflow for dispatch when its file is on the
default branch or when it has had a run. If the dispatch on `gate/f1215-python-wheel` is refused, one commit there adds a `push`
trigger limited to that branch, with the job skipped for a push; this gives the workflow its first run at no cost. The trigger
is removed before the registered run, which is then a dispatched run of the final file. It is said in the addendum if used.

## Checks

Each row holds on both platforms (suffix -W Windows, -L Linux). "The run" is one dispatched run.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| W1 | a1 | `maturin build` in the run | exit 0 and exactly one wheel, tagged `cp39-abi3`, for `win_amd64` or a `manylinux` tag of `x86_64` | ADR 1171 W1; F-1215 acceptance | holds; the Linux tag was never seen | exact | code verification |
| W2 | a2 | the wheel installed in a fresh environment of Python 3.14.11 that has numpy only | exit 0 | ADR 1171 W2; F-1215 acceptance | holds | exact | code verification |
| W3 | a2 | `python -I -c "import rcfd_py"` there | exit 0, from that environment's folder | ADR 1171 W3 | holds | exact | code verification |
| C1 | a3, a4 | `test_c1_fields_are_float64_arrays_equal_to_the_cli` with the release `rcfd` of the same job | bit for bit; the one-ulp control unequal | ADR 1171 C1; F-1215 acceptance | holds; on Linux both programs are the same source, compiler and platform | exact | code verification |
| C2 | a3, a4 | `test_c2_u_centreline_against_ghia_re100` | <= 0.02 | ADR 1171 C2; Ghia et al. (1982) Table I, Re = 100, via `cases/cavity/reference/ghia1982_u_centerline.csv` | 0.00316 (ADR 1171's result) | 6.3 | validation |
| M1 | a5 | the committed patch in the run (D4) | the build succeeds, the test fails and names C1 | F-1215 acceptance; ADR 1171 M1 | holds; C2 fails too (1.013) | exact | code verification |
| R1 | t4 | a second dispatched run, of a commit on the gate branch only that has the patch applied to `src/lib.rs` | both jobs red, at the test step | the task | holds | exact | code verification |
| S1 | t1, t2, t3 | the final file, parsed as YAML: its triggers, permissions, `uses` lines and pip lines; and the run's artifact list | `workflow_dispatch` alone; `contents: read` alone; every `uses` a 40-digit commit; every package `==`; no `secrets`; 0 artifacts | the task | holds | exact | code verification |

The equality of the Windows and the Linux numbers is not a check: C2's value on each is recorded.

**Cost, estimated**: Windows 25 min, Linux 20 min of runner time per run (ADR 1171 measured 10 min 22 s for `rcfd` and 5 min 53 s for
the wheel on a shared desktop). The measured minutes go in the addendum.

**Decision rule.** Done if W1 to W3, C1, C2 and M1 hold on both platforms in one dispatched run and R1 and S1 hold. Partial if a
row fails on one platform, with the measured number. A run that stops before the test starts because of a fault in the
workflow file is not a measurement: the file is corrected, and every such run is listed. A run in which the test itself
fails is a result and is not repeated to get another.

**Not covered**: other Python versions (ADR 1171 did 3.9.13 on Windows), macOS, ARM, a published wheel, a schedule.
`test_cavity.py` and its patch are not edited. No default of the solver can change: no source file is touched.

## Addendum 1 (2026-12-22): the first dispatched run stopped before the test; the crate's lock file corrected

The temporary trigger of D6 was needed: the dispatch was refused (404, not on the default branch). Commit 62716739a added it,
its push run 51073703024 was skipped (no job ran), and 5c44b82f5 removed it; the file is again that of 35b25a209.

Run 51073823913, dispatched at 5c44b82f5, stopped at W1 on both platforms (Windows after 7 min 7 s, Linux after 3 min 14 s), before any
test: `cannot update the lock file .../python/rcfd-py/Cargo.lock because --locked was passed`. The fault is not in the workflow but
on main: 88eec15c5 (F-014, ADR 1212, 2026-12-16) gave `rcfd-io` the dependency `miniz_oxide = "=0.9.1"` and updated the root's
lock file, not the one of `python/rcfd-py`, which is outside the root workspace. The design stays, `--locked` included. The
correction, committed with this addendum and before the next run, is the one missing line `"miniz_oxide 0.9.1"` under `rcfd-io` in
`python/rcfd-py/Cargo.lock`, written by hand as it stands in the root's file; the package itself was already listed there, so no
crate or version is added. By the decision rule the stopped run is not a measurement.

## Addendum 2 (2026-12-22): the second dispatched run; C1 and C2 pass, the mutation step corrected

Run 51075575059 at 75b8a7fd6: W1, W2, W3, C1 and C2 passed on both platforms (C2 0.00316 on each). The step of M1 then failed on both, in its
first half: the mutated wheel was not built (`FileNotFoundError: 'maturin'`), because maturin's build backend starts the program
`maturin` by name and the build environment was not on the `PATH`. No mutated test ran, so M1 is not measured, and the job was
red as D4 asks: a build that fails is not a catch. The correction, committed with this addendum and before the next run,
puts the folder of the build environment first on the `PATH` in that step only. The acceptance asks for all rows in one run, so the whole
job runs again; the results above stand as recorded and are not replaced.

## Addendum 3: results (2026-12-22)

Run 51078653608, started by `workflow_dispatch` at 1850adda0, green on both platforms
(<https://github.com/c4ss/rcfd/actions/runs/51078653608>). R1 is run 51078751033 at 1a3d3d551, a commit on the gate branch only.

| Id | Limit | Windows (`windows-latest`) | Linux (`ubuntu-24.04`) | Met |
|---|---|---|---|---|
| W1 | one wheel, `cp39-abi3`, the platform's tag | `rcfd_py-0.1.0-cp39-abi3-win_amd64.whl` | `rcfd_py-0.1.0-cp39-abi3-manylinux_2_35_x86_64.whl` | yes |
| W2 | exit 0 | installed, Python 3.14.11, numpy 2.5.5 | the same | yes |
| W3 | exit 0, from the fresh environment | from `venv-test` | from `venv-test` | yes |
| C1 | bit for bit; the control unequal | 121 steps; `ux`, `uy`, `uz`, `p`, `U` all equal; the control differs | the same | yes |
| C2 | <= 0.02 | 0.00316 at y = 0.9531 | 0.00316 at y = 0.9531 | yes |
| M1 | the mutant builds, the test fails and names C1 | built; C1 fails (`ux == U[:, 0]` False), C2 fails (1.01297) | the same | yes |
| R1 | both jobs red at the test step | red at "the cavity test", C1 and C2 fail | the same | yes |
| S1 | see the table of checks | `workflow_dispatch` alone, `contents: read` alone, 3 of 3 actions pinned by commit, maturin and numpy `==`, no `secrets`, 0 artifacts | the same file | yes |

**Cost**: 13 min 25 s on Windows and 5 min 40 s on Linux, side by side: 13.5 min of waiting and about 19 runner minutes per run. Of
these the release `rcfd` and the wheel take about 6 min each on Windows and 2 min 20 s each on Linux; the mutant takes 8 s or
less. All runs of this item, the two stopped ones and R1 included, took about 67 runner minutes.

**Limits of the result.** The Linux wheel is tagged `manylinux_2_35`, so it is for systems with glibc 2.35 or newer; this is a
test object, not a wheel for distribution. The job runs only when somebody starts it, so a change of a crate's dependencies
that leaves `python/rcfd-py/Cargo.lock` behind (Addendum 1) is found at the next start, not when it is made. `cargo deny` was not
run on the corrected lock file; no crate or version was added to it.

**Deviations**: the two corrections of Addenda 1 and 2, each before the run it applies to; the temporary trigger of D6, removed
before the first dispatched run.

**Not run**: any local build, `cargo fmt`, clippy or a Rust test (no Rust source is changed), `docs_site`.

Size (agent), actual: done; 0; 0; 0; about 200000

**Decision by the rule: done.** W1 to W3, C1, C2 and M1 hold on both platforms in one dispatched run; R1 and S1 hold.

## For the lead: roadmap entries

Status proposed: done.

> ADR 1324, 2026-12-22, done: .github/workflows/python-wheel.yml, started by hand only, builds the rcfd_py wheel with maturin 1.16.0 on Windows and Linux, installs it in a fresh Python 3.14.11 environment and runs test_cavity.py with a release rcfd; in the dispatched run 51078653608 C1 holds bit for bit and C2 is 0.00316 (limit 0.02) on both platforms, the committed mutation is caught on both, nothing is uploaded, and a run takes 13.5 minutes (about 19 runner minutes); the stale python/rcfd-py/Cargo.lock it found (miniz_oxide of rcfd-io) is corrected.

## Addendum 4 (2026-12-22): the brief

`scripts/process_report.py --check` asks a registration for its brief. The lead's message is now recorded as
`docs/adr/briefs/f1215-python-wheel-ci.md` ([the brief](briefs/f1215-python-wheel-ci.md)), written after the runs. No check, limit or
result changes.
