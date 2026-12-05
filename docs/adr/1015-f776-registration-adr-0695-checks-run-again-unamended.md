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
