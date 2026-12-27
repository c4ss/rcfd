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
