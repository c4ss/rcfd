# ADR 1488: F-1245 registration: the patterns of ADR 1321 land on today's base, and a script recounts the Studio inventory

Status: **REGISTERED 2026-12-24, written before any code and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1245-process-patterns.md` ([the brief](briefs/f1245-process-patterns.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Base 0e824fa76. Dependency: F-1244 (done).

Size (agent): done; 0; 0; 1; 156372

## What exists already

F-1245 was built on 2026-12-22 as ADR 1321 on the branch `scripts-1222c`: the three patterns without an upper bound, a self-test with f10021, a committed mutation, and the refresh of `scripts/test_push_main.items.mutation.patch`. Every row of it was met, but it never reached the main line, because the refresh changes a patch that is on `origin/main`. The lead's list of the maintainer's answer of 2026-12-23 has it as item 3: the refresh is approved and "F-1245 lands as a whole with it". The commits are also on `approved-stack-1223`, which is not merged, for other reasons.

So nothing is built again. The lead's message for this item forbids an edit of such a patch here. Two branches follow from that:

- `f1245-process-patterns`: this ADR and the recount (D2). All patches apply on it.
- `f1245-approved-patterns`, on top of it: the commits of ADR 1321 with that ADR (D1). The lead merges it if the recorded answer is enough.

## Design

**D1.** The commits f39803f26 (self-test), 020b79771 (patterns), 6733950e6 (committed mutation) and 8c7f97b20 (refresh), and the text of ADR 1321 with its four addenda, unchanged. Only the lines of the three patterns change in `push_main.py` and `adr_test_index.py`.

**D2. `scripts/studio_counts.py`.** `inventory.json` holds the number of its rows by kind, and `docs/studio-coverage.md` repeats these numbers and gives the case keys by section and the options by command. Two branches that each add one key write the same new number, and git takes it once. The script counts the rows. Without an option it names each wrong line and ends with status 1. With `--write` it corrects the `counts` of the inventory and, on the page, the summary, the headings and the line of each kind. Rows are never changed. It ends with status 2 and writes nothing if two rows have the same id, if the rows are out of order, or if a line that it has to correct is not there once: then `npm run capabilities` is the way.

A test in `scripts/test_studio_counts.py` runs the check on the repository's own files. The hosted job runs every `scripts/test_*.py`, so a merge without the recount is red there.

## Checks

| Row | Claim | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | the fault is real and repaired | a scratch git repository with today's two files; two branches each add one key of the section `turbulence` and count right; `git merge` | merges without conflict; check status 1; after `--write` status 0 and counts two above the start | D2 | as stated | exact | code verification |
| C2 | the output is the generator's | every number of both files set to 0, then `--write`, against the output of `inventoryText` and `inventoryReport` of the Studio, run by node; once, by hand | equal bytes | D2 | as stated | exact | code verification |
| C3 | nothing is written when it cannot be right | a repeated id; rows out of order; a missing heading | status 2; both files keep their bytes | D2 | as stated | exact | code verification |
| C4 | today's files are right | the check on the repository | status 0 | D2 | as stated | exact | code verification |
| C5 | it finds the fault of today | the check on the two files as they are in the parent of 0e824fa76 | status 1; after `--write` the bytes of 0e824fa76 | the lead's repair by hand | as stated | exact | code verification |
| P1 | the patterns of any length | on `f1245-approved-patterns`: `test_item_names_f1245.py` without the change of the patterns, then with it, three runs | 3 of 3 tests fail; 3 of 3 runs pass | acceptance | as stated | exact | code verification |
| P2 | no other place | a search of `scripts/*.py` for a lowercase f with a bounded number of digits, at the base and at the end | 3; 0 | acceptance | as stated | exact | code verification |
| P3 | today's names | stems of the tests of all crates, file names of `docs/adr`, all branches: items at base and end | equal | ADR 1321 N1 | equal | exact | unchanged default output |
| P4 | the refreshed patch | it applies, and `test_push_main.py` fails with it | as stated | acceptance | as stated | exact | code verification |
| B1 | nothing else breaks | all `scripts/test_*.py` at the end of `f1245-approved-patterns`, once | no failure that the base does not have | rule 7 | 0 | exact | unchanged default output |
| B2 | the patches | `git apply --check` of every `*.mutation.patch` on both branches | all apply | rule 16 | all | exact | code verification |

## Mutations

- **M1** (committed): the line of case keys by section is not rebuilt. C1 or C4's neighbour test must fail.
- **M2**: the total is left as it is. C1 must fail.
- **M3**: a repeated id is accepted. C3 must fail.
- **M4** (committed with ADR 1321): `branch_items` reads four digits. P1 must fail. **M5, M6**: each of the other two patterns back. P1 must fail.

## Decision rule

F-1245 is done when `f1245-approved-patterns` is merged and all rows are met. Until then it is partial, with the merge as its gap.

## Not covered

- Rows that differ from the engine, or a row that a merge lost: only `npm run capabilities` with the binaries shows that.
- ADR numbers of more than four digits, as in ADR 1249.

## Addendum 1: results of the recount (2026-12-24)

| Row | Limit | Measured | Met |
|---|---|---|---|
| C1 | merges without conflict; 1, then 0; two above the start | as stated | yes |
| C2 | equal bytes | equal, both files | yes |
| C3 | status 2; files unchanged | as stated, for each of the three faults | yes |
| C4 | status 0 | 0 | yes |
| C5 | status 1; the bytes of 0e824fa76 | as stated: six wrong lines named, both files equal after the repair | yes |

**Where the fault of today came from.** Two causes. The merge took the same number on the page once, as described. Beside that, the commit of F-1280 added its row to `inventory.json` by hand and left the file's own `counts` at 1,080; the Studio's test of the canonical form would have been red on that branch. The new check finds both.

**Mutations.** M1 failed the check on the repository alone in its first run, since the other tests took their expected text from the script itself. C1 now counts the section's keys on its own, and M1 fails there too. M2 failed C1; M3 failed C3.

**After a merge** that adds a row of the inventory: `python scripts/studio_counts.py --write`.

Rows P1 to P4, B1 and B2 belong to the branch `f1245-approved-patterns` and stand there in addendum 2. On this branch F-1245 is **partial**.

## Open questions for the maintainer

1. The refresh of `scripts/test_push_main.items.mutation.patch` (commit 8c7f97b20). The lead's list has it as approved on 2026-12-23, item 3. Options: (a) merge `f1245-approved-patterns` on that answer; (b) ask again. Recommendation: (a). The new text of the patch is the same as the one approved.

## For the lead: roadmap entries

> Status: partial until `f1245-approved-patterns` is merged, then done.

> ADR 1488, 2026-12-24, partial: `scripts/studio_counts.py` recounts the Studio inventory and its page from the rows after a merge, and its test fails while a number is wrong. The three patterns of ADR 1321 read item numbers of any length; they are finished on `f1245-approved-patterns`.

## Addendum 2: results on `f1245-approved-patterns` (2026-12-24)

| Row | Limit | Measured | Met |
|---|---|---|---|
| P1 | 3 of 3 fail; 3 of 3 runs pass | as stated | yes |
| P2 | 3; 0 | 3; 0 | yes |
| P3 | equal | equal: 4,468 stems, ADR files and branches | yes |
| P4 | applies; `test_push_main.py` fails | applies; 3 of 91 tests fail | yes |
| B1 | no failure that the base does not have | 603 tests, 0 failures, 11 skipped | yes |
| B2 | all apply | 605 patches on `f1245-process-patterns`, 606 here | yes |

**Mutations.** M4 failed the test of the branch name, M5 that of the stem, M6 that of the ADR file.

**Deviation.** My first search for P2 had a filter that hid one of the three places and also showed the corrected line; it was given again without the filter. ADR 1321 tells the same slip.

ADR 1321 is here as it stands on `approved-stack-1223`, so a later merge of that branch meets the same text. Its proposal `1321-F-1245.json` is not here; 1488-F-1245.json takes its place, and one of the two has to go when that branch is merged.

Size (agent), actual: done; 0; 0; 1; 156372 (the reading list; other reading was not counted)

Decision by the registered rule: **done** once this branch is merged.

### For the lead: roadmap entries

> Status: done, with the merge of this branch.

> ADR 1488, 2026-12-24, done, with ADR 1321: the three lowercase f<digits> patterns of adr_test_index.py and push_main.py read item numbers of any length; the self-test with f10021 fails without the change and passes 3 of 3 with it; the names of today give the same items; test_push_main.items.mutation.patch is refreshed (the maintainer's answer of 2026-12-23, item 3) and still fails its test. `scripts/studio_counts.py` recounts the Studio inventory and its page from the rows after a merge, and its test fails while a number is wrong.

## Addendum 3: the script of D2 is gone (2026-12-26)

The two Studio files hold no totals any more ([ADR 1550](1550-registration-the-adr-index-may-be-behind-the-records.md), addendum 2, on
the maintainer's answer of 2026-12-26), so `scripts/studio_counts.py`, its test and its planted fault are deleted. The name patterns
of this record are not touched.
