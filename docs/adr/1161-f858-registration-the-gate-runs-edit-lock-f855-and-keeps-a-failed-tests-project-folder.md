# ADR 1161: F-858 registration: the gate runs edit_lock_f855 and keeps the project folder of a failed edit-lock test

Status: **REGISTERED 2026-12-16, written before any code of F-858 and before any run of its checks.** What was done
before this text: reading (below) and one run of the unchanged script tests at the base (the baseline of K7). No script,
test, patch or workflow change of this work exists yet, and nothing was built. Results go in addenda at the end; nothing
above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f858-gate-runs-edit-lock-controls.md` ([the brief](briefs/f858-gate-runs-edit-lock-controls.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f858-gate-runs-edit-lock-controls`, at the brief's commit ed40a29f6 (`ed40a29f6991213aa28ef164948ac8b39bf8a90a`), the
base B of this work. Scratch folder `E:/projects/cfd/w49i-work/f858-gate-runs-edit-lock-controls-scratch` (S below).

Size (agent): partial; 1; 0; 1; 70000

## The item

The acceptance of F-858 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The full gate runs rcfd-project edit_lock_f855 with the feature test-hooks in the step that runs edit_lock_f755 (ADR 0681), with its times, log and attribution handled as that file's are, shown by the gate scripts' tests and one dispatched full gate; when a test of edit_lock_f751, edit_lock_f755 or edit_lock_f855 fails in a gate, its project folder (locks, claims, journal) is uploaded as an artifact of the run, shown by a forced failure in a registered trial run that is not a gate of main; a passing gate uploads nothing more and no default output changes.

Clauses: **a1** the hooks step runs `edit_lock_f855` with the feature, beside `edit_lock_f755`; **a2** its times, log and
attribution as `edit_lock_f755`'s; **a3** shown by the gate scripts' tests; **a4** shown by one dispatched full gate;
**a5** a failed test of the three files has its project folder (locks, claims, journal) uploaded with the run; **a6**
shown by a forced failure in a trial run that is not a gate of main; **a7** a passing gate uploads nothing more; **a8**
no default output changes.

## A difference between the brief's goal line and its decision, and which is followed

The brief's goal line and its task 4 name one full gate on GitHub, pushed to `gate/f858-gate-runs-edit-lock-controls`,
as the registered run. Its section "What the lead decided (2026-12-16)" says the hosted runners are saturated, that "a
full gate run on GitHub is registered as not needed, with the reason, and the registered run is local", and "Push
nothing"; rule 11 says do not push. The section and rule 11 are followed: **no push, no dispatch.** Reason: the
section is the lead's decision of the day and is the narrower of the two; a push to the public repository cannot be
undone by this agent. So clauses a4 and a6 (a run on GitHub) are not met by this work and the expected outcome is
partial; the local trial K5 shows what a6 asks on this machine, by the gate's own commands. Listed as open question 1.

## What was read

- The brief, AGENTS.md and the rules (version 6), in full.
- The entries F-858 and F-855 in `docs/roadmap.json` (by a script): F-858's note names ADR 0751 questions 4 and 6.
- [ADR 0681](0681-f761-registration-the-daily-gate-runs-the-feature-gated-edit-lock-controls.md) in full: the hooks step
  (`gate_test.py --no-doc --tsv gate-out/times_hooks.tsv -- -p rcfd-project --features test-hooks --test
  edit_lock_f755`, log `gate-out/test_hooks.log`), the attribution reading both tsv and log files with
  `--feature-binary edit_lock_f755=test-hooks`, the feature isolation step.
- [ADR 0751](0751-f855-registration-the-edit-locks-f2-lockbusy-diagnosed-under-loads.md): "What was read", the readings
  of the gate's artifacts ("The test's project folder is not among the artifacts"), the open questions (4: the gate does
  not run CJ and CC) and "What is not covered"; it records that the runner's project lies in the default temporary
  folder on C:, and that the volume of the project matters to the runs.
- `.github/workflows/gate.yml` at B in full: steps fmt, clippy, feature isolation, tests, hooks, summary, upload logs
  (`gate-out/`, artifact `gate-<os>-<sha><suffix>`), failure attribution, upload attribution; `decide` and `complete`
  download `gate-<os>-*` and read `times.tsv` and `test.log` of each folder.
- `scripts/test_gate_hooks_f761.py` in full: w1 requires the text `--features test-hooks --test edit_lock_f755` in the
  hooks step and `test-hooks` in no step's code but four; w2 requires `--feature-binary edit_lock_f755=test-hooks` in the
  attribution; **w3 requires exactly 12 steps in job `gate`** (PyYAML 6.0.3 is installed here, so w3 runs). An added
  step would fail w3, which is an existing test and is not edited; so this work adds no step.
- `scripts/gate_attribute.py` (`read_failures`: FAILED and TIMEOUT rows of the tsv files, keyed by binary stem),
  `scripts/gate_test.py` (the selection after `--` goes to cargo unchanged; every test executable of the build is listed
  and run, ignored tests are reported as `ignored` rows).
- `crates/rcfd-project/tests/common/mod.rs`: `scratch(name)` makes `<RCFD_PROJECT_SCRATCH or temp_dir>/rcfd-project-<name>-<pid>`,
  removed only at the start of a test, so it is left on disk after the test. The names in the three files all start with
  the file's number: `f751-...` (6 names), `f755-...` (7), `f855-...` (3). `crates/rcfd-project/src/atomic.rs`: the lock and
  the claim are `.rcfd/locks/<fnv64>.lock` and `.claim`; the journal is `.rcfd/edits.jsonl` (`edit_lock_f855.rs`).
  Every part of the folder the acceptance names is under the hidden folder `.rcfd`.
- Baseline at B: `python -m unittest discover -s scripts`: **434 tests, OK, skipped 6** (187 s).

Sources: the repository only (first principles of a CI step order and of a file copy). No algorithm, reference value or
vendor document is used.

## Design

**D1, the hooks step runs both files (a1, a2).** One line of `gate.yml` changes: the hooks command gets
`--test edit_lock_f855` after `--test edit_lock_f755`. Cargo takes several `--test` targets in one invocation; the
build's artifacts are both test binaries, `gate_test.py` lists and runs each test of each, one process per test, into
the same `times_hooks.tsv` and `test_hooks.log` (a2: times and log as `edit_lock_f755`'s). The ignored heavy record
`f2d_...` of `edit_lock_f855` stays ignored (a row `ignored`). Attribution (a2): the attribution line gets
`--feature-binary edit_lock_f855=test-hooks`, so its bisect probe builds with the feature; the attribution already reads
both files. No other line of that step changes.

**D2, the project folders of a failed edit-lock test are kept (a5, a7).** A new script `scripts/gate_keep_edit_lock.py`
(stdlib only): `--tsv FILE...` and `--out DIR`. It reads the failed tests with `gate_attribute.read_failures`; for each
binary among `edit_lock_f751`, `edit_lock_f755`, `edit_lock_f855` with a FAILED or TIMEOUT row it looks for folders named
`rcfd-project-<fNNN>-*` (the number of the file, see "What was read") in each folder a test may have used: the value of
`RCFD_PROJECT_SCRATCH`, `TMP`, `TEMP`, `TMPDIR` and `tempfile.gettempdir()`, each once; and writes them into one zip
file `<out>/edit_lock_folders_<binary>.zip`, every file with its path below the folder named `rcfd-project-...`. A zip
keeps the hidden folder `.rcfd` whatever the upload does with hidden files. Nothing failed in those binaries: the script
writes nothing, creates no folder and prints nothing (a7). An error while reading a folder is printed and skipped; the
script's exit is 0 in every case (it never changes the gate's result). It keeps all folders of the file, not only the
failed test's: a folder name does not name its test, and the file's folders are at most 7.

**D3, where it runs.** No new step (w3). One line in the existing step "summary" (`if: always()`, before "upload logs"):
`python scripts/gate_keep_edit_lock.py --tsv gate-out/times.tsv gate-out/times_hooks.tsv --out gate-out || true`. So the
zip, when there is one, goes up with the logs in the artifact `gate-<os>-<sha><suffix>` (a5: "uploaded as an artifact of
the run"); `decide` and `complete` read only `times.tsv` and `test.log` of each folder and a zip at the top of
`gate-out/` is neither. The environment of the tests is not changed: the runner's project stays in the default
temporary folder, as ADR 0751 requires of a comparison with earlier gates.

**D4, defaults (a8).** No Rust file, Cargo manifest, golden or hash table changes; the feature isolation step is
unchanged. `baseline_hashes` is therefore not run (no Rust source changes).

Files changed: `.github/workflows/gate.yml` (three lines: the hooks command, the attribution command, one line added to
the summary step), new `scripts/gate_keep_edit_lock.py`, new `scripts/test_gate_keep_f858.py`, new
`scripts/test_gate_keep_f858.mutation.patch`, this ADR, `docs/roadmap/proposals/1161-F-858.json`. The two shared files the
brief names: `gate.yml` changes by those three lines; `scripts/gate_test.py` is not changed.

## Checks (rule 14)

Each check is run once, after the code, at the head H of this work. Limits are by construction of the acceptance or of
ADR 0681 (its C3, C8, C9, C11, C12); no tolerance applies.

| id | clause | check (file, name; case) | limit | source of the limit | estimate | margin | kind |
|---|---|---|---|---|---|---|---|
| K1 | a1, a3 | `scripts/test_gate_keep_f858.py` `test_k1_hooks_step_runs_f855_with_the_feature` (gate.yml text, comments dropped) | the hooks step has `--features test-hooks --test edit_lock_f755 --test edit_lock_f855` and `--no-doc` | acceptance a1, ADR 0681 D1 | holds | n/a | code verification |
| K2 | a2, a3 | same file, `test_k2_attribution_names_f855_with_its_feature` | the attribution command has `--feature-binary edit_lock_f755=test-hooks` and `--feature-binary edit_lock_f855=test-hooks`, and both tsv and both log files | acceptance a2, ADR 0681 D4 | holds | n/a | code verification |
| K3 | a2, a3 | same file, `test_k3_gate_test_passes_both_targets_to_cargo` (fake cargo as in test n1 of ADR 0681) | the build call holds `--test edit_lock_f755 --test edit_lock_f855` after `-p rcfd-project --features test-hooks`, one call, no `--doc` | ADR 0681 C3 | holds | n/a | code verification |
| K4 | a5, a3 | same file, `test_k4_a_failed_f855_test_keeps_its_folders_with_the_hidden_files` (made-up tsv; made-up folders under a temporary `RCFD_PROJECT_SCRATCH`) | exactly one zip, `edit_lock_folders_edit_lock_f855.zip`; it holds `rcfd-project-f855-cj-11/.rcfd/locks/a.lock`, `.../a.claim` and `.../.rcfd/edits.jsonl`, and no member of the `f751` or `f8550` folder | acceptance a5 | holds | n/a | code verification |
| K5 | a7, a8 | same file, `test_k5_nothing_failed_writes_nothing` (all rows ok; a failed test of another binary; a missing tsv) | out folder not created, stdout and stderr empty, exit 0 in each of the three cases | acceptance a7 | holds | n/a | unchanged default output |
| K6 | a5, a3 | same file, `test_k6_the_summary_step_keeps_before_the_upload` (gate.yml) | the summary step runs the script with both tsv files and `--out gate-out`, ending `|| true`; "summary" comes before "upload logs"; job `gate` still has 12 steps | acceptance a5, test w3 of ADR 0681 | holds | n/a | code verification |
| K7 | a3, a8 | `python -m unittest discover -s scripts` at H, from a clean tree | OK; tests run = 434 + the new ones; skipped at most 6 | the baseline at B (above) | 434 + 6, skipped 6 | n/a | unchanged default output |
| K8 | a5, a6 | forced-failure trial (local, a trial run that is not a gate of main): a git copy of H in S with one test appended to `edit_lock_f855.rs` that makes `project("f855-forced")`, writes `cases/c.txt` through the library's journalled replace and then panics; run by the hooks step's command line (`gate_test.py --no-doc --tsv <S>/t/times_hooks.tsv -- -p rcfd-project --features test-hooks --test edit_lock_f755 --test edit_lock_f855`, `RCFD_PROJECT_SCRATCH` unset, own `CARGO_TARGET_DIR`, `CARGO_BUILD_JOBS=2`), then the summary line's script | gate_test exit non-zero; exactly 1 FAILED row, binary `edit_lock_f855`, test the forced one; one zip `edit_lock_folders_edit_lock_f855.zip` holding a member under `rcfd-project-f855-forced-<pid>/.rcfd/` with `edits.jsonl` | acceptance a5, a6 | holds | n/a | code verification |
| K9 | a1, a7 | control of K8: the same run on the unchanged copy of H | exit 0; rows of `edit_lock_f755`: 7 ok; of `edit_lock_f855`: `cj_...` and `cc_...` ok, `f2d_...` ignored; no FAILED or TIMEOUT row; the script creates nothing | ADR 0681 C3 (7 of 7), ADR 0751 (CJ, CC pass after its fix) | holds | n/a | code verification |
| K10 | a8 | `git diff B..H --stat` and `git diff B..H -- .github/workflows/gate.yml` | no `.rs`, `Cargo.toml`, golden or hash table file; gate.yml: 2 lines removed (the hooks and attribution commands), 3 added, all inside the steps hooks, summary and failure attribution | acceptance a8, the brief (smallest hunk) | holds | n/a | unchanged default output |
| K11 | rule 7 | `python scripts/roadmap_proposals.py check --start 1209` on the proposal file; `python scripts/process_report.py --check`; `cargo test -p rcfd-cli --release --test docs_site` (docs/ touched) | the first two pass except a generated file only not current; docs_site passes | the rules, version 6, rules 7 and 9 | holds | n/a | code verification |

K8 and K9 are local; they are not the gate's runner (Windows Server, a clean target folder) and they are not a4. The
fmt and clippy of the brief's goal line: no crate is touched, so none is run; that is stated in the addendum.

## Negative controls and mutations (rule 16)

Negative controls: K5 (nothing failed: nothing written), K9 (K8 without the forced failure).

Mutations, each on a scratch copy of H, each against the one test that must catch it:

- M1: `--test edit_lock_f855` dropped from the hooks command: K1 must fail.
- M2: the keep script keeps for any failed binary (the filter by the three names removed): K5 must fail (the case "a
  failed test of another binary"). **Committed** as `scripts/test_gate_keep_f858.mutation.patch`, first line
  `# expect-fail: python -m unittest scripts/test_gate_keep_f858.py`.
- M3: the zip skips names that start with a dot: K4 must fail.
- M4: the prefix match without the `-` after the number (`rcfd-project-f855*`): K4 must fail (the `f8550` folder).
- M5: the keep line dropped from the summary step: K6 must fail.
- M6: `--feature-binary edit_lock_f855=test-hooks` dropped: K2 must fail.

## Decision rule

- **done** for this part: K1 to K11 met with no amendment, every mutation caught. F-858 is then still **partial** as
  an item: a4 (one dispatched full gate) and a6 on GitHub (a forced failure in a trial run there) are not made by this
  work (the section on the brief's two instructions above).
- **partial** for this part: any check missed or not run, or a mutation not caught.

The proposal file proposes F-858 partial in either case, with the gap a4 and a6.

## Not covered

- The real runner: the Windows Server runner's temporary folder (`TMP`, `TEMP` as the bash step passes them to Python),
  the upload of the zip by the action, the Actions `if:` of the summary step: read, not run.
- Which of the kept folders belongs to the failed test: all folders of the file are kept (at most 7).
- Folders of a re-run by the attribution step: it runs after the upload, so they are not kept.
- Linux: CJ and CC are compiled on Windows only (ADR 0751); on a Linux gate the file runs its other tests.

## Open questions for the maintainer

1. The registered run. Options: (a) the lead dispatches one full gate of this branch's head when runners are free, and a
   trial run on a scratch branch with the K8 test appended (a4, a6), each by a new registration; (b) the first full gate
   on main after the merge counts for a4, and a6 is a trial by a dispatch of a scratch branch. Recommendation: (b): a4
   costs no extra runner time, and a6 needs one short dispatch that only the lead or the maintainer may make.

## Addendum 1: results (2026-12-16)

Head H of the code: dc3665c0f (`gate.yml` three lines: 214, 233 added, 256; `scripts/gate_keep_edit_lock.py`,
`scripts/test_gate_keep_f858.py`, `scripts/test_gate_keep_f858.mutation.patch`). Each check below ran once at H; K8 and
K9 on a `git archive` copy of H in S, with `TMP` and `TEMP` set to `S/tmp` (so the tests' folders went to the temporary
folder, as on the runner, and stayed inside S), `RCFD_PROJECT_SCRATCH` unset, `CARGO_TARGET_DIR=S/target`,
`CARGO_BUILD_JOBS=2`.

| id | limit | measured | met |
|---|---|---|---|
| K1 | hooks step has both `--test` after `--features test-hooks`, `--no-doc` | as registered | yes |
| K2 | attribution has both `--feature-binary`, both tsv and logs | as registered | yes |
| K3 | one cargo call with both targets, no `--doc` | one call, `cargo test -p rcfd-project --features test-hooks --test edit_lock_f755 --test edit_lock_f855 ...`, no `--doc` | yes |
| K4 | one zip for f855 with `.rcfd/locks/a.lock`, `a.claim`, `.rcfd/edits.jsonl`; nothing of f751 or f8550 | exactly those three members | yes |
| K5 | nothing written or printed, exit 0, in three cases | `(0, "", "")` and no out folder in each | yes |
| K6 | summary step runs the keep line before "upload logs"; 12 steps | as registered | yes |
| K7 | OK; 434 + new; skipped at most 6 | 441 run (434 + 7), OK, skipped 6, 222 s | yes |
| K8 | exit non-zero; 1 FAILED row, the forced test; zip with `rcfd-project-f855-forced-<pid>/.rcfd/edits.jsonl` | gate_test exit 101; 1 FAILED row (`edit_lock_f855 zz_forced_failure_keeps_the_project_folder`, 0.11 s); `edit_lock_folders_edit_lock_f855.zip` holds `rcfd-project-f855-forced-31888/p/.rcfd/edits.jsonl`, `p/cases/c.txt`, `p/rcfd-project.json`, and the four folders of cj and cc (two from K9, which used the same `S/tmp`) | yes |
| K9 | exit 0; f755 7 ok; f855 cj, cc ok, f2d ignored; nothing created | exit 0; 7 ok (0.04 to 22.35 s), cj 0.53 s ok, cc 0.58 s ok, f2d ignored; 23 s in all; no out folder, no output | yes |
| K10 | no Rust, manifest, golden or hash file; gate.yml 2 removed, 3 added in hooks, summary, attribution | 5 files, none of those kinds; gate.yml `-214 +214`, `+233`, `-255 +256` | yes |
| K11 | proposal check and process report pass (generated file excepted); docs_site passes | see Addendum 2 | see there |

The forced folder holds no lock or claim file: the forced test's edit released them before the panic, as the library
does; a test that fails while it holds them would leave them, and K4 shows they would be kept.

Mutations, each on a copy of `scripts/` and `.github/` of H, each against its one test: M1 caught by K1, M2 by K5, M3 by
K4, M4 by K4, M5 by K6, M6 by K2 (each `FAILED (failures=1)`): six of six. M2 is the committed patch.

Deviations: (1) No push, no dispatch (the section on the brief's two instructions): a4 and a6 on GitHub not made. (2)
Before H, the first run of the new test file failed K5 on a `ResourceWarning` that unittest switches on and that
`gate_attribute.read_failures` raises on its unclosed tsv; the test was corrected (the warning filtered inside K5's run)
before the commit, no limit changed; the registered run of K5 is the one at H. M2 was also tried once before H while
making the patch. (3) `TMP`/`TEMP` set to `S/tmp` for K8 and K9 (not written in the registration), so that nothing is
left outside S. (4) No crate touched, so fmt and clippy were not run; `baseline_hashes` not run (no Rust source).

Size (agent), actual: partial; 1; 0; 1; 80000

Decision by the registered rule: this part is **done** if K11 is met (Addendum 2): K1 to K10 met with no amendment, six
of six mutations caught. F-858 as an item is **partial**: a4 and a6 need runs on GitHub.

## Open questions for the maintainer (after the runs)

1. As question 1 above (the GitHub runs of a4 and a6). Recommendation unchanged: (b).

## For the lead: roadmap entries

> Proposed status: partial.

> ADR 1161, 2026-12-16, partial: the gate's test-hooks step now runs edit_lock_f855 beside edit_lock_f755 (same times_hooks.tsv, test_hooks.log, attribution with --feature-binary edit_lock_f855=test-hooks), and the summary step zips the rcfd-project-fNNN-* folders (with .rcfd: locks, claims, journal) of a failed edit_lock_f751/f755/f855 test into gate-out, uploaded with the logs; a local trial by the step's own commands kept the folder of a forced failure, a passing run writes nothing, six of six mutations caught, no Rust file changed.

> Gap: Missing after ADR 1161: one dispatched full gate showing the hooks step run edit_lock_f855 (cj and cc ok) and a trial run on GitHub, not a gate of main, with a forced failure of an edit-lock test whose gate-* artifact holds edit_lock_folders_edit_lock_f855.zip; the push and the dispatch were not made (the brief's decision of 2026-12-16: runners saturated, push nothing).

## Amendment 1 (2026-12-16): the kind of row K6

`python scripts/process_report.py --check` at 5e10f070a reads the kind of row K6 as "holds": the row's limit holds the
shell operator `|| true` inside a code span, whose bars split the table's cells. The kind of K6 is as written, **code
verification**; its limit and result are unchanged. The registration cannot be edited, so the lead is asked to add
`1161-f858-registration-the-gate-runs-edit-lock-f855-and-keeps-a-failed-tests-project-folder.md: K6` to
`docs/process/exceptions/registration-kind.txt`, as for ADRs 0767, 0806 and 0816.

## Addendum 2: K11 and the decision (2026-12-16)

K11, at e220d0d0d: `python scripts/roadmap_proposals.py check --start 1209 docs/roadmap/proposals/1161-F-858.json`
passes ("F-858: todo -> partial; gap set"); `cargo test -p rcfd-cli --release --test docs_site`: 2 passed, 0 failed;
`python scripts/process_report.py --check`: 2 failures, `docs/adr/index.md` not current (allowed, the lead's) and the
kind of row K6 read as "holds" (amendment 1; it passes only when the lead lists the row). **K11 is missed as
registered.** By the decision rule this part is therefore **partial** (one check missed, an amendment written), with
K1 to K10 met and six of six mutations caught; F-858 is partial.
