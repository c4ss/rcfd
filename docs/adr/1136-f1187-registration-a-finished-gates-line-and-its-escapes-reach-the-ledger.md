# ADR 1136: F-1187 registration: a finished gate's line and its escapes reach the ledger

Status: **REGISTERED 2026-12-16, written before any code of F-1187 and before any run of its checks.** What was done
before this text: reading (below), a listing of the gate runs of main with `gh run list`, the download of the artifacts
of the 24 runs of main since 2026-11-22 that the ledger lacks into the scratch folder (data, read as data), and the
arithmetic of findings 3 to 6 on them and on the ledger. No code of the script is written and no check below was run.
Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1187-gate-ledger.md` ([the brief](briefs/f1187-gate-ledger.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1187-gate-ledger`, at the
brief's commit 3fd054ea0 (`3fd054ea0c9e701f9f96ef1d109206b975c76546`), the base B of every comparison below. Scratch
folder `E:/projects/cfd/w49i-work/f1187-gate-ledger-scratch` (named S below).

Size (agent): done; 0; 0; 2; 150000

## The item and this part

The acceptance of F-1187 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. When push_main's budget leaves selected binaries out, the merge's ledger line names them and a run of exactly those is started (a dispatched gate run with the list as input) and its result written to the ledger; a later merge is refused while a left-out run of an earlier merge is failed and not recorded as escaped. Every scheduled gate writes its gate line, and a test it shows newly failing is written as escaped against the merge that left it out. Replayed on 075d8fc8f, 33fbf2c9d and 9d28cde34 the left-out run contains the tests that the next gate showed failing.

This registration covers one part (the brief): **a finished gate's line and its escapes reach the ledger**. Clauses of
this part: **c1** for a finished gate run of main, a new script writes the gate line that `push_main.py --gate-line`
writes; **c2** with `escaped=` filled: each test newly failing against the previous gate of the ledger, set against the
merge between the two gates that left its binary out (from that merge's ledger line) or that the attribution names, or
marked as not attributable with the reason; **c3** it is idempotent; **c4** it writes the lines of the gates missing
since 2026-11-22 from their kept artifacts and lists those that are lost; **c5** `process_report.py --weekly` reads the
result as it does now; **c6** nothing is written to main from a workflow (the lead runs the script). The rest of F-1187
(the left-out list in the merge line, the left-out run, the refusal, the replay of the left-out sets) is ADR 1135's part
(f1187-leftout-run) and is not covered here.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work; the entry of F-1187 in
`docs/roadmap.json` (by a script); ADR 1132 in full ([the scoping record](1132-running-only-the-tests-a-change-affects-scoping-record.md));
the sibling brief `docs/adr/briefs/f1187-leftout-run.md` lines 30 to 93; `scripts/gate_attribute.py` in full; of
`scripts/push_main.py` the docstring (lines 1 to 125), `default_times` to `newest_green` (lines 238 to 390),
`escaped_entry` and `gate_detail` (lines 561 to 600), `do_left_out` to the end (lines 1183 to 1364); of
`scripts/process_report.py` `since_green`, `detail_entries` and `ledger_measures` (lines 977 to 1049); of
`scripts/gate_test.py` the lines that name `passed`, `ignored` and `skipped`; of `.github/workflows/gate.yml` the lines of
the schedule, the artifacts and the attribution step; `docs/process/ledger.tsv` (the lines that are not merges in full,
the merge lines by script); of `scripts/test_gate_attribute.py` lines 1 to 60 (the form of a script test); ADR 1101's
checks, mutations and decision rule (the form of a registration). Bytes read: about 150 000. No published source is
needed: the item is a rule of a script over the repository's own records, from first principles (rule 4).

Findings, before any code:

1. **The line.** `push_main.py --gate-line` writes `ledger_line(date, kind=gate, commit=sha[:10], result, minutes,
   detail=gate_detail(passed, failed, ignored, attribution, note, skipped, times, escaped))`, green when `failed == 0` and
   the attribution has no `build_failed` and no `doc_failures`; on green it moves the local tag `verified`. `escaped=` is
   `COMMIT=BINARY::TEST,...` or `none` (`escaped_entry`). `process_report.py --weekly` counts, over the red gate lines of
   the last 28 days, those with an `escaped` entry and the distinct `commit=test` pairs.
2. **What the ledger holds.** 16 gate lines, the last at c76b2d8165 (2026-11-22); `escaped=` once (`none`). A merge line
   holds the count of left-out binaries (column `left_out`) and the commands it ran (`cmds=`), not the names of the
   binaries left out; several merges checked as one write one line with `joint=<the other merge commits>`.
3. **The runs.** `gh run list --workflow gate.yml --branch main` (S/main_runs_since_1122.tsv): 26 completed runs created
   on or after 2026-11-22; two are in the ledger by commit (44976047458 at 5d2bb6b154, 45053625700 at c76b2d8165), 24 are
   not: 45005965135 (b71bf2ddef, 2026-11-22), 45152293295 to 46248518280 (7 runs, green), 46403583992 to 49802544622 (16
   runs, red; 11 of them at c7260ba408). Every one of the 24 still has its `gate-*` artifacts (retention 90 days); they are
   in S/runs/<run>. No run is lost today.
4. **Each artifact** `gate-<os>-<sha>-shard-K` holds `test.log` (and in shard 1 `test_hooks.log`) with one `test result:
   ... N passed; N failed; N ignored` line per binary (gate_test.py: the ignored tests and the doc-tests are reported by
   shard 1 only, so the sums equal one run's), `times.tsv`, and `gate-attribution-...-shard-K` holds `attribution.json`
   and `adr_test_index.json` for a shard with a failure.
5. **The replay windows.** Run 46713851695 (094bc854e8) newly fails `sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`
   (rcfd-fem) against 46403583992 (e2943556db); the 141 first-parent commits between hold 35 merge lines, 33fbf2c9d3 among
   them (left_out 574; it changed 6 files under `crates/rcfd-fem`; its `cmds=` do not hold that binary). Run 47634447379
   (c7260ba408) newly fails, among others, `feature_registry_f1112` and `feature_registry_f1113` (rcfd-api) against
   47506974577 (ed53264a33); the 36 first-parent commits between hold 6 merge lines, 9d28cde34d among them (left_out 272,
   `joint=` with the merges of F-1123, F-1116 and F-1156; its `cmds=` do not hold either binary). 075d8fc8f's next gate
   (252c9279eb, 2026-11-20) is already in the ledger, without a list of its failures; it is outside this part.
6. **Before.** `python scripts/process_report.py --weekly` at B on 2026-12-16: `F-863, the 28 days to 2026-12-16: 220
   merge lines, 6 red gate lines` and `escaped defects: 0 (a commit and a test), brought in by 0 commits; merges in the
   window: 220; stated by 1 of 6 red gate lines`.

## Design

A new script `scripts/gate_ledger.py`, Python standard library, importing `push_main` (for `read_ledger`, `ledger_line`,
`gate_detail`, `escaped_entry`, `append_ledger`) and `gate_attribute` (for `lookup` and `candidates`); no existing file
changes. `gh` is called only through one function, which the tests replace.

    python scripts/gate_ledger.py --run N [--run N ...] [--write] [--work DIR] [--root .]
    python scripts/gate_ledger.py --backfill --since 2026-11-22 [--write] [--work DIR] [--root .]

**D1. The run.** `gh run view N --json databaseId,headSha,headBranch,status,conclusion,createdAt,startedAt,updatedAt`.
A run that is not of `main` or not `completed` is refused (exit 2, nothing written); a `cancelled` run gets no line
(listed). Artifacts: `<work>/<N>` when it exists and is not empty, else that folder is made and `gh run download N --dir
<work>/<N>`. A run with no `gate-*` artifact gets no line and is listed as lost.

**D2. The line.** `passed`, `failed`, `ignored`: the sums of the `test result:` lines of every `test*.log` of the
`gate-*` artifacts; `skipped`: the sum of `, N passed tests reported a skip` of the closing `gate_test:` lines, absent
when no line has it. The attribution: the `failures` and `doc_failures` of every shard's `attribution.json`, each test
once, then each `FAILED` or `TIMEOUT` row of the `times*.tsv` files that no attribution names, with no ADR and no item.
Date: the run's `createdAt` date; minutes: `updatedAt - startedAt`, rounded. Result: push_main's rule (finding 1), and red
also when the run's conclusion is not `success`. The note is `[unattributed=...;]GitHub run N` (the form of the lines of
2026-11-18). The line is `push_main.ledger_line(...)` with `push_main.gate_detail(...)`: the bytes `--gate-line` writes
for the same values with `--note` the same note. No `times=` (question 2); the tag `verified` is not moved (the lead's
`--gate-line` does that; the script changes no ref).

**D3. The previous gate.** Among the gate lines of the ledger (and the lines written before in the same call) whose
commit is the run's head or an ancestor of it, the nearest: the fewest first-parent commits from it to the head; of
equals, the last in the file. Its failed set: the `binary::test` keys of its `fails=`; a green line's set is empty; a red
line without `fails=`, or no previous line, has no known set.

**D4. Newly failing.** A test of the run's failed set (D2; a doc-test as `doc::<name>`) that is not in the previous set.

**D5. Escapes.** The window: the first-parent commits from the previous gate's commit to the head. Each is mapped to the
merge line of the ledger that covers it: its own line, or the line whose `joint=` names it. The candidates of a test:
`gate_attribute.candidates` over the window, with the index `adr_test_index.json` of the run's attribution artifacts and
the test's crate and file from `gate_attribute.lookup`. A merge line **left the binary B out** when its detail has an
entry `left_out=` that names B (`crate/binary` or `binary`, `,`-separated; the entry of ADR 1135, question 1), or, when
it has no such entry, when its `left_out` count is above 0, B is an integration-test binary (kind `test` in the index),
none of its `cmds=` is `--test <B's target>`, and it covers a candidate. For each newly failing test, in this order:

1. the attribution names it flaky (its re-run passed): not attributable, `passed on re-run`;
2. the previous set is not known: not attributable, `the previous gate line names no failed tests`;
3. a doc-test: not attributable, `a doc-test`;
4. its crate is not in the index: not attributable, `not in the test index`;
5. merge lines left B out: if the attribution's bisect names a commit one of them covers, that one; else those that cover
   a candidate of relation `direct`, if any; else all of them. Each gives `escaped` `<the line's commit>=B::test`;
6. the attribution's bisect names a commit of the window: `escaped` against it (its merge line's commit if it has one);
7. exactly one candidate: `escaped` against it (likewise);
8. otherwise not attributable: `no commit between the two gates`, `no commit between the two gates touches its crate or a
   dependency`, or `N commits touch its crate and none left it out`.

A red line gets `escaped=` from `push_main.escaped_entry` of the escapes, or `escaped=none` when it has none; the tests
not attributable go in `unattributed=B::test (reason),...`. A green line gets neither.

**D6. Idempotent.** A run is in the ledger when a gate line's detail names `GitHub run N`, or when a gate line of its
head commit names no GitHub run. Such a run is skipped and adds nothing.

**D7. Backfill.** `gh run list --workflow gate.yml --branch main --limit 400 --json
databaseId,createdAt,status,conclusion,headSha`, the completed runs created on or after `--since`, oldest first, each by
D1 to D6. The script prints each line, the runs skipped and why, and the lost runs. Without `--write` it writes nothing;
with it, it appends to `<root>/docs/process/ledger.tsv`.

**D8. Who runs it.** The lead, after a scheduled gate, on main: `python scripts/gate_ledger.py --run N --write`, then
the commit. No workflow is changed (question 1).

## Checks (rule 14)

The new script test is `scripts/test_gate_ledger.py` (run as `python scripts/test_gate_ledger.py`), in temporary git
repositories with fake artifacts and a fake `gh`; it starts no cargo and no network call. Its fixtures, built per test:
crates `a` (test binaries `ta`, `tb`), `b` (`tc`; `a` depends on `b`), `c` (`td`); merges such as M1 (touches `a`,
`left_out=3`, ran `tb` only), M3 (touches `a`, ran `ta`), M4 joint with M5 (M5 touches `b`), merges touching `c` that ran
`td`, and gate lines between them.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | c1 | `Line.test_l1_the_line_is_the_one_push_main_writes`: for a red run (one failure in an attribution, one in `times.tsv` only, a doc-test) and a green run, the line the script appends equals, byte for byte, the line `push_main.main(["--gate-line", ...])` appends to a copy of the same ledger with the same counts, date, minutes, merged attribution, `--escaped` values and `--note` | equal | F-1187 acceptance ("writes its gate line"); the brief (the line `--gate-line` writes) | equal | exact | code verification |
| T2 | c1 | `Line.test_l2_counts_and_result`: the sums of D2 over two shards and a hooks log; a run with `failed=0` and conclusion `failure` is red; a run not of main or not completed is refused, exit 2, nothing written | as stated | D1, D2 | met | exact | code verification |
| T3 | c2 | `Escape.test_e1_a_merge_that_left_it_out`: a test of `ta` newly failing; M1 left `ta` out (inferred) and M3 ran it: `escaped=<M1>=ta::<test>` only; with M1's line given `left_out=a/ta`, the same; with `left_out=a/tb` on M1, M1 is not named | as stated | F-1187 acceptance ("written as escaped against the merge that left it out"); D5 rule 5 | met | exact | code verification |
| T4 | c2 | `Escape.test_e2_joint_and_attribution`: a failure in `tc` (crate `b`) is set against M4's line through its `joint=` M5; a failure whose bisect names a window commit with no left-out merge is set against it; a failure with exactly one candidate that ran it is set against it | as stated | the brief ("or that the attribution names"); D5 rules 5 to 7 | met | exact | code verification |
| T5 | c2 | `Escape.test_e3_not_attributable_and_not_new`: a test failing in the previous gate too gives no entry; a flaky one, one after a red line without `fails=`, a doc-test, one at the previous gate's commit, one in crate `c` with two candidates that ran it: each in `unattributed=` with D5's reason; a red line without escapes has `escaped=none`; a green line has neither entry | as stated | the brief ("or marked as not attributable with the reason") | met | exact | code verification |
| T6 | c2 | `Escape.test_e4_the_previous_gate_is_the_nearest_ancestor`: with a gate line of a later commit written before one of an earlier commit (out of order in the file), the window of a third gate starts at the nearest ancestor, not at the last line | as stated | D3 | met | exact | code verification |
| T7 | c3 | `Idem.test_i1_twice_adds_nothing`: a second call for the same runs leaves the ledger byte-identical and prints them as in the ledger; a run whose commit has a gate line without a run number is skipped; a second run of the same commit is not | as stated | the brief ("idempotent") | met | exact | code verification |
| T8 | c4 | `Backfill.test_b1_order_lost_and_cancelled`: from a fake run list, the completed runs since the date, oldest first; a run without artifacts listed as lost and given no line; a cancelled run given no line; nothing written without `--write` | as stated | the brief | met | exact | code verification |
| R0 | c1 | `python scripts/gate_ledger.py --run 45053625700` (dry run, its artifacts downloaded into S/runs/45053625700): `passed=5992;failed=0;ignored=1742` and result green, as the lead's line of c76b2d8165 | equal | the ledger at B | equal | exact | code verification |
| R1 | c4 | `python scripts/gate_ledger.py --backfill --since 2026-11-22 --work S/runs --write` at the code commit, once, then committed alone as the backfill commit | exactly 24 lines appended, one per run of finding 3, in the order of `createdAt`, 8 green and 16 red; no run listed as lost; `git diff` of the ledger only appends | finding 3; the brief | as stated | exact | code verification |
| R2 | c2 | in the lines of R1: the line of run 46713851695 has the entry `33fbf2c9d3=sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main` in `escaped=` | present | F-1187 acceptance (the replay commits); finding 5 | present | exact | code verification |
| R3 | c2 | in the lines of R1: the line of run 47634447379 has `escaped=` with `9d28cde34d=feature_registry_f1112::z3c_solid_files_accepted_and_no_violation` or `9d28cde34d=feature_registry_f1113::z3c_solid_files_accepted_and_no_violation` | at least one present | F-1187 acceptance; finding 5 | present | exact | code verification |
| R4 | c3 | the same backfill command again after R1, without `--write`, then with it | 0 lines; the ledger byte-identical (`git status --short` empty) | the brief | as stated | exact | code verification |
| R5 | c5 | `python scripts/process_report.py --weekly` at the backfill commit, the same day as finding 6 | `... N red gate lines` and `stated by K of N red gate lines` with N = 6 + 16 and K = 1 + 16 | finding 6; D5 (every red line written states `escaped=`) | as stated | exact | code verification |
| L1 | - | every existing `python scripts/test_*.py` at the code commit | each exits 0; `git diff --name-only` B..head names no existing file under `scripts/` | rule 2; the brief | all pass | exact | unchanged default output |
| L2 | c6 | `git diff --name-only` B..head | only `scripts/gate_ledger.py`, `scripts/test_gate_ledger.py`, `scripts/test_gate_ledger.mutation.patch`, `docs/process/ledger.tsv` (R1's commit only), this ADR and `docs/roadmap/proposals/1136-F-1187.json` | the brief's owned files; rule 3 | as stated | exact | unchanged default output |
| L3 | - | `python scripts/test_gate_ledger.py` at the head; `git apply --check` of the committed patch at the head; the links of this ADR checked by a script (each relative link names a file that exists); `python scripts/roadmap_proposals.py check --start 1191 docs/roadmap/proposals/1136-F-1187.json` | exit 0 each; every link resolves | rules 7, 9, 16; the brief | pass | exact | code verification |
| P | - | `python scripts/process_report.py --check` at the head | 0 failures, except a generated file that is only not current (rule 7) | rule 7 | as stated | exact | code verification |

No row is of kind validation: the part claims no agreement with a measured case. No crate is touched (L2): `cargo fmt`,
`cargo clippy`, `--lib`, `baseline_hashes` and `docs_site` are not run (the lead's instruction for this work: no cargo
build or test); no golden, hash table or `baseline_hashes.rs` is touched, and the defaults are those of B by L1 and L2.

**The registered run** is the script tests and rows above, each once, in this order: T1 to T8 (one run of the new
file) and L1 at the code commit; R0; the mutations; R1 and its commit; R2, R3, R4 and R5; the results commit (addendum 1
and the proposal); L2, L3 and P at the head. A failure of an existing script test in L1 is a miss; it is diagnosed by
one run of the same file at B in a `git archive` copy, not run again at the head. **A full gate run on GitHub is
registered as not needed**: the work changes no Rust and no workflow; the gate's build and its Rust tests run the same
code as at B, and its scripts job runs the same `scripts/test_*.py` as L1 and L3 (the brief's paragraph on the four
agents: the registered run of this work is the script tests). Nothing is pushed and no workflow run is dispatched.

### Negative controls and mutations (rule 16)

Controls inside the rows: T3's `left_out=a/tb` (an explicit list that does not name the binary), T5 (a test failing in
the previous gate, a green line), T7's second run of the same commit, R4. Mutations, each on a `git archive` copy of the
code commit's `scripts/` in S/mut, applied by a scratch script with a guard that the replaced text occurs exactly once,
then `python scripts/test_gate_ledger.py` in the copy, which must fail in the named test; each run once:

| Id | Mutation | Must be caught by |
|---|---|---|
| M1 | every failed test counts as newly failing (the previous set is ignored) | T5 (`test_e3_not_attributable_and_not_new`) |
| M2 | the `cmds=` of a merge line are ignored (a merge that ran the binary counts as leaving it out) | T3 (`test_e1_a_merge_that_left_it_out`) |
| M3 | the check of D6 is removed | T7 (`test_i1_twice_adds_nothing`) |
| M4 | the previous gate is the last gate line in the file | T6 (`test_e4_the_previous_gate_is_the_nearest_ancestor`) |
| M5 | `joint=` is not read | T4 (`test_e2_joint_and_attribution`) |
| M6 | a flaky failure is not set aside | T5 (`test_e3_not_attributable_and_not_new`) |
| M7 | the times rows that no attribution names are not added to `fails=` | T1 (`test_l1_the_line_is_the_one_push_main_writes`) |

M1 is committed as `scripts/test_gate_ledger.mutation.patch`, made with `git diff`, first line `# expect-fail: python
scripts/test_gate_ledger.py`.

## Decision rule

**done** for this part if T1 to T8, R0 to R5, L1 to L3 and P are met in their registered run with no amendment, the
defaults are bit-identical (L1, L2) and each of M1 to M7 is caught by its registered check; **partial** otherwise, naming
the check that missed or was not run. A missed limit is recorded with its number (rule 2). F-1187 itself stays partial
until ADR 1135's part and the rest of its acceptance are met; the proposal file says what it lacks.

## Not covered

- The merge line's list of left-out binaries (ADR 1135): until it exists the script infers "left out" from the count,
  the commands and the crate relation (D5), which cannot tell which of several merges brought a failure in.
- 075d8fc8f and the red gate lines before 2026-11-22 that list no failed tests: not rewritten (the ledger is appended,
  not edited).
- A failure that a timing, a runner or a test's own flakiness caused and that the attribution's one re-run did not show
  as flaky: it is attributed by D5 as any other.
- The weekly report's wording and the lead's process pages are not changed (not files of this brief).

## Open questions for the maintainer

- **Q1. Who runs the script.** (a) the lead after each scheduled gate, on main (`--run N --write`, then the commit); (b)
  a workflow step after the gate that opens a pull request with the line; (c) a workflow step that pushes the line to
  main. Recommendation: (a), built here; (b) later if the lead misses gates; never (c), a workflow writes nothing to main
  (the brief).
- **Q2. `times=` in the written line.** (a) none, as built: push_main's recorded seconds keep coming from the newest line
  that names a times path; (b) `times=<work>/<run>` of the newest gate, which makes push_main's budget use that gate's
  seconds. Recommendation: (b) once ADR 1135 has decided whether the recorded times are stale, since it changes what the
  budget cuts; not taken here (rule 6: it changes the plans of later merges).
- **Q3 (to the lead, the interface with ADR 1135).** The entry that names the left-out binaries in a merge line: this
  script reads `left_out=crate/binary,...`; if ADR 1135 writes another name or a file, the script's one reader needs the
  name.

## Amendment 1: R0 reads the run's counts without the ledger's skip (2026-12-16)

Written after the run of T1 to T8 and of R0, and before any run of R0' below; nothing above is changed. R0 as registered
ran once, `python scripts/gate_ledger.py --run 45053625700 --work S/runs` at dcbc6b481, and printed `run 45053625700: in
the ledger` and `gate_ledger: 0 lines; lost: none`: D6 skips a run whose head commit has a gate line that names no run,
which the lead's line of c76b2d8165 is, so the set-up cannot show the counts. R0 is recorded as missed (no line, no
counts). The defect is in the set-up of the row, not in a limit.

**R0'** (c1, code verification, source the ledger at B, limit equal): `gate_ledger.read_artifacts` of S/runs/45053625700
gives `passed` 5992, `failed` 0, `ignored` 1742, no failure in its attribution, and `gate_ledger.build` of it with the run's
`gh run view` record and the ledger rows at B gives the result green; run once by the scratch script S/r0b.py. By the
registered decision rule the part is partial if R0 as registered missed, whatever R0' gives.

## Addendum 1: results (2026-12-16)

Written after the runs; nothing above is changed. Written by Claude Opus 5.5 (`claude-opus-5-5`). Commits: bc80a786d (this
registration, alone), dcbc6b481 (`scripts/gate_ledger.py`, `scripts/test_gate_ledger.py`), 37eb9a98e (amendment 1),
018891801 (the committed patch), 1d41d7b80 (the backfill, the ledger alone), then this addendum with the proposal.

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 to T8 | pass | `python scripts/test_gate_ledger.py -v` at dcbc6b481: 8 tests, OK (ResourceWarnings of unclosed files only) | met |
| R0 | the counts 5992/0/1742 and green | `run 45053625700: in the ledger`, 0 lines: no counts (D6 skips a commit with a line naming no run) | **missed** |
| R0' (amendment 1) | equal | `passed 5992 failed 0 ignored 1742 attribution failures 0 green True` | met (does not count towards done) |
| R1 | 24 lines, createdAt order, 8 green, 16 red, none lost, appends only | `gate_ledger: 24 lines; lost: none`; 45005965135 to 46248518280 green (8), 46403583992 to 49802544622 red (16); `git diff`: 24 insertions, 0 deletions | met |
| R2 | `33fbf2c9d3=sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main` in the line of 46713851695 | present, among 13 entries for that test (13 merges between the two gates touched rcfd-fem, left out at least one binary and did not run this one) | met |
| R3 | `9d28cde34d=feature_registry_f1112::...` or `...f1113::...` in the line of 47634447379 | both present (with 1601d0217d, d3461983c6 and 208b46878e for the same tests) | met |
| R4 | 0 lines, ledger byte-identical | `gate_ledger: 0 lines; lost: none` without and with `--write`; `git status --short` empty | met |
| R5 | N = 22, K = 17 | `220 merge lines, 22 red gate lines`; `escaped defects: 20 (a commit and a test), brought in by 17 commits; ... stated by 17 of 22 red gate lines` | met |
| L1 | 24 existing `scripts/test_*.py` exit 0 | 24 of 24 exit 0 at dcbc6b481 (two report `skipped=2`: their end-to-end tests need `GATE_TEST_E2E=1`) | met |
| L2, L3, P | as registered | run at the head after this commit; in the report to the lead | see the report |

Mutations, each once on a `git archive` copy of dcbc6b481 (S/mutations.log):

| Id | Caught by |
|---|---|
| M1 | `test_e3_not_attributable_and_not_new` (as registered) |
| M2 | **not caught**: no fixture merge has a left-out count above 0 and also ran the failing binary, so ignoring `cmds=` changes no result |
| M3 | `test_i1_twice_adds_nothing` |
| M4 | `test_e4_the_previous_gate_is_the_nearest_ancestor` |
| M5 | `test_e2_joint_and_attribution` and `test_e1_a_merge_that_left_it_out` |
| M6 | `test_e3_not_attributable_and_not_new` |
| M7 | `test_l1_the_line_is_the_one_push_main_writes` |

M1 is committed as `scripts/test_gate_ledger.mutation.patch`; `git apply --check` exit 0 at 018891801.

**Deviations.** Before the registered run of T1 to T8, a reading of the test file found three defects in it (two cases
of T3 shared a run number; T5's gate line at the head named no run, so D6 would skip the case; an unclosed file), fixed
before the first run. The patch was made in the worktree with a temporary file one folder above it, moved into
`scripts/` at once.

**What the backfill shows.** Of the 16 red lines, 2 set escapes against merges, 14 write `escaped=none`; 10 entries are in
`unattributed=` (5 passed on re-run; 3 with no commit between the two gates; 1 with no commit between them that touches
its crate; `rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`, a unit test, with 15 commits that
touch its crate and none that left it out, since push_main never cuts `--lib`). Where
many merges left a binary out (the window of 2026-12-01 has 35 merge lines, 29 with a left-out count), the inference
names each that touched the crate itself: 13 for one test. The count of escaped defects in the weekly report (20) is
therefore an upper bound until the merge lines name their left-out binaries (ADR 1135).

**Not run.** A full gate run on GitHub (registered as not needed); cargo fmt, clippy, `--lib`, `baseline_hashes` and
`docs_site` (no crate touched; no cargo build or test on this machine for this work).

**Size (actual).** partial; 0; 0; 3; 170000.

**Decision by the registered rule: partial.** R0 missed as registered (its set-up, corrected by amendment 1) and M2 was
not caught. Every other check was met.

## For the lead: roadmap entries

> F-1187 stays partial.

> ADR 1136, 2026-12-16, partial: scripts/gate_ledger.py writes a finished gate run's line as push_main --gate-line does, with escaped= set against the merges between two gates that left the failing binary out; 24 gate lines since 2026-11-22 backfilled (none lost), naming 33fbf2c9d and 9d28cde34 for the failures the next gate showed; R0 missed as registered (set-up, amendment 1) and mutation M2 was not caught.

> Gap: Missing: ADR 1135's part (the merge line names its left-out binaries, their run, the refusal, the replay). A scheduled gate's line is written only when the lead runs scripts/gate_ledger.py (ADR 1136 Q1). Until merge lines name the binaries left out, escapes are inferred from the count and cmds= and name every merge that touched the crate (13 for one test on 2026-12-01). Not shown: a merge that left a binary out yet ran the failing one (mutation M2 not caught).

The same entries are in `docs/roadmap/proposals/1136-F-1187.json`. No follow-up item is proposed.

## Amendment 2: the reader takes ADR 1135's `left=`, and a fixture for M2 (2026-12-16)

Written after addendum 1 and before any code or run it covers; nothing above is changed. The lead's message of
2026-12-16 settles Q3: ADR 1135 (branch f1187-leftout-run at 75ff030e1, read there: its docstring lines 70 to 84 of
`scripts/push_main.py`, `left_names`, and its T1) writes the left-out binaries of a merge line as
`left=crate/target,...` before `cmds=` (its T1's detail: `exit=0;mutations=0;left=a/slow,b/bt;cmds=<the command>`). Q1
is taken at (a) as built, on the lead's word; Q2 stays open for the maintainer.

**D5 changed.** The one reader takes the entry `left=` in that form (each token `crate/target`, the target compared with
`-` read as `_`), in place of `left_out=`. A merge line with `left=` left the binary out only if the binary is among
them; a line without it (every line written before ADR 1135) keeps the inference of D5, whose escapes are an upper bound
(addendum 1). The docstring says so.

**Tests.** `Escape.test_e1_a_merge_that_left_it_out` used the provisional key `left_out=`; under this amendment its third
case cannot hold. It stays in the file unchanged as an ignored record (`@unittest.skip` naming this amendment; rule 2),
and three tests are added:

| Id | Check | Limit | Source | Kind |
|---|---|---|---|---|
| T3b | `Escape.test_e1b_a_merge_that_left_it_out`: T3's three cases with `left=a/ta;` and `left=a/tb;` in place of `left_out=...;` | as T3 | T3; ADR 1135 D1 | code verification |
| T9 | `Escape.test_e5_the_left_entry_of_adr_1135`: M1's line with the detail `exit=0;mutations=0;left=a/slow,b/bt;cmds=cargo test -p a --release --test tb` (ADR 1135 T1's entry, copied) and `ta::t1` newly failing: M1 is not named and the escape is M4's (an old-form line, inferred); with `left=a/ta,b/bt` the escape is M1's only | as stated | the lead's message; ADR 1135 D1 | code verification |
| T10 | `Escape.test_e6_a_merge_that_ran_it_did_not_leave_it_out`: previous gate at M1; M3's line with `left_out` 4 and `cmds=` running `ta`; `ta::t1` newly failing: the escape is M4's only, M3 is not named | as stated | D5 (a merge that ran the binary did not leave it out) | code verification |

Registered run, each once: `python scripts/test_gate_ledger.py -v` at the code commit (limit: every test passes except
`test_e1_a_merge_that_left_it_out`, skipped); M2 of addendum 1 again, once, on a `git archive` copy of the code commit
(limit: caught by T10); then at the head `git apply --check` of the committed patch, `python
scripts/roadmap_proposals.py check --start 1191 docs/roadmap/proposals/1136-F-1187.json` and `python
scripts/process_report.py --check` (only a generated file not current may fail). The backfill is not run again and the
ledger commit is not touched. The decision of addendum 1 stands (partial: R0 missed as registered); this amendment does
not change it.

## Addendum 2: results of amendment 2 (2026-12-16)

Written after the runs of amendment 2; nothing above is changed. Commits: 8f59f28e7 (amendment 2, alone), 58ce21925 (the
reader takes `left=`; tests `test_e1b`, `test_e5`, `test_e6`; `test_e1` kept as a skipped record), then this addendum
with the proposal.

| Id | Limit | Measured | Met |
|---|---|---|---|
| tests at 58ce21925 | all pass, `test_e1` skipped | `Ran 11 tests`, `OK (skipped=1)`: the skipped one is `test_e1_a_merge_that_left_it_out` | met |
| T3b | as T3 | passed | met |
| T9 | M1 not named with `left=a/slow,b/bt` (escape M4's); M1's only with `left=a/ta,b/bt` | passed | met |
| T10 | M4's escape only, M3 (left_out 4, ran `ta`) not named | passed | met |
| M2 again | caught by T10 | `M2 exit 1 failed: test_e6_a_merge_that_ran_it_did_not_leave_it_out` (S/mutation_m2_again.log) | **caught** |

The backfill was not run again; the ledger commit 1d41d7b80 is unchanged. The 24 backfilled lines were written by the
inference (no line before ADR 1135 has `left=`; the ledger at B has no `left=` and no `left_out=` entry), so their
escapes stay an upper bound; a merge line written by ADR 1135's push_main names its binaries and is set against a
failing test only when it names that test's binary.

**Decision by the registered rule: partial**, unchanged: R0 missed as registered (addendum 1). With amendment 2 every
mutation, M1 to M7, is caught (M2 only after amendment 2, which does not count towards done).

> ADR 1136, 2026-12-16, partial: scripts/gate_ledger.py writes a finished gate run's line as push_main --gate-line does, with escaped= set against the merges between two gates that left the failing binary out (by ADR 1135's left= list, else inferred as an upper bound); 24 gate lines since 2026-11-22 backfilled (none lost), naming 33fbf2c9d and 9d28cde34 for the failures the next gate showed; R0 missed as registered (set-up, amendment 1); all 7 mutations caught, M2 after amendment 2.

> Gap: Missing: the merge of ADR 1135's part (left= in merge lines, their run, the refusal). A scheduled gate's line is written only when the lead runs scripts/gate_ledger.py after it (Q1 (a)). The 24 backfilled lines infer escapes from the left-out count and cmds= and name every merge that touched the crate (13 for one test on 2026-12-01): an upper bound. Open: times= in the gate line (Q2).

The proposal file is updated to these entries.
