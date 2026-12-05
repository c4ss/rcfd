# ADR 1069: F-968 registration: ADR 1038 on the current base

Status: **REGISTERED 2026-12-05, written before any code of F-968 and before any run of its checks.** Before this text
no test or library code of F-968 was written and no check of it was run: the files under "What was read" were read,
`origin/main` was merged into the branch (a fast-forward), `fmt` and `clippy` of `rcfd-workspace` and `rcfd-mcp` were
run at the merged base (step 0, both clean), and the release build of the set-up was made there. Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f968-adopt-paused-decoy-ends.md` ([the brief](briefs/f968-adopt-paused-decoy-ends.md)) and the
maintainer's answer of 2026-12-05 to question 1 of
[ADR 1038](1038-f968-registration-adopt-f288-a-n-ends-when-it-adopts-a-paused-decoy.md), and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f968-adopt-paused-decoy-ends`,
at 53edc37ed18da26c19975ddc4ec7da365bc39e5c after the merge of `origin/main` (a fast-forward from ADR 1038's head
8672dc328): the fixed base of every comparison below, never origin/main. Scratch folder
`E:/projects/cfd/w49i-work/f968-adopt-paused-decoy-ends-scratch`.

Size (agent): done; 0; 5; 0; 120000

## Why a new registration

ADR 1038 registered the work and stopped after the registration on rule 2 (an edit of the existing test
`crates/rcfd-mcp/tests/adopt_f288.rs`) and rule 6. Main has moved about 147 commits since its base
(871fdc9de53f8c2b196e293765616a42b639570a), so its fixed base no longer is the branch's base. This registration carries
ADR 1038's design, checks and test edit to the merged base, unchanged in meaning, and fixes the comparisons against the
new base and the head of this work. ADR 1038 stays as written (append-only).

## The maintainer's answer (2026-12-05)

Question 1 of ADR 1038: **(a)**, the recommended option: the watcher edit in `crates/rcfd-mcp/tests/adopt_f288.rs` is
allowed. That is exactly the edit ADR 1038 lists ("Design held for the maintainer's word"), and no other edit of an
existing test or golden is allowed by it.

Question 2 of ADR 1038 (the name of the committed patch): option (a), a second file
`crates/rcfd-mcp/tests/adopt_f288_f968.mutation.patch` beside ADR 0773's `adopt_f288.mutation.patch`, taken on the
maintainer's standing instruction of 2026-11-11 (take the recommendation); it changes no default, golden or scope.

## What was read

`AGENTS.md`; `docs/process/agent-rules.md` (version 6, whole); the brief (whole); ADR 1038 (whole). At the merged base,
re-read: `crates/rcfd-workspace/src/design.rs` (`RunKey::matches` lines 247 to 257, `choose`, `Queue::wait_end` lines
474 to 499); `crates/rcfd-workspace/src/runs.rs` (`cancel`, `wait`); `crates/rcfd-mcp/tests/adopt_f288.rs` (the head
comment, `runs_of`, `state_of`, `kill_during`, A-N, `a_n`); `crates/rcfd-mcp/tests/common/mod.rs` (`scratch`, `call`,
`ok`, `binaries`); `crates/rcfd-mcp/tests/adopt_f288.mutation.patch`; `scripts/push_main.py` (`patch_paths`,
`verify_patch`, `ENGINE_BINARIES`). `git diff --quiet 871fdc9de53f8c2b196e293765616a42b639570a 53edc37ed18da26c19975ddc4ec7da365bc39e5c`
over `adopt_f288.rs`, `tests/common`, `design.rs`, `runs.rs` and `adopt_f288.mutation.patch`: no change. So every path,
line, test and check ADR 1038 names holds as written, and its test edit still matches the file (the call at lines 576 to
582 of `adopt_f288.rs`, `before` at line 576). No published source is needed (control flow of the repository's own
code); nothing of a vendor was read.

## The item

The acceptance of F-968 and its clauses a1 to a4 as ADR 1038 reads them, unchanged:

> Every limit not stated here is registered in the ADR before the run. A mutation that drops one item of RunKey::matches (ADR 0773 M1) makes adopt_f288 A-N fail at an assertion instead of waiting without end, shown by a committed mutation patch, and A-N passes a registered number of runs.

## Design (ADR 1038's, unchanged in meaning)

A watcher in A-N (`a_n` in `crates/rcfd-mcp/tests/adopt_f288.rs`), around its one `design_evaluate` call on `s` (the call
that must make a new run). Nothing of the product changes; every file under `crates/*/src` stays as at the base.

1. Before the call, A-N starts a thread that owns the project path, the list `before` of run folders (already taken by
   A-N), the ids of the paused decoys (a) to (h); it makes its own `RunService::new(&dir, runner_exe())`.
2. The thread reads `runs/` every 50 ms. When a folder `r-*` not in `before` appears, it ends with "new run after t s".
   When `T = 120 s` pass without one, it cancels each of (a) to (h) by `RunService::cancel` and ends with "no new run in
   120 s; the decoys were cancelled".
3. After the call returns, A-N joins the thread and asserts first that it ended with a new run (message: "A-N: no new run
   within 120 s, the call waited on an adopted decoy: <the call's answer>", with the decoys' ids), then the existing
   assertions, unchanged. A-N prints the watcher's time to the new run (row W).

One precision of step 3, which changes no check: A-N tells the thread when the call has returned, and the thread then
makes one last read of `runs/` and ends ("the call returned without a new run") instead of waiting out the rest of
`T`. When the call returns, a run it made is in `runs/` already (it is submitted before the call waits), so the
assertion holds or fails exactly as in ADR 1038; the call cannot return on a paused adopted decoy, so rows M1 to M3
take ADR 1038's path. It only saves `T` where the call ends early without a new run (ADR 0773's M3, the patch beside
the same file, which adopts a failed decoy: A-N then still fails at the watcher's assertion).

The edit is an insertion only: no line of `adopt_f288.rs` at the base is removed or changed (row E). The same watcher
runs in the ignored record `a_n_record_before_adr0773`, which shares the body `a_n`; its ignore is not changed.

`T = 120 s`: the bound the same file already sets for a study call's runs to appear (`kill_during`, "runs after 120 s",
ADR 0201). The estimate for the new run's folder to appear is under 1 s (an index read and one `submit_with`); ADR 0773
measured whole A-N runs of 6.06 to 53.75 s, so the margin is above 100.

The committed mutation (rule 16): M1 below, made with `git diff`, committed as
`crates/rcfd-mcp/tests/adopt_f288_f968.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-mcp --test adopt_f288 a_n_a_run_that_differs_in_one_item_is_not_adopted`,
the command ADR 1038 registered. It has no `--target-dir target/mutation`: A-N needs `rcfd` and `rcfd-runner` beside
`rcfd-mcp` (`binaries()`), which `cargo test -p rcfd-mcp` does not build into a fresh target folder, so in one A-N
would fail at `binaries()` and not at the watcher; in the push script's own target they are built (`ENGINE_BINARIES`),
as for ADR 0773's patch beside it. The push script runs every `*.mutation.patch` a merge adds (`patch_paths`).

## Set-up

Every shell: `CARGO_TARGET_DIR=E:\projects\cfd\w49i-work\f968-adopt-paused-decoy-ends-scratch\target`,
`CARGO_BUILD_JOBS=8`, `TMP` and `TEMP` the scratch folder's `tmp`. The build:
`cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp -p rcfd-workspace`. Three other agents build on the
machine at the same time; free memory and `df -h /e` are checked before each heavy step. Each command is made once.

## Checks

Head: the commit that holds the code of this work (named in addendum 1). Base: 53edc37ed18da26c19975ddc4ec7da365bc39e5c.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R | a1 | this registration is the first commit after the base, alone, before any test code or run | first and alone | rule 1; acceptance of F-968 (first sentence) | as stated | 1 | code verification |
| N | a4 | `cargo test -p rcfd-mcp --release --test adopt_f288 a_n_a_run_that_differs_in_one_item_is_not_adopted`, 20 runs in a row at the head, no load started by this work | 20 of 20 pass | acceptance of F-968 ("a registered number of runs"); the count of ADR 0773 row a4 (A0, 20 runs) | 20 of 20 | 1 | code verification |
| W | a4 | in each run of N, the watcher's time to the new run folder, as A-N prints it | under 120 s in each | the same file's bound for a call's runs to appear (`kill_during`, ADR 0201) | under 1 s | above 100 | code verification |
| M1 | a2, a3 | ADR 0773 M1 (no comparison of `solver_version`) applied, A-N run once with an outer limit of 600 s | fails at the watcher's assertion, decoy (h) the adopted run, within 600 s | acceptance of F-968 ("fail at an assertion instead of waiting without end") | fails after about 121 s | about 5 | code verification |
| M2 | a2 | no comparison of `variant` applied, A-N run once, outer limit 600 s | fails at the watcher's assertion, decoy (a) the adopted run, within 600 s | acceptance of F-968 ("drops one item") | fails after about 121 s | about 5 | code verification |
| M3 | a2 | no comparison of `case_snapshot_hash` applied, A-N run once, outer limit 600 s | fails at the watcher's assertion, decoy (e) the adopted run, within 600 s | acceptance of F-968 ("drops one item") | fails after about 121 s | about 5 | code verification |
| P | a3 | `git apply --check` of the committed patch at the head (after its first line) | applies | rule 16 | applies | 1 | code verification |
| B | | `git diff --stat 53edc37ed18da26c19975ddc4ec7da365bc39e5c <head> -- crates/*/src` | empty | rule 3; the design (no product change) | empty | 1 | unchanged default output |
| F | | `git diff --name-only 53edc37ed18da26c19975ddc4ec7da365bc39e5c <head>` | only `adopt_f288.rs`, `adopt_f288_f968.mutation.patch`, this ADR and `docs/roadmap/proposals/1069-F-968.json` | the maintainer's answer (one test edit, no other); rule 3 | as stated | 1 | unchanged default output |
| E | | `git diff --numstat 53edc37ed18da26c19975ddc4ec7da365bc39e5c <head> -- crates/rcfd-mcp/tests/adopt_f288.rs` | 0 lines removed (insertion only) | the maintainer's answer (the edit ADR 1038 lists) | 0 | 1 | unchanged default output |
| G1 | | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| S5 | | `cargo test -p rcfd-mcp --release --lib` and `cargo test -p rcfd-workspace --release --lib` | pass | rule 7 | pass | 1 | code verification |
| S6 | | `python scripts/fmt_check.py rcfd-mcp rcfd-workspace`; `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings` | clean | rule 7 | clean | 1 | code verification |
| S7 | | `cargo test -p rcfd-cli --release --test docs_site` | pass | rule 7 | pass | 1 | code verification |
| S8 | | `python scripts/roadmap_proposals.py check --start 1154 docs/roadmap/proposals/1069-F-968.json` | exit 0 | rule 9 | exit 0 | 1 | code verification |
| S9 | | `python scripts/process_report.py --check` | no failure but a generated file only not current | rule 7 | as limited | 1 | code verification |

## Negative controls and planned mutations (rule 16)

Negative control: the 20 runs of N, without a mutation, must pass, and the watcher must have seen a new run in each
(row W): the watcher does not fail A-N when the key holds.

Each mutation, one named catcher: **A-N's watcher assertion** ("A-N: no new run within 120 s"). Each is run on its own
`git archive` copy of the head in the scratch folder, with its own fresh target folder there, by a script
(`mutate1069.py`) that removes the one line by exact text and guards that the original line occurs once before and that
the mutated text (the line before it followed directly by the line after it) is present after. Each copy is compiled
first (the build of the set-up, then `cargo test -p rcfd-mcp --release --test adopt_f288 --no-run`), then A-N is run
once by running that test executable with the filter `a_n_a_run_that_differs_in_one_item_is_not_adopted --exact`, with
an outer limit of 600 s that ends the test executable only (never cargo).

| Id | Mutation (line at the base) | Catcher | Why its data reaches the line |
| --- | --- | --- | --- |
| M1 (committed) | `&& rec.solver_version == self.solver_version` removed (`design.rs` line 256) | A-N, the watcher's assertion | decoy (h) differs from the key in `solver_version` alone and is paused; without the line it matches, `choose` adopts it (the only live match: (i) and (j) are cancelled and failed) and `wait_end` waits on a paused run until the watcher cancels it |
| M2 | `&& rec.variant == self.tags.variant` removed (line 250) | A-N, the watcher's assertion | decoy (a) differs in `variant` alone and is paused; the same path |
| M3 | `&& rec.case_snapshot_hash == self.case_snapshot_hash` removed (line 253) | A-N, the watcher's assertion | decoy (e) differs in the case bytes alone and is paused; the same path |

## Decision rule

**Done** for F-968 if every check above is met and every mutation is caught by its named catcher, with no amendment of
this ADR 1069; **partial** otherwise, naming the check or mutation that missed.

## What is not covered

* The product's behaviour on a paused adopted run (ADR 0201 S2) is not changed.
* The other key items (`condition`, `study`, `set`, `max_steps`, `case`) are not mutated; their decoys take the path of
  (a), (e) and (h).
* Linux and macOS: not run.

## Addendum 1: results (2026-12-05)

Written after the runs; nothing above is changed. Commits: ae570b146 (this registration, alone), 4156a89dc9e94ae9fce50220fca0ec663281e06c
(the watcher in `adopt_f288.rs` and `adopt_f288_f968.mutation.patch`: the head of the code), then this addendum with the
proposal. Each check was run once, at the head, with no amendment.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R | first and alone | `git log --reverse --stat 53edc37e..HEAD`: ae570b146 holds this file alone and is the first commit after the base | yes |
| N | 20 of 20 pass | 20 of 20 passed in a row (each `test result: ok. 1 passed`), test times 6.51 to 34.20 s, while no other run of this work ran | yes |
| W | under 120 s in each | the watcher saw the new run folder in each of the 20 runs, after 0.000 to 1.771 s | yes |
| M1 | fails at the watcher's assertion, decoy (h) the adopted run, within 600 s | exit 101 after 121.8 s, panic at `adopt_f288.rs:623` ("A-N: no new run within 120 s"), watcher `no new run in 120 s; the decoys were cancelled`; the answer's adopted run r-20261205T134307-ccf7 is decoy (h) | yes |
| M2 | fails at the watcher's assertion, decoy (a) the adopted run, within 600 s | exit 101 after 121.9 s, panic at `adopt_f288.rs:623`; adopted run r-20261205T134854-0d2c is decoy (a) | yes |
| M3 | fails at the watcher's assertion, decoy (e) the adopted run, within 600 s | exit 101 after 121.8 s, panic at `adopt_f288.rs:623`; adopted run r-20261205T135331-f776 is decoy (e) | yes |
| P | applies | `git apply --check crates/rcfd-mcp/tests/adopt_f288_f968.mutation.patch` at 4156a89d: applies | yes |
| B | empty | `git diff --stat 53edc37e 4156a89d -- crates/*/src`: empty | yes |
| F | only the four files named | at 4156a89d: `adopt_f288.rs`, `adopt_f288_f968.mutation.patch`, this ADR; this addendum's commit adds only this ADR and the proposal | yes |
| E | 0 lines removed | `git diff --numstat`: 45 added, 0 removed | yes |
| G1 | pass | 3 passed, 1 ignored (its own ignore), 0 failed | yes |
| S5 | pass | `rcfd-mcp --lib` 18 passed, 1 ignored; `rcfd-workspace --lib` 28 passed; 0 failed | yes |
| S6 | clean | at 4156a89d before its commit: `fmt_check.py rcfd-mcp rcfd-workspace` exit 0; clippy `-D warnings` exit 0 | yes |
| S7 | pass | `docs_site` on this file with this addendum: 2 passed, 0 failed | yes |
| S8 | exit 0 | `roadmap_proposals.py check --start 1154`: exit 0, "F-968: partial -> done; gap removed; note + 460 characters" | yes |
| S9 | no failure but a generated file only not current | one failure, "generated file is not current: docs/adr/index.md" (the lead's, rule 9) | yes |

Mutations: each on its own `git archive` copy of 4156a89d with its own fresh target folder (builds 221, 213 and 144 s),
the guard of `mutate1069.py` met (the original line once before, the mutated text present after), compiled with
`--no-run`, then the test executable run once; each caught by its named catcher, A-N's watcher assertion. The outer
limit of 600 s was not reached; no process was ended by it.

Deviation (set-up, before any mutation was applied or run): the first start of the mutation script failed at its copy
step (`tar` of Git Bash could not read a `E:\` path: "Cannot connect to E: resolve failed"); no copy was made, no
mutation applied, no build or test run. The step was changed to Python's `tarfile`, the empty folders removed, and the
script started again; its logs of the failed start are in the scratch folder's `setup-fail-1`. Not run: Linux and
macOS. No process of these runs was left (a search of the process list for the scratch paths after them).

Actual size: Size (agent): done; 0; 5; 0; 120000

Decision by the registered rule: **done**: every check met and each of M1 to M3 caught by its named catcher, with no
amendment of this ADR.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1069, 2026-12-05, done: ADR 1038's watcher in adopt_f288 A-N (on the maintainer's answer (a)), which cancels the paused decoys when no new run appears within 120 s, makes A-N fail at an assertion after about 122 s under each of three key mutations of RunKey::matches (solver_version, the committed patch adopt_f288_f968.mutation.patch; variant; case_snapshot_hash), and A-N passed 20 of 20 runs with the new run seen within 1.8 s; no product file changed.

> Follow-ups: none.

The same entries are `docs/roadmap/proposals/1069-F-968.json`.
