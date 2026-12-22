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
