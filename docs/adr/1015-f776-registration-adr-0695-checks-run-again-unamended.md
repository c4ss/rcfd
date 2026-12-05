# ADR 1015: F-776 registration: ADR 0695's checks run again on main unamended, with A0b registered from the start

Status: **REGISTERED 2026-12-05, written before any code of F-776 under this registration and before any run of its
checks.** Before this text nothing of this registration was run: the files under "What was read" were read; `git
rev-parse HEAD` gave fbf865b41773725be4c319b4527f8da1951afbec (the brief's commit, the fixed base of this work);
`df -h /e` gave 456 GB free on E:; the test targets named below were compiled once with `cargo test -p rcfd-api
--release --no-run` (to test the spelling of every target name; no test was run); each mutation text below was found
exactly once in its file, and the patch of M40 was made with `git diff` on a scratch copy and passed `git apply --check`
at fbf865b4. Every number below that is not a limit is taken from ADR 0695, not measured again. Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f776-lessons-verifier-checks-unamended.md`
([the brief](briefs/f776-lessons-verifier-checks-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f776-lessons-verifier-checks-unamended`, at fbf865b4.
Scratch folder `E:/projects/cfd/w49i-work/f776-lessons-verifier-checks-unamended-scratch`, with `CARGO_TARGET_DIR` its
`target` and `CARGO_BUILD_JOBS=8`. This is a further registration of F-776 under rule 13; its parent is
[ADR 0695](0695-f776-registration-lessons-read-the-verifier-drawn-checks.md), whose checks it runs again.

Size (agent): done; 0; 1; 0; 90000

## The item and the lead's decision

The acceptance of F-776 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. lessons drops a hypothesis whose latest drawn record, redone consistently by drawn_record_problems with the caller's model, did not reproduce, and reports the number of drawn checks per hypothesis; on synthetic ledgers an impostor caught by a drawn check gives 0 rows and an honest one keeps its row; ledgers without drawn records give the lessons of ADR 0624 bit for bit; every ADR 0624, ADR 0662 and ADR 0693 check keeps its result.

Its clauses here: **c0** every limit registered before the run (this ADR); **c1** a row whose latest consistent drawn
record did not reproduce is dropped, and the drawn checks are counted per row; **c2** on synthetic ledgers a caught
impostor gives 0 rows and an honest evaluator keeps its row; **c3** ledgers without drawn records give the lessons of ADR
0624 bit for bit (row order included); **c4** every ADR 0624, ADR 0662 and ADR 0693 check keeps its result.

Its gap: mutation M40 (the row order) survived ADR 0695's registered run and was caught only by A0b, added under
amendment 1. The lead's decision of 2026-11-30 (in the brief): ADR 0695's checks run again on main with A0b registered
from the start, limits unchanged, each check once and every mutation as registered, M40 among them; no code or
existing-test change and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always).

## What was read

AGENTS.md, the rules (version 6) and the brief, each in full; ADR 0695 in full (acceptance, D1, D2, checks A0 to A6 and
C1 to C5 and R, controls, mutations M33 to M40, decision rule, limits, amendment 1 with A0b, addendum 1 with its
measured numbers and its questions); the test file on main `crates/rcfd-api/tests/f776_lessons_drawn.rs` in full (593
lines, 6 tests, none ignored); `crates/rcfd-api/src/design/hypothesis.rs` at `drawn_record_problems` (lines 2950 to 3010)
and from `DrawnRow` to the end of `lessons_drawn` (lines 3585 to 3775); the names and `#[ignore]` lines of
`f701_hypothesis.rs` (21 tests, 2 ignored), `f727_rerun_sample.rs` (9, 1 ignored), `f745_drawn_sample.rs` (7, 1 ignored),
`f728_coupled_held.rs` (10) and `f749_floor_sample.rs` (8), and the bodies of the three files' heavy records with their
assertions; [ADR 0698](0698-f781-registration-drawn-checks-newer-than-the-evidence.md) as far as it changed
`lessons_drawn` (F-781 added the stale records: `drawn_stale`, `DrawnStale`, `DrawnLessons::stale`, and the skip of a
consistent record older than evidence of its row; `lessons` and the mutation sites of ADR 0695 are otherwise as ADR 0695
left them); [ADR 1001](1001-f1028-registration-adr-0949-checks-run-again-unamended.md) and
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md) for the form; `verify_patch` of `scripts/push_main.py`;
the list of committed `*.mutation.patch` files under `crates/rcfd-api/tests/` (none for `f776_lessons_drawn`);
[the tolerance table](../process/tolerances.md); the roadmap entry of F-776 (by a script).

No arithmetic was done beyond the margins: limit over ADR 0695's measured number, or for a lower bound the measured
number over the limit.

## Checks

ADR 0695's rows with its limits, A0b among them from the start, each run once in the release profile. The model is ADR
0695's code with ADR 0698's additions, as on main at fbf865b4: `lessons_drawn`, `DrawnLessons::plain` and
`drawn_record_problems` of `crates/rcfd-api/src/design/hypothesis.rs`, unchanged by this work. The evaluators are the
synthetic ones of the test files: W5 (`synthetic.w5`, version 1, tier cfd, `y = x0 + noise`) and the file-aware
impostors D1 and D2 copied from ADR 0693. T is `crates/rcfd-api/tests/f776_lessons_drawn.rs`; the assertion lines are at
fbf865b4. No row is of kind validation: the item claims no agreement with a measured case.

| Id | Clause | Check (test, assertion) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A0 | c3 | 40 worlds x (D1, D2, honest) x 5 queries without drawn records: `plain()` equals `lessons` (struct and Debug), counts 0, no drop, no flag (`a0_no_records_bit_for_bit`, T lines 294 and 295) | 600 of 600 equal | the acceptance (c3); ADR 0695 A0; the tolerance table, row "Bit-identity of default output" | 600 of 600 | 1 | unchanged default output |
| A0b | c3 | 40 worlds, two hypotheses, no drawn records, 5 queries: `plain()` equals `lessons`, rows H-1 then H-2 under the default query (`a0b_two_hypotheses_order`, T lines 589 to 591) | 200 of 200 equal; 40 of 40 in order | the acceptance (c3); ADR 0695 amendment 1; the tolerance table, row "Bit-identity of default output" | 200 of 200; 40 of 40 | 1 | unchanged default output |
| A1 | c2 | 40 worlds, D1 ledger, `verify_drawn` k = 4: caught gives 0 rows and `dropped` the record, not caught 1 row (`a1_a2_impostor_dropped_honest_kept`, T lines 350 and 351) | cases 40 of 40; caught and dropped at least 38 of 40 | the acceptance (c2); ADR 0695 A1 (miss probability 1.4e-5) | 40 of 40; 40 of 40 | 1; 1.05 | code verification |
| A2 | c2 | 40 worlds, honest ledger, k = 4: row kept, equal to the row of `lessons`, 1 check, 0 failed, latest the record (same test, T line 352) | 40 of 40 | the acceptance (c2); ADR 0695 A2 | 40 of 40 | 1 | code verification |
| A3 | c1 | world 776_900, D1: fail then pass kept with 2 checks, 1 failed, latest the pass; pass then fail dropped with that record (`a3_latest_wins`, T lines 371, 378 to 383, 389, 392 to 395) | each exactly | the acceptance (c1); ADR 0695 A3 | as ADR 0695 | 1 | code verification |
| A4 | c1 | world 776_901, forgeries (a) to (e) believed neither way (`a4_forgeries_are_not_believed`, T lines 426 to 439, 453 to 459, 476 to 479, 489 to 490, 501 to 502) | each exactly | the acceptance (c1, "redone consistently"); ADR 0695 A4 | as ADR 0695 | 1 | code verification |
| A5 | c2 | world 776_902, no model and a model of version 2: row kept, unchecked 1, checks 0, ignored 0, no flag (`a5_a6_no_model_no_drop`, T lines 517, 533 to 543) | exactly, both | the acceptance (c1, c2); ADR 0695 A5 | as ADR 0695 | 1 | code verification |
| A6 | c3, c4 | same ledger: `lessons` after the record equals `lessons` before it; before it no drop (same test, T lines 547 and 549) | equal | ADR 0693's claim; ADR 0695 A6 | equal | 1 | unchanged default output |
| C1 | c4 | `f701_hypothesis` (ADR 0624): 19 fast tests; once `--ignored`: `s1_s2_s5_nc1_nc2_worlds_heavy` (assertions lines 331 to 337) and `s4_boundary_size_heavy` (lines 431 and 432), their printed numbers | 19 pass; 2 heavy pass with S1 1, S2 1592 of 1595, NC1 400, NC2 61, S4 118 | the acceptance (c4); ADR 0695 C1 | as stated | 1 | unchanged default output |
| C2 | c4 | `f727_rerun_sample` (ADR 0662): 8 fast; once `--ignored`: `a1_a3_nc6_nc7_worlds_heavy` (lines 517 to 525), printed numbers | 8 pass; heavy passes with A1 394, A2 0, NC6 0, NC7 116, A3 pair counts 60 to 107 | the acceptance (c4); ADR 0695 C2 | as stated | 1 | unchanged default output |
| C3 | c4 | `f745_drawn_sample` (ADR 0693): 6 fast; once `--ignored`: `d_worlds_heavy` (lines 457 to 466), printed numbers | 6 pass; heavy passes with D1 399, D2 394, NC1 0 of 800 | the acceptance (c4); ADR 0695 C3 | as stated | 1 | unchanged default output |
| C4 | c4 | `f728_coupled_held` (10), `f749_floor_sample` (8), `rcfd-api` `--lib` | 0 failed | the acceptance (c4); ADR 0695 C4 | 0 failed | 1 | unchanged default output |
| BH | c3 | `baseline_hashes`, the file unedited | pass | rule 3 | pass | 1 | unchanged default output |
| R | c0 | `python scripts/fmt_check.py rcfd-api`; `cargo clippy -p rcfd-api --all-targets -- -D warnings` | clean | rule 7; ADR 0695 R | clean | 1 | code verification |
| N1 | c3 | after the proposal commit, `git diff --stat fbf865b41 HEAD` names only this ADR, `crates/rcfd-api/tests/f776_lessons_drawn.mutation.patch` and `docs/roadmap/proposals/1015-F-776.json`; the patch passes `git apply --check` at the head | none else; applies | rule 2; rule 3; rule 9 | none else; applies | 1 | unchanged default output |
| C5 | c0 | `cargo test -p rcfd-cli --release --test docs_site` after the proposal commit | pass | rule 7; ADR 0695 C5 | pass | 1 | code verification |

The numbers of C1 to C3 are those ADR 0695's addendum 1 measured with the same seeds; the heavy records are
deterministic, so "keeps its result" is these numbers exactly and each test's own assertions.

**The registered run**, each command once, in the worktree, with
`CARGO_TARGET_DIR=E:\projects\cfd\w49i-work\f776-lessons-verifier-checks-unamended-scratch\target` and
`CARGO_BUILD_JOBS=8`, on the commit that adds the mutation patch (nothing of the library or of any test changes):

0. `python scripts/fmt_check.py rcfd-api` and `cargo clippy -p rcfd-api --all-targets -- -D warnings` (R);
1. `cargo test -p rcfd-api --release --test f776_lessons_drawn -- --test-threads=1 --nocapture` (A0, A0b, A1 to A6);
2. `cargo test -p rcfd-api --release --no-fail-fast --test f701_hypothesis --test f727_rerun_sample --test
   f745_drawn_sample --test f728_coupled_held --test f749_floor_sample` (C1 to C4, fast);
3. `cargo test -p rcfd-api --release --no-fail-fast --test f701_hypothesis --test f727_rerun_sample --test
   f745_drawn_sample -- --ignored --nocapture` (C1 to C3, heavy records);
4. `cargo test -p rcfd-api --release --lib` (C4);
5. `cargo test -p rcfd-api --release --test baseline_hashes` (BH);
6. after the proposal commit: N1; `cargo test -p rcfd-cli --release --test docs_site` (C5); `python
   scripts/roadmap_proposals.py check --start 1145 docs/roadmap/proposals/1015-F-776.json`; `python
   scripts/process_report.py --check`.

A command of more than two minutes runs in the background and is waited for. A test that fails on a file refused by the
operating system under the shared machine's load is reported as such, not run again.

**Defaults (rule 3).** No library code, existing test, golden, hash table or `baseline_hashes.rs` is touched; the files
this work commits are this ADR, the mutation patch and the proposal file. A0, A0b, A6, C1 to C4, BH and N1 are the
bit-identity checks. No new test is written: every clause has a test on main.

## Negative controls and mutations (rule 16)

Negative controls, as ADR 0695: A0 and A0b (no records: nothing may change), A2 (the honest row is never dropped), A4 (a
forged record is believed neither way), A5 (a record that cannot be redone does not drop). M0, the copy without a
mutation, must pass all six tests of T (the harness's control).

ADR 0695's M33 to M40, each once, on a `git archive` copy of the commit that adds the mutation patch, in
`E:/projects/cfd/w49i-work/f776-lessons-verifier-checks-unamended-scratch/mut`, made a git repository there so that `git
diff --stat` is shown before each run (one file, 1 insertion and 1 deletion) and the tree reset after it. The script is
`mutate.py` of the scratch folder; each text below occurs exactly once in S =
`crates/rcfd-api/src/design/hypothesis.rs` at fbf865b4 (checked). Each mutant runs `cargo test -p rcfd-api --release
--target-dir target/mutation --test f776_lessons_drawn -- --test-threads=1` (all six tests of T). A mutant is caught when
at least one test of T fails; one that does not compile is not a run.

- **M33** (never drops) `Some((k, false, mismatched)) => {` becomes `Some((k, false, mismatched)) if false => {`. Reach:
  every row whose latest consistent record failed: A1's caught worlds, A3's pass then fail, A4 (b). Catcher: A1 (T line
  350), also A3 and A4.
- **M34** (stored `reproduced` used without the redo) `let mut why = drawn_record_problems(entries, k, model);` becomes
  `let mut why: Vec<String> = Vec::new();`. Reach: every drawn record of a row with a model; only the forged ones of A4
  change their reading (genuine records are consistent). Catcher: A4 ((a) at T line 428).
- **M35** (latest = first) `latest = Some((k, reproduced, mismatched));` becomes `if latest.is_none() { latest = Some((k,
  reproduced, mismatched)); }`. Reach: rows with two consistent records: only A3. Catcher: A3 (T line 378).
- **M36** (inconsistent counted) `row.drawn_ignored += 1;` becomes `row.drawn_ignored += 1; row.drawn_checks += 1;`.
  Reach: inconsistent records: A4 (a) to (e). Catcher: A4 ((a) at T line 428).
- **M37** (inconsistent drops) `row.drawn_ignored += 1;` becomes `row.drawn_ignored += 1; latest = Some((k, false,
  Vec::new()));`. Reach: rows whose last record is inconsistent: A4 (a), (c), (d), (e). Catcher: A4 ((a) at T line 426).
- **M38** (no model drops) `row.drawn_unchecked += 1;` becomes `row.drawn_unchecked += 1; latest = Some((k, false,
  Vec::new()));`. Reach: rows with a drawn record and no model: only A5 (A0's empty `rerun` has no records). Catcher: A5
  (T line 533).
- **M39** (hash comparison removed) `if e.settings.get("record_hash").and_then(Value::as_str) != Some(hash.as_str()) {`
  gets `false && ` after `if `. Reach: only A4 (d), whose record names another hash (`drawn_record_problems` does not
  read `record_hash`, lines 2950 to 3010). Catcher: A4 (T line 490).
- **M40** (rows reversed without records) `let base = lessons(entries, q, rerun);` in `lessons_drawn` becomes `let mut
  base = lessons(entries, q, rerun); if !entries.iter().any(|e| e.kind == KIND_DRAWN) { base.rows.reverse(); }`. Reach:
  ledgers with no drawn record and two rows or more: only A0b (A0's ledgers and A6's prefix hold one hypothesis).
  Catcher: A0b (T lines 590 and 591).

| Id | Expected to be caught by |
|---|---|
| M33 | A1, A3, A4 |
| M34 | A4 |
| M35 | A3 |
| M36 | A4 |
| M37 | A4 |
| M38 | A5 |
| M39 | A4 |
| M40 | A0b |

**The committed patch.** No `*.mutation.patch` exists for T, so M40 is committed, in the commit after this one, as
`crates/rcfd-api/tests/f776_lessons_drawn.mutation.patch` (made with `git diff` on a scratch copy of fbf865b4), whose
first line is `# expect-fail: cargo test -p rcfd-api --release --target-dir target/mutation --test f776_lessons_drawn --
a0b_two_hypotheses_order`. That test exists on main and is not ignored, so the command runs it.

## Decision rule

Done for F-776 if every row of the checks table holds in its one registered run with no amendment of this ADR, the
defaults are bit-identical (A0, A0b, A6, C1 to C4, BH, N1) and each of M33 to M40 is caught by a registered check of T;
partial otherwise. A mutation that does not compile, or a run not made for lack of disk space, is not a run and makes the
item partial. A check that misses is recorded as a miss with its cause and is not run again; if it could only be
corrected by an edit of an existing test, the work stops there and reports.

## Not covered

As ADR 0695 ("Limits (not covered)"): a ledger writer that appends genuine passing records after a failure; evidence
appended after a drawn record (F-781, ADR 0698, whose checks in `f781_drawn_newer.rs` are not this registration's);
rows whose evaluator the caller does not hold; library only, no MCP tool or CLI switch; synthetic evaluators, no CFD run.
No open question of scope was found before the run.

## Addendum 1: results (2026-12-05)

Commits: registration c14535c90; the mutation patch 5f48bc482; this addendum with the proposal file after them. Each
command of the registered run once, in the worktree on 5f48bc482, `CARGO_TARGET_DIR` the scratch folder's `target`,
`CARGO_BUILD_JOBS=8`; logs `step0_fmt.log` to `step5.log` in the scratch folder. No amendment was written.

| Id | Limit | Measured | Met |
|---|---|---|---|
| R | clean | `fmt_check.py rcfd-api` 330 target files, exit 0; clippy `-D warnings` exit 0 | met |
| A0 | 600 of 600 equal | 600 of 600 | met |
| A0b | 200 of 200 equal; 40 of 40 in order | 200 of 200; 40 of 40 | met |
| A1 | cases 40 of 40; caught and dropped at least 38 of 40 | 40 of 40; 40 of 40 | met |
| A2 | 40 of 40 | 40 of 40 | met |
| A3 | each exactly | fail then pass: 1 row, (checks 2, failed 1, latest 131); pass then fail: 0 rows, dropped record 131, mismatched [72] | met |
| A4 | each exactly | (a) 1 row, ignored 1, flag at 130; (b) 0 rows, dropped by the genuine record 130, forged 131 flagged ignored; (c), (d), (e) 1 row, checks 0, ignored 1 | met |
| A5 | exactly, both | no model and version 2: 1 row, unchecked 1, checks 0, ignored 0, no flag | met |
| A6 | equal | equal; no drop before the record | met |
| (T whole) | 6 pass | 6 passed, 39.1 s | met |
| C1 | 19 pass; S1 1, S2 1592 of 1595, NC1 400, NC2 61, S4 118 | 19 passed, 2 ignored; heavy 2 passed: S1 1, S2 1592 of 1595, NC1 400, NC2 61, S5 0, S3 0.047570, S4 118 of 4000 (372.9 s) | met |
| C2 | 8 pass; A1 394, A2 0, NC6 0, NC7 116, A3 60 to 107 | 8 passed, 1 ignored; heavy passed: A1 394, A1b 400, A2 0, NC6 0 (None 400), NC7 116, A3 800 of 800, pair counts 60..107 | met |
| C3 | 6 pass; D1 399, D2 394, NC1 0 of 800 | 6 passed, 1 ignored; heavy passed: D1 399, D2 394, D3 800, NC1 0 of 800, NC2 0, NC3 305, H1 0, H2 65..98 | met |
| C4 | 0 failed | f728 10 passed, f749 8 passed, `--lib` 160 passed, 4 ignored | met |
| BH | pass | 3 passed, 1 ignored (the known record) | met |

N1 and C5 follow in addendum 2, after the proposal commit.

**Mutations**, on a `git archive` copy of 5f48bc482 made a git repository of its own, `--target-dir target/mutation`,
each once; `git diff --stat` showed one file, 1 insertion and 1 deletion before each mutant, and the tree was clean after
each reset (`mut_run.log`, `mut_M*.log`). M0, the copy unmutated: 6 of 6 passed.

| Id | Failing tests of T (line) | Caught |
|---|---|---|
| M33 | A1 (350), A3 (392), A4 (453) | yes |
| M34 | A4 (428) | yes |
| M35 | A3 (378) | yes |
| M36 | A4 (428) | yes |
| M37 | A4 (426) | yes |
| M38 | A5 (533) | yes |
| M39 | A4 (490) | yes |
| M40 | A0b (590): 40 of 200 equal, 0 of 40 in order | yes |

Eight of eight caught, each by the check registered for it; M40 by A0b in the registered set, with no amendment.

**Deviations.** None. The mutations ran on their own copy at the same time as steps 1 to 5 of the registered run; no
registered command was run twice.

**Not run.** `f781_drawn_newer.rs` (ADR 0698's checks, not this registration's); whole-crate and workspace suites (the
lead's).

**Size (actual):** done; 0; 1; 0; 95000.

**Decision by the registered rule: done.** Every row of the checks table run so far held in its one registered run with no
amendment, the defaults are bit-identical by A0, A0b, A6, C1 to C4 and BH, and M33 to M40 were each caught by a
registered check; N1 and C5 are in addendum 2.

### Open questions for the maintainer

None of scope. ADR 0695's three remaining questions (latest wins after a genuine failure; library only; evidence newer
than the record, since answered by F-781) are not this registration's.

### For the lead: roadmap entries

> Status of F-776: done.

> ADR 1015, 2026-12-05, done: ADR 0695's checks run again on main unamended with A0b registered from the start; A0 600 of 600 and A0b 200 of 200 equal (40 of 40 in order), A1 40 of 40 caught and dropped, A2 to A6 met, every ADR 0624, 0662 and 0693 check kept its numbers, defaults bit-identical, and 8 of 8 mutations caught by registered checks, M40 (the row order) by A0b.

## Addendum 2: N1 and the checks after the proposal commit (2026-12-05)

Each once, on bfac2fbc3 (the commit of addendum 1 and the proposal file).

| Check | Limit | Measured | Met |
|---|---|---|---|
| N1 | only this ADR, the mutation patch and the proposal file; the patch applies | `git diff --stat fbf865b41 HEAD`: those three files, 268 insertions, 0 deletions; `git apply --check` of the patch: passed | met |
| C5 `cargo test -p rcfd-cli --release --test docs_site` | pass | 2 passed | met |
| `python scripts/roadmap_proposals.py check --start 1145 docs/roadmap/proposals/1015-F-776.json` | pass | "F-776: partial -> done; gap removed; note + 372 characters" | met |
| `python scripts/process_report.py --check` | only a generated file not current | 1 failure: `docs/adr/index.md` not current (the lead's, rule 9) | met |

The proposal check was run once on the file as written, just before its commit, which did not change it. This addendum
changes nothing above it. Every row of the checks table held: by the registered rule F-776 is done.
