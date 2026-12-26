# ADR 1550: registration: the ADR index may be behind the records, never wrong about them

Status: **REGISTERED 2026-12-25, written before any code and before any run of its checks.** Results go in addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/adr1550-index-behind.md` ([the brief](briefs/adr1550-index-behind.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 8. Branch `adr1550-index-behind`, base 7fb274e7e. It has no roadmap item.

Size (agent): done; 0; 0; 1; 26995

## Measured before the design

Read from git on 2026-12-25; no test was run. All 266 merge commits that reached main since 2026-12-24 (18 on main itself, the
others inside the branches) were merged again with `git merge-tree`.

| What | Number |
| --- | --- |
| merges with a conflict | 57 |
| of these, `docs/adr/index.md` in conflict | 30 |
| `docs/adr/index.md` the only file in conflict | 24 |
| `inventory.json` or `studio-coverage.md` the only files in conflict | 7 |
| nothing but these three files in conflict | 32 |
| merges on main after which the index was not current | 2 of 18 (b1252e5f2, 7beecebc9) |
| merges on main after which another generated page or a Studio count was wrong | 0 of 18 |

Both red merges had pull requests green before them. In b1252e5f2 one number was wrong: the count in the heading of a group to which
two pull requests had each added a row. In 7beecebc9 a second count was too, and a row stood in the group "no item", since its
item reached `docs/roadmap.json` by another pull request. No row said anything false of its record.

What a cell of the index depends on:

| Part | Depends on | Written by |
| --- | --- | --- |
| number, link, title, status word, date | the record alone | the pull request of the record |
| addenda | the record, which grows | the same |
| that the row is there; the number in a heading | every record | every pull request with a record |
| item status, the group, the items that cite the record | `docs/roadmap.json` and the category list | the lead's roadmap pull request |

The heads of records already on main did not change in this time: 17 were modified, none in its title or status line.

Rules 7 and 9 of the agents already leave the index to the lead. The check of a pull request asks for the opposite: it is red until
the pull request has rewritten the index. That contradiction is the cause.

## The design

`scripts/process_report.py --check` tells two things apart for `docs/adr/index.md`:

- **behind**: a record has no row yet; a count in a heading, an item status, a group, the items that cite a record, or an
  addenda count lower than the record's differs from what would be written now. It prints one line that starts with `NOTE`, says
  how many and which records have no row, and does not fail.
- **wrong**: a row for a record that does not exist; a title, status word or date that is not the record's; more addenda than the
  record has; an item that the record's file name does not name; an item status that is no status; the same row twice; any
  other line that the generator does not write. It fails, one line for each.

A missing index fails as before. Every other generated page is compared exactly as before: only the lead's roadmap pull requests
change those. `--write` is unchanged; the lead's roadmap step runs it, and that brings the index up to date. The page says in
its head that a newer record may not be listed yet.

A pull request then adds its record and leaves the index alone, as rule 9 says, so two of them have no line in common.

Not chosen: an index that is no longer committed (three pages link to it, and an existing test names it among the generated
files); an index without counts (rows that are neighbours still conflict); a job that writes it on main (it may not push).

The numbers of the two Studio files are asserted by existing tests. They are left alone here, and the exact texts of a
proposal go to the lead.

## Checks (rule 14)

New tests in `scripts/test_process_report_adr1550.py`; they run in `ci.yml`'s self-test job.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R0 | the first commit after 7fb274e7e holds the brief and this file alone | as stated | rule 1 | as stated | exact | code verification |
| M1 | in a git repository, two branches each add a record of neighbouring numbers in one group and leave the index; both merge into main one after the other | no conflict; `--check` exits 0 on each branch and after each merge, with a NOTE that names the records without a row | the brief | as stated | exact | code verification |
| M2 | negative control: the same two branches, each writing the index | the second merge conflicts in the index | the measurement above | conflict | exact | code verification |
| M3 | a roadmap commit made with `--write` on the state before the second merge | merges without conflict; `--check` exits 0; `--write` then `--check` prints no NOTE | the brief | as stated | exact | code verification |
| B1 | each kind of "behind" of the design, one at a time | exit 0 and a NOTE | the design | all | exact | code verification |
| W1 | each kind of "wrong" of the design, one at a time, and a missing index | exit 1 and a FAIL line that names the index | the brief ("really wrong") | all | exact | code verification |
| P1 | another generated page that is not current | exit 1 as before | the design | 1 | exact | unchanged default output |
| H1 | the index of b1252e5f2 and of 7beecebc9 beside their records and roadmap, read by the new check (static, on the machine) | behind, not wrong | the measurement above | as stated | exact | code verification |
| Q1 | the existing tests of `scripts/` unedited; `git apply --check` of every tracked patch; `process_report.py --check` | pass; none refused; no failure | rules 3, 7, 16 | pass | exact | unchanged default output |

Mutations, both committed: X1, every difference of the index counts as behind (W1 catches it). X2, a record without a row counts
as wrong (M1 catches it).

## Decision rule

Done when every row is met on the hosted run of the pull request. Partial when one is missed.

## Addendum 1: results (2026-12-25)

Runs 51768976640 (`ci.yml`) and 51768976695 (`pr-check.yml`) of pull request 1347, on commit b7705eafb.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R0 | the brief and this file alone | commit c93db7e0a holds these two files | yes |
| M1 | no conflict, exit 0, a NOTE naming the records | as stated on both branches and after both merges | yes |
| M2 | the second merge conflicts in the index | it does, and in no other file | yes |
| M3 | no conflict, exit 0, no NOTE after `--write` | as stated | yes |
| B1 | exit 0 and a NOTE | 6 of 6 kinds | yes |
| W1 | exit 1 and a FAIL line naming the index | 12 of 12 kinds, and the missing index | yes |
| P1 | exit 1 as before | 1 | yes |
| H1 | behind, not wrong | both behind with 0 wrong lines; the other 16 merges on main current | yes |
| Q1 | pass; none refused; no failure | 682 tests OK, 11 skipped; every patch applies; 0 failures, with a NOTE that this record has no row | yes |

Both mutations were caught (6 of 6 in the job, with the four older ones of the script). For H1 the sentence that this change adds
to the page's head was first put into the old pages.

Deviation: the first self-test job hung ten minutes in `git fetch`, before any test, and was cancelled by its time limit. That
job alone was started again and passed; its commit was the same.

Not covered:

- A title, status word or date changed on main while a roadmap pull request writes the old one into a new row: main is then
  red, and truthfully so. It happened 0 times in 17 changed records.
- `docs/reference-data.md`, made from one fragment per item, was in conflict in 2 of the 57 merges. It is compared as before.
- How long the index may stay behind has no limit; the NOTE is the only reminder.
- The two Studio files: a proposal with the lead. Replayed without their counts and with one name per line, the 13 merges
  that conflicted in one of them would leave 1 conflict, in the rows of the inventory.

Size (actual): done; 0; 0; 1; 26995. Decision: done, by the registered rule.

### For the lead: roadmap entries

> No item belongs to this record, so there is no proposal file. A pull request with a new record leaves docs/adr/index.md alone; the roadmap step writes it.

## Addendum 2: the totals leave the two Studio lists (2026-12-26)

The proposal named above under "Not covered" is carried out on the maintainer's answer of 2026-12-26 (item 104), as the lead passed
it on. It was not registered before its code, and it moves no limit of this record.

- `inventory.json` has no `counts` any more, and `docs/studio-coverage.md` has no summary and no number in a heading. The page has
  one line for each name; the case keys are named by section and the CLI options by command, as before.
- `scripts/studio_counts.py`, its test and its planted fault are gone (they came with ADR 1488): there is no number left to
  recount. After a merge that adds rows to the inventory, `npm run capabilities -- --report-only` in `apps/studio-web` writes the
  page again; it needs no engine and no packages.
- Existing tests changed, as approved: two titles and the checks of the totals in `tests/unit/capabilities.spec.ts`. The report must
  still name every service method, MCP tool, CLI command, monitor key, case section and command with options, now each on a line of
  its own. That the page is what the generator writes, and the inventory what the engine reports, is checked as before.

What is given up: a lost row no longer shows as a wrong total. The comparison with the engine finds it, where `rcfd` is built, as
in the hosted job. Rows for neighbouring names can still conflict; both are then kept, in order.

The text of the change was made at b7705eafb and made again here on main with F-1444, whose 1610 rows are unchanged.
