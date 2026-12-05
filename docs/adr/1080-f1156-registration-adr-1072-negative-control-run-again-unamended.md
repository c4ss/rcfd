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
