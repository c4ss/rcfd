# ADR 1321: F-1245 registration: the lowercase f<digits> names of the process scripts read item numbers of any length

Status: **REGISTERED 2026-12-22, written before any code of F-1245 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers [the brief](briefs/scripts-1222c.md) `docs/adr/briefs/scripts-1222c.md` (the lead's message of 2026-12-22, filed by the agent) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `scripts-1222c`, base d1659c0e4 (origin/main). Scratch folder `E:/projects/cfd/w49i-work/scripts-1222c-scratch`.

Size (agent): done; 0; 0; 1; 60000

## What was read

AGENTS.md and the rules, whole; the item in `docs/roadmap.json`; [ADR 1249](1249-f1244-registration-item-ids-of-any-length.md), whole; the three patterns and their callers; `scripts/test_push_main.items.mutation.patch`. No published source is
needed: the item corrects regular expressions against the repository's own form of a name.

## Design

An item number has no upper bound (ADR 1249). The three patterns that ADR 1249 listed lose their upper bound and keep their lower one; nothing else in the lines changes.

| Place | Now | Then |
| --- | --- | --- |
| `scripts/adr_test_index.py` `ITEM_IN_STEM` | `f(\d{2,4})` | `f(\d{2,})` |
| `scripts/push_main.py` `branch_items` | `f\d{1,4}-` | `f\d+-` |
| `scripts/push_main.py` `adrs_in_files` | `f(\d{1,4})` | `f(\d+)` |

The committed patch `scripts/test_push_main.items.mutation.patch` holds the second line as context and in its own mutated line, so it stops applying. The acceptance names its refresh: made with the same mutation against the new line, in a
commit of its own that holds nothing else, listed for the maintainer.

## Checks

Each registered run is made once, T2 three times as the acceptance says.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| S1 | `git grep -nE` for a lowercase `f` or `f(` followed by `\d{n,m}` or `\d{n}` in `scripts/*.py`: at the base; at the fix | the three places; none | acceptance | 3; 0 | exact | code verification |
| T1 | `python scripts/test_item_names_f1245.py` at the base code (the test committed, the fix not) | fails in each of its three tests, at the assertion on the item set | acceptance | as stated | exact | code verification |
| T2 | the same at the fix, three runs | 3 of 3 pass | acceptance | 3 of 3 | exact | code verification |
| N1 | every name the patterns can meet today, at base and fix: the stems of all `crates/*/tests/*.rs`, the file names of `docs/adr`, the branches of the ledger and of `git branch -a` | the same items, name for name | rule 3 | equal | exact | unchanged default output |
| U1 | `python -m unittest discover -s scripts -p "test_*.py"` at the head of the branch, once for all items of the branch | no test fails that passes at the base | rule 7 | 0 new | exact | unchanged default output |
| M0 | the refreshed patch applies and `python scripts/test_push_main.py` fails with it | fails | acceptance; rule 16 | fails | exact | code verification |
| M1 | the committed patch of this item, `scripts/test_item_names_f1245.mutation.patch`: `branch_items` back to `{1,4}` | the self-test fails | rule 16 | fails | exact | code verification |
| M2, M3 | scratch: each of the other two patterns back | the self-test fails | rule 16 | fails | exact | code verification |
| L | `git apply --check` of every tracked `*.mutation.patch` | those that apply at the base apply | rule 16 | all | exact | code verification |

The self-test gives each function a name with `f10021` beside a shorter one and asserts the exact set: a stem `mesh_f10021_f102`, a branch `f10021-f99-x-f2-y` (F-10021 and F-099, not F-002) and an ADR file `docs/adr/9001-f10021-f1021-registration-x.md`.

## Decision rule

Done if every row is met. Any row missed makes the item partial. The refresh of the patch is part of the acceptance; the maintainer may still refuse it, and then the item is partial with that as its gap.

## Not covered

ADR numbers of more than four digits, as in ADR 1249.

## Addendum 1: results (2026-12-22)

Commits: the self-test (f39803f26, the code still the base's), the fix (020b79771), the refreshed patch alone (55672dfe7), the committed mutation (6733950e6).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| S1 | 3 places at the base; 0 at the fix | 3; 0 | yes |
| T1 | each of the three tests fails at the item set | 3 of 3 fail there | yes |
| T2 | 3 of 3 pass | 3 of 3 | yes |
| N1 | the same items, name for name | equal | yes |
| U1 | no test fails that passes at the base | base: 525 run, 2 errors; head: 533 run, the same 2 errors and 1 failure, from the brief | no in the one run; corrected |
| M0 | the refreshed patch applies and fails `test_push_main.py` | applies; 3 tests fail | yes |
| M1 (committed), M2, M3 | caught | all three by `test_item_names_f1245.py` | yes |
| L | the patches that apply at the base apply | all of 398 at the head | yes |

Deviations: my first command for S1 at the base piped the list through a filter of my own that hid one of the three lines; it was given again without the filter. The brief was filed by the agent, since the
lead's message named no file. **U1 failed once at the head**: `test_apply_proposals.Real.test_real_repository`, which passes at the base, runs the process check on a clone, and the check refused that brief for its missing `Size (lead)` line. No code of the branch was at fault. The line was added and that
file run again: OK. The whole set was not run again here; the hosted job runs it. Decided on U1 with this correction. The two errors of U1 are at the base as well: this machine's Python has no `yaml`; the hosted job has it.

For the maintainer: the refresh of `scripts/test_push_main.items.mutation.patch`, commit 55672dfe7, which holds nothing else. The patch makes the same mutation as before against the new line.

Size (actual): done; 0; 0; 1; 60000

Decision by the registered rule: **done**.

Open questions for the maintainer: the refresh above. Recommendation: accept it; the acceptance of F-1245 asks for it, and without it the patch does not apply.

### For the lead: roadmap entries

> status: done

> ADR 1321, 2026-12-22, done: the three lowercase f<digits> patterns (adr_test_index.py, and branch_items and adrs_in_files of push_main.py) read item numbers of any length; the self-test with f10021 fails at the base in each of its three tests and passes 3 of 3; every stem, ADR file name and branch name of today gives the same items; test_push_main.items.mutation.patch is refreshed in a commit of its own, for the maintainer, and still fails its test; three of three mutations caught.

The same entries are in `docs/roadmap/proposals/1321-F-1245.json`.

## Addendum 2: U1 and the decision rules (2026-12-22)

Read to the letter, the decision rules here and in ADR 1322 make an item partial when a row is missed, and U1 was missed in its one registered run. **Done** is proposed all the same, because the miss lay in the set-up (a brief filed without a line that the process check asks for), not in the
code under test, and the file that failed passes with the line added. The correction was made by a commit of the brief and was not registered as an amendment before the repeat, which rule 2 asks for: a deviation. The whole set is run again by the hosted job `scripts` of `ci.yml`; if a test
of it fails there, the items are partial. The lead decides.

## Addendum 3: registration of one more run of U1 (2026-12-22)

Written before the run, at the lead's word. The whole set, `python -m unittest discover -s scripts -p "test_*.py"`, is run once in this worktree at the commit of this addendum. Limit, as registered: no test fails that passes at the base, so the only faults allowed are the two import errors of
`test_gate_render_order_f1243` and `test_gate_selection_f1186` (no `yaml` in this machine's Python). If it is met, U1 is met with the first run's miss kept on record; if not, F-1245, F-1235 and F-1236 are partial.

## Addendum 4: result of the run of addendum 3 (2026-12-22)

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| U1 | no fault but the two import errors | at caf44800e, once: 533 tests in 388 s, 9 skipped, 2 errors, the import of `test_gate_render_order_f1243` and of `test_gate_selection_f1186` (no `yaml`); no failure | yes |

The run was not made in a quiet minute: three samples in a row below 75 % of processor load did not come in about 30 minutes, the last read 100 %, and the run was then started under that load. On the hosted runner, which has `yaml`, the
same step passed at 195cd2e06 (ci run 51085136901: 556 tests, 11 skipped, no fault); between the two commits only this ADR changed. By the rule of addendum 3 U1 is met, with the miss of the first run (addendum 1) kept on record. The decisions
proposed for F-1245, F-1235 and F-1236 stand.

## Note (2026-12-23): the approved edit is in

Approved by the maintainer's answer of 2026-12-23, item 3, and applied in 8c7f97b20: `scripts/test_push_main.items.mutation.patch`. The test passes and the mutation is caught. Status: **done**, unchanged.
