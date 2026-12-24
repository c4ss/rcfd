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

## Addendum 1: results (2026-12-24)

D1 is in: the maintainer answered on 2026-12-24 "yes, edit both selector tests" (item 79, passed on by the lead). Changed are
`scripts/test_select_tests.py` lines 136, 137 and 141 and `scripts/test_select_tests_f1219.py` lines 144, 145, 147 and 152, as
listed there and nowhere else. The table's measured rows come from reading git objects and logs; no test ran on this machine.
A1, A2, L1, L2, S1, S2, S3 and the three mutations run in the pull request's own checks, which must be green before it merges.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R0 | as stated | the first commit holds the two files alone | yes |
| P1, gates | selected, or named with the reason | 33 pairs of a red gate's test and a merge (ledger, and the list of ADR 1133): the old rule selects 20, the new one the same 20 | yes |
| P1, ci.yml | selected, or named with the reason | from 5 to 23 December 10 jobs turned from green to red on main: 8 would have run, 2 not (below) | yes |
| P2 | reported | below | - |
| P3 | reported | below | - |
| Q1 | none refused; no failure | none refused; 0 failures | yes |

**The two that would not have run.** Studio on Windows, commits 8c35a729f (run 51134240160) and c91b451a4 (run 51173444987). Both
failed one test, `responsiveness.spec.ts:260`, on its time limits (tasks over 100 ms, frames over 150 ms). Both changed only roadmap
files, the changelog, pages under `docs/` and `scripts/roadmap_progress.py`. That the runner's speed is the cause is inferred from
this; neither commit was run again.

**The 13 pairs that neither rule selects.** `sa_beam_opt_ins_default_f672_bits` on 11 merges of the gate of 2026-12-01, and
`feature_registry_f1112` and `feature_registry_f1113` on 9d28cde34d (gate of 2026-12-06). They are misses of the selector as it was
before this item and are outside P1's limit; their cause was not looked for here.

**P2.** The 300 merges end on 23 December at 21:28 UTC and begin on 5 December. Hours are estimates: median job times of
main's runs (Studio 26.6 and 30.8 min, unit tests 6.3, clippy 1.6, Rust 1.90 1.4), one minute for a job that skips its steps, and for the
tests the seconds of the gate of 2026-12-21 with an assumed build time for each shard. Mutation jobs are not counted.

| 300 merges, as pull requests | Old | New |
| --- | --- | --- |
| merges that select every test | 24 | 4 |
| test job hours | 393 | 292 |
| ci.yml jobs that do their work (of the four kinds, five jobs) | 1 500 | 484 |
| their job hours | 333 | 126 |
| job hours together | 726 | 418 |

The four that still select everything: three changed a crate's `Cargo.toml`, one `THIRD_PARTY_LICENSES.md`, which no test found reads.
Four merges changed `Cargo.lock`; they select the dependents of 1, 5, 7 and 19 crates.

**P3.** One file of each crate, at the base of this branch:

| Crate | Binaries | Run time of the tests | Job hours |
| --- | --- | --- | --- |
| rcfd-core | 1 741 | 728 min | 7.7 |
| rcfd-linalg | 1 637 | 692 min | 7.3 |
| rcfd-fem | 1 275 | 332 min | 4.0 |
| rcfd-fv | 1 129 | 618 min | 5.4 |
| rcfd-api | 740 | 243 min | 2.3 |
| rcfd-mcp | 129 | 19 min | 0.3 |

rcfd-api's own 517 binaries take 217 min, and 10 of them take 113: `pressure_interp_f246` 27, `wall_motion` 17, `fan_sector` 13,
`rotating_mesh_study` 11, `validation_blasius_plate` 9, `transient_sources` 9, `solved_rotation_f1066` 8, `naca0012_sst_f043` 7,
`validation_cavity_ghia` 6, `seam_flux_w33a` 5. Options, none taken:

1. Leave it. The checks are complete; a change of rcfd-core or rcfd-linalg costs 7 to 8 job hours.
2. For a change in a crate that the slow tests only depend on, leave the slowest binaries (a named list) to the daily gate. This saves
   the most, and a fault that only such a test finds then reaches main and shows up to a day later. This is the maintainer's decision.
3. Make the ten slowest tests cheaper, one item each. Nothing is lost, but it is work on the tests themselves.

Recommended: 1 now, and 3 for the first two or three.

Actual size: done; 0; 0; 1; 16039. Decision by the rule: done when the pull request's checks have run green; until then the
rows A1 to S3 are open.

### For the lead: roadmap entries

> F-1407, status done. ADR 1519, 2026-12-24, done: a pull request runs the tests its change can affect. Workflow files and gate scripts select their readers and four quick binaries, Cargo.lock the crates that reach a changed package, and four kinds of jobs of ci.yml skip their steps when the change does not concern them; pushes and gates run everything. Over 300 merges: 24 select everything before, 4 now; about 726 job hours before, 418 now (estimate).

## Addendum 2 (2026-12-24): the 13 pairs that neither rule selects are not misses

Addendum 1 calls them "misses of the selector as it was before this item" and says that their cause was not looked for. That was
wrong; this is the cause. The ledger's `escaped=` names every merge before the red gate that touched the test's crate and left the test
out of its own run. It is a list of suspects, not of culprits. The changes that broke the tests are known, and the selector of
today selects the tests on both merges, and so did the rule before this item:

| Red test | What broke it | Merge | Selected there |
| --- | --- | --- | --- |
| `sa_beam_opt_ins_default_f672_bits` | f622503c5 (F-1038) added a field to a `Debug` text that the test hashes (ADR 1113, and the test's own header) | 33fbf2c9d3 | yes, rcfd-fem is touched |
| `feature_registry_f1112`, `feature_registry_f1113` | 5574d364c (F-1116) added solid cases that are invalid on purpose (ADR 1113) | 9af50ef23 | yes, rcfd-api is touched |

The 11 merges paired with the first test hold decision records, proposals and other tests with their patches; none changes a source of
rcfd-fem. Merge 9d28cde34d, paired with the other two, holds briefs, an index and two process pages. None of these can change the
result of the test it is paired with, so leaving it out is right.

One way to miss the second kind of fault was tried on the tree of today: a new solid case under `tests/` of another crate (rcfd-io,
rcfd-fem, rcfd-mcp), under `cases/` or under `bench/`. Each selects both `feature_registry` tests, because their folder scan is seen.
No item F-1408 is needed for these pairs.

## Addendum 3 (2026-12-24): the first hosted run, and a comment that is out of date

Pull request 75, CI run 51590673318: the self-test job was red, 2 failures in 639 tests. The mutation job reported 16 of 16 caught,
but the patches of `test_select_tests_f1219` and `test_select_tests_f1404` do not count, since those files were red without them too.

- `test_select_tests_f1219.py` line 146: the value approved as item 79 was wrong. The range from `pin` also holds a change of
  `crates/z/src/lib.rs`, so the three tests of that crate are selected. The maintainer approved the right value the same day (item 81).
- `test_select_tests_f1404.py`, new with F-1404: it asked for the page's full path in `erosion_presets_f254.rs`, which names folder
  and file apart. The selection was right; the check now takes both forms.

In `test_select_tests_f1219.py` the comment "a fault while the diff is read leaves the file on the select-everything list" is out of
date: a workflow file is no longer on that list, and after such a fault it is placed by its readers. The comment is not part of the
approval and stays as it is.
