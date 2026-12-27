# Process

How work on rcfd is issued, recorded, checked and merged. [agent-rules.md](agent-rules.md) is the rule set every agent
follows, in both streams. [lead-process.md](lead-process.md) is the lead's side: issuing, merging, the single writer of each
shared file, questions to the maintainer and the full run. [pull-requests.md](pull-requests.md) is the route to main: the
process, the chain and the settings of main. [tolerances.md](tolerances.md) is the draft table of allowed
limits by class of check. [Briefs](../adr/briefs/README.md) holds what each agent was told. `ledger.tsv` in this folder is
the record of merges into main and of full runs, written on main only; the `exceptions/` folder holds the lists of known
cases that the checks of the process report pass over, which only shrink.
One of them, `new-builder-uses.txt`, is written by hand: a pull request that must use a mesh builder once more adds its file, item and
reason there ([ADR 1638](../adr/1638-f1533-registration-the-use-of-shape-builders-cannot-rise.md)).
[documentation-process-review.md](documentation-process-review.md) is the review these pages came from, with the
maintainer's decisions of 2026-11-18.
[framework-reconciliation.md](framework-reconciliation.md) says how a wider proposal of 2026-11-17, kept in the folder
`framework-2026-11-17/`, stands against these pages: what of it is adopted and what is not.

Commands, from the repository root:

    python scripts/process_report.py            print the report
    python scripts/process_report.py --write    write the generated pages ([the ADR index](../adr/index.md), the overview numbers, the area lists)
    python scripts/process_report.py --check    exit non-zero if a generated page is stale or a check fails (CI); an ADR index that only lacks newer records is a NOTE
    python scripts/process_report.py --weekly   the weekly list for the maintainer
    python scripts/push_main.py                 the route to main before 2026-12-24: checks, selected tests, ledger line and push
