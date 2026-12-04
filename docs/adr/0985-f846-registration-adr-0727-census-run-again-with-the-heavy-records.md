# ADR 0985: F-846 registration: ADR 0727's census of the warm start as a default run again on main, the state-length row in amendment 1's form, CF1's second clause on recorded inputs, and the ignored records of the 34 binaries under the switch and at the defaults

Status: **REGISTERED 2026-12-01, written before any code of F-846 under this registration and before any run of its
checks.** Before this text nothing of this registration was run: the files under "What was read" were read, two
`git archive` copies of 094bc854 were made in the scratch folder and instrumented, and their 34 test binaries were
compiled (not run) while this was written. The estimates below are the measured numbers of ADR 0727's addendum, not
measured again. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f846-warm-start-census-unamended.md` ([the brief](briefs/f846-warm-start-census-unamended.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f846-warm-start-census-unamended`, at the brief's commit 094bc854. Scratch folder
`E:/projects/cfd/w49i-work/f846-warm-start-census-unamended-scratch` (below: the scratch folder). This is a further
registration of roadmap item F-846 under rule 13; its parent is
[ADR 0727](0727-f846-registration-what-switching-the-default-local-mode-update-of-the-incompatible-hex8-to-the-warm-start-would-move.md),
whose census and checks it runs again.

**This is a measurement, not a default change.** No library line and no existing test is changed. The flip of the
constructor's default exists only in a scratch copy, as in ADR 0727.

## The item and the lead's decision

The acceptance of F-846 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. With the model's warm start turned on in test-only copies of each case (no default changed), the existing nonlinear tests of the incompatible Hex8 and the rcfd-api baseline cases that use the element: the number of results whose bits change, the largest relative change of each recorded measure against a registered tolerance, every solve whose outcome changes, and the committed element states through the save and restart path; the default bits unchanged.

Its gap: "One clause of a control could not be evaluated, and the heavy records were not run. The state-length row was
registered too strictly and was corrected by an amendment before the comparison."

The lead's decision of 2026-11-30 (in the brief): ADR 0727's checks are run again on main, with ADR 0727's census
registered from the start with the state-length row in amendment 1's form (SL' and CX), CF1's second clause given a
set-up that can be evaluated or stated as not covered before the run, and the ignored heavy records of the 34 binaries
run under the switch and at the defaults as part of the census (their count, time and outcome registered); the
mutations as ADR 0727 registered them; limits unchanged; no default changed; no library change; no amendment, on the
maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Scope ADR 0727 names as not
covered is not this work's.

ADR 0727's clauses are kept: **c0** every limit registered (here, ADR 0727's, unchanged); **c1** the warm start
(`SolidModel::set_incompatible_mode_warm_start(true)`, ADR 0660 D1, alone) turned on in test-only copies, no default
changed; **c2** the existing nonlinear tests of the incompatible Hex8; **c3** the rcfd-api baseline cases that use the
element; **c4** the number of results whose bits change; **c5** the largest relative change of each recorded measure
against a registered tolerance; **c6** every solve whose outcome changes; **c7** the committed element states through
the save and restart path; **c8** the default bits unchanged.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; ADR 0727 in full (the clauses, the readings c1 to c7, the
arithmetic 1 to 6, D1, D2, the check tables, the controls, MU1 to MU6, the decision rule, amendment 1, Addendum 1, the
remaining questions and the roadmap entries); the form of
[ADR 0981](0981-f779-registration-adr-0697-checks-run-unamended.md); ADR 0727's scratch scripts
`w49i-work/f846-scratch/instrument.py`, `compare.py`, `run_census.sh` and `mutations.py`, and the head of its
`mutations.log`; the test file `crates/rcfd-fem/tests/si_eas_warm_default_f846.rs` on main (its checks and the lines
below); in `crates/rcfd-fem/src/` on main: `nonlinear.rs` (`check_fields`, `hex8_evaluate`, `solve_increment`,
`solve_from_field_reusing`, the internal-force path at line 1040), `nl_incompatible.rs` (`evaluate` at line 990,
`warm_state`, `given_warm`), `nl_transient.rs` (`restore`, lines 1060 to 1100), `arclength.rs` (`trace`, `trace_from`),
`rotating.rs` (the copy at line 344), `model.rs` (`SolidModel::new`, line 1028); the ignore texts of the 90 ignored
tests of the 34 files; the call sites of `solve_increment` and `solve_from` in the 34 files; the roadmap entry of F-846
(by a script); `scripts/process_report.py` (the table of checks it reads); the tolerance table's row "Bit-identity of
default output" ([the tolerance table](../process/tolerances.md)).

Arithmetic beforehand: the margins of the check table (limit over ADR 0727's measured number), the count of ignored
tests (below), and the time of the heavy part (below).

## The code on main against what ADR 0727 measured (recorded before the run)

ADR 0727 ran its census on `git archive` copies of 3e14b06b. At 094bc854:

- **The 34 census files are unchanged**: `git diff --stat 3e14b06b 094bc854` is empty for each of the 34 root files and
  for `crates/rcfd-fem/tests/f703/` (the body of `si_eas_hg3_rd` and `si_eas_hg3_rl`). None of the 34 uses
  `tests/common/mod.rs`, which changed. The in-process file `si_eas_warm_default_f846.rs` is unchanged from 3e14b06b.
- **Library files on the census paths changed by later items** (`git diff --stat 3e14b06b 094bc854 --
  crates/rcfd-fem/src`): `nl_incompatible.rs` and `nonlinear.rs` (F-847, ADR 0729: the public element entry points accept
  a state with the nine modes, `given_warm`; `hex8_evaluate` passes `given_warm(material, state)` where it passed
  `false`), `nl_transient.rs` (ADR 0729 D3: the restore's refusal names the first element and its two lengths; the rule
  of what is accepted is unchanged), `nonlinear.rs` and `arclength.rs` (F-797, ADR 0726: `trace_from` and the prescribed
  load of a control, off by default; `trace` itself unchanged), `rotating.rs` (ADR 0847: the hyperelastic-structures copy
  removed; the warm-start copy at line 352 kept), `model.rs` (comments, ADR 0746's lifted refusal, two shell checks;
  the constructor's line `incompatible_mode_warm_start: false` kept, now line 1028), and `assemble.rs`, `mesh.rs`,
  `mat_hyper.rs` and others on paths of other elements.
- **Expected effect** (reading, not a limit): the driver evaluates with the model's flag as before (`evaluate` takes
  `model.incompatible_mode_warm_start()`, line 1051 and 1150 of `nonlinear.rs`), and the default model still refuses a
  state with modes at the driver (`check_state` in `evaluate`); so the census's records should repeat ADR 0727's. The one
  expected change: the four patch tests of ADR 0727's class (iv) no longer fail at `modes_and_strains` (ADR 0729 makes it
  accept a warm state) but, as the roadmap's note of F-846 records, at their own PT4 set-up line (an index into a 9-value
  chunk); they stay class (iv). The refusal text of NCR1 differs (ADR 0729 D3); NCR1 asserts only the refusal (line 598).
- **Test files added since ADR 0727 that name the formulation** (`grep -l Incompatible` over the added files):
  `sa_arclength_fold_f845.rs`, `sa_arclength_given_state_f797.rs`, `si_eas_warm_entry_f847.rs`,
  `si_harmonic_elastic_beside_visco.rs`. They are not among ADR 0727's 34 binaries, which the brief names as the census;
  they are not run here (open question 1).
- ADR 0727's instrument applies to main unchanged (every anchor string of `instrument.py` occurs once; the copies
  compiled), and ADR 0727's mutation strings occur in `si_eas_warm_default_f846.rs` at 094bc854 as `mutations.py`
  requires (counted by a script): MU1 4 times (lines 178, 240, 258, 275), MU2 once (586), MU3 once (444), MU4 once (68),
  MU5 once (664).

This registration measures main's code; where a number differs from ADR 0727's, the difference is recorded, not
diagnosed away.

## Design

No design of its own: ADR 0727's D1 (the census, scratch) and D2 (the in-process file, on main), with three set-up
choices fixed here before any run.

### The census copies and the instrument

Two `git archive` copies of 094bc854 in the scratch folder, **base** and **flip** (094bc854 and the tip of this work
differ only in files that are not compiled: this ADR, the mutation patch, the proposal file). Both are instrumented by
`scripts/instrument.py` of the scratch folder, which is ADR 0727's `instrument.py` (kept beside it as
`instrument_adr0727.py`) with one addition: the records of `solve_increment` and `solve_from` also write the inputs of
the solve, `in_u` (the committed or start displacement), `in_state_lengths` and `in_state_values` (the given states).
Nothing else of the instrument changes; it changes no value. flip also gets the one changed line
`incompatible_mode_warm_start: false` to `true` in `SolidModel::new` (`model.rs` line 1028). `diff -r -q` of the two
copies names `model.rs` alone, and its diff is that line (checked after the instrumentation).

### CF1's second clause: a set-up that can be evaluated

ADR 0727 amendment 1 found the clause not evaluable because the records held no input states. With the input record
above, the clause is evaluated as **CF1b**: every paired `ok/ok` record of `solve_increment` or `solve_from` that is
**switched** (by SL') and whose inputs `in_u`, `in_state_lengths` and `in_state_values` are bit-equal in the two copies.
Equal input lengths on a switched record mean no input state carries the nine modes (the base model is a default model
and refuses a state with modes, `check_state`), so arithmetic 1 of ADR 0727 applies: the first evaluation is the
default's from `alpha = 0`, and `0` values may differ in `u`, the internal force and the material part of the states.
Expected to qualify (reading): at least the column solves of `si_eas_hg14` `f774_fast_amended`, from `initial_states`
(line 1928). **If no record qualifies in either census part, CF1b is not evaluated and counts as a row not run** in the
decision rule; that is stated now, before the run.

### The heavy records: which, how and how long

**Which.** Every ignored test of the 34 binaries: counted by `#[ignore` in the 34 root files (`f703/r_body.rs` has
none), **90**: `si_eas` 1, `si_eas_hg` 1, `si_eas_hg2` 5, `si_eas_hg3` 6, `si_eas_hg4` 1, `si_eas_hg5` 3, `si_eas_hg6` 2,
`si_eas_hg7` 2, `si_eas_hg8` 2, `si_eas_hg9` 3, `si_eas_hg10` 1, `si_eas_hg11` 2, `si_eas_hg12` 4, `si_eas_hg13` 3,
`si_eas_hg14` 3, `si_eas_hg15` 3, `si_eas_hg16` 3, `si_eas_hg17` 1, `si_eas_hg18` 2, `si_eas_hg19` 1, `si_eas_hg20` 1,
`si_eas_hg21` 1, `si_eas_hg_smooth` 1, `si_eas_local_update_f844` 3, `si_fbar` 8, `si_hex8x` 1, `si_hex8x_linear` 3,
`si_scaffold` 23, the other six 0. They are of three sorts by their ignore texts: heavy records (about 55, the `16^3`
traces and the dense pencil sweeps, 59 s to 409 s each as their texts record), records of known misses and defective
set-ups (expected to fail at the defaults as they are recorded), and retired refusal records (`si_scaffold`,
`si_fbar`, `si_hex8x_linear`, mostly expected to fail at the defaults). All 90 are run, in both copies, because the
brief asks for the ignored records of the 34 binaries and a choice among them would be a choice after reading results.
The ignored records are not edited (rule 2); running them is not an edit.

**How.** Each ignored test is run alone, once per copy: the copy's test executable with `--ignored --exact <name>`,
current directory the copy's `crates/rcfd-fem`, `F846_DUMP` set to the copy's heavy dump folder of that binary; its
seconds are measured by the runner and its log kept. The names are those of `--list --ignored` of the base executables
(H0). Three runs at once per copy, both copies at once (six processes) on the shared machine.

**How long** (arithmetic): the times in the ignore texts of the heavy records sum to about 3300 s; the eleven sweeps of
`si_eas_hg2` and `si_eas_hg3` and the other records are not timed there, about 3000 s more at 60 s to 200 s each; about
6300 s of test time per copy, so about 1 to 2 h of wall time with three lanes per copy, under the load of the other agent.
Times are reported as measured; no time is a limit.

### The default census

As ADR 0727: each of the 34 executables run once per copy with its default tests (libtest's default threads), with
`F846_DUMP` set to the copy's default dump folder of that binary, current directory the copy's `crates/rcfd-fem`, logs
kept. The executables are run directly (not through `cargo test`), so that the two copies' runs do not wait on cargo's
lock; the binaries are those cargo built (`--no-run`, their paths from cargo's JSON messages).

### The comparison

`scripts/compare.py` of the scratch folder, ADR 0727's `compare.py` (kept as `compare_adr0727.py`) with: the folders as
arguments (the default part and the heavy part are compared separately, each base against flip); SL' and CX evaluated as
amendment 1 of ADR 0727 wrote them, SL as registered there dropped (the brief: amendment 1's form from the start); CF1b
as above; and, for the heavy part, a test outcome change also when both copies fail with a different first failing text.
Value groups, measures, `T`, the outcome rules and the classes (i) to (iv) are ADR 0727's, unchanged: a result is one
outermost driver entry; c4 counts paired `ok/ok` records with a value of `u`, `v`, `a`, the reactions, the internal force,
the load factors (and times) or the material part of the states that differs in its bits; c5 is, per value group, the
max-norm of the difference over the max-norm of base (`0` when both are zero, infinite when only base is zero or the
lengths differ), the largest over the switched records without an outcome change, against **`T = 1e-6`** (above `T`: a
finding, named); c6 counts a paired record `ok` in one copy and `err` in the other, `err` in both with different texts,
or `ok` in both with a different number of increments, halvings or substeps; an iteration change alone is reported
apart; a test outcome change is a test that passes in one copy and fails in the other, with its class.

### The in-process file

`crates/rcfd-fem/tests/si_eas_warm_default_f846.rs` on main, unchanged (ADR 0727 D2): three default tests,
`f846_default_records_with_the_warm_start` (line 388), `f846_transient_save_and_restart` (line 548),
`f846_static_restart` (line 682). Each row prints `met` or `MISSED` (`Checks`, lines 30 to 61) before the one assertion
of its test (`finish`, line 59). The models are ADR 0727's: the `6^3` and `4^3` patches (`patch`, line 161), the ADR 0608
Q1 block (`block`, 226), the CB2 cantilever `25 x 1 x 1` (`cantilever`, 252) and the NT1 bar `4 x 1 x 1` (`bar`, 270).

## Checks

The registered runs are, once each: the default census in base and in flip; the heavy census in base and in flip; in
the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`,
`cargo test -p rcfd-fem --release --test si_eas_warm_default_f846 -- --nocapture --test-threads=1` (B);
`cargo test -p rcfd-api --release --test baseline_hashes` in the worktree (BH) and in the flip copy (BH-F, its own target
under the scratch folder's `target`); S6 to S8.

Every limit is ADR 0727's, unchanged (SL' and CX in the form of its amendment 1). Estimates are ADR 0727 Addendum 1's
measured numbers; for the heavy part there is no earlier measurement, and the estimate is the default part's. Margins
are limit over estimate; `n/a` where the limit is exact or a report. Rows marked "reported" are findings of the
measurement, not limits (ADR 0727: a measure above `T`, a class (iv) test and an outcome change are what the item asks
for).

| Id | Clause | Check (where) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C0 | c2 | base, default census: every default test of the 34 binaries (their libtest logs) | every test passes (a failure is recorded with its text and its test left out of the test-level counts) | ADR 0727 C0 | every test passed | n/a | code verification |
| C1 | c8 | flip, default census: `si_eas_default_bits` | passes | ADR 0727 C1 | passed, no record | n/a | unchanged default output |
| C2 | c1 | flip, default census: `si_eas_hg_default_bits` | fails | ADR 0727 C2 | fails (B1 digest) | n/a | code verification |
| CF1a | c4 | default census: paired `ok/ok` `solve_with` records of one increment and no halving: values differing (`compare.py`) | `0` in every one | ADR 0727 CF1, first clause | 9 records, `0` | n/a (exact) | code verification |
| CF1b | c4 | default census: paired `ok/ok` switched `solve_increment` and `solve_from` records with bit-equal inputs: values differing in `u`, the internal force, the material part of the states | `0` in every one; no record: not run | ADR 0727 CF1, second clause | at least 1 record, `0` | n/a (exact) | code verification |
| SL' | c7 | default census: every paired `ok/ok` record with states is switched (each Incompatible element's flip state is base's plus 9 values, every other element's equal) or explicit (every length equal) | no record in neither class | ADR 0727 amendment 1, SL' | `0` (140 switched, 119 explicit) | n/a (exact) | code verification |
| CX | c1 | default census: every explicit record: values differing and counts | `0` and equal counts in every one | ADR 0727 amendment 1, CX | `0` of 119 | n/a (exact) | code verification |
| N0 | c2 | default census: records per binary and test, base, flip, paired; unpaired records | reported | ADR 0727 N0 | 321 base, 305 flip | n/a | code verification |
| N4 | c4 | default census: switched results whose bits change, of the paired switched `ok/ok`; values differing | reported | ADR 0727 N4 | 112 of 140; 102714 of 259875 values | n/a | solution verification |
| N5 | c5 | default census: per value group the largest relative change over the switched records without an outcome change, its record | reported against `T = 1e-6` (above `T`: a finding, named) | ADR 0727 N5 | largest `7.8e-11` (`u`) | 1.3e4 | solution verification |
| N6 | c6 | default census: the solves whose outcome changes, each listed; iteration changes; unpaired records | reported | ADR 0727 N6 | 13 err to ok, 3 fewer halvings, 1 iteration change, 16 unpaired | n/a | solution verification |
| NT | c6 | default census: tests whose outcome changes, each with its class (i) to (iv) and its first failing text | reported; class (iv) listed one by one | ADR 0727 NT | 8: (i) 2, (iii) 2, (iv) 4 (now at the tests' PT4 line) | n/a | solution verification |
| BH-F | c3 | `cargo test -p rcfd-api --release --test baseline_hashes` in the flip copy | passes | ADR 0727 BH-F; rule 3 | passes (3 passed, 1 ignored) | n/a | unchanged default output |
| H0 | c2 | heavy census: the ignored tests listed by `--list --ignored` of the 34 base executables | 90 | the 34 files at 094bc854 (the count above) | 90 | n/a (exact) | code verification |
| HC0 | c2 | heavy census: each of the 90 run once in base and in flip: its outcome (passed, failed with its first failing text, or did not finish) and its seconds in each copy | reported, every one of the 90 in both copies | the brief (count, time and outcome registered) | about 55 heavy records pass, the known-miss and retired records fail in both; 1 to 2 h wall | n/a | code verification |
| HCF1a | c4 | heavy census: as CF1a | `0` in every one | ADR 0727 CF1, first clause | `0` | n/a (exact) | code verification |
| HCF1b | c4 | heavy census: as CF1b | `0` in every one; no record: not run | ADR 0727 CF1, second clause | `0` | n/a (exact) | code verification |
| HSL' | c7 | heavy census: as SL' | no record in neither class | ADR 0727 amendment 1, SL' | `0` | n/a (exact) | code verification |
| HCX | c1 | heavy census: as CX | `0` and equal counts in every one | ADR 0727 amendment 1, CX | `0` | n/a (exact) | code verification |
| HN0 | c2 | heavy census: as N0 | reported | ADR 0727 N0 | reported | n/a | code verification |
| HN4 | c4 | heavy census: as N4 | reported | ADR 0727 N4 | most multi-increment records change bits | n/a | solution verification |
| HN5 | c5 | heavy census: as N5 | reported against `T = 1e-6` (above `T`: a finding, named) | ADR 0727 N5 | below `1e-9` | 1e3 | solution verification |
| HN6 | c6 | heavy census: as N6 | reported | ADR 0727 N6 | changes toward convergence only | n/a | solution verification |
| HNT | c6 | heavy census: tests whose outcome changes (pass and fail, or both fail with a different first failing text), each with its class | reported; class (iv) listed one by one | ADR 0727 NT | the records that assert the default's failure (classes i, iii) | n/a | solution verification |
| DF | c1 | B: the default copies' nine digests against the records' `EXPECTED` (line 393) | equal | ADR 0727 DF | 9 of 9 equal | n/a (exact) | unchanged default output |
| Z1 | c4 | B: patches' tangent and force at the initial states, the E state: values differing (lines 411, 439, 536) | `0` | ADR 0727 Z1 | `0` | n/a (exact) | code verification |
| Z2 | c4 | B: the first increment's residuals of the multi-increment solves, warm against default (line 374) | `0` bits differ | ADR 0727 Z2 | `0` on each of 3 | n/a (exact) | code verification |
| NCW | c1 | B: CB2, values of `u` differing (line 469) | `> 0` | ADR 0727 NCW | 293 | n/a | code verification |
| WB | c4, c5, c6 | B: per case values differing, largest relative change per group, increments, halvings (lines 353 to 371, 489 to 503) | reported against `T`; same increments and halvings | ADR 0727 WB | largest `1.8e-15`; same | 5.6e8 | solution verification |
| WL | c7 | B: every warm Incompatible state `points x state_size + 9` values, default `points x state_size` (lines 380, 507) | holds | ADR 0727 WL | holds (4 cases) | n/a (exact) | code verification |
| R1 | c7 | B: the warm transient state at step 3, 9 values per element (line 561) | holds | ADR 0727 R1 | holds | n/a (exact) | code verification |
| R2 | c7 | B: through `to_bytes` and `from_bytes`, values differing (line 573) | `0` | ADR 0727 R2 | `0` | n/a (exact) | code verification |
| R3 | c7 | B: restored and 3 steps against the uninterrupted 6, values differing (line 590) | `0` | ADR 0727 R3 | `0` | n/a (exact) | code verification |
| NCR1 | c7 | B: the default integrator's restore of the warm state (line 598) | refused | ADR 0727 NCR1 | refused (text now ADR 0729 D3's) | n/a | code verification |
| NCR2 | c7 | B: the warm state without modes restored: accepted; values differing from R3's (lines 604, 611) | accepted; `> 0` | ADR 0727 NCR2 | accepted; 58 | n/a | code verification |
| RM | c7 | B: the default state restored into a warm integrator, 3 steps: accepted; largest relative change (lines 617 to 632) | accepted; reported against `T` | ADR 0727 RM | accepted; `1.1e-16` | 9.1e9 | solution verification |
| S1 | c7 | B: four `solve_increment` against `solve` with 4 increments, warm: `u` and states (line 691) | `0` bits differ | ADR 0727 S1 | `0` | n/a (exact) | code verification |
| S2 | c7 | B: every element's state after every link, 9 values (line 696) | holds | ADR 0727 S2 | holds | n/a (exact) | code verification |
| NCS1 | c7 | B: the default model's `solve_increment` given the warm states (line 717) | refused (key `"state"`) | ADR 0727 NCS1 | refused | n/a | code verification |
| NCS2 | c7 | B: the warm chain with the modes cut at the second link, final `u` differing (line 729) | `> 0` | ADR 0727 NCS2 | 53 | n/a | code verification |
| SM | c7 | B: default to the first link, warm from there: accepted; largest relative change of `u` (lines 734 to 744) | accepted; reported against `T` | ADR 0727 SM | accepted; `9.3e-17` | 1.1e10 | solution verification |
| B | c8 | `git diff --stat 094bc854 -- crates/*/src` at the tip | empty | rule 3; ADR 0727 B | empty | n/a (exact) | unchanged default output |
| BH | c8 | `cargo test -p rcfd-api --release --test baseline_hashes` in the worktree | passes | rule 3; tolerance table, "Bit-identity of default output" | passes | n/a (exact) | unchanged default output |
| S6 | | `python scripts/fmt_check.py rcfd-fem`; `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` | clean | ADR 0727 S6; rule 7 | clean | n/a | code verification |
| S7 | | release: `cargo test -p rcfd-fem --release --lib`; the default tests of `si_eas_hg6`, `si_eas_hg7`, `si_eas_hg8`, `si_eas_local_update_f844` | pass | ADR 0727 S7; rule 7 | pass | n/a | code verification |
| S8 | | `cargo test -p rcfd-cli --release --test docs_site` | pass | ADR 0727 S8; rule 7 | pass | n/a | code verification |

No row is of kind validation: the item claims no agreement with a measured case. ADR 0727's S9 (every commit builds)
is replaced by its plain form: the commits of this work change no compiled file, so the tip's build is every commit's
build. Beside these, by rule 7: `python scripts/roadmap_proposals.py check --start 1143` on the proposal file and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations (rule 16)

The controls are ADR 0727's: C1 (the switch does not reach the Full and BBar paths nor the linear Incompatible path),
C2 (the flip reaches the driver), CF1a, CF1b, HCF1a, HCF1b, Z1, Z2 (the first increment and the initial states do not
move), NCW (B's opt-in reaches the driver), NCR1, NCS1 (the default refuses a state with modes), NCR2, NCS2 (the
committed modes are used at the restart), DF (B's copies are those of the records), CX and HCX (the flip does not reach
a model that sets the flag itself).

The mutations are ADR 0727's MU1 to MU6, MU1 to MU5 applied by exact text replacement in
`crates/rcfd-fem/tests/si_eas_warm_default_f846.rs` with the strings of ADR 0727's `mutations.py` (copied unchanged to the
scratch folder as `mutations_adr0727.py`; counts and lines above):

| Id | Mutation (line at 094bc854) | Must be caught by (at least one) |
|---|---|---|
| MU1 | the warm builders ignore the flag, `set_incompatible_mode_warm_start(false)` (lines 178, 240, 258, 275) | NCW, WL, R1, S2 |
| MU2 | the transient restart restores the state with its modes cut off (line 586) | R3 |
| MU3 (committed) | the default copy of the Q1 block uses 5 increments (line 444) | DF |
| MU4 | B's bit counter compares a vector with itself (line 68) | NCW, NCR2, NCS2 |
| MU5 | the static chain passes the initial states at every link (line 664) | S1, S2 |
| MU6 | the census without the flip | realised by the base copy: C2's binary passes there and fails in flip (no separate run) |

Each of MU1 to MU5 is applied to one `git archive` copy of the tip (the patch commit) in the scratch folder, the test file
restored from an unmutated copy before the next and compared byte for byte at the end, all built in that copy with
`--target-dir target/mutation`. Before each run `git diff --no-index --stat` of the unmutated and the mutated file shows
the change. Each is run once:
`cargo test -p rcfd-fem --release --target-dir target/mutation --test si_eas_warm_default_f846 -- --nocapture --test-threads=1`,
and the rows that print `MISSED` and the failing tests are recorded. A mutation is caught when at least one of its
catchers prints `MISSED`.

**The committed mutation.** No mutation patch of `si_eas_warm_default_f846.rs` is on main. MU3 is committed, after this
registration, as `crates/rcfd-fem/tests/si_eas_warm_default_f846.mutation.patch` (made with `git diff` from the one-line
change of line 444), whose first line is

`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_eas_warm_default_f846 f846_default_records_with_the_warm_start`

`f846_default_records_with_the_warm_start` exists and runs (not ignored); under MU3 DF misses (ADR 0727: digest
`0x208b96098c8727b8`) and its `finish` fails the test. The committed patch is applied in the mutation copy by `git apply`
(after the restore) and its first line's command run there once.

The test-only copies (base, flip, the mutation copy) and their targets are deleted when the results are written.

## Size

Size (agent): done; 0; 2; 1; 160000

(Expected done: ADR 0727's rows were met but for its registration's two defects, which this registration does not
carry; CF1b is expected to have qualifying records. No further registration of mine. Two heavy runs: the heavy census
in base and in flip, about 1 to 2 h of wall time each, at the same time. One question for the maintainer. Bytes to
read: the brief, AGENTS.md and the rules (about 21000), ADR 0727 (50291), ADR 0981 (about 35000), ADR 0727's scripts
(about 25000), the code and test lines above (about 30000).)

## Decision rule

- **done** for F-846: the default census and the heavy census run once in both copies and compared, with N0 to NT and
  HN0 to HNT reported and every one of the 90 ignored tests run in both copies with its outcome and time (HC0); C0, C1,
  C2, CF1a, CF1b, SL', CX, BH-F, H0, HCF1a, HCF1b, HSL', HCX met; every row of B (DF to SM) met in its single registered
  run; B, BH and S6 to S8 met; MU1 to MU5 each caught by a catcher named above and MU6 realised by C2; and no amendment of
  this registration.
- **partial**: otherwise: a limit row missed (recorded with its number and cause), a row not run (CF1b or HCF1b with no
  qualifying record among them), an ignored test that does not finish in a copy, or a mutation not caught.
- **todo**: B or BH fails (a default bit changed), or the census was not run.

A measure above `T`, a test of class (iv) and an outcome change are findings of the measurement, not misses.

## What is not covered

- What ADR 0727 lists under "Limits (not covered)" other than the heavy records: the driver entries listed only (a test's
  own Newton iteration is covered at the test level), one switch only (the warm start alone), the drivers' outputs as the
  value groups, no file-level save of the static driver's states, no default changed.
- The test files added since ADR 0727 that name the formulation (above; open question 1).
- The whole `rcfd-fem` integration suite is not run beyond the census (rule 7).

## Open questions for the maintainer

1. **The test files added since ADR 0727 that name the formulation** (`sa_arclength_fold_f845.rs`,
   `sa_arclength_given_state_f797.rs`, `si_eas_warm_entry_f847.rs`, `si_harmonic_elastic_beside_visco.rs`) are outside
   the 34 binaries the brief names. Options: (a) take them into the census of the switch item, which has to run every
   test of the element anyway; (b) a small registration under F-846 (rule 13) that runs the same census on them; (c)
   leave them out. Recommendation: (a). Not taken (rule 6: it changes the scope of the item); open.
2. **Whether the warm start becomes the default** stays open as ADR 0727's remaining question 1; this registration only
   measures.

## Amendment 1 (2026-12-04, before the run of three ignored tests and before the heavy census was compared)

Written after the heavy census runs of both copies ended and before any of their records were compared (`compare.py
heavy` has not been run).

1. **The runner of the heavy census was defective for three tests.** `run_census.py` names each test's log
   `<binary>__<test name>.log`. The three ignored tests of `si_eas_local_update_f844` sit in a module, so their names are
   `trace::f844_trace_backtracking_heavy`, `trace::f844_trace_trust_region_heavy` and `trace::f844_trace_warm_heavy`, and
   `::` is not allowed in a Windows file name: opening the log raised `OSError` before the test was started, in both
   copies. These three tests **were not run** in the registered run. The other 87 of the 90 were run once in each copy
   (their logs are complete). The exception also stopped the runner's summary after 52 tests: the other 35 ran (the pool
   waits for its submitted tasks), but their seconds were not written to `_summary.log`.
2. **The corrected set-up.** The three tests are run once each in each copy, alone, as registered (`--ignored --exact`,
   the same executables, current directory and `F846_DUMP` folders), by the same runner with the log name's `::` replaced
   by `__` and limited to these three tests. Nothing else changes; no limit changes. Their outcome counts in HC0 and in the
   heavy comparison, recorded as met only after this amendment.
3. **The times of the 35 tests without a summary line** are read from libtest's own `finished in` line of each log
   (the test binary's run time, without the start of the process); they are reported as such.

By the registered decision rule a row met only after an amendment makes the outcome **partial**, whatever the other rows
give.

## Addendum 1: results (2026-12-04)

Commits: the registration 2158eaeb (alone); the committed mutation 13c8b34d
(`crates/rcfd-fem/tests/si_eas_warm_default_f846.mutation.patch`, MU3); amendment 1 d887e6c4 (before the run of the
three tests it covers and before the heavy comparison); this addendum with the proposal file. No library or test file
changed. The census copies are `git archive` of 094bc854 with the instrument; `diff -r -q` named only `model.rs`, whose
diff is the one line of the flip. Each registered run was made once; the three tests of amendment 1 were run once each
after it. No limit was changed. Logs in the scratch folder: `logs-default-base/`, `logs-default-flip/`,
`logs-heavy-base/`, `logs-heavy-flip/` (one libtest log per test, `_summary.log`, `_list.txt`), `census-compare-default.log`,
`census-compare-heavy.log`, `run1-b.log`, `bh-worktree.log`, `bh-flip.log`, `s6-fmt.log`, `s6-clippy.log`, `s7-*.log`,
`b-src-diff.log`, `mutations.log`, `mut-*.log`; the scripts in `scripts/`.

### The default census

Base: all 34 binaries passed (C0). Records: 321 in each copy, all paired (ADR 0727: 305 in flip, 16 unpaired, because
the four patch tests stopped at `modes_and_strains`; since ADR 0729 they run to their own PT4 line). Paired `ok/ok`: 156
switched (ADR 0727: 140), 119 explicit, 0 in neither class (SL'); the explicit records: 0 values and 0 counts differ
(CX). CF1a: 13 one-increment `solve_with` records, 0 values differ. CF1b: 5 qualifying records (`si_eas_hg14`
`f774_fast_amended` `solve_from` 1 to 3, `si_eas_hg15` `f779_fast_amended` `solve_increment` 0 and 1), 0 values differ.

N4: 112 of the 156 switched results change bits; 102714 of 267623 values (ADR 0727: 112 of 140, the same 102714). N5,
against `T = 1e-6`: `u` 7.77e-11 (`si_eas_hg15` `f779_fast_amended`, `solve_increment` 15), internal force 1.59e-11 (the
same), reactions 6.60e-14, states (material part) 8.46e-15, `v` 7.9e-18, `a` 4.8e-17, load factors 0: none above `T`, the
same numbers as ADR 0727. N6: the same 16 solves, every one toward convergence (13 `err` to `ok`, 3 fewer halvings), 1
iteration change, none `ok` to `err`. NT: 8 tests pass in base and fail in flip, none the reverse: class (i)
`si_eas_hg_default_bits` B1 and `si_eas_hg3_bits` B3 (digest changed); class (iii) `si_eas_hg6` `db4_met_rows` and
`si_eas_hg7` `r_and_s_on_the_four_blocks` (NC1, NCB: the default no longer fails); class (iv) the four patch tests
(`si_eas`, `si_eas_hg`, `si_eas_hg3_rd`, `si_eas_hg3_rl`), now "index out of bounds: the len is 9 but the index is 12"
at their own PT4 set-up line, as the roadmap's note of F-846 foresaw.

### The heavy census

H0: `--list --ignored` gave 90. Every one of the 90 ran once in each copy (87 in the registered run, the three
`si_eas_local_update_f844` `trace::` tests after amendment 1). Time: libtest's run times sum to 8875 s in base and 8800 s
in flip; the longest 411.7 s (base, `si_eas_hg20`) and 467.4 s (flip, `si_eas_hg18`); three lanes per copy, both copies
at once, about 50 minutes of wall time for the 87 and 4 minutes for the three. Outcomes (HC0): base 32 passed, 58 failed;
flip 25 passed, 65 failed (the failures in base are the records of known misses, defective set-ups and retired
refusals).

Records: base 396, flip 398, 396 paired, 2 in flip only (`si_eas_hg16` `f783_nh16_branch_heavy_known_miss` `solve_from`
12, 13: the flip trace goes further). HSL': 190 switched, 122 explicit, 0 in neither. HCX: 0 differences on the 122.
HCF1a: 2 records, 0. HCF1b: 5 records (the same `solve_from` and `solve_increment` calls in the known-miss twins of the
fast tests), 0. HN4: 173 of 190 switched results change bits; 3563156 of 4405136 values.

HN5 against `T = 1e-6`: reactions 8.2e-15, states 0, `v`, `a`, load factors 0; **`u` 9.69e-5 and the internal force
5.03e-5 are above `T`**, both in `si_eas_hg16` `f783_nh16_branch_heavy_known_miss`, `solve_from` 7 to 10 (8 values
above `T`, from 4.6e-5 to 9.7e-5): the corrector solves of a trace along the bifurcated branch past ADR 0711's fold,
where the flip's Newton took 13 iterations where base took 6 (the one iteration change); a finding (named), not a miss.

HN6: 40 records change outcome. 16 `err` to `ok` (the distorted-block and seed solves of `si_eas_hg5`, `si_eas_hg6`,
`si_eas_hg7` in their diagnosis and known-miss records, and one `si_eas_hg16` corrector); 1 `ok` to `err`
(`si_eas_hg16` `f783_nh16_branch_heavy_known_miss` `solve_from` 6: the modes of element 3720 not converged in 25 local
iterations; the trace then converges at 11 where base failed); 5 `ok/ok` with fewer halvings in flip; 18 `err` in both
with a different text. Of those 18, 12 are the observed default `16^3` punch solve of ADR 0678 (load step 10, singular
tangent at node 4768): its pivot is `-4.651826504388123e6` in base and `-4.651826511252696e6` in flip, the same failure
with different last digits; 2 are the creep `solve_in_time` of the retired RF1 records (a different relative residual
of the same non-convergence); 4 are `si_eas_hg16` correctors with different residuals.

HNT: 9 tests pass in base and fail in flip, 2 fail in base and pass in flip, 7 fail in both with a different first
failing text.

| Test | Base, flip | Class | The failing rows in flip |
|---|---|---|---|
| `si_eas_hg15` `f779_nh16_bracket_heavy_amended` | ok, failed | (iii) | OB: the error text of ADR 0678 (the pivot's last digits) |
| `si_eas_hg17` `f789_nh16_subcritical_heavy` | ok, failed | (iii) | OB |
| `si_eas_hg19` `f780_nh16_retry_heavy` | ok, failed | (iii) | OB16 |
| `si_eas_hg20` `f841_nh16_warm_trace_heavy` | ok, failed | (iii), (iv) | OB; S5 (ADR 0711 rung 5 rebuilt: lambda 1.09e-12 against 1e-12, a 9.3e-9 against 1e-9, sigma 3.3e-6 against 1e-6, mu_1 3.2e-6 against 1e-9) |
| `si_eas_hg21` `f843_nh16_fold_heavy` | ok, failed | (iii), (iv) | OB; S5 as above |
| `si_eas_hg18` `f796_nh16_end_of_branch_heavy` | ok, failed | (iii), (iv) | OB; S5 as above; X1, X2 (ADR 0711's attempt texts); FT0 3.2e-6 against 1e-6 |
| `si_eas_local_update_f844` `trace::f844_trace_trust_region_heavy` | ok, failed | (iii), (iv) | OB; S5 as above |
| `si_eas_local_update_f844` `trace::f844_trace_backtracking_heavy` | ok, failed | (iii), (iv) | OB; S5; PLN (the plain trace starts); B0 (lengths differ) |
| `si_eas_local_update_f844` `trace::f844_trace_warm_heavy` | ok, failed | (iv) | a refusal: `FieldLength { key: "state", expected: 0, found: 9 }` at element 0, a warm state handed to a model of the test that is not warm |
| `si_eas_hg5` `db_punch_block_distorted_against_fbar_known_miss` | failed, ok | | the known miss passes under the switch |
| `si_eas_hg7` `r_and_s_on_three_further_seeds_known_miss` | failed, ok | | the known miss passes under the switch |

The class (iv) rows S5, X1, X2 and FT0 are reproductions of ADR 0711's recorded rung-5 numbers to `1e-12` and `1e-9`
of a default-path trace, not accuracy limits of a physics measure; they are listed as class (iv) because ADR 0727's
class (i) is a bit record and they are not one. Failing in both with a different text: `si_eas` and `si_fbar` RF1 (the
residual digits), `si_eas_hg6` `db4_line_search_and_backtracking_known_miss` (now NC1: the default no longer fails),
`si_eas_hg15` `f779_fast_known_miss` (PV 6.0e-6 in base, 1.4e-4 in flip, against 1e-6), `si_eas_hg15`
`f779_nh16_bracket_heavy_known_miss`, `si_eas_hg16` `f783_nh16_branch_heavy_known_miss` and
`f783_nh16_branch_heavy_amended_known_miss` (each adds OB).

### The in-process file, the defaults and the static rows

B's single run (`run1-b.log`, 3 passed, 0.78 s): every row met with ADR 0727's numbers: DF 9 of 9; Z1 0; Z2 0 on 3;
NCW 293; WB the same increments, halvings and iterations, largest `u` 1.83e-15; WL; R1; R2 0 (2320 bytes); R3 0; NCR1
refused ("the material state of element 0 has 9 values where the model's layout has 0", ADR 0729 D3's text); NCR2
accepted, 58; RM accepted, 1.09e-16; S1 0; S2; NCS1 refused (key `'state'`); NCS2 53; SM accepted, 9.25e-17.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C0 | every base test passes | 34 binaries passed | yes |
| C1 | passes in flip | passed | yes |
| C2 | fails in flip | failed (B1 digest changed) | yes |
| CF1a | `0` | 13 records, `0` | yes |
| CF1b | `0`; no record: not run | 5 records, `0` | yes |
| SL' | no record in neither class | `0` | yes |
| CX | `0`, equal counts | `0` of 119 | yes |
| N0, N4, N5, N6, NT | reported | above | reported |
| BH-F | passes | 3 passed, 1 ignored | yes |
| H0 | 90 | 90 | yes |
| HC0 | every one of the 90 in both copies | 87 in the registered run; 3 only after amendment 1 | after the amendment |
| HCF1a | `0` | 2 records, `0` | yes |
| HCF1b | `0`; no record: not run | 5 records, `0` | yes |
| HSL' | no record in neither class | `0` | yes |
| HCX | `0`, equal counts | `0` of 122 | yes |
| HN0, HN4, HN5, HN6, HNT | reported | above; HN5 `u` 9.69e-5 above `T` (a finding) | reported |
| DF to SM | as registered | as above, every row | yes |
| B | empty | empty (`b-src-diff.log`, 0 bytes) | yes |
| BH | passes | 3 passed, 1 ignored | yes |
| S6 | clean | `fmt_check.py rcfd-fem` 397 files, exit 0; clippy clean | yes |
| S7 | pass | `--lib` 17 passed; `si_eas_hg6` 4, `si_eas_hg7` 4, `si_eas_hg8` 5, `si_eas_local_update_f844` 4 passed | yes |
| S8 | pass | `cargo test -p rcfd-cli --release --test docs_site`: 2 passed | yes |

### Mutations (each on a `git archive` copy of 13c8b34d, `--target-dir target/mutation`, run once)

| Id | Caught | By |
|---|---|---|
| MU1 | yes | NCW (0), WL (4 cases), S2; also NCS1, NCS2, NCR1, NCR2 |
| MU2 | yes | R3 (133 values differ); also NCR2 |
| MU3 (committed) | yes | DF (digest `0x208b96098c8727b8`); the patch's own command failed with the same row |
| MU4 | yes | NCW, NCS2, NCR2 (0) |
| MU5 | yes | S1 (lengths differ), S2; also NCS1, NCS2 |
| MU6 | realised | the base copy: `si_eas_hg_default_bits` passed there, failed in flip |

Each mutated file showed a change in `git diff --no-index --stat` before its run; the test file was restored byte for
byte after each.

### Deviations

- Amendment 1: the heavy runner could not open a log whose name held `::`; three tests ran only after the amendment,
  and the times of 35 tests are libtest's.
- Estimate HN5 (below `1e-9`) was wrong: the bifurcated-branch correctors of `si_eas_hg16` move by up to 9.7e-5.
  Estimate HNT was incomplete: besides the default-outcome rows (OB), the rung-5 reproductions S5 and one refusal miss.
- Two tests that are known misses at the defaults pass under the switch.

### Not run

The four test files outside the 34 binaries (open question 1). The whole `rcfd-fem` suite (rule 7).

### Size

Size (actual): partial; 0; 2; 1; 170000

### Decision

**partial**, by the registered rule: HC0 was met only after amendment 1 (three of the 90 ignored tests were not run by
the registered runner). Every other limit row was met in its single run, the defaults are bit-identical (B, BH, C1, DF),
and MU1 to MU5 were caught (MU6 realised). The measurement asked for is complete: c4 112 of 156 and 173 of 190 switched
results change bits; c5 within `T` on the default tests (7.8e-11) and above it on one heavy trace (9.7e-5, the
bifurcated branch of `si_eas_hg16`); c6 16 and 40 outcome changes, the heavy ones including one solve that converges in
base and fails in flip; c7 the modes survive the bytes and both restarts bit for bit; c8 no library line changed.

### Open questions for the maintainer

1. As registered (the four test files outside the 34 binaries). Recommendation (a), open.
2. **Whether F-846 needs a further run for the three tests of amendment 1.** Their numbers are in hand (all three pass
   in base and fail in flip, by OB, S5 and a refusal). Options: (a) the lead closes F-846 on this record, the amendment
   being a runner defect, not a set-up of a check; (b) a further registration that runs the three again unamended.
   Recommendation: (a): the run of the three is the same command as the other 87, and a repeat would measure nothing
   new. Not taken (rule 6: the item's status is the lead's); open.
3. The switch itself stays ADR 0727's remaining question 1, now with the heavy findings: nine heavy records would fail
   (OB, S5, one refusal), so the switch item would also re-record ADR 0678's error text and ADR 0711's rung-5 numbers.

## For the lead: roadmap entries

> Proposed status: partial.

> F-846 (ADR 0985, 2026-12-04): ADR 0727's census of the warm start as a default run again on main, with SL' and CX from the start, CF1's second clause on recorded inputs (5 records, 0 values differ) and all 90 ignored tests of the 34 binaries in both copies. Default tests: the same 112 results change bits by at most 7.8e-11, the same 16 solves change outcome toward convergence, 8 tests fail under the switch (the four patch tests now at their own PT4 line). Ignored tests: 173 of 190 switched results change bits; one bifurcated-branch trace of si_eas_hg16 moves by 9.7e-5 (above 1e-6); 16 solves converge that failed, one fails that converged; 9 heavy records fail under the switch (ADR 0678's error text differs in its last digits, ADR 0711's rung-5 numbers move by up to 3e-6, one refusal of a warm state) and 2 known misses pass. Defaults bit-identical; 5 of 5 mutations caught. Partial: three ignored tests ran only after an amendment (the runner could not name their logs).

> Gap: Three ignored tests of si_eas_local_update_f844 (trace::f844_trace_*_heavy) were run only after amendment 1 of ADR 0985, because the census runner could not name their logs; every other row was met unamended. Four test files added after ADR 0727 that name the element are outside the census.

## Answers of the maintainer (2026-12-04), written by the lead

Question 1: option (a), the four later test files join the census in the switch item, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Question 2: option (b), the three tests are run again with no amendment under F-846 (ADR 0986), since a check met only after an amendment does not count (rule 13). Question 3: the switch stays the maintainer's decision. Merged at 5f7ce740f; F-846 recorded partial.
