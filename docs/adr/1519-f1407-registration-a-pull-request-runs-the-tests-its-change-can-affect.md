# ADR 1519: F-1407 registration: a pull request runs the tests its change can affect

Status: **REGISTERED 2026-12-24, written before any code of F-1407 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1407-applicable-checks.md` ([the brief](briefs/f1407-applicable-checks.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1407-applicable-checks`, base 9f37887a8
(`f1405-mutation-selection`). It changes rule 1 of `scripts/select_tests.py`
([ADR 1133](1133-f1186-registration-the-selector-script-and-its-replay-over-mains-history.md)) and the jobs of `ci.yml`.

Size (agent): done; 0; 0; 1; 16039

## Design

**D1, the selector's rule 1.** The select-everything list keeps `rust-toolchain`, `rust-toolchain.toml`, `.cargo/` and every
`Cargo.toml`. A file under `.github/` and the eight gate scripts are placed as any file of `scripts/` is: the readers of rule 3. A file
that drives the test run (`DRIVERS`: those eight scripts, `scripts/pr_check.py`, and the workflows `gate*.yml`, `pr-check.yml` and
`mutations-weekly.yml`) also selects the smoke list: the unit tests of rcfd-core, `rcfd-particles/breakup_momentum_f323`,
`rcfd-turb/sst_true_seams_f1252` and `rcfd-cli/docs_site`, the quickest kinds of test on record; `baseline_hashes` comes with every
list. For the same files `pr_check.py` adds one mutation patch, that of `breakup_momentum_f323` (2 s on record). So a changed
driver still builds, runs, counts, catches a fault and reports. This part edits existing tests on main (`test_select_tests.py`
lines 136, 137 and 141; `test_select_tests_f1219.py` lines 144, 145, 147 and 152) and is committed only on the maintainer's word.

**D2, `Cargo.lock`.** The file names every package with its dependencies. Both versions are read. A package entry that is new, gone or
changed is touched; the crates of the workspace that reach a touched entry, in the old or the new graph, are selected with all their
binaries. Everything is selected when a version cannot be read, holds an entry the reader does not know, or changes outside its
packages (its format version). The graph of the lock file holds the dependencies of all systems and of tests, so it can only
select more than cargo builds.

**D3, `ci.yml`.** On a pull request each of the jobs `clippy`, `unit-tests`, `min-toolchain` and `studio-web` first asks
`scripts/ci_scope.py` whether the change concerns it; if not, its other steps are skipped and the job is green. It runs when:
- the event is not a pull request, the script fails or prints nothing, or the selector selects everything;
- the job's own text in ci.yml changed, or what stands above the jobs (comments apart), or `ci_scope.py` itself;
- Rust jobs: a Rust source, a file under a crate's `src/`, a Cargo or toolchain file or a lint setting changed, or a file was
  deleted that a Rust source reads. `unit-tests` also when the selector selects a library or binary target;
- `studio-web`: a file of `apps/studio-web/`, a source, manifest or directly read file of a crate the packaged engine is built from, the
  lock file for one of these crates, or a file that a Studio test reads.

Why steps and not the job's `if:`: a job skipped by `if:` "will report its status as "Success"" (GitHub Docs, "Using conditions to
control job execution"), so a plan job that fails or is cancelled could turn required checks green that never ran. And the
condition "is evaluated before `jobs.<job_id>.strategy.matrix` is applied" (GitHub Docs, "Workflow syntax", `jobs.<job_id>.if`), so
a skipped matrix job would not report as "unit tests, ubuntu-24.04 ...", which is required. The price is one runner for about a minute.

## Checks (rule 14)

New tests in `scripts/test_ci_scope_f1407.py` and, with D1, `scripts/test_select_tests_f1407.py`; they run in the self-test job. The
replay reads git objects and starts no test.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R0 | the first commit after the base holds the brief and this file alone | as stated | rule 1 | as stated | exact | code verification |
| A1 | each driver selects the smoke list and its patch; another file of `.github/` neither; a toolchain file, `.cargo/`, a `Cargo.toml` everything | as stated | the brief, (1) | as stated | exact | code verification |
| A2 | the smoke list and its patch exist in the checkout, and the patch names one of the list | as stated | the brief, (1) | as stated | exact | code verification |
| L1 | lock files of a fixture: a changed version, a new package, a removed one; a package of another crate | the crates that reach it and no other | the brief, (2) | as stated | exact | code verification |
| L2 | an unreadable version, an unknown entry, a changed format version | everything | the brief, (2) | as stated | exact | code verification |
| S1 | the scope of each job for one file of each kind in the design | as stated | the brief, (3) | as stated | exact | code verification |
| S2 | a push, a fault, no output | every job runs | the brief, (3) and (4) | as stated | exact | code verification |
| S3 | the text of ci.yml: in the four jobs each step after the scope step carries the condition; no job has an `if:`; the names of the seven required checks are unchanged | as stated | the brief, (3) | as stated | exact | code verification |
| P1 | the past failures: each test that a red gate on record attributes to a merge, and each job of ci.yml that turned red on main, over the last 300 merges, that the old rule selects | selected by the new rule, or named with the reason | the brief | all | exact | code verification |
| P2 | jobs and job hours of the last 300 merges, old and new | reported | the brief | less than half | none (reported) | solution verification |
| P3 | what a change of rcfd-api or rcfd-linalg selects, with options | reported | the brief | about 1 000 to 1 700 binaries | none (reported) | solution verification |
| Q1 | `git apply --check` of every tracked patch; `process_report.py --check` | none refused; no failure | rules 7, 16 | pass | exact | code verification |

Mutations: X1, committed: `ci_scope.py` answers false on a fault (S2). X2, committed: the lock reader takes the new graph alone, so
that a removed package touches nothing (L1). X3, committed with D1: the smoke list is empty (A1).

## Decision rule

Done if every row is met. Partial if D1 waits for the maintainer or a row is missed with its cause named. Todo if P1 finds a failure
that the new rule loses and the design cannot keep it.

## Amendment 1 (2026-12-24, before any test run): three points of the design

Found while the code was written and in a first, reported replay of 300 merges.

- D2: the old graph of the lock file is not walked. A package that is gone has changed the entry of each package that named it, so the
  new graph finds the same crates. Mutation X2 is therefore: only the crates that name a changed package themselves are taken (L1).
- D3, `unit-tests`: a library selected only because a source names a folder the file lies in does not start the job. The word
  "docs" in `crates/rcfd-api/src/ui.rs`, the name of a kind of link, did so for 189 of the 300 merges. `pr-check.yml` still runs that library.
- D3, `studio-web`: a Studio test counts when it names the file. Of folders count `cases/` and `example-projects/`, which the tests copy
  whole. The words "docs" and "crates" as parts of a path had started the job for all 300 merges.
