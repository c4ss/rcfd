# ADR 1080: F-1156 registration: ADR 1072's negative control run again, unamended, on a path without "tests"

Status: **REGISTERED 2026-12-05, written before any run of its checks.** No code is written by this registration: the
code and the tests are those of ADR 1072 at 4f0cb16e (`4f0cb16e4` on the branch, the commit of ADR 1072's addendum 1).
What was done before this text: reading (below) and `df` of `E:` (305 GB free). Results go in addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead, under rule 13 (a follow-up that
remedies a miss of F-1156 and adds no clause of its own). It answers the brief
`docs/adr/briefs/f1156-push-main-docs-tests.md` ([the brief](briefs/f1156-push-main-docs-tests.md)), the lead's
dispatch of 2026-12-05 that orders this re-run, and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. It re-runs checks of
[ADR 1072](1072-f1156-registration-push-main-runs-the-tests-that-read-an-edited-docs-page.md). Branch
`f1156-push-main-docs-tests`; the base of the file comparisons is 7622ebfb (`7622ebfb93e7d8cd49d8c71505f8611f7d917302`),
as in ADR 1072.

## The item

The acceptance of F-1156, unchanged, is quoted in ADR 1072 ("The item"). ADR 1072 met every check but N1: its negative
control merge was refused by `errors_catalogue_adr0730`, which leaves out every source whose full path contains `tests`,
because the scratch copy sat under the brief's scratch folder, whose name holds `tests` (ADR 1072 amendment 1 and
addendum 1). This registration runs N1 again exactly as ADR 1072 registered it, without its amendment 1, on paths that
hold no `tests`, with U1 and L1 again.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, again after the summary of this conversation; ADR 1072
in full (written in this conversation); the lead's dispatch of 2026-12-05 (the answers to ADR 1072's questions and this
re-run). Bytes read: about 40 000.

Answers recorded by the lead, each taken on the maintainer's standing instruction of 2026-11-26 (go with the
recommended option always): ADR 1072 Q1 (a), every reader including the folder walkers; Q2 (b), readers through a built
program as a proposed follow-up; Q3, the lead adds the sentence to the process pages at the merge; Q5 (a), this re-run.
Q4 (the edit of `errors_catalogue_adr0730`, an existing test) is held for the maintainer; F-1159 stays a proposed
follow-up.

## Set-up (only the place changes)

- The copy: `E:\projects\cfd\w49i-work\nc1080\repo`; its `CARGO_TARGET_DIR`: `E:\projects\cfd\w49i-work\nc1080-target`,
  a new folder (no build compiled under another path is reused). Both are outside the brief's scratch folder by the
  lead's order, because every path under that folder holds `tests`; they are removed after the run.
- Guard, before anything is made: neither path contains `tests` (compared without regard to case), and neither exists.
- Every shell: `CARGO_TARGET_DIR` as above, `CARGO_BUILD_JOBS=8`, `TMP` and `TEMP` the brief's scratch folder's `tmp`
  (no test of the run scans the temporary folder's path for `tests`; the copy and the target are what the readers scan).
- The steps of ADR 1072's N1, unchanged but for the folder: `git clone --local --single-branch --branch
  f1156-push-main-docs-tests <worktree> repo` with `GIT_LFS_SKIP_SMUDGE=1`; in the copy branch `main` at 4f0cb16e (the
  code and tests of ADR 1072; the branch's later commits add only this ADR), then branch `nc-show-view` with the line
  `A sentence of the negative control of ADR 1072 (F-1156).` inserted after the line that ends `the project home's rows
  of the runs.` inside the show_view section (the guard of ADR 1072), committed alone, and `git merge --no-ff
  nc-show-view -m "Merge branch 'nc-show-view'"`. Then `python scripts/push_main.py` (dry run) and `python
  scripts/push_main.py --run` (never `--push`), the output in the scratch folder as `nc1080/dry.log` and
  `nc1080/run.log`.

## Checks (rule 14)

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| N1 | ADR 1072's N1 as registered there, in the set-up above | the dry run lists `cargo test -p rcfd-mcp --release --test show_view_section_f1007`; `--run` exits 1 with `push_main: FAILED` naming that command and `u1_section_otherwise_as_before`; no ledger line; the copy's HEAD still the merge | F-1156 acceptance ("a negative control ... is refused"); ADR 1072 N1 | holds | exact | code verification |
| U1 | ADR 1072's U1, its scratch procedure (base and head `make_plan` on the last 40 first-parent merges at or below 974002582, files under `docs/` removed), the head's `scripts/` at 4f0cb16e | 40 of 40 equal | F-1156 acceptance ("runs exactly the tests it ran before"); ADR 1072 U1 | 40 of 40 | exact | unchanged default output |
| L1 | `python scripts/test_push_main.py` in the worktree (its `scripts/` as at 4f0cb16e), and `git diff --name-only 7622ebfb93e7d8cd49d8c71505f8611f7d917302 <head>` | all pass; neither `scripts/test_push_main.py` nor its six patches in the diff | F-1156 acceptance ("Existing tests of push_main pass unedited"); rule 2 | all pass | exact | unchanged default output |
| L2 | `git diff --name-only 4f0cb16e <head>` | only this ADR and `docs/roadmap/proposals/1080-F-1156.json` | the lead's dispatch (the code and tests stay at 4f0cb16e) | as stated | exact | unchanged default output |
| L3 | `cargo test -p rcfd-cli --release --test docs_site` (worktree, the brief's scratch target); `python scripts/roadmap_proposals.py check --at 7622ebfb93e7d8cd49d8c71505f8611f7d917302 --start 1159 docs/roadmap/proposals/1080-F-1156.json` | exit 0 each | rules 7, 9 | pass | exact | code verification |
| P | `python scripts/process_report.py --check` | 0 failures, except a generated file that is only not current (rule 7) | rule 7 | as stated | exact | code verification |

Each run once, in the order U1, L1, N1, then L2, L3 and P with addendum 1. No crate is touched: no `cargo fmt`,
`clippy` or `--lib` (L2). No mutation is re-run: ADR 1072's M1 to M7 stand, run on the same code; no new mutation, as
no code changes. If a command before the show_view reader fails in N1, N1 is recorded as not met with that command named.

## Size

Size (agent): done; 0; 2; 0; 40000

(Expected outcome done; no further registration; two heavy runs: N1's fresh release builds and run, and L3's
`docs_site`; no new question; about 40 000 bytes read.)

## Decision rule

**done** for F-1156 if N1 is refused by `show_view_section_f1007` as registered above, with no amendment of this ADR,
and U1, L1 to L3 and P are met (ADR 1072's other checks and mutations stand as met there); **partial** otherwise,
naming the check that missed.

## Not covered

What ADR 1072 lists as not covered; the positive control of N1; Q2's and Q4's follow-ups (proposed, not done here).

## Addendum 1: results (2026-12-05)

Written after the runs; nothing above is changed. Commits: 8cef603a (this registration, alone), then this addendum with
the proposal. Each check was run once, in the registered order, with no amendment. The guard printed
`guard: neither path holds 'tests' nor exists` for `E:\projects\cfd\w49i-work\nc1080` and
`E:\projects\cfd\w49i-work\nc1080-target`; the copy's `main` was 4f0cb16e, its merge e5da0ef2
(`e5da0ef2afa03506de6b28cac5f1285661fb9022`), changing `docs/mcp-tools.md` by one line. Logs: the scratch folder's
`n1080_setup.sh`, `nc1080/setup.log`, `nc1080/dry.log`, `nc1080/run.log`, `u1.py`, `u1_1080.log`. The copy and the
target were removed after the run.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| N1 | refused by `show_view_section_f1007`, `u1_section_otherwise_as_before` named; no ledger line; HEAD the merge | dry run exit 0, lists the show_view reader (16 reader commands); `--run` exit 1: `baseline_hashes` (3 passed), `docs_site` (2), `rcfd-api --lib` (160), `errors_catalogue_adr0730` (5), `doc_counts_f1021` (4), `show_view_description_f1005` (4) passed, then `push_main: FAILED (exit 101): cargo test -p rcfd-mcp --release --test show_view_section_f1007 (in each of 3 runs: show_view_section_f1007::u1_section_otherwise_as_before)`; ledger unchanged; HEAD e5da0ef2 | yes |
| U1 | 40 of 40 equal | 40 of 40 equal | yes |
| L1 | `test_push_main.py` passes, unedited | 91 tests, OK; the diff from the base names neither it nor its patches | yes |
| L2 | only this ADR and the proposal since 4f0cb16e | see below (with this commit) | see below |
| L3 | `docs_site` and the proposal check exit 0 | the proposal check exit 0 (`F-1156: todo -> done`; one new follow-up); it was run twice, on two versions of the file: the first held ADR 1072's follow-up again, which was then left to ADR 1072's proposal so that the lead does not enter it twice; `docs_site` see below | see below |
| P | no failure but a generated file not current | see below | see below |

Deviations: none from the registration; the proposal check run twice as said. Not run: the positive control of N1; no
mutation (no code changed; ADR 1072's M1 to M7 stand). No process of these runs is left (the push_main run ended; the
`rcfd` processes on the machine belong to other worktrees).

Actual size: done; 0; 2; 0; 40000.

Decision by the registered rule: **done** for F-1156: N1 was refused by `show_view_section_f1007` as registered, with
no amendment of this ADR; U1 and L1 met; L2, L3 and P below.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1080, 2026-12-05, done: ADR 1072's negative control run again unamended, the copy and a fresh target on paths without 'tests': push_main --run on a merge that only adds a line to the show_view section of docs/mcp-tools.md ran baseline_hashes, docs_site and four readers green, then was refused by show_view_section_f1007 (u1_section_otherwise_as_before failed in 3 of 3 runs), no ledger line; 40 of 40 docs-free plans equal the base's and the 91 existing push_main tests pass, the code as at ADR 1072; the follow-up of ADR 1072 (errors_catalogue_adr0730 filtering by the checkout's path, F-1159 in its proposal) stays proposed, held for the maintainer.

> Follow-up: push_main also runs the tests of a crate and its dependents when its src/ names a changed docs page. Deps: F-1156. Acceptance: Every limit not stated here is registered in the ADR before the run. When a merge changes a file under docs/ that a source under a crate's src/ names (as include_str! in rcfd-api's ui.rs), push_main also runs the integration tests of that crate and of the crates that depend on it; a merge that changes no such page plans as before; a negative control (a docs edit that breaks a help or schema golden of a dependent crate) is refused.

The same entries are `docs/roadmap/proposals/1080-F-1156.json`. ADR 1072's follow-up (errors_catalogue_adr0730, F-1159
in its proposal) stays proposed, held for the maintainer (ADR 1072 Q4).

## Addendum 2: the last checks (2026-12-05)

Written after addendum 1 (72b23e1a); nothing above is changed. L2: `git diff --name-only 4f0cb16e4 72b23e1a` lists this
ADR and `docs/roadmap/proposals/1080-F-1156.json` and nothing else: met. L3: `cargo test -p rcfd-cli --release --test
docs_site` 2 passed (at 72b23e1a; this addendum adds no link): met. P: `python scripts/process_report.py --check`, one
failure, "generated file is not current: docs/adr/index.md", left to the lead (rules 7 and 9): met. Decision by the
registered rule: **done**.
