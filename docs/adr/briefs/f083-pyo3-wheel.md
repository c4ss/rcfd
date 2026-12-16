# Brief: F-083, the PyO3 extension, its wheel and the cavity test (the whole acceptance)

Branch: f083-pyo3-wheel
Items: F-083
ADR: 1171
Rules version: 7
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): done; 0; 0; 0; 26252

The rules are `docs/process/agent-rules.md`, version 7, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f083-pyo3-wheel`, on the branch `f083-pyo3-wheel`, which the controller made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f083-pyo3-wheel-scratch`.

## Goal

The controller starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f083-pyo3-wheel.md (F-083, ADR 1171) is carried out on the branch f083-pyo3-wheel, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f083-pyo3-wheel, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 7), ADR 1170 and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1171 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the registered run is the one local run the brief describes, in release, shown with its output, together with `cargo deny check` of the new crate's graph, fmt and clippy of the new crate, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed, nothing is merged, `git diff --stat <the brief's commit>..HEAD` lists only the files the brief's list of owned files names, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1170-f083-record-python-bindings-scoping.md 10213

Also, as needed: the entry of F-083 in `docs/roadmap.json` (read with a script, never the whole file), ADR 0034 D5,
`docs/python.md`, `python/rcfd/` and `python/tests/test_rcfd.py`, `crates/rcfd-api/src/sim.rs` (`Simulation::new`,
`run`, `field`), `crates/rcfd-api/src/case.rs` and `case_text.rs` (loading a case and setting dotted keys),
`example-projects/quick-start/cases/cavity-re100.toml`, `cases/cavity/case.json` and `cases/cavity/reference/`,
`docs/tutorials/cavity.md`, `deny.toml`. PyO3 and rust-numpy are read from their own published crate documentation
(docs.rs), which describes a library, not a solver; no CFD vendor material.

## What the controller decided (2026-12-16)

The lead started a controller for F-083 on 2026-12-16 ("spin up subagent controllers for the 'swarms within themselves'
tickets", the maintainer's words to the lead that day). This part is the whole acceptance:

The item's acceptance, in full: pip-installable wheel; Python test reproduces cavity and reads fields as numpy arrays.

The maintainer answered ADR 1170 on 2026-12-16 (its addendum "Answers of the maintainer"): "`rcfd-py` 1(a) and 2.
install a newer python". So the crate `python/rcfd-py/`, outside the root workspace, may depend on pyo3 0.30 and numpy
0.30 and the crates they pull in, with `unsafe_code = "forbid"` kept (rule 5, version 7), and the build and test use
Python 3.14.11 (`py -3.14`, installed by the lead; the default `python` is still 3.9.13 and is not used). Cite that
answer as the maintainer's, from ADR 1170, not as your own decision.

## Task

One registration, `docs/adr/1171-f083-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**, clause by clause, each with its test (file and name), its limit fixed in advance
   with its source (rule 15) and the case it runs on:
   - the wheel: `maturin build --release` in a virtual environment under your scratch folder gives one wheel;
     `pip install` of that wheel into a second, fresh virtual environment succeeds; `python -I -c "import <module>"`
     there succeeds. Both environments are made with `py -3.14 -m venv` under your scratch folder; numpy and maturin
     are installed into them only. Nothing is installed into the user's Python.
   - the cavity: a Python test file under `python/rcfd-py/tests/` loads
     `example-projects/quick-start/cases/cavity-re100.toml` through the extension, runs it in-process, and reads the
     velocity components and the pressure as `numpy.ndarray` of dtype float64 with one value per cell. Register two
     rows: (i) code verification, the arrays equal bit for bit the values `rcfd_api::sim::Simulation::field` gives for
     the same case in the same process or a Rust test of the new crate, or the CLI's run of the same file read in
     full precision (say which and why, from the code read); (ii) validation, u on the vertical centreline against
     Ghia et al. (1982) Table I, Re = 100, from `cases/cavity/reference/ghia1982_u_centerline.csv`, limit 2 percent of lid speed
     (the tolerance of `cases/cavity/case.json`, F-028), with your estimate and margin from what the repository already
     records for this case (`docs/tutorials/cavity.md`, existing tests); a miss is a recorded miss.
   - the defaults: `git diff --stat <brief commit>..HEAD` touches no file under `crates/`, neither the root `Cargo.toml`
     nor `Cargo.lock`, no golden and no hash table; hence `baseline_hashes` and the gate are unchanged by construction.
     Register that diff as the check.
   - `cargo deny check licenses bans sources` (the command of the `deny` job of `.github/workflows/ci.yml`) with the
     repository's `deny.toml` on the new crate's manifest passes, and `cargo deny check advisories` there names no
     advisory that the same command on the root workspace at your base does not (ADR 1170: three serde_json advisories
     on main at 5e699d995); the crates it adds are
     listed (ADR 1170 lists the probe's 20; numpy 0.27 is not used, its pyo3 has two advisories).
   - negative controls and mutations (rule 16): at least one that swaps or truncates a returned field and must fail
     row (i), committed as `python/rcfd-py/tests/test_cavity.mutation.patch` with `# expect-fail:` naming the command
     that runs the Python test.
2. **Write the crate and the test.** `python/rcfd-py/` with its own `[workspace]` table, `publish = false`, the
   workspace's licence, `[lints.rust] unsafe_code = "forbid"`, a `Cargo.lock` seeded by copying the root `Cargo.lock`
   (so every shared crate keeps its version), `pyproject.toml` with maturin as the build backend, built as abi3.
   The registration states the abi3 floor: keep `abi3-py39` (the probe's floor) as the lowest pyo3 0.30 supports, and
   state that only 3.14 is tested and the wheel is untested below 3.14; if you also run the test on 3.9 (the machine's
   default `python`, in its own venv), say so and the floor is tested there too. The Python module exposes only what the acceptance needs: load a case from a path or text, set dotted
   settings with the schema's validation, run to the end or for a number of steps, list field names, read a field as
   an array (cell vectors as an (n, 3) array), cell centres as an (n, 3) array. Reuse `rcfd-api`; write no solver code.
   No `unsafe` in the crate. Name the module so it does not collide with the existing pure-Python package `rcfd`.
3. **Local runs only.** Release, one at a time, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` under your scratch folder.
   Before any build check the free commit memory (`powershell -NoProfile -c "(Get-CimInstance
   Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and look again. cargo-deny is not on
   PATH: install it with `cargo install --locked cargo-deny --root <scratch>/tools` or use the controller's build at
   `E:/projects/cfd/w49i-work/ctl-f083-python-bindings-scratch/tools/bin/cargo-deny.exe`. If a wheel cannot be built
   without installing a toolchain or a system library, stop and report.
4. **The registered run is local** (no existing crate changes, so there is no hosted gate): build the wheel, install it
   in a fresh environment, run the Python test once, record its output in the addendum. Then `cargo fmt
   --manifest-path python/rcfd-py/Cargo.toml --check` and `cargo clippy --manifest-path python/rcfd-py/Cargo.toml
   --all-targets -- -D warnings`.

Decision rule to register: done if the wheel installs and imports, both cavity rows hold in the registered run with no
amendment, both `cargo deny` rows hold, the defaults diff is empty outside the owned files and the mutation is caught;
partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope; a CI job that builds the
wheel and runs the test on GitHub (proposed as a follow-up item, not done here).

Files you own: `python/rcfd-py/` (new: `Cargo.toml`, `Cargo.lock`, `pyproject.toml`, `src/`, `tests/` with the test
and its mutation patch, a short README only if maturin needs one), ADR 1171, `docs/roadmap/proposals/1171-F-083.json`,
a new section of `docs/python.md` on the extension. Existing tests, goldens, hash tables, the root `Cargo.toml` and
`Cargo.lock`, `python/rcfd/` and `python/tests/` are not edited. If your part cannot be done without another file, stop
at that point and report the lines you need. Never end a cargo process you did not start.

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: algorithms
and reference values only from published sources that were read and that a page of the repository records with their
citation; nothing from memory (rule 4); vendor documentation is never a source. Delete nothing outside your worktree and
your scratch folder.

The controller and the lead merge nothing on your behalf until the report is read. Do not merge, do not push. Commit
messages are plain: no agent marker, no trailers. Rule 9: you do not edit `docs/roadmap.json`, `docs/milestones.json`
or a generated page; you write your roadmap entries as quoted paragraphs and as the proposal file
`docs/roadmap/proposals/1171-F-083.json`, checked with `python scripts/roadmap_proposals.py check --start 1209` (new
item numbers start at F-1209; the lead renumbers at the merge). Check every link of your ADR against the file it names
before you commit: an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the local run's output against what was
registered; the crates added and the `cargo deny check` result; mutations or negative controls; deviations; what was
not run; every shared file changed (expected: none); what F-083 still lacks; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
