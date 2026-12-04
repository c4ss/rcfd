# ADR 0979: F-655 registration: the heavy record of ADR 0566 run once, unchanged, on a quiet machine

Status: **REGISTERED 2026-12-01, written before any code of F-655 and before any run of its checks.** Before this text
nothing of this registration was written, compiled or run: the files under "What was read" were read, `df -h /e` gave 465
GB free on E:, one `tasklist` listing showed no `cargo` or `rustc` process, and free physical memory was 17.3 GB. Every
number below that is not a limit is taken from ADR 0566's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f655-quiet-heavy-record.md` ([the brief](briefs/f655-quiet-heavy-record.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f655-quiet-heavy-record`, at the
brief's commit f1d500b8 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f655-quiet-heavy-record-scratch`, with `CARGO_TARGET_DIR` its `target` and `CARGO_BUILD_JOBS=8`.
Roadmap item F-655 (dep F-624), the follow-up proposed by
[ADR 0566](0566-f624-registration-cached-dissection-order-and-symbolic-analysis-of-the-newton-supernodal-factor.md) (its
remaining question 1, option (a)).

## The item and the lead's decision

The acceptance of F-655 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The heavy record f624_tl_hub_n16_reuse_against_present_heavy of ADR 0566, unchanged, run once with no cargo or rustc process on the machine at any 5 s sample of the run: min(t_s)/min(t_p) below 1/3 and the digests of ADR 0542 kept.

The lead's decision of 2026-11-30 (in the brief): F-624 measured its time clause at 0.254 against 1/3, but its condition of
no other build on the machine was not met (other builds ran during 35 of 41 process samples); F-655 is that heavy record
run on a quiet machine; the lead runs no other agent and no push while this one works, on the maintainer's standing
instruction of 2026-11-26 (go with the recommended option always).

Clauses: **a0** every limit registered here, before the run; **a1** the heavy record of ADR 0566, unchanged (its test file
and its shared module unedited, run by its exact name with `--ignored`); **a2** run once; **a3** no `cargo` or `rustc`
process on the machine at any 5 s sample of the run; **a4** `min(t_s)/min(t_p)` below 1/3; **a5** the digests of ADR 0542
kept.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0566 in full (the acceptance of F-624 and its clauses,
designs D1 and D2, the time protocol and the sampling of Q, the checks, controls and mutations, the decision rule,
amendment 1, Addendum 1 and its roadmap entries); ADR 0974 in full (the form of a registration that runs a parent's checks
again with no code change); the test file on main `crates/rcfd-fem/tests/sa_newton_reuse_f624.rs` in full by its parts
(lines 1 to 20, 84 to 100, 155 to 215: the header, the fast tests, the heavy record) and `crates/rcfd-fem/tests/f624_common/mod.rs`
at `Route`, `options` and `solve_fit` (lines 510 to 580); `crates/rcfd-fem/src/nonlinear.rs` `factor_solve` (lines 2434 to
2500); `crates/rcfd-linalg/src/sparse_chol.rs` `SupernodalAnalysis::matches` (lines 1467 to 1469); ADR 0566's script
`w49i-work/f624-scratch/heavy.ps1`, its samples `heavy-samples.log` and its log `run-heavy.log`; `verify_patch` of
`scripts/push_main.py`; the head of one committed patch of `crates/rcfd-fem/tests` (the form of its first line); the table of
checks part of `scripts/process_report.py`; the rows of [the tolerance table](../process/tolerances.md); the roadmap entries
of F-624 and F-655 (by a script). No source outside the repository; no vendor's.

**Main against what ADR 0566 measured.** `git diff --stat 7e6abe04 f1d500b8` (7e6abe04: ADR 0566's last code commit, an
ancestor of main) shows the test file and `f624_common` unchanged, `crates/rcfd-linalg/src/sparse_chol.rs` unchanged in the
reuse path read above, and `nonlinear.rs` (1224 insertions) and `contact.rs` (164) changed by later opt-in items (F-608 line
search, F-690 stagnation, F-767 predictor damping, F-774 indefinite tangent, F-780 indefinite retry, F-797 arc-length from a
state, the incompatible Hex8 items). Each is off by default, so the record's two routes should take ADR 0566's paths; V16 and
D below decide that by the bits, and the present time `t_p` is measured again in the same process, so a change of the
present driver's speed enters both terms of the ratio as ADR 0566 registered.

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0566's measured number).

## Design

No design of its own and no code change: the code is the library on main, the test is ADR 0566's heavy record on main, and
the time protocol is ADR 0566's (five present and five supernodal solves of ADR 0517's hub at `n = 16`, `d = 1e-4 a`,
alternating in one process; `T1 = min(t_s) / min(t_p)`; then one supernodal solve in a rayon pool of one thread; rayon's
default pool, 16 threads on this machine). No new test file is written. The one new file under `crates/` is the committed
mutation patch (rule 16).

### How the run is made (a1, a2, a3)

1. The test binary is built once, in the worktree: `cargo test -p rcfd-fem --release --test sa_newton_reuse_f624 --no-run`
   (with `CARGO_TARGET_DIR` and `CARGO_BUILD_JOBS` as above), its `Executable` line recorded. While it builds, the sampler
   below runs as the negative control NQ.
2. Every build ends; then the script `quiet_run.ps1` in the scratch folder (written after this commit, before its run, and
   quoted in the addendum) runs the binary directly, not through cargo, so that no cargo or rustc process on the machine is
   this agent's during the run:
   - **Wait.** Every 30 s, `tasklist /FO CSV /NH`, counting the processes whose image name is `cargo.exe` or `rustc.exe`;
     it starts on the first sample with a count of 0. If none is 0 within 120 minutes it starts regardless, and Q decides.
   - **Samples.** A background job takes `tasklist /FO CSV /NH` at every 5 s mark from the start (0 s, 5 s, 10 s, ...) until
     the binary exits, and one sample synchronously just before the binary starts and one just after it exits. Each sample is
     written to `samples.log` (time, count of `cargo.exe`, count of `rustc.exe`, the matching lines) and the full listing to
     `tasklist-full.log`.
   - **Run.** `<binary> f624_tl_hub_n16_reuse_against_present_heavy --ignored --exact --nocapture --test-threads 1`, its
     output to `run-heavy.log`, its exit code recorded; working directory `crates/rcfd-fem`.
3. The run is made once (a2). It is not repeated for any outcome: a run during which a `cargo` or `rustc` process appears is
   recorded as Q missed, with the samples, and is not made again (rule 2). No process that this agent did not start is
   ended.

The other checks (the fast tests, the bit records, fmt, clippy, docs_site, the mutations) run after the heavy run, so that
no build of this agent overlaps it.

## Checks

Every limit of T1, Q and V16 is the acceptance of F-655 (with ADR 0542's digest values as ADR 0566 registered them); D and
the fast rows are ADR 0566's registered limits, unchanged. Estimates are ADR 0566's measured numbers (Addendum 1); margins
are limit over estimate.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | a4 | heavy record `f624_tl_hub_n16_reuse_against_present_heavy` (`sa_newton_reuse_f624.rs`), ADR 0517 hub at `n = 16`, `d = 1e-4 a`: `min(t_s) / min(t_p)` over five alternating pairs | `< 1/3` | the acceptance of F-655 (and of F-624, clause a3); tolerance table, "Run time or memory, as a budget" | `0.2536` | 1.31 | unchanged default output |
| Q | a3 | `quiet_run.ps1` samples: count of `cargo.exe` and `rustc.exe` in `tasklist` just before the start, at every 5 s mark of the run, and just after the exit | 0 at every sample | the acceptance of F-655 | 0 (the lead runs no other agent and no build) | 1 | code verification |
| V16 | a5 | heavy record: the digest of `flat` of each of the five supernodal solves; of each of the five present solves | `0xfc936c7553ff35d5` each; `0xa5faff8918362a96` each | the acceptance of F-655; ADR 0542's digests as registered in ADR 0566 (V16); tolerance table, "Bit-identity of default output" | as stated | 1 | unchanged default output |
| D | a5 | heavy record: the supernodal solve in a rayon pool of one thread: digest | `0xfc936c7553ff35d5` | ADR 0566 check D; the acceptance of F-655 (ADR 0542's digest) | as stated | 1 | unchanged default output |
| U | a1 | the record unchanged: `git diff f1d500b8 HEAD -- crates/rcfd-fem/tests/sa_newton_reuse_f624.rs crates/rcfd-fem/tests/f624_common` empty at the commit run, and the run's output has the line `test f624_tl_hub_n16_reuse_against_present_heavy ... ok` or `FAILED` (the one test run) | as stated | the acceptance of F-655 ("unchanged"); rule 2 | as stated | 1 | unchanged default output |
| R | a4 | heavy record, recorded: every `t_p`, `t_s`, the five pair ratios, the ratio of the medians, the one-thread time, the rayon thread count, the start delay, free memory at the start | recorded | ADR 0566 check R | | | code verification |
| F1 | a5 | fast, `f624_v0_tl_hub_n4_adr0542_bits` (`sa_newton_reuse_f624.rs`): ADR 0542's hub at `n = 4` by both supernodal routes | `0xecd8f40c5721a14f` both | ADR 0566 check V0 | as stated | 1 | unchanged default output |
| F2 | a1 | fast, `f624_a_counts_and_bits_cantilever` (same file): ADR 0566's A1, A1b, A2, N1, N3 | as ADR 0566 registered (`analyses()` 1; 2; bit for bit; 0, 0; `2 != 1`) | ADR 0566 checks A1, A1b, A2, N1, N3 | as stated | 1 | code verification |
| B1 | defaults | `cargo test -p rcfd-fem --release --test sa_newton_f624_bits` (ADR 0566's G3 to G8) and `--test sa_newton_reuse_f624` (F1, F2); `cargo test -p rcfd-fem --release --lib` | pass | ADR 0566 check B; rule 7 | pass | 1 | unchanged default output |
| B2 | defaults | `cargo test -p rcfd-api --release --test baseline_hashes`; `cargo test -p rcfd-cli --release --test docs_site` | pass | rule 3; rule 7 | pass | 1 | unchanged default output |
| B3 | defaults | this work changes no source: `git diff f1d500b8 --stat -- crates` at the branch head lists only `crates/rcfd-fem/tests/sa_newton_reuse_f624.mutation.patch` | as stated | rule 3 | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

A miss is recorded as a miss with its number and its cause. The heavy record is already an ignored record with its limits
intact, so a miss of T1, V16 or D needs no new test; a miss of a fast row would be held as a `*_known_miss` record by an
amendment (rule 2). None is run again.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` (in place of `cargo fmt -p rcfd-fem --check`, which stops
with os error 206 on this machine) and `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` (the crate whose
`tests/` gets the patch file; no source of it changes); `python scripts/roadmap_proposals.py check --start 1143` on the
proposal file; `python scripts/process_report.py --check`. Each is made once.

## Negative controls and planned mutations

| Id | Control | Must hold |
|---|---|---|
| NQ | the same sampler (5 s, `tasklist`) run during this agent's build of the test binary (step 1), into `samples-build.log` | at least one sample with a count of `cargo.exe` or `rustc.exe` above 0 (the sampler sees a build when there is one) |
| NV | V16's present digest differs from its supernodal one (`0xa5faff8918362a96` against `0xfc936c7553ff35d5`) | the two differ in the run (the routes are different factorisations, so the bit checks are not of one path twice) |

The mutations, each applied alone to a `git archive` copy of the branch head after the patch commit (made a git repository
of one commit so that `git diff --stat` shows the change), built and run with `--target-dir target/mutation` inside the
copy, after the registered heavy run; the copy is deleted at the end.

| Id | Mutation (line on main) | Must be caught by |
|---|---|---|
| MU1 (committed, rule 16) | ADR 0566's M3, an analysis at every factorisation: in `factor_solve` (`crates/rcfd-fem/src/nonlinear.rs` line 2453, the only line with `is_some_and` and `x.matches(a)`) the test that the cached analysis does not match the tangent replaced by `if true {` (the exact text of the line is in the committed patch) | F2 (A1's `analyses()`) |
| MU2 | ADR 0566's M2 in a coarser form, the pattern not compared: `SupernodalAnalysis::matches` (`crates/rcfd-linalg/src/sparse_chol.rs` line 1468) `a.n == self.n && a.ncols == self.ncols && a.row_ptr == self.row_ptr && a.col == self.col` -> `a.n == self.n && a.ncols == self.ncols` | the heavy record (V16 or D missed, or a solve fails: the test fails) and F1 |

MU1 is committed as `crates/rcfd-fem/tests/sa_newton_reuse_f624.mutation.patch` (made with `git diff` on a scratch copy;
no patch is committed for this test file yet), first line `# expect-fail: cargo test --release -p rcfd-fem --target-dir
target/mutation --test sa_newton_reuse_f624 f624_a_counts_and_bits_cantilever`. Its command is run once in the copy with the
patch applied by `git apply`. MU2 is run once as `cargo test -p rcfd-fem --release --target-dir target/mutation --test
sa_newton_reuse_f624 -- --include-ignored --test-threads=1 --nocapture` (the fast tests and the heavy record, about five
minutes): the second heavy run on the shared machine, not a run of F-655's checks (it is not timed against a limit and needs
no quiet machine). A mutation is caught when a test its row names fails under it.

Declared as not planned: a mutation that only slows the supernodal route (MU1 does, by about four analyses of 0.36 s at `n =
16`, ADR 0566's probe) is not expected to move T1 past 1/3 (about `0.30`), so T1 is not named as its catcher and the heavy
record is not run under MU1.

## Size

Size (agent): done; 0; 2; 0; 130000

(Expected done: ADR 0566 measured T1 at 0.254 with every pair below 1/3 under load, and the lead keeps the machine quiet. No
further registration. Two heavy runs: the registered one and MU2's. No question for the maintainer expected. Bytes to read:
the brief's 50086 plus ADR 0974, the test file's parts and ADR 0566's scratch files.)

## Decision rule

- **done** for F-655: every clause holds in its registered run (T1, Q, V16, D, U met; R recorded; F1, F2, B1, B2, B3 met)
  with no amendment of this registration; the defaults are bit-identical (V16, D, F1, B1, B2, B3); NQ and NV hold; and MU1
  and MU2 are each caught by a check their row names.
- **partial**: otherwise: a row missed (Q included: a run during which a sample sees a `cargo` or `rustc` process),
  recorded as a miss with its number and its cause, a row met only after an amendment, a row not run, a control that does
  not hold, or a mutation not caught.
- **todo**: the heavy record could not be built or run.

**F-624.** ADR 0566's decision rule made F-624 partial for two reasons: Q missed, and A4 met only after its amendment 1.
This work can remove the first only. The status proposed for F-624 is therefore partial whatever F-655's result, with its
gap reduced to A4 if Q, T1, V16 and D hold here; the lead decides.

## What is not covered

- ADR 0566's other checks (A3, A4, A5, N2 of `rcfd-linalg`; the gates of the whole crates), and A4's amendment: not this
  item's acceptance; F-624's gap for A4 stays the lead's.
- What ADR 0566 lists as not covered (one cached pattern, the reuse of `solve_from` across user calls, the numeric phase,
  ADR 0542's open questions 1 to 3).
- The whole `rcfd-fem` integration suite: left to the lead's push and full run (rule 7).

## Open questions for the maintainer

None expected. No question of scope.

## Addendum 1: results (2026-12-01)

Commits: the registration 109f1c8d (alone); the committed mutation MU1, da5c2e73 (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. Logs and scripts are in
`E:/projects/cfd/w49i-work/f655-quiet-heavy-record-scratch`.

Before the commit of the registration, `cargo test -p rcfd-cli --release --test docs_site` was run once as the brief's link
check (`docs-site-pre.log`: 2 passed). The test binary was built at da5c2e73 (`build.log`, 30.6 s, executable
`target/release/deps/sa_newton_reuse_f624-1b3a93bbe9819787.exe`) with the sampler running (NQ). After the build ended,
`tasklist` showed no `cargo` or `rustc` process and `quiet_run.ps1` (with `sampler.ps1`, the two scripts as described under
"How the run is made"; their text is in the scratch folder) made the registered run, once: the first wait sample was quiet
(start after 0.02 min, 17.35 GB free), the binary ran from 04:25:29.25 to 04:28:32.63 UTC (183.4 s, exit 0; `run-heavy.log`).
`git diff f1d500b8 HEAD` over the test file and `f624_common` was empty before the run.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| T1 | `< 1/3` | `min(t_s)/min(t_p)` = 5.97 s / 27.58 s = `0.2163` | yes |
| Q | 0 at every sample | 39 samples (`samples.log`): before the start, 37 at the 5 s marks 0 s to 180 s, after the exit (3.1 s after the 180 s mark): `cargo 0, rustc 0` at each | yes |
| V16 | `0xfc936c7553ff35d5` each; `0xa5faff8918362a96` each | all five supernodal `fc936c7553ff35d5`; all five present `a5faff8918362a96` | yes |
| D | `0xfc936c7553ff35d5` | `0xfc936c7553ff35d5` (one thread, 14.27 s) | yes |
| U | as stated | diff empty; `test f624_tl_hub_n16_reuse_against_present_heavy ... ok`, 1 passed, 2 filtered out | yes |
| R | recorded | pairs (t_p, t_s, ratio): 27.96, 5.99, 0.2143; 27.87, 6.02, 0.2161; 27.66, 6.08, 0.2199; 27.73, 6.06, 0.2186; 27.58, 5.97, 0.2163; medians 27.73 s, 6.02 s, ratio 0.2172; rayon threads 16; start delay 0.02 min; 17.35 GB free | recorded |
| F1 | `0xecd8f40c5721a14f` both | V0 Contact and V0 Newton: holds (`fast.log`) | yes |
| F2 | as ADR 0566 | A1 one analysis, a factorisation per correction, A1b two analyses, N3, A2 four calls bit for bit, N1: each holds (`fast.log`) | yes |
| B1 | pass | `sa_newton_reuse_f624` 2 passed, 1 ignored (the heavy record); `sa_newton_f624_bits` 1 passed; `rcfd-fem --lib` 17 passed, 1 ignored | yes |
| B2 | pass | `baseline_hashes` 3 passed, 1 ignored (`bh.log`); `docs_site` run once after this addendum, its result in the report | yes (baseline_hashes); docs_site in the report |
| B3 | as stated | `git diff f1d500b8 --stat -- crates`: the patch file only | yes |

Controls: NQ holds (`samples-build.log`: 7 of 7 samples during the build show `cargo 1` and `rustc` 1 to 2). NV holds (the
present digest `a5faff8918362a96` differs from the supernodal `fc936c7553ff35d5`).

Beside the checks: `python scripts/fmt_check.py rcfd-fem` exit 0 (397 files in 10 batches); `cargo clippy -p rcfd-fem
--release --all-targets -- -D warnings` exit 0, no warning; `python scripts/roadmap_proposals.py check
docs/roadmap/proposals/0979-F-655.json --start 1143` exit 0 (`F-655: todo -> done`).

**Mutations** (a `git archive` copy of da5c2e73 made a git repository of one commit, `--target-dir target/mutation` in the
copy, each run once after the registered run; `git diff --stat` showed one changed file before each, and each log has a
`Compiling rcfd-fem` line; the copy was then deleted):

| Id | Caught by |
| --- | --- |
| MU1 (committed) | `git apply` of the committed patch and its first line's command (with ` -- --nocapture` appended), exit 101: F2 (A1 one analysis, A1b two analyses, N3 missed; `mut_MU1.log`) |
| MU2 | the heavy record fails (its first supernodal solve refused, after the first present solve: "singular tangent: pivot -1.2576e10 at node 7783"; the test fails before V16), F1 fails the same way (`singular tangent` at `n = 4`), F2 fails (`singular tangent`); 3 failed in 29.8 s (`mut_MU2.log`) |

Two of two caught, each by a test its row names. MU2's heavy run stopped at its first supernodal solve, so it took about 30 s,
not five minutes.

**Deviations.** (1) The committed patch's command was run with ` -- --nocapture` appended so that the log shows the checks;
the flag changes only what is printed. (2) `docs_site` was run twice: once before the registration's commit as the brief's
link check, and once on the final tree (B2). No other deviation: no amendment, no limit changed, no test edited, ignored or
run again; the registered heavy run was made once.

What was not run: the whole `rcfd-fem` integration suite (rule 7, as registered).

Size (actual): done; 0; 2; 0; 140000

**Decision by the registered rule: done.** T1, Q, V16, D and U hold in the one registered run, R is recorded, F1, F2, B1,
B2 (baseline_hashes) and B3 hold, NQ and NV hold, and MU1 and MU2 are each caught by a check their row names, with no
amendment. The decision assumes docs_site passes on the handed-back tree, as the report states. On a quiet machine the
reuse of ADR 0566 takes ADR 0517's hub at 16 cells from 27.58 s to 5.97 s (0.216 against 1/3), ADR 0542's bits kept.

**F-624**, by the rule registered above: clause a4 of F-624 (no other build on the machine) is now met with a3 and a5, by
this run; ADR 0566's A4 stays met only after its amendment 1, so by ADR 0566's decision rule F-624 stays partial, its gap
reduced to A4.

### Open questions for the maintainer

None of scope.

## For the lead: roadmap entries

> Proposed status of F-655: done.

> ADR 0979, 2026-12-01, done: ADR 0566's heavy record f624_tl_hub_n16_reuse_against_present_heavy run once, unchanged, on main, with no cargo or rustc process at any of its 39 tasklist samples (5 s marks, before the start and after the exit): min(t_s)/min(t_p) = 5.97 s / 27.58 s = 0.216 against 1/3 (every pair 0.214 to 0.220, ratio of medians 0.217), ADR 0542's digests kept by the five supernodal and five present solves and by the one-thread solve (14.27 s); two of two mutations caught (MU1 committed as a patch).

> Proposed status of F-624: partial (ADR 0566's decision rule: A4 met only after its amendment 1).

> F-624 gap: The time clause is met on a quiet machine (ADR 0979: 0.216 against 1/3, no cargo or rustc process at any of 39 samples, ADR 0542's digests kept). What remains is ADR 0566's A4 (refusals equal), met only after an amendment of its set-up (NaN compared by ==); an unamended run of A4 is needed.

## Answers of the maintainer (2026-12-01), written by the lead

No open questions. Merged at 077eabac; F-655 recorded done.
