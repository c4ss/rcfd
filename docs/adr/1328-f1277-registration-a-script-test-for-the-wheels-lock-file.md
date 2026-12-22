# ADR 1328: F-1277 registration: a script test that finds a stale lock file of the Python wheel

Status: **REGISTERED 2026-12-22, written before any code of F-1277 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers [the brief](briefs/f1277-wheel-lock.md) `docs/adr/briefs/f1277-wheel-lock.md` and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1277-wheel-lock`, base ba80a1a12 (`f1215-python-wheel-ci`).
Scratch folder `E:/projects/cfd/w49i-work/f1277-wheel-lock-scratch`.

Size (agent): done; 0; 0; 0; 30000

## What was read

AGENTS.md and the rules, whole; [ADR 1324](1324-f1215-registration-ci-job-for-the-python-wheel.md), Addendum 1; `python/rcfd-py/Cargo.toml`, the root's `Cargo.toml`, the job `scripts` of `ci.yml`. Before this text the dependency tables of the manifests were printed beside the lock file's lists, at the base: they agree, except that
`cudarc`, optional in `rcfd-gpu`, is not in the lock file. No published source is needed.

## Design

`python/rcfd-py` lies outside the root workspace with a lock file of its own, so a dependency added to a workspace crate does not reach it, and only the wheel's own build with `--locked`, started by hand, finds that (ADR 1324 Addendum 1). `scripts/test_wheel_lock_f1277.py` reads both with `tomllib` and calls no cargo. From the wheel's manifest
it follows the `path` dependencies, `workspace = true` resolved in the root's `[workspace.dependencies]`. For each crate so reached:

- D1. the lock file holds it, without a source, in the version of its manifest;
- D2. the names in its `dependencies` list are those of its `[dependencies]` and `[build-dependencies]`, those under `[target.*]` included, a renamed one by its `package`. An optional one may be there or not (its feature decides); a development dependency is not counted, as cargo locks none for a path dependency outside the workspace;
- D3. the version locked for a crate from the registry satisfies the requirement, for the forms the manifests use (`1`, `0.30`, `=0.9.1`: Cargo's caret and exact rules). Another form is a fault that says it is not read.

D2 asks for equality, not only that nothing is missing: a list with a name too many also stops `--locked`. Every fault names the crate and the dependency. The job `scripts` finds the file by its name; no workflow is changed.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| T1 | the test against the tree of d1659c0e4 | fails, its one fault `rcfd-io` without `miniz_oxide` | acceptance | as stated | exact | code verification |
| T2 | the test at the head of this branch | passes | acceptance | passes | exact | code verification |
| T3 | trees written by the test: a missing, a surplus, a renamed, an optional, a target and a development dependency; a crate not in the lock file; another crate version; a requirement not met; a form not read | the exact faults | D1 to D3 | as stated | exact | code verification |
| T4 | time of the file, start of Python included | at most 1 s | the lead's message | 0.2 s | 5 | code verification |
| M1 | committed `scripts/test_wheel_lock_f1277.mutation.patch`: the line `miniz_oxide 0.9.1` under `rcfd-io` taken out of the lock file, the fault of main | the test fails | rule 16 | fails | exact | code verification |
| M2, M3 | scratch: target dependencies not read; equality made "nothing missing" | T3 fails | rule 16 | fails | exact | code verification |
| L | `process_report.py --check`; the patch applies | only `docs/adr/index.md` not current; applies | rules 7, 16 | as stated | exact | code verification |

## Decision rule

Done if every row is met; a missed row makes the item partial.

## Not covered

Whether the lock file is current in what lies below the registry crates, which only cargo can say; the workflow of F-1215 does. Activated optional dependencies are not derived from features.

## Addendum 1: results (2026-12-22)

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| T1 | fails on d1659c0e4 with one fault | `rcfd-io: miniz_oxide is missing`, no other | yes |
| T2 | passes at the head | 3 of 3 tests | yes |
| T3 | the exact faults | all as stated, first run | yes |
| T4 | at most 1 s | 0.31, 0.34 and 0.31 s on the loaded machine | yes |
| M1 (committed) | the test fails | fails, naming `rcfd-io` and `miniz_oxide` | yes |
| M2, M3 | T3 fails | `test_names` fails on both | yes |
| L | only the index not current; the patch applies | as stated | yes |

Beside the registered checks: with the manifests of 380270465 (`lead-land9-1222`, batches 9 and 10) and this branch's lock file the test passes too, so that merge needs no change of the lock file. No hosted run: `python -m unittest discover -s scripts -p "test_wheel_lock*.py"`, the job's command with a narrower pattern,
finds and passes the file here. The job is red when it fails, as for every script test; it needs Python 3.11 or later (`tomllib`), and the job takes the newest 3.x.

Deviations: none. Size (actual) below.

Size (actual): done; 0; 0; 0; 30000

Decision by the registered rule: **done**.

Open questions for the maintainer: none.

### For the lead: roadmap entries

F-1277 is not in the roadmap yet; `roadmap_proposals.py check` accepts the proposal only once it is entered. The item as proposed: phase 7, deps F-1215.

> Title: A script test finds a stale lock file of the Python wheel

> Acceptance: Every limit not stated here is registered in the ADR before the run. A script test in scripts/, which ci.yml's job scripts finds by its name, compares python/rcfd-py/Cargo.lock with the manifests it is made from, without cargo: for the wheel's crate and every workspace crate it reaches, the names of the normal and build dependencies in Cargo.toml are those the lock file lists (an optional one may be absent), the crate's version is the locked one, and the locked version of a registry crate meets the requirement. It fails on d1659c0e4 naming rcfd-io's miniz_oxide, passes with the lock file of F-1215, takes at most a second, and a committed mutation is caught.

> status: done

> ADR 1328, 2026-12-22, done: scripts/test_wheel_lock_f1277.py compares python/rcfd-py/Cargo.lock with the manifests of the wheel's crate and of the workspace crates it reaches (names of the normal and build dependencies, crate versions, version requirements) and calls no cargo; on d1659c0e4 its one fault is rcfd-io without miniz_oxide, with F-1215's lock file it passes, in about 0.3 s; three of three mutations caught. What lies below the registry crates only cargo checks (F-1215's workflow).

The status and the note are in `docs/roadmap/proposals/1328-F-1277.json`.
