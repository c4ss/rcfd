# ADR 0986: F-846 registration: the three si_eas_local_update_f844 trace tests of ADR 0985's census run again unamended, at the defaults and under the switch

Status: **REGISTERED 2026-12-04, written before any code of F-846 under this registration and before any run of its
checks.** Before this text nothing of this registration was run: the files under "What was read" were read, two
`git archive` copies of d368d80b1 were made in the scratch folder and instrumented, and their three test binaries were
being compiled (not run) while this was written. The estimates below are the numbers ADR 0985 measured, not measured
again. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f846-three-tests-unamended.md` ([the brief](briefs/f846-three-tests-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f846-three-tests-unamended`,
at the brief's commit d368d80b1. Scratch folder `E:/projects/cfd/w49i-work/f846-three-tests-unamended-scratch` (below:
the scratch folder). This is a further registration of roadmap item F-846 under rule 13; its parents are
[ADR 0985](0985-f846-registration-adr-0727-census-run-again-with-the-heavy-records.md), whose three tests of amendment 1
it runs again, and
[ADR 0727](0727-f846-registration-what-switching-the-default-local-mode-update-of-the-incompatible-hex8-to-the-warm-start-would-move.md).

**This is a measurement, not a default change.** No library line and no existing test is changed. The flip of the
constructor's default exists only in a scratch copy, as in ADRs 0727 and 0985.

## The item and the lead's decision

The acceptance of F-846 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. With the model's warm start turned on in test-only copies of each case (no default changed), the existing nonlinear tests of the incompatible Hex8 and the rcfd-api baseline cases that use the element: the number of results whose bits change, the largest relative change of each recorded measure against a registered tolerance, every solve whose outcome changes, and the committed element states through the save and restart path; the default bits unchanged.

Its gap: "Three ignored tests of si_eas_local_update_f844 (trace::f844_trace_*_heavy) were run only after amendment 1 of
ADR 0985, because the census runner could not name their logs; every other row was met unamended. Four test files added
after ADR 0727 that name the element are outside the census."

The lead's decision of 2026-11-30 (in the brief), on the maintainer's answer to ADR 0985's question 2 (option (b)): the
three tests are registered from the start, run once at the defaults and once under the switch on test-only copies as
ADR 0985 did, with log names that hold no character Windows refuses (checked before the run); limits and expected
outcomes as ADR 0985's amendment 1 measured them; ADR 0985's other rows cited, not run again; no default changed; no
library change and no amendment, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option
always). The four later test files are the switch item's (the maintainer's answer to ADR 0985's question 1); not this
work's.

The clauses are ADR 0727's, as ADR 0985 kept them: **c0** every limit registered (here, ADR 0985's and ADR 0725's,
unchanged); **c1** the warm start (`SolidModel::set_incompatible_mode_warm_start(true)`, ADR 0660 D1, alone) turned on
in test-only copies, no default changed; **c2** the existing nonlinear tests of the incompatible Hex8 (here the three);
**c3** the rcfd-api baseline cases that use the element (ADR 0985 BH-F, cited); **c4** the number of results whose bits
change; **c5** the largest relative change of each recorded measure against a registered tolerance; **c6** every solve
whose outcome changes; **c7** the committed element states through the save and restart path (the state classes of the
three tests' records here; the save and restart rows R1 to SM of ADR 0985's B in the run named DF and BR below); **c8**
the default bits unchanged.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; ADR 0985 in full (its registration, amendment 1, Addendum 1 and
the answers of 2026-12-04); in ADR 0985's scratch folder `E:/projects/cfd/w49i-work/f846-warm-start-census-unamended-scratch`
the scripts `instrument.py`, `compare.py`, `run_census.py`, `run_census_amendment1.py`, `mutations.py`, `build.sh`, the
lists `logs-heavy-base/_list_amendment1.txt`, the summaries of the three tests' runs and `census-compare-heavy.log` (the
lines of `si_eas_local_update_f844`); `crates/rcfd-fem/tests/si_eas_local_update_f844.rs` on main (the header, `Checks`
lines 13 to 58, the module `trace` from line 983: `block_mesh` line 1086, `ADR0678_TEXT` line 1125, `rebuild_to_rung_4`
line 2726, `trace_of` line 2813, the three tests lines 3024 to 3151); the roadmap entry of F-846 (by a script); the
proposal file of ADR 0985; `scripts/process_report.py` (the table of checks it reads); the tolerance table's row
"Bit-identity of default output" ([the tolerance table](../process/tolerances.md)).

**The code on main against what ADR 0985 measured.** `git diff --stat 094bc854 d368d80b1 -- crates/rcfd-fem/src` is
empty, and so is the diff of `si_eas_local_update_f844.rs`, `si_eas_warm_default_f846.rs`, `si_eas_default_bits.rs` and
`si_eas_hg_default_bits.rs`; between the two commits `crates/` gained only test files of other items
(`si_eas_hg6_backtracking_f732.rs`, lines added to `si_eas_hg15.rs`) and mutation patches, among them ADR 0985's
`si_eas_warm_default_f846.mutation.patch`. ADR 0985's instrument applied to d368d80b1 unchanged (every anchor occurs
once), and `diff -r -q` of the two copies names `model.rs` alone, whose diff is the one line of the flip (line 1028,
`copies-diff.log`). ADR 0727's mutation strings occur in `si_eas_warm_default_f846.rs` at d368d80b1 as `mutations.py`
requires (counted by a script): MU1 4, MU2 1, MU3 1, MU4 1, MU5 1.

**Arithmetic beforehand.** (1) ADR 0985's numbers for the three tests alone: ADR 0985's records were compared by this
work's `compare.py` (below), limited to the binary `si_eas_local_update_f844`, on ADR 0985's dump and log folders
(`adr0985-f844-compare.log` in the scratch folder): 24 records in each copy, all paired; 21 switched `ok/ok`, 0 explicit,
0 in neither class; 21 of 21 switched results change bits, 492453 of 619038 values; largest relative change `u`
1.29e-14, internal force 2.89e-14, every other group 0; no record qualifies for CF1a or CF1b; 3 outcome changes (the
observed `16^3` punch solve of ADR 0678, `err` in both, pivot `-4.651826504388123e6` in base and `-4.651826511252696e6`
in flip); 0 iteration changes. These are the estimates below. (2) The log-name check made on ADR 0985's listed names
(`ln-dry.log`): the names the runner writes are `si_eas_local_update_f844__trace__f844_trace_backtracking_heavy.log`,
`si_eas_local_update_f844__trace__f844_trace_trust_region_heavy.log` and
`si_eas_local_update_f844__trace__f844_trace_warm_heavy.log`; **none holds a character Windows refuses** (the nine
characters backslash, slash, colon, asterisk, question mark, double quote, less than, greater than and vertical bar);
the test of the check flags `x__trace::a.log` and `a?b.log`. The runner repeats this check on the names it lists before
it starts any test (LN below). (3) Margins: limit over estimate.

## Design

No design of its own: ADR 0985's census (ADR 0727 D1) for one binary, with ADR 0985's scripts copied into
`scripts/` of the scratch folder, changed only as listed.

- **The copies.** Two `git archive` copies of d368d80b1, **base** and **flip**, instrumented by ADR 0985's
  `instrument.py` unchanged (flip with `--flip`: `incompatible_mode_warm_start: true` in `SolidModel::new`). d368d80b1
  and the tip of this work differ only in files that are not compiled (this ADR, the proposal file). Built by
  `build.sh` (ADR 0985's, the binary list set to `si_eas_local_update_f844`, `si_eas_default_bits`,
  `si_eas_hg_default_bits`), targets under the scratch folder's `target`, `--no-run`; executables from cargo's JSON.
- **The runner.** `run_census.py` is ADR 0985's runner of its amendment 1 (the log name `<binary>__<test name>.log`
  with `::` as `__`), with `bins.txt` naming the one binary and one addition, the check **LN**: after listing the ignored
  tests (`--list --ignored`) and before starting any, it writes every log name and those that hold one of the nine
  characters to `_summary.log`, and stops with nothing run if any does. Run once per copy:
  `python scripts/run_census.py <copy> heavy 3`, both copies at once (three lanes each, so the three tests of a copy at
  once), `F846_DUMP` the copy's heavy dump folder, current directory the copy's `crates/rcfd-fem`. Each test runs alone
  (`--ignored --exact <name>`), its seconds measured by the runner.
- **C1 and C2.** In flip, the executables of `si_eas_default_bits` and `si_eas_hg_default_bits` are run once each with
  their default tests, as ADR 0985's default census ran them (current directory the copy's `crates/rcfd-fem`), with
  `F846_DUMP` unset (the instrument writes nothing then); logs `c1-flip.log`, `c2-flip.log`.
- **The comparison.** `compare.py` is ADR 0985's with the scratch root as an optional second argument and the binary list
  set to `si_eas_local_update_f844`; nothing else changed: value groups, `T = 1e-6`, SL' and CX, CF1a, CF1b, the outcome
  rules and the heavy part's test outcome change (pass and fail, or both fail with a different first failing text) are
  ADR 0985's. Run once: `python scripts/compare.py heavy`, output `compare-heavy.log`.
- **ADR 0985's B, in the worktree.** `cargo test -p rcfd-fem --release --test si_eas_warm_default_f846 -- --nocapture
  --test-threads=1`, once (DF and BR below), as the unmutated run of the mutations' catchers on main.

## Checks

The registered runs are, once each: the runner in base and in flip; C1 and C2 in flip; the comparison; in the worktree
with `CARGO_TARGET_DIR` the scratch folder's `target`, ADR 0985's B (DF, BR), BH, S6, S7, S8; the mutations.

The three tests' limits are their own (ADR 0725's, in the file on main, unchanged); the census limits are ADR 0985's.
Estimates are ADR 0985's measured numbers (arithmetic 1). Margins are limit over estimate; `n/a` where the limit is exact
or a report. Rows marked "reported" are findings of the measurement, not limits (ADR 0727 and ADR 0985: a measure above
`T`, a class (iv) test and an outcome change under the switch are what the item asks for).

| Id | Clause | Check (where) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| LN | c2 | the runner, in each copy, before any test starts: the log names of the listed ignored tests against the nine characters Windows refuses | none holds one (else nothing is run, and the run is recorded as not made) | the brief (the lead's decision of 2026-11-30) | 0 of 3 (`ln-dry.log`) | n/a (exact) | code verification |
| H0' | c2 | `--list --ignored` of the base and the flip executable of `si_eas_local_update_f844` (`_list.txt`) | exactly `trace::f844_trace_backtracking_heavy`, `trace::f844_trace_trust_region_heavy`, `trace::f844_trace_warm_heavy` | ADR 0985 amendment 1 (its list) | the three | n/a (exact) | code verification |
| HC0' | c2 | each of the three run once in base and once in flip by the registered runner, with no amendment: outcome (passed, failed with its first failing text, did not finish) and seconds | 3 of 3 run and finished in each copy | the brief; ADR 0985 HC0 | 3 of 3; base 171.6 s, 240.1 s, 152.9 s; flip 112.3 s, 113.0 s, 113.1 s | n/a | code verification |
| HB | c2, c8 | base: the three tests' own rows (OB line 2734; R1 lines 2780 to 2784; S5 lines 2787 to 2795; W0, B0, T0 lines 2842 to 2898; RW1 to RW3 lines 3037 to 3075; PLN lines 3116 to 3130), the one assertion `finish` (line 56) | each of the three passes | ADR 0725 (the limits in the file, unchanged); ADR 0985 amendment 1 measured | 3 passed | n/a | code verification |
| HF | c6 | flip: the three tests' outcomes and first failing texts | reported; expected as ADR 0985 measured: backtracking fails at OB, S5 (three rows), PLN, B0; trust region at OB, S5 (three rows); warm at the refusal `FieldLength` of key `state` (expected 0, found 9) at element 0 | ADR 0985 Addendum 1, HNT | the three fail as said | n/a | solution verification |
| HN0' | c2 | records of the three tests, base, flip, paired; unpaired | reported | ADR 0985 HN0 | 24, 24, 24; 0 unpaired | n/a | code verification |
| HSL' | c7 | every paired `ok/ok` record with states is switched or explicit | no record in neither class | ADR 0727 amendment 1, SL'; ADR 0985 HSL' | 0 (21 switched, 0 explicit) | n/a (exact) | code verification |
| HCX | c1 | every explicit record: values differing and counts | `0` and equal counts in every one | ADR 0727 amendment 1, CX; ADR 0985 HCX | no explicit record | n/a (exact) | code verification |
| HCF1 | c4 | CF1a and CF1b of ADR 0985 on the three tests' records | `0` in every qualifying record; with none, reported as none (the clause stands on ADR 0985's HCF1a, 2 records, and HCF1b, 5 records, cited) | ADR 0727 CF1; ADR 0985 HCF1a, HCF1b | no qualifying record | n/a (exact) | code verification |
| HN4' | c4 | switched results whose bits change, of the paired switched `ok/ok`; values differing | reported | ADR 0985 HN4 | 21 of 21; 492453 of 619038 | n/a | solution verification |
| HN5' | c5 | per value group the largest relative change over the switched records without an outcome change | reported against `T = 1e-6` (above `T`: a finding, named) | ADR 0727 N5; ADR 0985 HN5 | `u` 1.29e-14, internal force 2.89e-14, others 0 | 3.5e7 | solution verification |
| HN6' | c6 | solves whose outcome changes, each listed; iteration changes | reported | ADR 0985 HN6 | 3 (`err` in both, the pivot's last digits); 0 iteration changes | n/a | solution verification |
| HNT' | c6 | tests whose outcome changes, each with its class | reported | ADR 0985 HNT | the three pass in base and fail in flip: backtracking and trust region (iii), (iv); warm (iv) | n/a | solution verification |
| C1 | c8 | flip: `si_eas_default_bits` default tests | passes | ADR 0727 C1; ADR 0985 C1 | passes | n/a | unchanged default output |
| C2 | c1 | flip: `si_eas_hg_default_bits` default tests | fails | ADR 0727 C2; ADR 0985 C2 | fails (B1 digest) | n/a | code verification |
| B | c8 | `git diff --stat d368d80b1 -- crates/*/src` at the tip | empty | rule 3; ADR 0985 B | empty | n/a (exact) | unchanged default output |
| BH | c8 | `cargo test -p rcfd-api --release --test baseline_hashes` in the worktree | passes | rule 3; tolerance table, "Bit-identity of default output" | 3 passed, 1 ignored | n/a (exact) | unchanged default output |
| DF | c8 | ADR 0985's B in the worktree: the default copies' nine digests against the records' `EXPECTED` (line 393 of `si_eas_warm_default_f846.rs`) | equal | ADR 0727 DF; ADR 0985 DF | 9 of 9 | n/a (exact) | unchanged default output |
| BR | c4, c5, c7 | the same run: ADR 0985's rows Z1 to SM (its table, lines 221 to 236), each printing `met`; 3 tests passed | every row met | ADR 0727 Z1 to SM; ADR 0985 the same rows | every row met, ADR 0985's numbers | n/a | code verification |
| S6 | | `python scripts/fmt_check.py rcfd-fem`; `cargo clippy -p rcfd-fem --release --lib --test si_eas_local_update_f844 --test si_eas_warm_default_f846 -- -D warnings` (no crate is touched; the targets run here) | clean | rule 7; ADR 0985 S6 | clean | n/a | code verification |
| S7 | | `cargo test -p rcfd-fem --release --lib`; `cargo test -p rcfd-fem --release --test si_eas_local_update_f844` (its default tests) | pass | rule 7; ADR 0985 S7 | 17 passed; 4 passed | n/a | code verification |
| S8 | | `cargo test -p rcfd-cli --release --test docs_site` | pass | rule 7; ADR 0985 S8 | 2 passed | n/a | code verification |

No row is of kind validation: the item claims no agreement with a measured case. Beside these, by rule 7:
`python scripts/roadmap_proposals.py check --start 1143` on the proposal file and `python scripts/process_report.py
--check`. Each is made once; an output already shown is not made again.

**Cited, not run again** (ADR 0985, Addendum 1, met in its registered run on code that d368d80b1 does not change): the
default census (C0, CF1a, CF1b, SL', CX, N0 to NT), BH-F (c3), H0 (90) and the heavy census of the other 87 ignored
tests with HCF1a, HCF1b, HSL', HCX, HN0 to HNT on them.

## Negative controls and planned mutations (rule 16)

Controls: C2 and the flip's three tests (the flip reaches the driver), C1 (it does not reach the Full and BBar paths nor
the linear Incompatible path), HCF1 where a record qualifies, HCX (the flip does not reach a model that sets the flag
itself), DF (B's copies are those of the records), and ADR 0985's controls inside BR (Z1, Z2, NCW, NCR1, NCS1, NCR2, NCS2).

The mutations are ADR 0985's MU1 to MU6, MU1 to MU5 by exact text replacement in
`crates/rcfd-fem/tests/si_eas_warm_default_f846.rs` with the strings of ADR 0727's `mutations.py` (copied unchanged as
`scripts/mutations_adr0727.py`), driven by ADR 0985's `mutations.py` (the scratch path changed, nothing else):

| Id | Mutation (line at d368d80b1) | Must be caught by (at least one) |
|---|---|---|
| MU1 | the warm builders ignore the flag, `set_incompatible_mode_warm_start(false)` (lines 178, 240, 258, 275) | NCW, WL, R1, S2 (in BR) |
| MU2 | the transient restart restores the state with its modes cut off (line 586) | R3 (in BR) |
| MU3 (committed by ADR 0985) | the default copy of the Q1 block uses 5 increments (line 444) | DF |
| MU4 | B's bit counter compares a vector with itself (line 68) | NCW, NCR2, NCS2 (in BR) |
| MU5 | the static chain passes the initial states at every link (line 664) | S1, S2 (in BR) |
| MU6 | the census without the flip | realised by base: the three tests and C2's binary pass there and fail in flip (no separate run) |

Each of MU1 to MU5 is applied to one `git archive` copy of the tip (the registration commit) in the scratch folder
(`mut`), the test file restored from an unmutated copy before the next and compared byte for byte at the end, all built
there with `--target-dir target/mutation`; `git diff --no-index --stat` of the unmutated and the mutated file shows each
change before its run. Each is run once:
`cargo test -p rcfd-fem --release --target-dir target/mutation --test si_eas_warm_default_f846 -- --nocapture --test-threads=1`,
and the rows that print `MISSED` and the failing tests are recorded. A mutation is caught when at least one of its
catchers prints `MISSED`.

**The committed mutation.** One is committed already: `crates/rcfd-fem/tests/si_eas_warm_default_f846.mutation.patch`
(ADR 0985, MU3), whose first line is
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_eas_warm_default_f846 f846_default_records_with_the_warm_start`;
the test it names exists and runs (not ignored). No further patch is committed (the brief: one only if none is
committed). It is applied in `mut` by `git apply` after the restore, and its first line's command run there once; it
must fail with DF printing `MISSED`.

The test-only copies (base, flip, mut) and their targets are deleted when the results are written.

## Size

Size (agent): done; 0; 2; 0; 115000

(Expected done: the three tests ran in ADR 0985 with the outcomes registered here, and the one defect was the log name,
checked now. No further registration. Two heavy runs: the three tests in base and in flip, at once, about 5 minutes of
wall time with the builds before them. No question for the maintainer. Bytes to read: the brief, AGENTS.md and the rules
(about 24000), ADR 0985 (47544), its scripts (about 25000), the lines of the test file named above (about 18000).)

## Decision rule

- **done** for F-846: LN met and the runs made; H0' met; HC0' met with each of the three run once in each copy by the
  registered runner; HB met (the three pass at the defaults); HSL', HCX and HCF1 met (HCF1 with no qualifying record
  counts as reported, as registered above); HF, HN0' to HNT' reported; C1, C2, B, BH, DF and BR met; S6 to S8 met; MU1 to
  MU5 each caught by a catcher named above, the committed patch's command failing, MU6 realised; and no amendment of
  this registration.
- **partial**: otherwise: a limit row missed (recorded with its number and cause), a row not run, a test that does not
  finish in a copy, a mutation not caught, or an amendment.
- **todo**: B, BH, C1 or DF fails (a default bit changed), or the three tests were not run.

A measure above `T`, a test of class (iv) and an outcome change under the switch (HF, HN4' to HNT'), including one that
differs from ADR 0985's, are findings of the measurement, not misses.

## What is not covered

- ADR 0985's other rows (cited above) and what ADR 0985 lists as not covered: the four test files added after ADR 0727
  that name the element (the switch item's, by the maintainer's answer to ADR 0985's question 1), the driver entries
  listed only, one switch only, no file-level save of the static driver's states, no default changed.
- The whole `rcfd-fem` integration suite (rule 7).

## Open questions for the maintainer

None at registration. Whether the warm start becomes the default stays the maintainer's (ADR 0985's question 3).

## Addendum 1: results (2026-12-04)

Commits: the registration 21f1ad1f8 (alone); this addendum with the proposal file `docs/roadmap/proposals/0986-F-846.json`.
No library or test file changed; no patch committed (ADR 0985's MU3 patch is the committed mutation). There is no
amendment. Each registered run was made once; no limit was changed. Logs in the scratch folder: `copies-diff.log`,
`ln-dry.log`, `adr0985-f844-compare.log`, `logs-heavy-base/`, `logs-heavy-flip/` (one libtest log per test,
`_summary.log`, `_list.txt`), `compare-heavy.log`, `c1-flip.log`, `c2-flip.log`, `b-src-diff.log`, `run1-b.log`,
`bh-worktree.log`, `s6-fmt.log`, `s6-clippy.log`, `s7-lib.log`, `s7-si_eas_local_update_f844.log`, `mutations.log`,
`mut-*.log`, `s8-docs.log`; the scripts in `scripts/`.

**LN.** The runner wrote, in each copy before starting any test: "LN log names checked: 3
[`si_eas_local_update_f844__trace__f844_trace_backtracking_heavy.log`, `..._trust_region_heavy.log`,
`..._warm_heavy.log`]; holding a refused character: 0". Met; the run was made.

**The three tests.** Both copies at once, three lanes each. Base: all three passed (status 0; runner seconds 174.0,
256.8, 151.7 for backtracking, trust region, warm; libtest 173.96 s, 256.74 s, 151.66 s). Flip: all three failed
(status 101; 108.9 s, 109.2 s, 110.0 s), with exactly ADR 0985's first failing texts: backtracking at OB, S5 (`lambda_5`
1.094e-12 against 1e-12, `a_5` 9.34e-9 against 1e-9, `sigma_5` 3.29e-6 against 1e-6), PLN (the plain trace starts) and
B0 BT (lengths differ); trust region at OB and the same three S5 rows; warm at the refusal `FieldLength { key: "state",
expected: 0, found: 9 }` at element 0.

**The comparison** (`compare-heavy.log`): records 24, 24, 24 paired, 0 unpaired; 21 switched, 0 explicit, 0 in neither
class; no qualifying CF1a or CF1b record; 21 of 21 switched results change bits, 492453 of 619038 values; largest
relative change `u` 1.290e-14, internal force 2.886e-14, every other group 0, none above `T`; 3 outcome changes, the
observed punch solve of ADR 0678 `err` in both with the pivot `-4.651826504388123e6` in base and `-4.651826511252696e6`
in flip; 0 iteration changes. Apart from the seconds, the output equals line for line the same script's output on ADR
0985's records (`adr0985-f844-compare.log`).

| Id | Limit | Measured | Met |
|---|---|---|---|
| LN | no log name holds a refused character | 0 of 3, in each copy | yes |
| H0' | the three named tests | the three, in base and flip | yes |
| HC0' | 3 of 3 run and finished in each copy, no amendment | 3 of 3 in each copy, once | yes |
| HB | each passes in base | 3 passed | yes |
| HF | reported | the three fail as ADR 0985 measured | reported |
| HN0' | reported | 24, 24, 24; 0 unpaired | reported |
| HSL' | no record in neither class | 0 (21 switched) | yes |
| HCX | `0`, equal counts | no explicit record | yes |
| HCF1 | `0`; none: reported | no qualifying record (reported; ADR 0985 HCF1a, HCF1b cited) | reported as registered |
| HN4' | reported | 21 of 21; 492453 of 619038 | reported |
| HN5' | reported against `T = 1e-6` | `u` 1.29e-14, internal force 2.89e-14 | reported, within `T` |
| HN6' | reported | 3 (`err` in both), 0 iteration changes | reported |
| HNT' | reported | the three pass in base, fail in flip | reported |
| C1 | passes in flip | 1 passed | yes |
| C2 | fails in flip | failed (B1, line 329) | yes |
| B | empty | empty (`b-src-diff.log`, 0 bytes) | yes |
| BH | passes | 3 passed, 1 ignored | yes |
| DF | equal | 9 of 9 equal | yes |
| BR | every row met | 35 rows `met`, 0 `MISSED`, 3 passed (NCW 293, NCS2 53, largest WB `u` 1.83e-15) | yes |
| S6 | clean | `fmt_check.py rcfd-fem` 398 files, exit 0; clippy exit 0 | yes |
| S7 | pass | `--lib` 17 passed, 1 ignored; `si_eas_local_update_f844` 4 passed, 3 ignored | yes |
| S8 | pass | `cargo test -p rcfd-cli --release --test docs_site`: 2 passed (run on this addendum's text before this cell was filled) | yes |

### Mutations (each on a `git archive` copy of 21f1ad1f8, `--target-dir target/mutation`, run once)

| Id | Caught | By |
|---|---|---|
| MU1 | yes | NCW (0), WL (4 cases), S2; also NCS1, NCS2, NCR1, NCR2 |
| MU2 | yes | R3 (133 values differ); also NCR2 |
| MU3 (committed) | yes | DF (digest `0x208b96098c8727b8`); the patch's own command exited 101 with the same row |
| MU4 | yes | NCW, NCS2, NCR2 (0) |
| MU5 | yes | S1 (lengths differ), S2; also NCS1, NCS2 |
| MU6 | realised | base: the three tests passed there and failed in flip; C2's binary failed in flip |

Each mutated file showed a change in `git diff --no-index --stat` before its run; the test file was restored byte for
byte after each (`restored byte for byte: True`, twice).

### Deviations

None. Times differ from ADR 0985's by a few seconds; no time is a limit.

### Not run

What the registration cites from ADR 0985 (the default census, BH-F, the other 87 ignored tests). The whole `rcfd-fem`
suite (rule 7).

### Size

Size (actual): done; 0; 2; 0; 115000

### Decision

**done**, by the registered rule: LN met and the runs made; H0', HC0', HB,
HSL', HCX met; HCF1 reported as registered (no qualifying record); C1, C2, B, BH, DF, BR, S6, S7 met; MU1 to MU5 caught,
the committed patch's command failed, MU6 realised; no amendment. With ADR 0985's rows met unamended, every row of F-846's
census now holds in a registered run with no amendment. The measurement for the three tests: 21 of 21 switched results
change bits, by at most 2.9e-14; one solve changes its error text (the pivot's last digits); all three heavy records
fail under the switch (OB and ADR 0711's rung-5 numbers, and one refusal of a warm state), as ADR 0985 found.

### Open questions for the maintainer

None. Whether the warm start becomes the default stays the maintainer's (ADR 0985's question 3).

## For the lead: roadmap entries

> Proposed status: done.

> F-846 (ADR 0986, 2026-12-04): the three si_eas_local_update_f844 trace tests of ADR 0985's census run again with no amendment (log names checked before the run, none refused): at the defaults all three pass; under the warm start all three fail as ADR 0985 measured (ADR 0678's error text in the pivot's last digits, ADR 0711's rung-5 numbers by up to 3.3e-6, one refusal of a warm state); 21 of 21 switched results change bits by at most 2.9e-14. Defaults bit-identical (baseline_hashes, DF 9 of 9); 5 of 5 mutations caught. With ADR 0985's other rows, every check of F-846 is met unamended.

## Answers of the maintainer (2026-12-01), written by the lead

No open questions. Merged at 06f63fad9; F-846 recorded done.
