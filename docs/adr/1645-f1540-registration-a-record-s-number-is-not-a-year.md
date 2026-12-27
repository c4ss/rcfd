# ADR 1645: F-1540 registration: the number of a record is not a year

Status: **REGISTERED 2026-12-27, before any code of F-1540 and before any run of its checks.** Results go in an addendum at the end.

There is no brief file: the lead gave the task as a message. Rules: [agent-rules.md](../process/agent-rules.md), version 10.

Size (agent): done; 0; 0; 0; 20000

## The fault

Section s of `scripts/process_report.py` asks for a place (page, equation, table) beside each source that an ADR names. It takes a name and a number
from 1500 to 2099 in brackets for an author and a year. Since the records reached 1500, a record's own number in brackets, `ADR` and four
digits followed by a comma, is taken for the source "ADR 1626" and fails.

**Repair:** `ADR` and `ADRs` join the words that are no surname (`NOT_SURNAMES`). Nothing else changes.

## Checks

`scripts/test_process_report_f1540.py`.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | a record's number from 1500 on in brackets: with a comma, a semicolon, alone, two of them, and with the number itself in brackets | no source named | the task | none | exact | code verification |
| A2 | an author and a year in the same block as such a number, without a place | that source fails, and it alone | rule 4 | one | exact | code verification |
| A3 | the sources that section s names in all records of main, before and after | equal, but for names `ADR` and `ADRs` | the task | equal | exact | unchanged default output |

A3 is run once by hand. Committed mutation: the two words are taken out again; A1 must fail. Done if every row holds.

## Addendum 1: results (2026-12-27)

| Id | Limit | Measured | Met |
|---|---|---|---|
| A1, A2 | exact | both tests pass | yes |
| A3 | equal, but for `ADR` and `ADRs` | 685 mentions of a source before, 663 after; the 22 that went are all numbers of records, in 11 files; the rest are equal and in the same order | yes |

In those 11 files the number had passed only because the same block names a table or a section. The mutation fails A1 and A2 and is committed as
`scripts/test_process_report_f1540.mutation.patch`. The existing tests of the process report pass unedited. Run on Windows by hand; the job of `ci.yml`
runs them on Linux.

Decision by the registered rule: **done**. Size (agent), actual: done; 0; 0; 0; about 15000.

For the lead: roadmap entries.

> ADR 1645, 2026-12-27, done: the process report no longer takes the number of a record from 1500 on, in brackets, for the year of a source; every other source it names is unchanged.
