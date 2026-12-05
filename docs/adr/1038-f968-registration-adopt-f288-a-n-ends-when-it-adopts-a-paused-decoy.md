# ADR 1038: F-968 registration: adopt_f288 A-N ends when it adopts a paused decoy

Status: **REGISTERED 2026-12-05, written before any code of F-968 and before any run of its checks.** Before this text
no test or library code of F-968 was written and no test was run: the files under "What was read" were read, `fmt` and
`clippy` of `rcfd-workspace` and `rcfd-mcp` were run at the base (step 0, both clean), and the three planned mutations
were applied one at a time to a `git archive` copy of the base in the scratch folder and compiled there
(`cargo check -p rcfd-workspace`, each clean), not run. Results go in the addenda at the end; nothing above them is
changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f968-adopt-paused-decoy-ends.md` ([the brief](briefs/f968-adopt-paused-decoy-ends.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f968-adopt-paused-decoy-ends`,
at the brief's commit 871fdc9de53f8c2b196e293765616a42b639570a (main plus the briefs; the fixed base of every comparison
below, never origin/main). Scratch folder `E:/projects/cfd/w49i-work/f968-adopt-paused-decoy-ends-scratch`.

Size (agent): partial; 0; 0; 2; 90000

## The item and the lead's decision

The acceptance of F-968 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A mutation that drops one item of RunKey::matches (ADR 0773 M1) makes adopt_f288 A-N fail at an assertion instead of waiting without end, shown by a committed mutation patch, and A-N passes a registered number of runs.

The item was entered on the maintainer's answer of 2026-11-25 to
[ADR 0773](0773-f876-registration-the-replace-of-run-json-refused-in-adopt-f288.md) question 1 (option (a)). The lead's
decision of 2026-12-04 (in the brief): F-968 is todo, its acceptance as above. The brief names the files this work owns:
"a bounded wait in the adopt path or a new test beside A-N (a new test file, or the library code A-N calls)"; the
adopt_f288 test file itself is an existing test, and an edit of it, "even an added timeout, is a rule 2 stop".

Clauses, as read here: **a1** every limit not stated in the acceptance is registered here before the run; **a2** a
mutation that drops one item of `RunKey::matches` (ADR 0773 M1: the comparison of `solver_version`) makes
`adopt_f288::a_n_a_run_that_differs_in_one_item_is_not_adopted` (`crates/rcfd-mcp/tests/adopt_f288.rs`, "A-N") fail at
an assertion instead of waiting without end; **a3** shown by a committed mutation patch; **a4** A-N passes a registered
number of runs.

## What was read

`AGENTS.md`; `docs/process/agent-rules.md` (version 6, whole); the brief (whole); ADR 0773 (whole); ADR 0201, S1 to S4,
the plan of A-N and the rows A-N, A-U and "Can fail" of its results; `crates/rcfd-mcp/tests/adopt_f288.rs` (whole) and its
committed patch `adopt_f288.mutation.patch`; `crates/rcfd-mcp/tests/common/mod.rs` (`scratch`, `call`, `ok`,
`binaries`); `crates/rcfd-workspace/src/design.rs` (`RunKey`, `RunKey::matches`, `choose`, `RunIndex`, `Queue::queue`,
`Queue::wait_end`, `Queue::ran`, the constants `POLL` and `RUNNER_CHECK`); `crates/rcfd-workspace/src/runs.rs`
(`pause`, `resume`, `cancel`, `wait`); `crates/rcfd-workspace/tests/adopt_f288.rs` (A-U, its head);
`scripts/push_main.py` (how it selects and runs a mutation patch: `patch_paths`, `verify_patch`). No published source is
needed: the work is about the control flow of the repository's own code. Nothing of a vendor was read.

## What stands at the base (read, not run)

* `RunKey::matches` (`design.rs` lines 247 to 257) compares the three tags, `case`, `case_snapshot_hash`, `settings.set`,
  the launch settings and `solver_version`. `choose` (lines 262 to 272) adopts, among matches that are not `failed` or
  `cancelled`, the newest `finished`, else the newest of the others: `queued`, `running` or `paused`. That a paused match
  is adopted and waited for without a time limit is ADR 0201 S2, the maintainer's answer Q2 (a).
* `Queue::wait_end` (lines 474 to 499) loops on the status every `POLL` (100 ms) until the state is terminal, starting
  the runner again when it stopped; it has no time limit ("no time limit, as in process; `cancel_run` ends it"). A paused
  run is not terminal and is never launched while paused, so a call that adopted a paused run returns only when someone
  else resumes or cancels it.
* A-N pauses its decoys (a) to (h) before the call, each differing from the key in one item: (a) `variant`, (b)
  `condition`, (c) `study`, (d) one more entry of `set`, (e) the case bytes (`case_snapshot_hash`), (f) `max_steps`, (g)
  `case`, (h) `solver_version` (`unknown` against the key's `rcfd ...`). (i) and (j) carry the full key and are cancelled
  and failed. Then A-N calls `design_evaluate` once, in process, on the same thread, with no time limit.
* So a mutation that drops one compared item whose decoy is paused makes the server adopt that decoy and the call never
  return. Measured before: ADR 0201 "Can fail" (2) and (5), stopped after 240 s each; ADR 0773 amendment 2 (M1), stopped
  after 81 minutes. A-U (`crates/rcfd-workspace/tests/adopt_f288.rs`) does fail at an assertion for each of those
  mutations, since it tests `matches` on records directly; the acceptance asks for A-N.

## Why this work stops after this registration

A-N can end only if (i) something in A-N itself bounds or releases the wait, or (ii) the library call it makes,
`design_evaluate` through `Queue::wait_end`, returns while the adopted decoy is paused. There is no third route: the call
runs in process on the test's thread, A-N's set-up starts no other thread, and nothing outside the call acts on the
decoys until after it returns.

* Route (i) is an edit of `crates/rcfd-mcp/tests/adopt_f288.rs`, an existing test. By rule 2 and the brief it is a stop;
  the lead cannot approve it, it needs the maintainer's word.
* Route (ii) changes what a study call does by default when it adopts a paused run, in every case and for every user,
  not only under a mutation: today it waits until the run is resumed or cancelled (ADR 0201 S2, the maintainer's answer
  Q2 (a), "no time limit"). Any library change that makes A-N end (a time limit on a paused adopted run, resuming it, or
  not adopting a paused run) replaces that answer. An opt-in bound cannot help, since A-N does not opt in and is not to
  be edited. By rule 6 such a question (it changes a default result and the scope of a decision the maintainer made) is
  not taken; it is listed as open. Not adopting a paused run would also make A-U fail (it asserts that `paused` is
  adopted), an existing test.
* A new test file beside A-N (a copy of A-N's set-up that releases the wait) does not meet the acceptance as written,
  which names A-N; A-N itself would still wait without end under a key mutation. Taking it would change the acceptance:
  scope, by rule 6 not taken.

So this work stops here, as the brief and the lead's note say ("stop after the registration and report with options and
a recommendation"). The design below is the recommended option, registered in full now so that, on the maintainer's
yes to question 1 (a) as written, the work goes on under this registration with no amendment. No code of it is written
before that answer.

## Design held for the maintainer's word (question 1, option (a))

A watcher in A-N, around its one `design_evaluate` call on `s` (the call that must make a new run). Nothing of the
product changes; `design.rs`, `runs.rs` and every other file under `crates/*/src` stay as at the base.

1. Before the call, A-N starts a thread that owns the project path, the list `before` of run folders (already taken by
   A-N), the ids of the paused decoys (a) to (h) and the runner path. It makes its own
   `RunService::new(&dir, runner_exe())`.
2. The thread reads `runs/` every 50 ms. When a folder `r-*` not in `before` appears, it ends with "new run after t s".
   When `T = 120 s` pass without one, it cancels each of (a) to (h) by `RunService::cancel` and ends with "no new run in
   120 s; the decoys were cancelled".
3. After the call returns, A-N joins the thread and asserts first that it ended with a new run (message: "A-N: no new run
   within 120 s, the call waited on an adopted decoy: <the call's answer>"), then the existing assertions, unchanged.

Without a mutation the call submits its new run at once (it reads the index and submits before it waits), so the thread
ends early and A-N's result is as before. With a key mutation the server adopts a paused decoy and no new run is made;
after 120 s the cancel makes that decoy terminal, `wait_end` returns, the call answers with `runs_total` 0 and
`runs_adopted` 1, and A-N fails at the watcher's assertion (and would fail at `runs_total` after it). The same watcher
runs in the ignored record `a_n_record_before_adr0773`, which shares the body `a_n`; its ignore is not changed.

`T = 120 s`: the bound the same test file already sets for the runs of a study call to appear (`kill_during`, "runs
after 120 s", ADR 0201). The estimate for the new run's folder to appear is under 1 s (an index read and one
`submit_with`, whose `rcfd --version` is the slowest step); ADR 0773 measured whole A-N runs of 6.06 to 53.75 s, so a
margin above 100 holds even under its load of new files.

The committed mutation (rule 16): `adopt_f288.mutation.patch` already holds ADR 0773's M3 (the state filter of `choose`).
The patch of M1 is committed as `crates/rcfd-mcp/tests/adopt_f288_f968.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-mcp --test adopt_f288 a_n_a_run_that_differs_in_one_item_is_not_adopted`;
the push script runs every `*.mutation.patch` a merge adds (`patch_paths`), so it is run at the merge. Its name is not
the `<test file stem>` form of rule 16 because that name is taken; question 2 below.

## Checks

Release profile, `CARGO_TARGET_DIR` in the scratch folder. Each command is made once; an output already shown is not
made again. Rows R and S5 to S9 run whether or not the maintainer answers; rows N, W, M1 to M3, B and G1 run only after
the yes of question 1 (a).

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R | a1 | this registration is the first commit of the work, alone, before any test code or run | first and alone | rule 1; acceptance of F-968 (first sentence) | as stated | 1 | code verification |
| N | a4 | `cargo test -p rcfd-mcp --release --test adopt_f288 a_n_a_run_that_differs_in_one_item_is_not_adopted`, 20 runs in a row, no load started by this work | 20 of 20 pass | acceptance of F-968 ("a registered number of runs"); the count of ADR 0773 row a4 (A0, 20 runs) | 20 of 20 | 1 | code verification |
| W | a4 | in each run of N, the watcher's time to the new run folder, as A-N prints it | `< 120 s` in each | the same file's bound for a call's runs to appear (`kill_during`, ADR 0201) | under 1 s | above 100 | code verification |
| M1 | a2, a3 | ADR 0773 M1 (no comparison of `solver_version`) applied, A-N run once with an outer limit of 600 s | fails at the watcher's assertion, decoy (h) named adopted, within 600 s | acceptance of F-968 ("fail at an assertion instead of waiting without end") | fails after about 121 s | about 5 | code verification |
| M2 | a2 | no comparison of `variant` applied, A-N run once, outer limit 600 s | fails at an assertion, decoy (a) adopted, within 600 s | acceptance of F-968 ("drops one item") | fails after about 121 s | about 5 | code verification |
| M3 | a2 | no comparison of `case_snapshot_hash` applied, A-N run once, outer limit 600 s | fails at an assertion, decoy (e) adopted, within 600 s | acceptance of F-968 ("drops one item") | fails after about 121 s | about 5 | code verification |
| B | | `git diff --stat 871fdc9de53f8c2b196e293765616a42b639570a <head> -- crates/*/src` | empty | rule 3; the design (no product change) | empty | 1 | unchanged default output |
| G1 | | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| S5 | | `cargo test -p rcfd-mcp --release --lib` and `cargo test -p rcfd-workspace --release --lib` | pass | rule 7 | pass | 1 | code verification |
| S6 | | `python scripts/fmt_check.py rcfd-mcp rcfd-workspace`; `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings` | clean | rule 7 | clean | 1 | code verification |
| S7 | | `cargo test -p rcfd-cli --release --test docs_site` | pass | rule 7 | pass | 1 | code verification |
| S8 | | `python scripts/roadmap_proposals.py check docs/roadmap/proposals/1038-F-968.json --start 1148` | no failure | rule 9 | no failure | 1 | code verification |
| S9 | | `python scripts/process_report.py --check` | no failure but a generated file only not current | rule 7 | as limited | 1 | code verification |

## Negative controls and planned mutations (rule 16)

Negative control: the 20 runs of N, without a mutation, must pass, and the watcher must have seen a new run in each
(row W): the watcher does not fail A-N when the key holds.

The mutations are applied by exact text replacement (`mutate.py` in the scratch folder, each removing one line of
`RunKey::matches` that occurs once, checked) to a `git archive` copy of the branch head in the scratch folder, one at a
time, the file restored from an unmutated copy before the next and compared byte for byte at the end. Each was compiled
at the base before this registration (`cargo check -p rcfd-workspace`, clean). Each is run once as in its row, with an
outer limit of 600 s set and ended by this work (the test executable only, never cargo).

| Id | Mutation (line at the base) | Must be caught by | Why its data reaches the line |
| --- | --- | --- | --- |
| M1 (committed) | `&& rec.solver_version == self.solver_version` removed (`design.rs` line 256) | A-N, the watcher's assertion | decoy (h) differs from the key in `solver_version` alone and is paused; without the line it matches, `choose` adopts it (the only live match: (i) and (j) are cancelled and failed) and `wait_end` waits on a paused run |
| M2 | `&& rec.variant == self.tags.variant` removed (line 250) | A-N, the watcher's assertion | decoy (a) differs in `variant` alone (`nu=0.0151`; its `set` is the key's) and is paused; the same path |
| M3 | `&& rec.case_snapshot_hash == self.case_snapshot_hash` removed (line 253) | A-N, the watcher's assertion | decoy (e) differs in the case bytes alone and is paused; the same path |

At the base (without the watcher) none of the three is caught by A-N: it waits without end (ADR 0201 "Can fail" (2) and
(5), ADR 0773 amendment 2). This is not run again here.

## Decision rule

Done for F-968 if every clause holds in its registered run with no amendment, the defaults are bit-identical and each
mutation is caught by a registered check; partial otherwise. A stop after this registration (rule 2 or rule 6) is
partial by this rule: no clause a2 to a4 is run, and the roadmap entry says so.

## What is not covered

* The product's own behaviour on a paused adopted run (ADR 0201 S2) is not changed; question 1 (b) is the way to change
  it, if the maintainer wants that.
* The other key items (`condition`, `study`, `set`, `max_steps`, `case`) are not mutated here; their decoys (b), (c),
  (d), (f), (g) take the same path as (a), (e) and (h).
* Linux and macOS: not run; the watcher uses no system call of its own.

## Open questions for the maintainer

1. How A-N is to end when it adopts a paused decoy. Options: (a) the watcher above in
   `crates/rcfd-mcp/tests/adopt_f288.rs` (an edit of an existing test: rule 2, your word), no product change, every key
   mutation whose decoy is paused fails A-N at an assertion after 120 s; (b) a bounded wait in `Queue::wait_end` for an
   adopted run that stays paused (or resuming it, or not adopting it), which replaces your answer Q2 (a) of ADR 0201 for
   every study call, and in its "not adopted" form makes A-U fail; (c) a new test file beside A-N with a copy of its
   set-up and the watcher, the acceptance amended to name it, A-N still waiting without end under a key mutation; (d)
   close F-968 as it stands, since A-U already fails at an assertion for each key mutation. Recommendation: (a): it is
   the smallest change, keeps the product's decided behaviour, and makes the gate fail instead of hang.
2. The name of the committed mutation patch. `adopt_f288.mutation.patch` holds ADR 0773's M3. Options: (a) a second file
   `adopt_f288_f968.mutation.patch` beside it, run by the push script at the merge that adds it; (b) replace the content
   of `adopt_f288.mutation.patch` with M1 (ADR 0773's M3 is then no longer run at a merge). Recommendation: (a).

## Addendum 1: results (2026-12-05)

Commits: cbcdecd7 (this registration, alone), then this addendum and the proposal file. The work stopped after the
registration, as registered ("Why this work stops after this registration"): no test or library code was written.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R | first and alone | cbcdecd7 is the first commit after the base and holds this file alone | yes |
| N, W, M1, M2, M3, B, G1 | as registered | not run: they wait for the maintainer's answer to question 1 | not run |
| S6 | clean | at the base, before the registration: `python scripts/fmt_check.py rcfd-mcp rcfd-workspace` exit 0; `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings` exit 0; no code changed since | yes |
| S7 | pass | `docs_site`: 2 passed, 0 failed (run before the registration's commit, on this file) | yes |
| S8 | no failure | as the report of this work states | see the report |
| S9 | no failure but a generated file only not current | `docs/adr/index.md` not current (the lead's, rule 9); no other failure | yes |

Mutations: M1, M2 and M3 were compiled at the base (`cargo check -p rcfd-workspace`, each clean; the copy restored and
compared byte for byte with the base file: equal); none was run. Deviations: none from the registration. Not run: every
row that needs the watcher.

Actual size: Size (agent): partial; 0; 0; 2; 110000

Decision by the registered rule: **partial**. No clause a2 to a4 was run; the work stopped on rule 2 (an edit of the
existing test adopt_f288.rs) and rule 6 (a change of ADR 0201 S2), with questions 1 and 2 above.

## For the lead: roadmap entries

> Status: partial.

> Note: ADR 1038, 2026-12-05, partial: stopped after the registration; A-N can end on an adopted paused decoy only by an edit of the existing test adopt_f288.rs (rule 2) or by replacing ADR 0201's decided wait without limit on a paused adopted run (rule 6), so a watcher in A-N (cancel the paused decoys when no new run appears within 120 s, then fail at an assertion), its 20 runs and three key mutations are registered and wait for the maintainer's word.

> Gap: A-N still waits without end when a key mutation lets it adopt a paused decoy; the registered remedy (a watcher in A-N, ADR 1038 question 1 (a)) edits an existing test and waits for the maintainer's word, and no clause of the acceptance has been run.
